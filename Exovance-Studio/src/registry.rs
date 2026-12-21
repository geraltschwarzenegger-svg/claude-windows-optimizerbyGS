use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Hive {
    Hklm,
    Hkcu,
}

impl Hive {
    pub fn as_prefix(self) -> &'static str {
        match self {
            Self::Hklm => "HKLM",
            Self::Hkcu => "HKCU",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value")]
pub enum RegValue {
    Dword(u32),
    Qword(u64),
    String(String),
    ExpandString(String),
    MultiString(Vec<String>),
    Binary(Vec<u8>),
}

impl RegValue {
    /// Human-readable representation for GUI tables and live logs.
    pub fn display_short(&self) -> String {
        match self {
            Self::Dword(v) => {
                if *v <= 9999 {
                    format!("0x{v:08X} ({v})")
                } else {
                    format!("0x{v:08X}")
                }
            }
            Self::Qword(v) => format!("0x{v:016X}"),
            Self::String(s) | Self::ExpandString(s) => format!("\"{s}\""),
            Self::MultiString(items) => format!("[{}]", items.join(", ")),
            Self::Binary(bytes) => format!("REG_BINARY ({} B)", bytes.len()),
        }
    }
}

#[cfg_attr(not(windows), allow(dead_code))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RegDiffStatus {
    Applied,
    NotApplied,
    Drift,
    AccessDenied,
}

#[cfg_attr(not(windows), allow(dead_code))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegEntryAudit {
    pub hive: Hive,
    pub subkey: String,
    pub name: String,
    pub current: Option<RegValue>,
    pub target: Option<RegValue>,
    pub status: RegDiffStatus,
    pub error: Option<String>,
}

#[cfg_attr(not(windows), allow(dead_code))]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AuditSummary {
    pub total: usize,
    pub applied: usize,
    pub not_applied: usize,
    pub drift: usize,
    pub access_denied: usize,
}

#[cfg_attr(not(windows), allow(dead_code))]
pub fn inspect_ops(store: &impl RegStore, ops: &[RegEntrySpec]) -> Vec<RegEntryAudit> {
    let mut results = Vec::with_capacity(ops.len());
    for op in ops {
        let target = match &op.action {
            RegAction::Set { value, .. } => Some(value.clone()),
            RegAction::DeleteValue => None,
        };
        match store.read_value(op.hive, &op.subkey, &op.name) {
            Ok(current) => {
                let status = match (&target, &current) {
                    (Some(want), Some(cur)) if cur == want => RegDiffStatus::Applied,
                    (Some(_), Some(_)) => RegDiffStatus::Drift,
                    (Some(_), None) => RegDiffStatus::NotApplied,
                    (None, None) => RegDiffStatus::Applied,
                    (None, Some(_)) => RegDiffStatus::NotApplied,
                };
                results.push(RegEntryAudit {
                    hive: op.hive,
                    subkey: op.subkey.clone(),
                    name: op.name.clone(),
                    current,
                    target,
                    status,
                    error: None,
                });
            }
            Err(err) => {
                results.push(RegEntryAudit {
                    hive: op.hive,
                    subkey: op.subkey.clone(),
                    name: op.name.clone(),
                    current: None,
                    target,
                    status: RegDiffStatus::AccessDenied,
                    error: Some(format!("{err:#}")),
                });
            }
        }
    }
    results
}

