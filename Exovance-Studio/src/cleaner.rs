//! Safe, preview-first shader cache cleaner, disk cleanup planner, and system
//! drive space monitor. Strictly refuses symlinks/reparse points and reports
//! freed bytes vs locked/busy files honestly.
use serde::Serialize;
use std::{
    fs,
    path::{Path, PathBuf},
    time::{Duration, SystemTime},
};

const TEMP_MIN_AGE: Duration = Duration::from_secs(7 * 24 * 60 * 60);

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct DiskSpace {
    pub drive: String,
    pub free_bytes: u64,
    pub total_bytes: u64,
}

impl DiskSpace {
    pub fn free_gib(&self) -> f64 {
        self.free_bytes as f64 / (1024.0 * 1024.0 * 1024.0)
    }

    pub fn total_gib(&self) -> f64 {
        self.total_bytes as f64 / (1024.0 * 1024.0 * 1024.0)
    }

    pub fn low_space(&self) -> bool {
        self.total_bytes > 0 && self.free_bytes < 20 * 1024 * 1024 * 1024
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum CleanKind {
    ShaderCache,
    SafeDiskCleanup,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CleanTarget {
    pub label: String,
    pub path: PathBuf,
    pub min_age_days: u32,
    pub requires_admin: bool,
    pub file_count: usize,
    pub total_bytes: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct CleanPlan {
    pub targets: Vec<CleanTarget>,
    pub total_files: usize,
    pub total_bytes: u64,
    pub skipped_reparse: usize,
}

impl CleanPlan {
    pub fn needs_admin(&self) -> bool {
        self.targets
            .iter()
            .any(|t| t.requires_admin && t.file_count > 0)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct CleanOutcome {
    pub deleted_files: usize,
    pub freed_bytes: u64,
    pub locked_files: usize,
    pub access_denied: usize,
    pub skipped_reparse: usize,
    pub errors: Vec<String>,
}

impl CleanOutcome {
    pub fn summary(&self, ru: bool) -> String {
        let mb = self.freed_bytes as f64 / (1024.0 * 1024.0);
        if self.deleted_files == 0 && self.access_denied > 0 && self.locked_files == 0 {
            if ru {
                format!(
                    "Нет прав на удаление системных файлов ({}). Запустите от имени администратора.",
                    self.access_denied
                )
            } else {
                format!(
                    "Access denied for {} system files. Run as Administrator.",
                    self.access_denied
                )
            }
        } else if self.deleted_files == 0 && self.locked_files > 0 {
            if ru {
                format!(
                    "Файлы заняты активными приложениями: пропущено {} (закройте игры и повторите).",
                    self.locked_files
                )
            } else {
                format!(
                    "Files are in use by running apps: {} locked (close games and retry).",
                    self.locked_files
                )
            }
        } else if self.deleted_files == 0 && self.locked_files == 0 && self.access_denied == 0 {
            if ru {
                "Подходящих файлов для удаления не найдено.".into()
            } else {
                "No eligible files found to remove.".into()
            }
        } else if ru {
            let mut s = format!(
                "Освобождено {mb:.1} МБ · удалено файлов: {} · занято: {}",
                self.deleted_files, self.locked_files
            );
            if self.access_denied > 0 {
                s.push_str(&format!(" · нет прав: {}", self.access_denied));
            }
            s
        } else {
            let mut s = format!(
                "Freed {mb:.1} MB · deleted files: {} · locked: {}",
                self.deleted_files, self.locked_files
            );
            if self.access_denied > 0 {
                s.push_str(&format!(" · access denied: {}", self.access_denied));
            }
            s
        }
    }
}

pub fn format_bytes(bytes: u64) -> String {
    const MIB: f64 = 1024.0 * 1024.0;
    const GIB: f64 = 1024.0 * 1024.0 * 1024.0;
    if bytes as f64 >= GIB {
        format!("{:.2} GiB", bytes as f64 / GIB)
    } else if bytes as f64 >= MIB {
        format!("{:.1} MB", bytes as f64 / MIB)
    } else if bytes >= 1024 {
        format!("{:.0} KB", bytes as f64 / 1024.0)
    } else {
        format!("{bytes} B")
    }
}

pub fn system_drive_space() -> Option<DiskSpace> {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetDiskFreeSpaceExW(
                directory: *const u16,
                free_bytes_available: *mut u64,
                total_number_of_bytes: *mut u64,
                total_number_of_free_bytes: *mut u64,
            ) -> i32;
        }

        let drive = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into());
        let root = format!("{}\\", drive.trim_end_matches('\\'));
        let wide: Vec<u16> = std::ffi::OsStr::new(&root)
            .encode_wide()
            .chain([0])
            .collect();
        let mut free_avail = 0u64;
        let mut total = 0u64;
        let mut total_free = 0u64;
        let ok = unsafe {
            GetDiskFreeSpaceExW(wide.as_ptr(), &mut free_avail, &mut total, &mut total_free)
        };
        if ok != 0 {
            Some(DiskSpace {
                drive: root,
                free_bytes: free_avail,
                total_bytes: total,
            })
        } else {
            None
        }
    }
    #[cfg(not(windows))]
    {
        None
    }
}

fn is_reparse_or_symlink(path: &Path) -> bool {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return true;
    };
    if meta.file_type().is_symlink() {
        return true;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
        if meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return true;
        }
    }
    false
}

fn eligible_by_age(meta: &fs::Metadata, min_age: Option<Duration>, now: SystemTime) -> bool {
    let Some(min_age) = min_age else {
        return true;
    };
    let Ok(modified) = meta.modified() else {
        return false;
    };
    now.duration_since(modified).is_ok_and(|age| age >= min_age)
}

fn walk_scan(
    dir: &Path,
    min_age: Option<Duration>,
    now: SystemTime,
    files: &mut usize,
    bytes: &mut u64,
    skipped_reparse: &mut usize,
    depth: usize,
) {
    if depth > 12 || !dir.exists() {
        return;
    }
    if is_reparse_or_symlink(dir) {
        *skipped_reparse += 1;
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if is_reparse_or_symlink(&path) {
            *skipped_reparse += 1;
            continue;
        }
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if meta.is_dir() {
            walk_scan(
                &path,
                min_age,
                now,
                files,
                bytes,
                skipped_reparse,
                depth + 1,
            );
        } else if meta.is_file() && eligible_by_age(&meta, min_age, now) {
            *files += 1;
            *bytes = bytes.saturating_add(meta.len());
        }
    }
}

fn walk_delete(
    dir: &Path,
    min_age: Option<Duration>,
    now: SystemTime,
    outcome: &mut CleanOutcome,
    depth: usize,
    remove_empty_dir: bool,
) {
    if depth > 12 || !dir.exists() {
        return;
    }
    if is_reparse_or_symlink(dir) {
        outcome.skipped_reparse += 1;
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if is_reparse_or_symlink(&path) {
            outcome.skipped_reparse += 1;
            continue;
        }
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if meta.is_dir() {
            // Do not prune empty directories when an age filter is active (%TEMP%),
            // because running applications may own freshly created temp directories.
            walk_delete(&path, min_age, now, outcome, depth + 1, min_age.is_none());
        } else if meta.is_file() && eligible_by_age(&meta, min_age, now) {
            let size = meta.len();
            match fs::remove_file(&path) {
                Ok(()) => {
                    outcome.deleted_files += 1;
                    outcome.freed_bytes = outcome.freed_bytes.saturating_add(size);
                }
                Err(err) => {
                    // Distinguish Access Denied (Win32 5) from Sharing/Lock Violation (32/33).
                    if matches!(err.raw_os_error(), Some(32 | 33)) {
                        outcome.locked_files += 1;
                    } else if matches!(err.raw_os_error(), Some(5))
                        || err.kind() == std::io::ErrorKind::PermissionDenied
                    {
                        outcome.access_denied += 1;
                    } else if outcome.errors.len() < 12 {
                        outcome.errors.push(format!("{}: {err}", path.display()));
                    }
                }
            }
        }
    }
    if remove_empty_dir {
        let _ = fs::remove_dir(dir);
    }
}

fn shader_cache_roots() -> Vec<(&'static str, PathBuf)> {
    let mut out = Vec::new();
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        let local = PathBuf::from(local);
        out.push(("DirectX Shader Cache (D3DSCache)", local.join("D3DSCache")));
        out.push(("NVIDIA DXCache", local.join("NVIDIA").join("DXCache")));
        out.push(("NVIDIA GLCache", local.join("NVIDIA").join("GLCache")));
        out.push(("AMD DxCache", local.join("AMD").join("DxCache")));
        out.push(("AMD DxcCache", local.join("AMD").join("DxcCache")));
        out.push(("AMD VkCache", local.join("AMD").join("VkCache")));
        out.push(("Intel ShaderCache", local.join("Intel").join("ShaderCache")));
    }
    if let Ok(roaming) = std::env::var("APPDATA") {
        out.push((
            "NVIDIA ComputeCache",
            PathBuf::from(roaming).join("NVIDIA").join("ComputeCache"),
        ));
    }
    out
}

