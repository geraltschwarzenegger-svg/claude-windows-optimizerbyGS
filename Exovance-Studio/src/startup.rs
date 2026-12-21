//! Read-only inventory of Windows Run values, StartupApproved flags, and
//! Startup folders. Never resolves or executes commands, and never stores raw
//! commands or tokens on disk.
use anyhow::{ensure, Context, Result};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{ErrorKind, Read, Write},
    path::Path,
};

const BASELINE: &str = "startup-run-v1.json";
const MAX_BYTES: u64 = 2 * 1024 * 1024;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum StartupState {
    Enabled,
    Disabled,
    #[default]
    Unknown,
}

impl StartupState {
    pub fn label(self, ru: bool) -> &'static str {
        match (self, ru) {
            (Self::Enabled, true) => "Включено",
            (Self::Enabled, false) => "Enabled",
            (Self::Disabled, true) => "Отключено в Windows",
            (Self::Disabled, false) => "Disabled in Windows",
            (Self::Unknown, true) => "Не подтверждено",
            (Self::Unknown, false) => "Unconfirmed",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StartupItem {
    pub label: String,
    pub source: String,
    pub state: StartupState,
    pub safety_lock: Option<&'static str>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StartupReport {
    pub total: usize,
    pub enabled_count: usize,
    pub disabled_count: usize,
    pub baseline_exists: bool,
    pub entries: Vec<String>,
    pub items: Vec<StartupItem>,
    pub added: Vec<String>,
    pub changed: Vec<String>,
    pub removed: Vec<String>,
    pub errors: Vec<String>,
    // Only scan() can produce a complete snapshot eligible for acceptance.
    current: Option<Snapshot>,
    previous: Option<Snapshot>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Snapshot {
    values: BTreeMap<String, Entry>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Entry {
    label: String,
    command_fingerprint: u64,
    #[serde(default)]
    state: StartupState,
}

/// Decodes Windows Explorer `StartupApproved` 12-byte binary value:
/// First byte `0x02` or `0x06` (even non-zero) means Enabled; `0x03` or odd means Disabled.
pub fn parse_startup_approved(bytes: &[u8]) -> StartupState {
    let Some(&first) = bytes.first() else {
        return StartupState::Unknown;
    };
    if bytes.len() < 4 {
        return StartupState::Unknown;
    }
    if first == 2 || first == 6 {
        StartupState::Enabled
    } else if first & 1 == 1 {
        StartupState::Disabled
    } else {
        StartupState::Unknown
    }
}

/// Classifies critical security, anti-cheat, audio, and GPU tray items that
/// should be clearly marked as protected from accidental disabling.
pub fn classify_safety_lock(name: &str) -> Option<&'static str> {
    let low = name.to_ascii_lowercase();
    if low.contains("securityhealth") || low.contains("defender") {
        Some("Безопасность Windows")
    } else if low.contains("vgtray")
        || low.contains("vanguard")
        || low.contains("faceit")
        || low.contains("easyanticheat")
        || low.contains("battleye")
    {
        Some("Античит")
    } else if low.contains("rtkaud") || low.contains("realtek") {
        Some("Аудиодрайвер")
    } else if low.contains("nvidia") || low.contains("nvbackend") || low.contains("amd") {
        Some("Драйвер GPU")
    } else {
        None
    }
}

// Stable FNV-1a for detecting accidental changes across builds. This is not
// a security check. Neither the command nor its arguments go to disk or logs.
fn fingerprint(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
    })
}

impl Snapshot {
    fn insert_with_state(
        &mut self,
        source: &str,
        name: &str,
        kind: u32,
        data: &[u8],
        state: StartupState,
    ) -> Result<()> {
        let identity = format!(
            "{source}/{:016x}",
            fingerprint(name.to_lowercase().as_bytes())
        );
        // Registry value names are untrusted UI text. Some applications also
        // use their launch command as a value name; omit paths and switches.
        let visible = name
            .split(['\\', '/', ':', '"', '\'', '='])
            .next()
            .unwrap_or("")
            .split(" -")
            .next()
            .unwrap_or("")
            .trim();
        let mut label: String = visible
            .chars()
            .take(100)
            .filter(|c| {
                !c.is_control() && !matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
            })
            .collect();
        if label.len() != name.len() || label.is_empty() {
            label.push_str(&format!("… ({})", &identity[identity.len() - 6..]));
        }
        let entry = Entry {
            label: format!("{source} · {label}"),
            command_fingerprint: fingerprint(data) ^ u64::from(kind),
            state,
        };
        ensure!(
            self.values.insert(identity, entry).is_none(),
            "Run changed during enumeration"
        );
        Ok(())
    }