#[cfg_attr(not(windows), allow(dead_code))]
pub fn summarize_audit(rows: &[RegEntryAudit]) -> AuditSummary {
    let mut summary = AuditSummary {
        total: rows.len(),
        ..Default::default()
    };
    for row in rows {
        match row.status {
            RegDiffStatus::Applied => summary.applied += 1,
            RegDiffStatus::NotApplied => summary.not_applied += 1,
            RegDiffStatus::Drift => summary.drift += 1,
            RegDiffStatus::AccessDenied => summary.access_denied += 1,
        }
    }
    summary
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RegAction {
    Set { value: RegValue, create_key: bool },
    DeleteValue,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegEntrySpec {
    pub hive: Hive,
    pub subkey: String,
    pub name: String,
    pub action: RegAction,
}

impl RegEntrySpec {
    pub fn dword(
        hive: Hive,
        subkey: impl Into<String>,
        name: impl Into<String>,
        val: u32,
        create_key: bool,
    ) -> Self {
        Self {
            hive,
            subkey: subkey.into(),
            name: name.into(),
            action: RegAction::Set {
                value: RegValue::Dword(val),
                create_key,
            },
        }
    }

    pub fn sz(
        hive: Hive,
        subkey: impl Into<String>,
        name: impl Into<String>,
        val: impl Into<String>,
        create_key: bool,
    ) -> Self {
        Self {
            hive,
            subkey: subkey.into(),
            name: name.into(),
            action: RegAction::Set {
                value: RegValue::String(val.into()),
                create_key,
            },
        }
    }

    pub fn delete(hive: Hive, subkey: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            hive,
            subkey: subkey.into(),
            name: name.into(),
            action: RegAction::DeleteValue,
        }
    }
}

pub trait RegStore {
    // All persistent stores require a durable snapshot before the first write.
    const PERSISTENT: bool = true;
    fn key_exists(&self, hive: Hive, subkey: &str) -> Result<bool>;
    fn enum_subkeys(&self, hive: Hive, subkey: &str) -> Result<Vec<String>>;
    fn read_value(&self, hive: Hive, subkey: &str, name: &str) -> Result<Option<RegValue>>;
    fn write_value(
        &mut self,
        hive: Hive,
        subkey: &str,
        name: &str,
        value: &RegValue,
        create_key: bool,
    ) -> Result<()>;
    fn delete_value(&mut self, hive: Hive, subkey: &str, name: &str) -> Result<bool>;
}

#[derive(Debug, Default, Clone, Copy)]
pub struct WindowsRegistry;

impl WindowsRegistry {
    pub fn new() -> Self {
        Self
    }
}

#[derive(Debug, Clone, Default)]
pub struct ApplyReport {
    pub title: String,
    pub total: usize,
    pub created: usize,
    pub updated: usize,
    pub deleted: usize,
    pub unchanged: usize,
    pub verified: usize,
    pub failed: usize,
    pub backup_path: Option<PathBuf>,
    pub errors: Vec<String>,
    pub verify_mismatches: Vec<String>,
    pub recovery: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct RestoreReport {
    pub title: String,
    pub restored: usize,
    pub deleted: usize,
    pub skipped: usize,
    pub failed: usize,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupEntry {
    pub hive: Hive,
    pub subkey: String,
    pub name: String,
    pub previous: Option<RegValue>,
    #[serde(default)]
    pub operation: Option<RegAction>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupSnapshot {
    pub version: u32,
    pub title: String,
    pub created_at: String,
    pub entries: Vec<BackupEntry>,
}

fn sanitize_slug(title: &str) -> String {
    let mut slug = String::new();
    let mut prev_dash = false;
    for ch in title.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !slug.is_empty() {
            slug.push('-');
            prev_dash = true;
        }
        if slug.len() >= 40 {
            break;
        }
    }
    let trimmed = slug.trim_matches('-').to_string();
    if trimmed.is_empty() {
        "tweak".to_string()
    } else {
        trimmed
    }
}

fn unique_backup_path(dir: &Path, title: &str) -> PathBuf {
    let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
    let slug = sanitize_slug(title);
    let primary = dir.join(format!("backup-{stamp}-{slug}.json"));
    if !primary.exists() {
        return primary;
    }
    for n in 2..1000u32 {
        let candidate = dir.join(format!("backup-{stamp}-{slug}-{n}.json"));
        if !candidate.exists() {
            return candidate;
        }
    }
    dir.join(format!(
        "backup-{stamp}-{slug}-{}.json",
        uuid::Uuid::new_v4()
    ))
}

/// Shared by the GUI, saved profiles and legacy backups.
fn normalize_guard_path(subkey: &str) -> String {
    let mut out = String::with_capacity(subkey.len());
    let mut prev_sep = false;
    for ch in subkey.chars() {
        if ch == '/' || ch == '\\' {
            if !prev_sep {
                out.push('\\');
                prev_sep = true;
            }
        } else {
            out.push(ch.to_ascii_lowercase());
            prev_sep = false;
        }
    }
    out
}

fn guard_target(subkey: &str) -> Result<()> {
    let path = normalize_guard_path(subkey);
    if [
        r"policies\system",
        "windows defender",
        "securityhealth",
        "windows security",
        "deviceguard",
        "codeintegrity",
        "mitigationoptions",
        "exploit protection",
        "firewallpolicy",
        r"services\luafv",
        r"services\windefend",
        r"services\wscsvc",
        r"services\mpssvc",
        r"services\bfe",
        r"services\wuauserv",
    ]
    .iter()
    .any(|k| path.contains(k))
    {
        bail!("Изменение параметров защиты в Studio заблокировано: {subkey}");
    }
    Ok(())
}

/// Operation-aware target guard: allows explicitly restoring critical Windows Update
/// / Base Filtering Engine services (`wuauserv` -> 2|3, `BFE` -> 2) while strictly
/// blocking disabling them or modifying any Windows security controls.
fn guard_target_op(subkey: &str, name: &str, action: &RegAction) -> Result<()> {
    let path = normalize_guard_path(subkey);
    if name.eq_ignore_ascii_case("Start") {
        if let RegAction::Set {
            value: RegValue::Dword(start),
            ..
        } = action
        {
            if (path.ends_with(r"services\wuauserv") && matches!(start, 2 | 3))
                || (path.ends_with(r"services\bfe") && *start == 2)
            {
                return Ok(());
            }
        }
    }
    guard_target(subkey)
}

pub fn apply_with_backup<S: RegStore>(
    store: &mut S,
    title: &str,
    ops: &[RegEntrySpec],
    backup_dir: Option<&Path>,
) -> Result<ApplyReport> {
    let mut report = ApplyReport {
        title: title.to_string(),
        total: ops.len(),
        ..Default::default()
    };

    // Only tests using an in-memory store may opt out of persistent backups.
    if S::PERSISTENT && !ops.is_empty() && backup_dir.is_none() {
        bail!("Нет папки резервных копий. Запись в реестр отменена.");
    }
    if S::PERSISTENT {
        for op in ops {
            guard_target_op(&op.subkey, &op.name, &op.action)?;
        }
    }
    let mut priors = Vec::with_capacity(ops.len());
    for op in ops {
        let prior = store
            .read_value(op.hive, &op.subkey, &op.name)
            .with_context(|| {
                format!(
                    "Не удалось сохранить исходное значение {}\\{}\\{}",
                    op.hive.as_prefix(),
                    op.subkey,
                    op.name
                )
            })?;
        priors.push(prior);
    }

    if let Some(dir) = backup_dir.filter(|_| !ops.is_empty()) {
        fs::create_dir_all(dir).with_context(|| {
            format!(
                "Не удалось создать папку резервных копий: {}",
                dir.display()
            )
        })?;
        let snapshot = BackupSnapshot {
            version: 2,
            title: title.to_string(),
            created_at: chrono::Local::now().to_rfc3339(),
            entries: ops
                .iter()
                .zip(priors.iter())
                .map(|(op, previous)| BackupEntry {
                    hive: op.hive,
                    subkey: op.subkey.clone(),
                    name: op.name.clone(),
                    previous: previous.clone(),
                    operation: Some(op.action.clone()),
                })
                .collect(),
        };
        let path = unique_backup_path(dir, title);
        let json = serde_json::to_string_pretty(&snapshot)?;
        fs::write(&path, json)
            .with_context(|| format!("Не удалось сохранить резервную копию: {}", path.display()))?;
        report.backup_path = Some(path);
    }

    for (op, prior) in ops.iter().zip(priors.iter()) {
        match &op.action {
            RegAction::Set { value, create_key } => {
                if prior.as_ref() == Some(value) {
                    report.unchanged += 1;
                    report.verified += 1;
                    continue;
                }
                match store.write_value(op.hive, &op.subkey, &op.name, value, *create_key) {
                    Ok(()) => {
                        if prior.is_none() {
                            report.created += 1;
                        } else {
                            report.updated += 1;
                        }
                        match store.read_value(op.hive, &op.subkey, &op.name) {
                            Ok(Some(ref actual)) if actual == value => {
                                report.verified += 1;
                            }
                            Ok(actual) => {
                                report.verify_mismatches.push(format!(
                                    "{}\\{} -> {}: ожидалось {}, прочитано {}",
                                    op.hive.as_prefix(),
                                    op.subkey,
                                    op.name,
                                    value.display_short(),
                                    actual.as_ref().map_or_else(
                                        || "отсутствует".into(),
                                        RegValue::display_short
                                    )
                                ));
                            }
                            Err(err) => {
                                report.verify_mismatches.push(format!(
                                    "{}\\{} -> {}: ошибка проверки чтения: {err:#}",
                                    op.hive.as_prefix(),
                                    op.subkey,
                                    op.name
                                ));
                            }
                        }
                    }
                    Err(err) => {
                        report.failed += 1;
                        report.errors.push(format!(
                            "{}\\{} -> {}: {err:#}",
                            op.hive.as_prefix(),
                            op.subkey,
                            op.name
                        ));
                    }
                }
            }
            RegAction::DeleteValue => match store.delete_value(op.hive, &op.subkey, &op.name) {
                Ok(true) => {
                    report.deleted += 1;
                    match store.read_value(op.hive, &op.subkey, &op.name) {
                        Ok(None) => report.verified += 1,
                        Ok(Some(actual)) => {
                            report.verify_mismatches.push(format!(
                                "{}\\{} -> {}: значение не удалилось ({})",
                                op.hive.as_prefix(),
                                op.subkey,
                                op.name,
                                actual.display_short()
                            ));
                        }
                        Err(err) => {
                            report.verify_mismatches.push(format!(
                                "{}\\{} -> {}: ошибка проверки удаления: {err:#}",
                                op.hive.as_prefix(),
                                op.subkey,
                                op.name
                            ));
                        }
                    }
                }
                Ok(false) => {
                    report.unchanged += 1;
                    report.verified += 1;
                }
                Err(err) => {
                    report.failed += 1;
                    report.errors.push(format!(
                        "{}\\{} -> {}: {err:#}",
                        op.hive.as_prefix(),
                        op.subkey,
                        op.name
                    ));
                }
            },
        }
    }

    report.failed += report.verify_mismatches.len();
    if report.failed > 0 && report.created + report.updated + report.deleted > 0 {
        if let Some(path) = report.backup_path.as_ref() {
            let text = match restore_backup_file(store, path) {
                Ok(r) => {
                    report.errors.extend(r.errors);
                    format!("Откат · восстановлено {}, удалено новых {}, без изменений {}, не подтверждено {}",r.restored,r.deleted,r.skipped,r.failed)
                }
                Err(e) => format!("Откат не подтверждён · {e:#}"),
            };
            report.recovery = Some(text);
        }
    }
    Ok(report)
}

pub fn read_backup_snapshot(backup_path: &Path) -> Result<BackupSnapshot> {
    let raw = fs::read_to_string(backup_path).with_context(|| {
        format!(
            "Не удалось прочитать файл резервной копии: {}",
            backup_path.display()
        )
    })?;
    serde_json::from_str(&raw).with_context(|| {
        format!(
            "Повреждённый JSON резервной копии: {}",
            backup_path.display()
        )
    })
}

pub fn restore_backup_file(store: &mut impl RegStore, backup_path: &Path) -> Result<RestoreReport> {
    restore_snapshot(store, read_backup_snapshot(backup_path)?)
}

pub fn restore_snapshot(
    store: &mut impl RegStore,
    snapshot: BackupSnapshot,
) -> Result<RestoreReport> {
    let mut report = RestoreReport {
        title: snapshot.title,
        ..Default::default()
    };

    if !matches!(snapshot.version, 1 | 2)
        || (snapshot.version == 2 && snapshot.entries.iter().any(|e| e.operation.is_none()))
    {
        bail!("Неизвестный или неполный формат резервной копии");
    }
    for entry in &snapshot.entries {
        if let Some(op) = &entry.operation {
            guard_target_op(&entry.subkey, &entry.name, op)?;
        } else {
            guard_target(&entry.subkey)?;
        }
    }
    for entry in &snapshot.entries {
        // Legacy v1 snapshots lack a postcondition. New backups must never
        // overwrite a third value written later by Windows or a driver.
        if let Some(operation) = &entry.operation {
            let expected = match operation {
                RegAction::Set { value, .. } => Some(value),
                RegAction::DeleteValue => None,
            };
            match store.read_value(entry.hive, &entry.subkey, &entry.name) {
                Ok(current) if current == entry.previous => {
                    report.skipped += 1;
                    continue;
                }
                Ok(current) if current.as_ref() == expected => {}
                result => {
                    report.failed += 1;
                    let why = result.err().map_or_else(
                        || "значение изменено после бэкапа".into(),
                        |e| e.to_string(),
                    );
                    report
                        .errors
                        .push(format!("{}\\{}: {why}", entry.subkey, entry.name));
                    continue;
                }
            }
        }
        let result = match &entry.previous {
            Some(value) => store
                .write_value(entry.hive, &entry.subkey, &entry.name, value, true)
                .map(|()| true),
            None => store.delete_value(entry.hive, &entry.subkey, &entry.name),
        }
        .and_then(|changed| {
            if store.read_value(entry.hive, &entry.subkey, &entry.name)? != entry.previous {
                bail!("Проверка отката не пройдена");
            }
            Ok(changed)
        });
        match result {
            Ok(false) => report.skipped += 1,
            Ok(true) if entry.previous.is_some() => report.restored += 1,
            Ok(true) => report.deleted += 1,
            Err(err) => {
                report.failed += 1;
                report.errors.push(format!(
                    "{}\\{} -> {}: {err:#}",
                    entry.hive.as_prefix(),
                    entry.subkey,
                    entry.name
                ));
            }
        }
    }

    Ok(report)
}

fn collect_backups(dir: &Path, depth: usize, out: &mut Vec<(SystemTime, PathBuf)>) -> Result<()> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Ok(());
    };
    for item in entries {
        let Ok(entry) = item else { continue };
        let path = entry.path();
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        if meta.is_dir() {
            if depth < 2 {
                collect_backups(&path, depth + 1, out)?;
            }
            continue;
        }
        if meta.is_file() {
            let is_backup = path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|name| name.starts_with("backup-") && name.ends_with(".json"));
            if is_backup {
                let mtime = meta.modified().unwrap_or(UNIX_EPOCH);
                out.push((mtime, path));
            }
        }
    }
    Ok(())
}