fn disk_cleanup_roots() -> Vec<(&'static str, PathBuf, u32, bool)> {
    let mut out = Vec::new();
    if let Ok(temp) = std::env::var("TEMP") {
        out.push((
            "Временные файлы пользователя (>7 дн.)",
            PathBuf::from(temp),
            7,
            false,
        ));
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        out.push((
            "Дампы сбоев приложений (CrashDumps)",
            PathBuf::from(local).join("CrashDumps"),
            0,
            false,
        ));
    }
    if let Ok(prog_data) = std::env::var("ProgramData") {
        let wer = PathBuf::from(prog_data)
            .join("Microsoft")
            .join("Windows")
            .join("WER");
        out.push((
            "Отчёты об ошибках Windows (Archive)",
            wer.join("ReportArchive"),
            0,
            true,
        ));
        out.push((
            "Отчёты об ошибках Windows (Queue)",
            wer.join("ReportQueue"),
            0,
            true,
        ));
    }
    if let Ok(win_dir) = std::env::var("SystemRoot") {
        out.push((
            "Минидампы системы (Minidump)",
            PathBuf::from(win_dir).join("Minidump"),
            0,
            true,
        ));
    }
    out
}

pub fn scan_targets(roots: &[(&str, PathBuf, u32, bool)]) -> CleanPlan {
    let now = SystemTime::now();
    let mut plan = CleanPlan::default();
    for (label, path, min_age_days, requires_admin) in roots {
        if !path.is_dir() {
            continue;
        }
        let min_age =
            (*min_age_days > 0).then(|| Duration::from_secs(u64::from(*min_age_days) * 86_400));
        let mut files = 0;
        let mut bytes = 0;
        walk_scan(
            path,
            min_age,
            now,
            &mut files,
            &mut bytes,
            &mut plan.skipped_reparse,
            0,
        );
        plan.total_files += files;
        plan.total_bytes = plan.total_bytes.saturating_add(bytes);
        plan.targets.push(CleanTarget {
            label: (*label).to_owned(),
            path: path.clone(),
            min_age_days: *min_age_days,
            requires_admin: *requires_admin,
            file_count: files,
            total_bytes: bytes,
        });
    }
    plan
}

