//! Read-only inventory of Windows Run values. This does not resolve or
//! execute commands, and a Run entry need not be enabled by Task Manager.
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

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StartupReport {
    pub total: usize,
    pub baseline_exists: bool,
    pub entries: Vec<String>,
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
}

// Stable FNV-1a for detecting accidental changes across builds. This is not
// a security check. Neither the command nor its arguments go to disk or logs.
fn fingerprint(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
    })
}

impl Snapshot {
    fn insert(&mut self, source: &str, name: &str, kind: u32, data: &[u8]) -> Result<()> {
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
        };
        ensure!(
            self.values.insert(identity, entry).is_none(),
            "Run changed during enumeration"
        );
        Ok(())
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
    let mut report = StartupReport {
        total: now.values.len(),
        baseline_exists: previous.is_some(),
        entries: now.values.values().map(|e| e.label.clone()).collect(),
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
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::{
        Foundation::{
            ERROR_FILE_NOT_FOUND, ERROR_NO_MORE_ITEMS, ERROR_PATH_NOT_FOUND, ERROR_SUCCESS,
            FILETIME,
        },
        System::Registry::{
            RegCloseKey, RegEnumValueW, RegOpenKeyExW, RegQueryInfoKeyW, HKEY, HKEY_CURRENT_USER,
            HKEY_LOCAL_MACHINE, KEY_QUERY_VALUE, KEY_WOW64_32KEY, KEY_WOW64_64KEY, REG_EXPAND_SZ,
            REG_SZ,
        },
    };

    struct Key(HKEY);
    impl Drop for Key {
        fn drop(&mut self) {
            // SAFETY: constructed only after successful RegOpenKeyExW.
            unsafe {
                RegCloseKey(self.0);
            }
        }
    }

    // A changed key can reorder the remaining values while enumerating.
    // Avoid treating a skipped index as a removal in that case.
    fn key_state(key: &Key) -> Result<(u32, u32, u32)> {
        let mut count = 0;
        let mut time = FILETIME {
            dwLowDateTime: 0,
            dwHighDateTime: 0,
        };
        // SAFETY: valid key handle and writable outputs. Unused outputs are null.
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

    fn collect(snapshot: &mut Snapshot, source: &str, hive: HKEY, view: u32) -> Result<()> {
        let path: Vec<u16> = r"Software\Microsoft\Windows\CurrentVersion\Run"
            .encode_utf16()
            .chain([0])
            .collect();
        let mut raw = null_mut();
        // SAFETY: null-terminated key path and valid output pointer. No write permission.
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
            // SAFETY: name length in UTF-16 units, data length in bytes;
            // both capacities are reset for every entry. Reject truncated data.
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
                snapshot.insert(source, &value_name, kind, &data[..bytes as usize])?;
            }
        }
        bail!("Run changed during enumeration")
    }

    let mut snapshot = Snapshot::default();
    let mut errors = Vec::new();
    // HKCU Software is shared. HKLM Software has two views; do not address
    // the reserved Wow6432Node path directly.
    for (source, hive, view) in [
        ("HKCU", HKEY_CURRENT_USER, KEY_WOW64_64KEY),
        ("HKLM x64", HKEY_LOCAL_MACHINE, KEY_WOW64_64KEY),
        ("HKLM x86", HKEY_LOCAL_MACHINE, KEY_WOW64_32KEY),
    ] {
        if let Err(err) = collect(&mut snapshot, source, hive, view) {
            errors.push(format!("{source} · {err:#}"));
        }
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
}