pub fn list_session_backups(root: &Path) -> Result<Vec<PathBuf>> {
    let logs_dir = root.join("logs").join("rust");
    if !logs_dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut found = Vec::new();
    collect_backups(&logs_dir, 0, &mut found)?;
    found.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.cmp(&a.1)));
    Ok(found.into_iter().map(|(_, path)| path).collect())
}

pub fn format_apply_summary(report: &ApplyReport) -> String {
    let mut out = format!(
        "Операция: {}\nВсего параметров: {}\nСоздано: {} · Обновлено: {} · Удалено: {} · Без изменений: {} · Ошибок: {}",
        report.title,
        report.total,
        report.created,
        report.updated,
        report.deleted,
        report.unchanged,
        report.failed
    );
    if let Some(note) = &report.recovery {
        out.push_str(&format!("\n{note}"));
    }
    if let Some(path) = &report.backup_path {
        out.push_str(&format!("\n\nРезервная копия: {}", path.display()));
    }
    if !report.errors.is_empty() {
        out.push_str("\n\nОшибки:");
        for err in &report.errors {
            out.push_str(&format!("\n- {err}"));
        }
    }
    out
}

#[cfg(any(windows, test))]
const REG_TYPE_SZ: u32 = 1;
#[cfg(any(windows, test))]
const REG_TYPE_EXPAND_SZ: u32 = 2;
#[cfg(any(windows, test))]
const REG_TYPE_BINARY: u32 = 3;
#[cfg(any(windows, test))]
const REG_TYPE_DWORD: u32 = 4;
#[cfg(any(windows, test))]
const REG_TYPE_MULTI_SZ: u32 = 7;
#[cfg(any(windows, test))]
const REG_TYPE_QWORD: u32 = 11;