pub fn scan_shader_caches() -> CleanPlan {
    let roots: Vec<_> = shader_cache_roots()
        .into_iter()
        .map(|(lbl, p)| (lbl, p, 0, false))
        .collect();
    scan_targets(&roots)
}

pub fn scan_disk_cleanup() -> CleanPlan {
    let roots = disk_cleanup_roots();
    scan_targets(&roots)
}

pub fn execute_plan(plan: &CleanPlan) -> CleanOutcome {
    let now = SystemTime::now();
    let mut outcome = CleanOutcome::default();
    for target in &plan.targets {
        let min_age = if target.min_age_days > 0 {
            Some(
                Duration::from_secs(u64::from(target.min_age_days) * 86_400).max(
                    TEMP_MIN_AGE.min(Duration::from_secs(u64::from(target.min_age_days) * 86_400)),
                ),
            )
        } else {
            None
        };
        walk_delete(&target.path, min_age, now, &mut outcome, 0, false);
    }
    outcome
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn scans_and_executes_clean_plan_accurately() {
        let dir = std::env::temp_dir().join(format!("exovance-clean-{}", Uuid::new_v4()));
        let sub = dir.join("nested");
        fs::create_dir_all(&sub).unwrap();
        fs::write(dir.join("a.bin"), vec![1u8; 4096]).unwrap();
        fs::write(sub.join("b.bin"), vec![2u8; 2048]).unwrap();

        let plan = scan_targets(&[("Test Cache", dir.clone(), 0, false)]);
        assert_eq!(plan.total_files, 2);
        assert_eq!(plan.total_bytes, 6144);
        assert!(!plan.needs_admin());

        let out = execute_plan(&plan);
        assert_eq!(out.deleted_files, 2);
        assert_eq!(out.freed_bytes, 6144);
        assert_eq!(out.locked_files, 0);
        assert_eq!(out.access_denied, 0);
        assert!(
            dir.exists(),
            "root cache directory itself must be preserved"
        );
        assert!(!sub.exists(), "empty nested cache dir should be pruned");

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn temp_age_filter_preserves_recent_files() {
        let dir = std::env::temp_dir().join(format!("exovance-age-{}", Uuid::new_v4()));
        let fresh_sub = dir.join("fresh_empty_subdir");
        fs::create_dir_all(&fresh_sub).unwrap();
        fs::write(dir.join("fresh.tmp"), b"keep me").unwrap();

        let plan = scan_targets(&[("Recent Temp", dir.clone(), 7, false)]);
        assert_eq!(plan.total_files, 0);
        let out = execute_plan(&plan);
        assert_eq!(out.deleted_files, 0);
        assert!(dir.join("fresh.tmp").is_file());
        assert!(
            fresh_sub.is_dir(),
            "empty subdir in age-filtered temp must be preserved"
        );

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn outcome_distinguishes_locked_and_access_denied_from_empty_cache() {
        let locked = CleanOutcome {
            deleted_files: 0,
            freed_bytes: 0,
            locked_files: 5,
            access_denied: 0,
            skipped_reparse: 0,
            errors: Vec::new(),
        };
        assert!(locked.summary(true).contains("заняты"));
        assert!(locked.summary(false).contains("5 locked"));

        let denied = CleanOutcome {
            deleted_files: 0,
            freed_bytes: 0,
            locked_files: 0,
            access_denied: 3,
            skipped_reparse: 0,
            errors: Vec::new(),
        };
        assert!(denied.summary(true).contains("администратора"));
        assert!(denied.summary(false).contains("Access denied"));

        let empty = CleanOutcome::default();
        assert!(empty.summary(true).contains("не найдено"));
    }

    #[test]
    fn disk_space_low_threshold_is_20_gib() {
        let low = DiskSpace {
            drive: "C:\\".into(),
            free_bytes: 19 * 1024 * 1024 * 1024,
            total_bytes: 500 * 1024 * 1024 * 1024,
        };
        assert!(low.low_space());
        let ok = DiskSpace {
            free_bytes: 25 * 1024 * 1024 * 1024,
            ..low
        };
        assert!(!ok.low_space());
    }
}