    #[cfg(test)]
    fn insert(&mut self, source: &str, name: &str, kind: u32, data: &[u8]) -> Result<()> {
        self.insert_with_state(source, name, kind, data, StartupState::Enabled)
    }
}

fn read_baseline(root: &Path) -> Result<Option<Snapshot>> {
    let file = match File::open(root.join(BASELINE)) {
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(None),
        other => other.context("Run inventory")?,
    };
    let mut bytes = Vec::new();
    file.take(MAX_BYTES + 1).read_to_end(&mut bytes)?;
    ensure!(bytes.len() as u64 <= MAX_BYTES, "Run inventory too large");
    serde_json::from_slice(&bytes)
        .map(Some)
        .context("Run inventory")
}

fn compare(root: &Path, now: Snapshot, mut errors: Vec<String>) -> StartupReport {
    let previous = read_baseline(root).unwrap_or_else(|err| {
        errors.push(format!("{err:#}"));
        None
    });
    let mut items: Vec<StartupItem> = now
        .values
        .values()
        .map(|e| {
            let source = e.label.split(" · ").next().unwrap_or("").to_owned();
            StartupItem {
                label: e.label.clone(),
                source,
                state: e.state,
                safety_lock: classify_safety_lock(&e.label),
            }
        })
        .collect();
    items.sort_by(|a, b| a.label.cmp(&b.label));
    let enabled_count = items
        .iter()
        .filter(|i| i.state == StartupState::Enabled)
        .count();
    let disabled_count = items
        .iter()
        .filter(|i| i.state == StartupState::Disabled)
        .count();

    let mut report = StartupReport {
        total: now.values.len(),
        enabled_count,
        disabled_count,
        baseline_exists: previous.is_some(),
        entries: now.values.values().map(|e| e.label.clone()).collect(),
        items,
        errors,
        ..Default::default()
    };
    report.entries.sort();
    // Never report a deletion or let the user accept an incomplete scan.
    if !report.errors.is_empty() {
        return report;
    }
    if let Some(old) = &previous {
        for (key, entry) in &now.values {
            match old.values.get(key) {
                None => report.added.push(entry.label.clone()),
                Some(prev) if prev.command_fingerprint != entry.command_fingerprint => {
                    report.changed.push(entry.label.clone());
                }
                _ => {}
            }
        }
        for (key, entry) in &old.values {
            if !now.values.contains_key(key) {
                report.removed.push(entry.label.clone());
            }
        }
        report.added.sort();
        report.changed.sort();
        report.removed.sort();
    }
    report.current = Some(now);
    report.previous = previous;
    report
}

pub fn scan(data_root: &Path) -> StartupReport {
    let (current, errors) = enumerate();
    compare(data_root, current, errors)
}

/// Explicit acknowledgement only. Reject stale inventory and stale baselines.
pub fn accept(data_root: &Path, report: &StartupReport) -> Result<()> {
    save_checked(data_root, report, &scan(data_root))
}

fn save_checked(root: &Path, shown: &StartupReport, fresh: &StartupReport) -> Result<()> {
    ensure!(
        shown.errors.is_empty() && shown == fresh,
        "Run inventory changed or unavailable. Refresh (F5)."
    );
    let snapshot = fresh.current.as_ref().context("Incomplete Run inventory")?;
    let encoded = serde_json::to_vec(snapshot)?;
    ensure!(encoded.len() as u64 <= MAX_BYTES, "Run inventory too large");
    fs::create_dir_all(root)?;
    let temp = root.join(format!("startup-{}.tmp", uuid::Uuid::new_v4()));
    let mut file = File::create_new(&temp)?;
    let result = (|| -> Result<()> {
        file.write_all(&encoded)?;
        file.sync_all()?;
        drop(file);
        // Same-directory rename keeps the old baseline intact on failure.
        fs::rename(&temp, root.join(BASELINE))?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

#[cfg(not(windows))]
fn enumerate() -> (Snapshot, Vec<String>) {
    (Snapshot::default(), vec!["Windows only".into()])
}

#[cfg(windows)]
fn enumerate() -> (Snapshot, Vec<String>) {
    use anyhow::bail;
    use std::{
        collections::HashMap,
        path::PathBuf,
        ptr::{null, null_mut},
    };
    use windows_sys::Win32::{
        Foundation::{
            ERROR_FILE_NOT_FOUND, ERROR_NO_MORE_ITEMS, ERROR_PATH_NOT_FOUND, ERROR_SUCCESS,
            FILETIME,
        },
        System::Registry::{
            RegCloseKey, RegEnumValueW, RegOpenKeyExW, RegQueryInfoKeyW, HKEY, HKEY_CURRENT_USER,
            HKEY_LOCAL_MACHINE, KEY_QUERY_VALUE, KEY_WOW64_32KEY, KEY_WOW64_64KEY, REG_BINARY,
            REG_EXPAND_SZ, REG_SZ,
        },
    };

    struct Key(HKEY);
    impl Drop for Key {
        fn drop(&mut self) {
            unsafe {
                RegCloseKey(self.0);
            }
        }
    }

    fn key_state(key: &Key) -> Result<(u32, u32, u32)> {
        let mut count = 0;
        let mut time = FILETIME {
            dwLowDateTime: 0,
            dwHighDateTime: 0,
        };
        let code = unsafe {
            RegQueryInfoKeyW(
                key.0,
                null_mut(),
                null_mut(),
                null(),
                null_mut(),
                null_mut(),
                null_mut(),
                &mut count,
                null_mut(),
                null_mut(),
                null_mut(),
                &mut time,
            )
        };
        ensure!(code == ERROR_SUCCESS, "RegQueryInfoKeyW · Win32 {code}");
        Ok((count, time.dwLowDateTime, time.dwHighDateTime))
    }

    fn read_approved(hive: HKEY, subkey: &str, view: u32) -> HashMap<String, StartupState> {
        let mut map = HashMap::new();
        let path: Vec<u16> = subkey.encode_utf16().chain([0]).collect();
        let mut raw = null_mut();
        let status =
            unsafe { RegOpenKeyExW(hive, path.as_ptr(), 0, KEY_QUERY_VALUE | view, &mut raw) };
        if status != ERROR_SUCCESS {
            return map;
        }
        let key = Key(raw);
        let Ok(initial) = key_state(&key) else {
            return map;
        };
        let mut name = vec![0u16; 1024];
        let mut data = vec![0u8; 64];
        for index in 0..initial.0.min(4096) {
            let mut chars = name.len() as u32;
            let mut bytes = data.len() as u32;
            let mut kind = 0;
            let st = unsafe {
                RegEnumValueW(
                    key.0,
                    index,
                    name.as_mut_ptr(),
                    &mut chars,
                    null(),
                    &mut kind,
                    data.as_mut_ptr(),
                    &mut bytes,
                )
            };
            if st == ERROR_NO_MORE_ITEMS {
                break;
            }
            if st == ERROR_SUCCESS && kind == REG_BINARY && chars > 0 {
                if let Ok(vname) = String::from_utf16(&name[..chars as usize]) {
                    map.insert(
                        vname.to_lowercase(),
                        parse_startup_approved(&data[..bytes as usize]),
                    );
                }
            }
        }
        map
    }

    fn collect(
        snapshot: &mut Snapshot,
        source: &str,
        hive: HKEY,
        view: u32,
        approved_subkey: &str,
    ) -> Result<()> {
        let approved = read_approved(hive, approved_subkey, KEY_WOW64_64KEY);
        let path: Vec<u16> = r"Software\Microsoft\Windows\CurrentVersion\Run"
            .encode_utf16()
            .chain([0])
            .collect();
        let mut raw = null_mut();
        let status =
            unsafe { RegOpenKeyExW(hive, path.as_ptr(), 0, KEY_QUERY_VALUE | view, &mut raw) };
        match status {
            ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND => return Ok(()),
            ERROR_SUCCESS => (),
            code => bail!("RegOpenKeyExW · Win32 {code}"),
        }
        let key = Key(raw);
        let initial = key_state(&key)?;
        ensure!(initial.0 <= 4096, "Too many Run entries");
        let mut name = vec![0u16; 16_384];
        let mut data = vec![0u8; 65_536];
        for index in 0..=initial.0 {
            let mut chars = name.len() as u32;
            let mut bytes = data.len() as u32;
            let mut kind = 0;
            let status = unsafe {
                RegEnumValueW(
                    key.0,
                    index,
                    name.as_mut_ptr(),
                    &mut chars,
                    null(),
                    &mut kind,
                    data.as_mut_ptr(),
                    &mut bytes,
                )
            };
            match status {
                ERROR_NO_MORE_ITEMS => {
                    ensure!(
                        index == initial.0 && key_state(&key)? == initial,
                        "Run changed during enumeration"
                    );
                    return Ok(());
                }
                ERROR_SUCCESS => (),
                code => bail!("RegEnumValueW · Win32 {code}"),
            }
            if matches!(kind, REG_SZ | REG_EXPAND_SZ) && chars != 0 {
                let value_name = String::from_utf16(&name[..chars as usize])?;
                let state = approved
                    .get(&value_name.to_lowercase())
                    .copied()
                    .unwrap_or(StartupState::Enabled);
                snapshot.insert_with_state(
                    source,
                    &value_name,
                    kind,
                    &data[..bytes as usize],
                    state,
                )?;
            }
        }
        bail!("Run changed during enumeration")
    }

    fn collect_folder(snapshot: &mut Snapshot, source: &str, dir: &Path, hive: HKEY) {
        if !dir.is_dir() {
            return;
        }
        let approved = read_approved(
            hive,
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\StartupFolder",
            KEY_WOW64_64KEY,
        );
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let file_name = entry.file_name().to_string_lossy().into_owned();
            if file_name.eq_ignore_ascii_case("desktop.ini") {
                continue;
            }
            let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
            let state = approved
                .get(&file_name.to_lowercase())
                .copied()
                .unwrap_or(StartupState::Enabled);
            let _ = snapshot.insert_with_state(source, &file_name, 0, &size.to_le_bytes(), state);
        }
    }

    let mut snapshot = Snapshot::default();
    let mut errors = Vec::new();
    for (source, hive, view, approved_key) in [
        (
            "HKCU",
            HKEY_CURRENT_USER,
            KEY_WOW64_64KEY,
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run",
        ),
        (
            "HKLM x64",
            HKEY_LOCAL_MACHINE,
            KEY_WOW64_64KEY,
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run",
        ),
        (
            "HKLM x86",
            HKEY_LOCAL_MACHINE,
            KEY_WOW64_32KEY,
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run32",
        ),
    ] {
        if let Err(err) = collect(&mut snapshot, source, hive, view, approved_key) {
            errors.push(format!("{source} · {err:#}"));
        }
    }
    if let Ok(appdata) = std::env::var("APPDATA") {
        let dir = PathBuf::from(appdata)
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs")
            .join("Startup");
        collect_folder(&mut snapshot, "Folder User", &dir, HKEY_CURRENT_USER);
    }
    if let Ok(prog_data) = std::env::var("ProgramData") {
        let dir = PathBuf::from(prog_data)
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs")
            .join("StartUp");
        collect_folder(&mut snapshot, "Folder All", &dir, HKEY_LOCAL_MACHINE);
    }
    (snapshot, errors)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root() -> std::path::PathBuf {
        std::env::temp_dir().join(format!("studio-run-{}", uuid::Uuid::new_v4()))
    }

    fn sample() -> Snapshot {
        let mut old = Snapshot::default();
        for (area, name) in [("HKLM x64", "App"), ("HKLM x86", "App"), ("HKCU", "A")] {
            old.insert(area, name, 1, b"private --token=secret")
                .unwrap();
        }
        old
    }

    #[cfg(windows)]
    #[test]
    fn windows_run_inventory_scan_never_creates_a_directory() {
        let dir = root();
        let report = scan(&dir);
        assert!(!dir.exists());
        assert_eq!(report.total, report.entries.len());
        assert_eq!(report.current.is_some(), report.errors.is_empty());
    }

    #[test]
    fn snapshot_is_explicit_and_contains_no_command() {
        let dir = root();
        let mut values = sample();
        values
            .insert(
                "HKCU",
                r"C:\private\secret.exe --token=secret",
                1,
                b"private",
            )
            .unwrap();
        let report = compare(&dir, values.clone(), vec![]);
        assert!(!dir.exists());
        assert_eq!(report.entries.len(), 4);
        assert!(report.added.is_empty() && !report.baseline_exists);
        save_checked(&dir, &report, &report).unwrap();
        let text = fs::read_to_string(dir.join(BASELINE)).unwrap();
        assert!(!text.contains("secret") && !text.contains("private"));
        let check = compare(&dir, values, vec![]);
        assert!(check.baseline_exists && check.errors.is_empty());
        assert!(check.added.is_empty() && check.changed.is_empty() && check.removed.is_empty());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn views_are_distinct_and_change_requires_new_acknowledgement() {
        let dir = root();
        let initial = compare(&dir, sample(), vec![]);
        save_checked(&dir, &initial, &initial).unwrap();
        let mut new = Snapshot::default();
        new.insert("HKLM x64", "app", 1, b"private --token=secret")
            .unwrap();
        new.insert("HKLM x86", "App", 1, b"updated").unwrap();
        new.insert("HKCU", "Новое", 2, b"start").unwrap();
        let current = compare(&dir, new.clone(), vec![]);
        assert_eq!(current.total, 3);
        assert_eq!(current.changed, ["HKLM x86 · App"]);
        assert_eq!(current.added, ["HKCU · Новое"]);
        assert_eq!(current.removed, ["HKCU · A"]);
        assert!(save_checked(&dir, &initial, &current).is_err());
        assert_eq!(read_baseline(&dir).unwrap(), Some(sample()));
        save_checked(&dir, &current, &current).unwrap();
        let latest = compare(&dir, new, vec![]);
        assert!(latest.changed.is_empty());
        assert!(save_checked(&dir, &current, &latest).is_err());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn incomplete_scans_and_broken_baselines_do_not_show_removals_or_overwrite() {
        let dir = root();
        let initial = compare(&dir, sample(), vec![]);
        save_checked(&dir, &initial, &initial).unwrap();
        let denied = compare(&dir, Snapshot::default(), vec!["HKLM x86 · Win32 5".into()]);
        assert!(denied.removed.is_empty() && !denied.errors.is_empty());
        assert!(save_checked(&dir, &denied, &denied).is_err());
        assert_eq!(read_baseline(&dir).unwrap(), Some(sample()));
        let gone = compare(&dir, Snapshot::default(), vec![]);
        assert_eq!(gone.removed.len(), 3);
        fs::write(dir.join(BASELINE), b"broken").unwrap();
        let bad = compare(&dir, sample(), vec![]);
        assert!(!bad.errors.is_empty() && bad.added.is_empty());
        assert!(save_checked(&dir, &bad, &bad).is_err());
        assert_eq!(fs::read(dir.join(BASELINE)).unwrap(), b"broken");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn decodes_startup_approved_flags_and_safety_locks() {
        assert_eq!(
            parse_startup_approved(&[2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
            StartupState::Enabled
        );
        assert_eq!(
            parse_startup_approved(&[6, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
            StartupState::Enabled
        );
        assert_eq!(
            parse_startup_approved(&[3, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8]),
            StartupState::Disabled
        );
        assert_eq!(parse_startup_approved(&[]), StartupState::Unknown);
        assert_eq!(
            classify_safety_lock("HKLM x64 · SecurityHealth"),
            Some("Безопасность Windows")
        );
        assert_eq!(classify_safety_lock("HKLM x64 · vgtray"), Some("Античит"));
        assert_eq!(
            classify_safety_lock("HKLM x64 · RtkAudUService64"),
            Some("Аудиодрайвер")
        );
        assert_eq!(classify_safety_lock("HKCU · Discord"), None);
    }
}