#[cfg(any(windows, test))]
fn encode_utf16_sz(text: &str) -> Vec<u8> {
    text.encode_utf16()
        .chain(std::iter::once(0))
        .flat_map(u16::to_le_bytes)
        .collect()
}

#[cfg(any(windows, test))]
fn encode_utf16_multi_sz(items: &[String]) -> Vec<u8> {
    let mut words = Vec::new();
    for item in items {
        words.extend(item.encode_utf16());
        words.push(0);
    }
    words.push(0);
    if words.len() == 1 {
        words.push(0);
    }
    words.into_iter().flat_map(u16::to_le_bytes).collect()
}

#[cfg(any(windows, test))]
fn decode_utf16_sz(bytes: &[u8]) -> String {
    let mut words: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .copied()
        .map(u16::from_le_bytes)
        .collect();
    if let Some(pos) = words.iter().position(|&w| w == 0) {
        words.truncate(pos);
    }
    String::from_utf16_lossy(&words)
}

#[cfg(any(windows, test))]
fn decode_utf16_multi_sz(bytes: &[u8]) -> Vec<String> {
    let words: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .copied()
        .map(u16::from_le_bytes)
        .collect();
    words
        .split(|&w| w == 0)
        .take_while(|slice| !slice.is_empty())
        .map(String::from_utf16_lossy)
        .collect()
}

#[cfg(any(windows, test))]
fn encode_reg_value(value: &RegValue) -> (u32, Vec<u8>) {
    match value {
        RegValue::Dword(v) => (REG_TYPE_DWORD, v.to_le_bytes().to_vec()),
        RegValue::Qword(v) => (REG_TYPE_QWORD, v.to_le_bytes().to_vec()),
        RegValue::String(s) => (REG_TYPE_SZ, encode_utf16_sz(s)),
        RegValue::ExpandString(s) => (REG_TYPE_EXPAND_SZ, encode_utf16_sz(s)),
        RegValue::MultiString(items) => (REG_TYPE_MULTI_SZ, encode_utf16_multi_sz(items)),
        RegValue::Binary(bytes) => (REG_TYPE_BINARY, bytes.clone()),
    }
}

#[cfg(any(windows, test))]
fn decode_reg_value(value_type: u32, bytes: &[u8]) -> Result<RegValue> {
    match value_type {
        REG_TYPE_DWORD => {
            if bytes.len() < 4 {
                bail!("Некорректный размер REG_DWORD: {} байт", bytes.len());
            }
            Ok(RegValue::Dword(u32::from_le_bytes([
                bytes[0], bytes[1], bytes[2], bytes[3],
            ])))
        }
        REG_TYPE_QWORD => {
            if bytes.len() < 8 {
                bail!("Некорректный размер REG_QWORD: {} байт", bytes.len());
            }
            Ok(RegValue::Qword(u64::from_le_bytes([
                bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
            ])))
        }
        REG_TYPE_SZ => Ok(RegValue::String(decode_utf16_sz(bytes))),
        REG_TYPE_EXPAND_SZ => Ok(RegValue::ExpandString(decode_utf16_sz(bytes))),
        REG_TYPE_MULTI_SZ => Ok(RegValue::MultiString(decode_utf16_multi_sz(bytes))),
        REG_TYPE_BINARY => Ok(RegValue::Binary(bytes.to_vec())),
        other => bail!("Неподдерживаемый тип значения реестра: {other}"),
    }
}

#[cfg(windows)]
mod win {
    use super::{decode_reg_value, encode_reg_value, Hive, RegStore, RegValue, WindowsRegistry};
    use anyhow::{bail, Result};
    use windows_sys::Win32::{
        Foundation::{
            ERROR_FILE_NOT_FOUND, ERROR_MORE_DATA, ERROR_NO_MORE_ITEMS, ERROR_PATH_NOT_FOUND,
            ERROR_SUCCESS,
        },
        System::Registry::{
            RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegEnumKeyExW, RegOpenKeyExW,
            RegQueryValueExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE,
            KEY_ENUMERATE_SUB_KEYS, KEY_QUERY_VALUE, KEY_SET_VALUE, KEY_WOW64_64KEY,
            REG_OPTION_NON_VOLATILE, REG_SAM_FLAGS, REG_VALUE_TYPE,
        },
    };

    struct OwnedHkey(HKEY);

    impl Drop for OwnedHkey {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe {
                    RegCloseKey(self.0);
                }
            }
        }
    }

    fn root_hkey(hive: Hive) -> HKEY {
        match hive {
            Hive::Hklm => HKEY_LOCAL_MACHINE,
            Hive::Hkcu => HKEY_CURRENT_USER,
        }
    }

    fn to_wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn open_key(hive: Hive, subkey: &str, access: REG_SAM_FLAGS) -> Result<Option<OwnedHkey>> {
        let subkey_w = to_wide(subkey);
        let mut raw: HKEY = std::ptr::null_mut();
        let status = unsafe {
            RegOpenKeyExW(
                root_hkey(hive),
                subkey_w.as_ptr(),
                0,
                access | KEY_WOW64_64KEY,
                &mut raw,
            )
        };
        if status == ERROR_SUCCESS {
            Ok(Some(OwnedHkey(raw)))
        } else if status == ERROR_FILE_NOT_FOUND || status == ERROR_PATH_NOT_FOUND {
            Ok(None)
        } else {
            bail!(
                "RegOpenKeyExW({}\\{}) ошибка Win32 {}",
                hive.as_prefix(),
                subkey,
                status
            )
        }
    }

    fn create_key(hive: Hive, subkey: &str, access: REG_SAM_FLAGS) -> Result<OwnedHkey> {
        let subkey_w = to_wide(subkey);
        let mut raw: HKEY = std::ptr::null_mut();
        let status = unsafe {
            RegCreateKeyExW(
                root_hkey(hive),
                subkey_w.as_ptr(),
                0,
                std::ptr::null(),
                REG_OPTION_NON_VOLATILE,
                access | KEY_WOW64_64KEY,
                std::ptr::null(),
                &mut raw,
                std::ptr::null_mut(),
            )
        };
        if status == ERROR_SUCCESS {
            Ok(OwnedHkey(raw))
        } else {
            bail!(
                "RegCreateKeyExW({}\\{}) ошибка Win32 {}",
                hive.as_prefix(),
                subkey,
                status
            )
        }
    }

    impl RegStore for WindowsRegistry {
        fn key_exists(&self, hive: Hive, subkey: &str) -> Result<bool> {
            Ok(open_key(hive, subkey, KEY_QUERY_VALUE)?.is_some())
        }

        fn enum_subkeys(&self, hive: Hive, subkey: &str) -> Result<Vec<String>> {
            let Some(key) = open_key(hive, subkey, KEY_ENUMERATE_SUB_KEYS)? else {
                return Ok(Vec::new());
            };
            let mut out = Vec::new();
            let mut index = 0u32;
            let mut buf = vec![0u16; 512];
            loop {
                let mut len = buf.len() as u32;
                let status = unsafe {
                    RegEnumKeyExW(
                        key.0,
                        index,
                        buf.as_mut_ptr(),
                        &mut len,
                        std::ptr::null(),
                        std::ptr::null_mut(),
                        std::ptr::null_mut(),
                        std::ptr::null_mut(),
                    )
                };
                match status {
                    ERROR_SUCCESS => {
                        out.push(String::from_utf16_lossy(&buf[..len as usize]));
                        index += 1;
                    }
                    ERROR_MORE_DATA if buf.len() < 4096 => {
                        buf.resize(buf.len() * 2, 0);
                    }
                    ERROR_NO_MORE_ITEMS => break,
                    other => bail!(
                        "RegEnumKeyExW({}\\{}) ошибка Win32 {}",
                        hive.as_prefix(),
                        subkey,
                        other
                    ),
                }
            }
            Ok(out)
        }

        fn read_value(&self, hive: Hive, subkey: &str, name: &str) -> Result<Option<RegValue>> {
            let Some(key) = open_key(hive, subkey, KEY_QUERY_VALUE)? else {
                return Ok(None);
            };
            let name_w = to_wide(name);
            let mut value_type: REG_VALUE_TYPE = 0;
            let mut byte_len = 0u32;
            let status = unsafe {
                RegQueryValueExW(
                    key.0,
                    name_w.as_ptr(),
                    std::ptr::null(),
                    &mut value_type,
                    std::ptr::null_mut(),
                    &mut byte_len,
                )
            };
            if status == ERROR_FILE_NOT_FOUND {
                return Ok(None);
            }
            if status != ERROR_SUCCESS {
                bail!(
                    "RegQueryValueExW({}\\{}\\{}) ошибка Win32 {}",
                    hive.as_prefix(),
                    subkey,
                    name,
                    status
                );
            }

            let mut buf = vec![0u8; byte_len as usize];
            if byte_len > 0 {
                let mut attempts = 0u8;
                loop {
                    let mut len = buf.len() as u32;
                    let status = unsafe {
                        RegQueryValueExW(
                            key.0,
                            name_w.as_ptr(),
                            std::ptr::null(),
                            &mut value_type,
                            buf.as_mut_ptr(),
                            &mut len,
                        )
                    };
                    if status == ERROR_SUCCESS {
                        buf.truncate(len as usize);
                        break;
                    }
                    if status == ERROR_FILE_NOT_FOUND {
                        return Ok(None);
                    }
                    if status == ERROR_MORE_DATA && attempts < 4 {
                        attempts += 1;
                        buf.resize(len as usize, 0);
                        continue;
                    }
                    bail!(
                        "RegQueryValueExW({}\\{}\\{}) ошибка Win32 {}",
                        hive.as_prefix(),
                        subkey,
                        name,
                        status
                    );
                }
            }

            Ok(Some(decode_reg_value(value_type, &buf)?))
        }

        fn write_value(
            &mut self,
            hive: Hive,
            subkey: &str,
            name: &str,
            value: &RegValue,
            create_if_missing: bool,
        ) -> Result<()> {
            let key = if create_if_missing {
                create_key(hive, subkey, KEY_SET_VALUE)?
            } else {
                match open_key(hive, subkey, KEY_SET_VALUE)? {
                    Some(k) => k,
                    None => bail!("Ключ реестра не найден: {}\\{}", hive.as_prefix(), subkey),
                }
            };
            let (value_type, bytes) = encode_reg_value(value);
            let name_w = to_wide(name);
            let ptr = if bytes.is_empty() {
                std::ptr::null()
            } else {
                bytes.as_ptr()
            };
            let len = u32::try_from(bytes.len())?;
            let status = unsafe { RegSetValueExW(key.0, name_w.as_ptr(), 0, value_type, ptr, len) };
            if status != ERROR_SUCCESS {
                bail!(
                    "RegSetValueExW({}\\{}\\{}) ошибка Win32 {}",
                    hive.as_prefix(),
                    subkey,
                    name,
                    status
                );
            }
            Ok(())
        }

        fn delete_value(&mut self, hive: Hive, subkey: &str, name: &str) -> Result<bool> {
            let Some(key) = open_key(hive, subkey, KEY_SET_VALUE)? else {
                return Ok(false);
            };
            let name_w = to_wide(name);
            let status = unsafe { RegDeleteValueW(key.0, name_w.as_ptr()) };
            if status == ERROR_SUCCESS {
                Ok(true)
            } else if status == ERROR_FILE_NOT_FOUND {
                Ok(false)
            } else {
                bail!(
                    "RegDeleteValueW({}\\{}\\{}) ошибка Win32 {}",
                    hive.as_prefix(),
                    subkey,
                    name,
                    status
                )
            }
        }
    }
}

#[cfg(not(windows))]
impl RegStore for WindowsRegistry {
    fn key_exists(&self, _hive: Hive, _subkey: &str) -> Result<bool> {
        bail!("Windows Registry API is only available on Windows")
    }

    fn enum_subkeys(&self, _hive: Hive, _subkey: &str) -> Result<Vec<String>> {
        bail!("Windows Registry API is only available on Windows")
    }

    fn read_value(&self, _hive: Hive, _subkey: &str, _name: &str) -> Result<Option<RegValue>> {
        bail!("Windows Registry API is only available on Windows")
    }

    fn write_value(
        &mut self,
        _hive: Hive,
        _subkey: &str,
        _name: &str,
        _value: &RegValue,
        _create_key: bool,
    ) -> Result<()> {
        bail!("Windows Registry API is only available on Windows")
    }

    fn delete_value(&mut self, _hive: Hive, _subkey: &str, _name: &str) -> Result<bool> {
        bail!("Windows Registry API is only available on Windows")
    }
}

#[cfg(any(test, windows))]
#[derive(Debug, Default, Clone)]
struct MockKey {
    original_subkey: String,
    values: std::collections::BTreeMap<String, RegValue>,
}

#[cfg(any(test, windows))]
#[derive(Debug, Default, Clone)]
pub struct MockRegistry {
    denied_read: Option<String>,
    keys: std::collections::BTreeMap<(Hive, String), MockKey>,
}

#[cfg(any(test, windows))]
impl MockRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn seed_key(&mut self, hive: Hive, subkey: &str) {
        let mut built_original = String::new();
        for seg in subkey.split('\\').filter(|s| !s.is_empty()) {
            if !built_original.is_empty() {
                built_original.push('\\');
            }
            built_original.push_str(seg);
            let lower = built_original.to_ascii_lowercase();
            self.keys.entry((hive, lower)).or_insert_with(|| MockKey {
                original_subkey: built_original.clone(),
                values: std::collections::BTreeMap::new(),
            });
        }
    }

    pub fn seed(&mut self, hive: Hive, subkey: &str, name: &str, value: RegValue) {
        self.seed_key(hive, subkey);
        let lower_key = subkey.trim_matches('\\').to_ascii_lowercase();
        if let Some(node) = self.keys.get_mut(&(hive, lower_key)) {
            node.values.insert(name.to_ascii_lowercase(), value);
        }
    }
}

#[cfg(any(test, windows))]
impl RegStore for MockRegistry {
    const PERSISTENT: bool = false;
    fn key_exists(&self, hive: Hive, subkey: &str) -> Result<bool> {
        let lower = subkey.trim_matches('\\').to_ascii_lowercase();
        Ok(self.keys.contains_key(&(hive, lower)))
    }

    fn enum_subkeys(&self, hive: Hive, subkey: &str) -> Result<Vec<String>> {
        let parent_lower = subkey.trim_matches('\\').to_ascii_lowercase();
        let prefix = if parent_lower.is_empty() {
            String::new()
        } else {
            format!("{parent_lower}\\")
        };
        let mut found = std::collections::BTreeMap::new();
        for ((h, k_lower), node) in &self.keys {
            if *h != hive || !k_lower.starts_with(&prefix) {
                continue;
            }
            let rest = &node.original_subkey[prefix.len()..];
            if let Some(seg) = rest.split('\\').next().filter(|s| !s.is_empty()) {
                found
                    .entry(seg.to_ascii_lowercase())
                    .or_insert_with(|| seg.to_string());
            }
        }
        Ok(found.into_values().collect())
    }

    fn read_value(&self, hive: Hive, subkey: &str, name: &str) -> Result<Option<RegValue>> {
        if self.denied_read.as_deref() == Some(name) {
            bail!("Access denied");
        }
        let lower_key = subkey.trim_matches('\\').to_ascii_lowercase();
        Ok(self
            .keys
            .get(&(hive, lower_key))
            .and_then(|node| node.values.get(&name.to_ascii_lowercase()))
            .cloned())
    }

    fn write_value(
        &mut self,
        hive: Hive,
        subkey: &str,
        name: &str,
        value: &RegValue,
        create_key: bool,
    ) -> Result<()> {
        let trimmed = subkey.trim_matches('\\');
        let lower_key = trimmed.to_ascii_lowercase();
        if !self.keys.contains_key(&(hive, lower_key.clone())) {
            if !create_key {
                bail!("Ключ реестра не найден: {}\\{}", hive.as_prefix(), trimmed);
            }
            self.seed_key(hive, trimmed);
        }
        if let Some(node) = self.keys.get_mut(&(hive, lower_key)) {
            node.values.insert(name.to_ascii_lowercase(), value.clone());
        }
        Ok(())
    }

    fn delete_value(&mut self, hive: Hive, subkey: &str, name: &str) -> Result<bool> {
        let lower_key = subkey.trim_matches('\\').to_ascii_lowercase();
        let Some(node) = self.keys.get_mut(&(hive, lower_key)) else {
            return Ok(false);
        };
        Ok(node.values.remove(&name.to_ascii_lowercase()).is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utf16_roundtrip_for_sz_and_multi_sz() {
        let text = "Exovance · Профиль";
        let (ty, bytes) = encode_reg_value(&RegValue::String(text.into()));
        assert_eq!(ty, REG_TYPE_SZ);
        assert_eq!(
            decode_reg_value(ty, &bytes).unwrap(),
            RegValue::String(text.into())
        );

        let multi = vec!["Alpha".into(), "Бета".into()];
        let (mty, mbytes) = encode_reg_value(&RegValue::MultiString(multi.clone()));
        assert_eq!(mty, REG_TYPE_MULTI_SZ);
        assert_eq!(
            decode_reg_value(mty, &mbytes).unwrap(),
            RegValue::MultiString(multi)
        );

        let (empty_ty, empty_bytes) = encode_reg_value(&RegValue::MultiString(vec![]));
        assert_eq!(
            decode_reg_value(empty_ty, &empty_bytes).unwrap(),
            RegValue::MultiString(vec![])
        );
    }

    #[test]
    fn protected_settings_cannot_be_restored_by_a_backup() {
        for key in [
            r"Software\Microsoft\Windows\CurrentVersion\Policies\System",
            r"SYSTEM\CurrentControlSet\Services\luafv",
            r"Software\Policies\Microsoft\Windows Defender",
        ] {
            assert!(guard_target(key).is_err());
        }
    }
    #[test]
    fn partial_failure_restores_a_zero_and_removes_new_value() {
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        let mut reg = MockRegistry::new();
        reg.seed(Hive::Hkcu, "ready", "zero", RegValue::Dword(0));
        let ops = [
            RegEntrySpec::dword(Hive::Hkcu, "ready", "zero", 3, false),
            RegEntrySpec::dword(Hive::Hkcu, "ready", "missing", 0, false),
            RegEntrySpec::dword(Hive::Hkcu, "missing", "test", 9, false),
        ];
        let r = apply_with_backup(&mut reg, "partial", &ops, Some(&dir)).unwrap();
        assert_eq!(r.failed, 1);
        assert!(r.recovery.is_some());
        assert_eq!(
            reg.read_value(Hive::Hkcu, "ready", "zero").unwrap(),
            Some(RegValue::Dword(0))
        );
        assert_eq!(
            reg.read_value(Hive::Hkcu, "ready", "missing").unwrap(),
            None
        );
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn persistent_store_refuses_missing_backup_directory_before_any_io() {
        let ops = [RegEntrySpec::dword(Hive::Hkcu, "Test", "Value", 1, true)];
        let err = apply_with_backup(&mut WindowsRegistry::new(), "Test", &ops, None).unwrap_err();
        assert!(err.to_string().contains("резервных копий"));
    }

    #[test]
    fn legacy_snapshot_remains_readable_but_incomplete_v2_is_rejected() {
        let mut reg = MockRegistry::new();
        let data = r#"{"version":1,"title":"fixture","created_at":"","entries":[{"hive":"Hkcu","subkey":"Test","name":"A","previous":{"kind":"Dword","value":3}}]}"#;
        let mut backup: BackupSnapshot = serde_json::from_str(data).unwrap();
        backup.version = 2;
        assert!(restore_snapshot(&mut reg, backup.clone()).is_err());
        assert!(reg.keys.is_empty());
        backup.version = 1;
        assert_eq!(restore_snapshot(&mut reg, backup).unwrap().restored, 1);
    }

    #[test]
    fn preflight_read_failure_aborts_entire_batch() {
        let mut reg = MockRegistry::new();
        reg.denied_read = Some("B".into());
        let ops = ["A", "B"].map(|name| RegEntrySpec::dword(Hive::Hkcu, "Test", name, 1, true));
        assert!(apply_with_backup(&mut reg, "Test", &ops, None).is_err());
        assert!(reg.keys.is_empty());
    }

    #[test]
    fn restore_protects_later_edits_and_is_idempotent() {
        let mut reg = MockRegistry::new();
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        let ops = ["A", "B"].map(|name| RegEntrySpec::dword(Hive::Hkcu, "Test", name, 1, true));
        let path = apply_with_backup(&mut reg, "Test", &ops, Some(&dir))
            .unwrap()
            .backup_path
            .unwrap();
        reg.seed(Hive::Hkcu, "Test", "B", RegValue::Dword(7));
        let first = restore_backup_file(&mut reg, &path).unwrap();
        assert_eq!((first.deleted, first.failed), (1, 1));
        let second = restore_backup_file(&mut reg, &path).unwrap();
        assert_eq!((second.skipped, second.failed), (1, 1));
        assert_eq!(
            reg.read_value(Hive::Hkcu, "Test", "B").unwrap(),
            Some(RegValue::Dword(7))
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn apply_with_backup_and_restore_roundtrips_created_updated_and_deleted() {
        let root = std::env::temp_dir().join(format!("exovance-reg-test-{}", uuid::Uuid::new_v4()));
        let session_dir = root.join("logs").join("rust").join("session-1");

        let mut reg = MockRegistry::new();
        reg.seed(
            Hive::Hklm,
            r"SOFTWARE\Test",
            "ExistingDword",
            RegValue::Dword(5),
        );
        reg.seed(
            Hive::Hklm,
            r"SOFTWARE\Test",
            "UnchangedDword",
            RegValue::Dword(1),
        );
        reg.seed(
            Hive::Hkcu,
            r"Software\Test",
            "ToDelete",
            RegValue::String("old".into()),
        );

        let ops = vec![
            RegEntrySpec::dword(Hive::Hklm, r"SOFTWARE\Test", "ExistingDword", 0, true),
            RegEntrySpec::dword(Hive::Hklm, r"SOFTWARE\Test", "UnchangedDword", 1, true),
            RegEntrySpec::sz(Hive::Hklm, r"SOFTWARE\NewKey", "CreatedSz", "High", true),
            RegEntrySpec::delete(Hive::Hkcu, r"Software\Test", "ToDelete"),
        ];

        let apply_report =
            apply_with_backup(&mut reg, "UAC Test", &ops, Some(&session_dir)).unwrap();
        assert_eq!(apply_report.total, 4);
        assert_eq!(apply_report.created, 1);
        assert_eq!(apply_report.updated, 1);
        assert_eq!(apply_report.deleted, 1);
        assert_eq!(apply_report.unchanged, 1);
        assert_eq!(apply_report.failed, 0);

        let backup_path = apply_report.backup_path.clone().unwrap();
        assert!(backup_path.is_file());
        assert!(format_apply_summary(&apply_report).contains("UAC Test"));

        assert_eq!(
            reg.read_value(Hive::Hklm, r"SOFTWARE\Test", "ExistingDword")
                .unwrap(),
            Some(RegValue::Dword(0))
        );
        assert_eq!(
            reg.read_value(Hive::Hklm, r"SOFTWARE\NewKey", "CreatedSz")
                .unwrap(),
            Some(RegValue::String("High".into()))
        );
        assert_eq!(
            reg.read_value(Hive::Hkcu, r"Software\Test", "ToDelete")
                .unwrap(),
            None
        );

        let listed = list_session_backups(&root).unwrap();
        assert_eq!(listed, vec![backup_path.clone()]);

        let restore_report = restore_backup_file(&mut reg, &backup_path).unwrap();
        assert_eq!(restore_report.restored, 2);
        assert_eq!(restore_report.skipped, 1);
        assert_eq!(restore_report.deleted, 1);
        assert_eq!(restore_report.failed, 0);

        assert_eq!(
            reg.read_value(Hive::Hklm, r"SOFTWARE\Test", "ExistingDword")
                .unwrap(),
            Some(RegValue::Dword(5))
        );
        assert_eq!(
            reg.read_value(Hive::Hklm, r"SOFTWARE\NewKey", "CreatedSz")
                .unwrap(),
            None
        );
        assert_eq!(
            reg.read_value(Hive::Hkcu, r"Software\Test", "ToDelete")
                .unwrap(),
            Some(RegValue::String("old".into()))
        );

        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn write_without_create_key_fails_when_missing() {
        let mut reg = MockRegistry::new();
        let ops = vec![RegEntrySpec::dword(
            Hive::Hklm,
            r"SYSTEM\CurrentControlSet\Services\MissingSvc",
            "Start",
            4,
            false,
        )];
        let report = apply_with_backup(&mut reg, "Missing Service", &ops, None).unwrap();
        assert_eq!(report.failed, 1);
        assert_eq!(report.errors.len(), 1);
    }

    #[test]
    fn mock_enum_subkeys_is_case_insensitive_and_unique() {
        let mut reg = MockRegistry::new();
        reg.seed_key(Hive::Hklm, r"SYSTEM\Class\0001\Ndi");
        reg.seed_key(Hive::Hklm, r"system\class\0002");
        let subs = reg.enum_subkeys(Hive::Hklm, r"SYSTEM\CLASS").unwrap();
        assert_eq!(subs, vec!["0001".to_string(), "0002".to_string()]);
    }

    #[test]
    fn inspect_ops_distinguishes_applied_drift_and_not_applied() {
        let mut reg = MockRegistry::new();
        reg.seed(Hive::Hklm, r"SOFTWARE\Test", "Match", RegValue::Dword(1));
        reg.seed(Hive::Hklm, r"SOFTWARE\Test", "Diff", RegValue::Dword(5));
        reg.seed(
            Hive::Hklm,
            r"SOFTWARE\Test",
            "PresentToDel",
            RegValue::Dword(2),
        );

        let ops = vec![
            RegEntrySpec::dword(Hive::Hklm, r"SOFTWARE\Test", "Match", 1, true),
            RegEntrySpec::dword(Hive::Hklm, r"SOFTWARE\Test", "Diff", 0, true),
            RegEntrySpec::dword(Hive::Hklm, r"SOFTWARE\Test", "Missing", 1, true),
            RegEntrySpec::delete(Hive::Hklm, r"SOFTWARE\Test", "AlreadyGone"),
            RegEntrySpec::delete(Hive::Hklm, r"SOFTWARE\Test", "PresentToDel"),
        ];

        let rows = inspect_ops(&reg, &ops);
        assert_eq!(rows[0].status, RegDiffStatus::Applied);
        assert_eq!(rows[1].status, RegDiffStatus::Drift);
        assert_eq!(rows[2].status, RegDiffStatus::NotApplied);
        assert_eq!(rows[3].status, RegDiffStatus::Applied);
        assert_eq!(rows[4].status, RegDiffStatus::NotApplied);

        let summary = summarize_audit(&rows);
        assert_eq!(summary.total, 5);
        assert_eq!(summary.applied, 2);
        assert_eq!(summary.drift, 1);
        assert_eq!(summary.not_applied, 2);
        assert_eq!(summary.access_denied, 0);
    }

    #[test]
    fn guard_allows_wu_and_bfe_repair_but_blocks_disabling_or_security_writes() {
        let mut reg = MockRegistry::new();
        reg.seed(
            Hive::Hklm,
            r"SYSTEM\CurrentControlSet\Services\wuauserv",
            "Start",
            RegValue::Dword(4),
        );
        reg.seed(
            Hive::Hklm,
            r"SYSTEM\CurrentControlSet\Services\BFE",
            "Start",
            RegValue::Dword(4),
        );

        let repair = vec![
            RegEntrySpec::dword(
                Hive::Hklm,
                r"SYSTEM\CurrentControlSet\Services\wuauserv",
                "Start",
                3,
                false,
            ),
            RegEntrySpec::dword(
                Hive::Hklm,
                r"SYSTEM\CurrentControlSet\Services\BFE",
                "Start",
                2,
                false,
            ),
        ];
        // Verify operation-aware guard directly (enforced on persistent WindowsRegistry):
        for op in &repair {
            assert!(
                guard_target_op(&op.subkey, &op.name, &op.action).is_ok(),
                "repair op should be allowed: {}",
                op.subkey
            );
        }
        let rep = apply_with_backup(&mut reg, "WU Repair", &repair, None).unwrap();
        assert_eq!(rep.failed, 0);
        assert_eq!(rep.verified, 2);

        // Disabling wuauserv or BFE or touching Defender/UAC must stay strictly blocked!
        let disable_wu = RegEntrySpec::dword(
            Hive::Hklm,
            r"SYSTEM\CurrentControlSet\Services\wuauserv",
            "Start",
            4,
            false,
        );
        assert!(guard_target_op(&disable_wu.subkey, &disable_wu.name, &disable_wu.action).is_err());

        let disable_bfe = RegEntrySpec::dword(
            Hive::Hklm,
            r"SYSTEM\CurrentControlSet\Services\BFE",
            "Start",
            4,
            false,
        );
        assert!(
            guard_target_op(&disable_bfe.subkey, &disable_bfe.name, &disable_bfe.action).is_err()
        );

        let defender = RegEntrySpec::dword(
            Hive::Hklm,
            r"SOFTWARE\Policies\Microsoft\Windows Defender",
            "DisableAntiSpyware",
            1,
            true,
        );
        assert!(guard_target_op(&defender.subkey, &defender.name, &defender.action).is_err());
    }
}
