use crate::{
    journal::Journal,
    model::{Entry, Help},
    registry::{
        self, ApplyReport, BackupSnapshot, Hive, RegEntrySpec, RegStore, RestoreReport,
        WindowsRegistry,
    },
    ui::Ui,
};
use anyhow::Result;
use serde_json::json;
use std::{
    fs,
    path::{Path, PathBuf},
};

const UAC_KEY: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System";
const GAME_CONFIG_KEY: &str = r"System\GameConfigStore";
const GAME_DVR_KEY: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\GameDVR";
const GAME_DVR_POLICY_KEY: &str = r"SOFTWARE\Policies\Microsoft\Windows\GameDVR";
const GAME_BAR_KEY: &str = r"SOFTWARE\Microsoft\GameBar";
const HAGS_KEY: &str = r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers";
const PRIORITY_CONTROL_KEY: &str = r"SYSTEM\CurrentControlSet\Control\PriorityControl";
const KERNEL_SESSION_KEY: &str = r"SYSTEM\CurrentControlSet\Control\Session Manager\kernel";
pub(crate) const MMCSS_SERVICE_KEY: &str = r"SYSTEM\CurrentControlSet\Services\MMCSS";
const MMCSS_PROFILE_KEY: &str =
    r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile";
const MMCSS_AUDIO_KEY: &str =
    r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Audio";
const MMCSS_PRO_AUDIO_KEY: &str =
    r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Pro Audio";
const MMCSS_PLAYBACK_KEY: &str =
    r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Playback";
pub const SAFE_SERVICES: &[&str] = &[
    "Themes",
    "Spooler",
    "WSearch",
    "edgeupdate",
    "RmSvc",
    "SessionEnv",
    "rdpbus",
    "NdisVirtualBus",
    "amdfendr",
    "AMD Crash Defender Service",
    "AMD External Events Utility",
];

pub const LLC_SERVICE_DEFAULTS: &[(&str, u32)] = &[
    ("rdpbus", 3),
    ("umbus", 3),
    ("CompositeBus", 3),
    ("vid", 1),
    ("vdrvroot", 0),
    ("NdisVirtualBus", 3),
    ("Themes", 2),
    ("Spooler", 2),
    ("WSearch", 2),
    ("edgeupdate", 2),
    ("luafv", 2),
    ("RmSvc", 3),
    ("SessionEnv", 3),
    ("GameInputSvc", 3),
    ("MsRPC", 3),
    ("bam", 1),
    ("amdfendr", 3),
    ("AMD Crash Defender Service", 2),
    ("AMD External Events Utility", 2),
];

pub fn uac_disable_ops() -> Vec<RegEntrySpec> {
    [
        "EnableLUA",
        "ConsentPromptBehaviorAdmin",
        "ConsentPromptBehaviorUser",
        "PromptOnSecureDesktop",
        "EnableInstallerDetection",
        "EnableVirtualization",
        "FilterAdministratorToken",
        "EnableUIADesktopToggle",
        "ValidateAdminCodeSignatures",
        "EnableSecureUIAPaths",
    ]
    .into_iter()
    .map(|name| RegEntrySpec::dword(Hive::Hklm, UAC_KEY, name, 0, true))
    .collect()
}

pub fn uac_enable_ops() -> Vec<RegEntrySpec> {
    [
        ("EnableLUA", 1),
        ("ConsentPromptBehaviorAdmin", 5),
        ("ConsentPromptBehaviorUser", 3),
        ("PromptOnSecureDesktop", 1),
        ("EnableInstallerDetection", 1),
        ("EnableVirtualization", 1),
        ("FilterAdministratorToken", 0),
        ("EnableUIADesktopToggle", 0),
        ("ValidateAdminCodeSignatures", 0),
        ("EnableSecureUIAPaths", 1),
    ]
    .into_iter()
    .map(|(name, val)| RegEntrySpec::dword(Hive::Hklm, UAC_KEY, name, val, true))
    .collect()
}

/// Separate, opt-in display workaround (G05). Never part of automatic profiles.
pub fn mpo_disable_ops() -> Vec<RegEntrySpec> {
    vec![
        RegEntrySpec::dword(
            Hive::Hklm,
            r"SOFTWARE\Microsoft\Windows\Dwm",
            "OverlayTestMode",
            5,
            false,
        ),
        RegEntrySpec::dword(
            Hive::Hklm,
            r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers",
            "DisableOverlays",
            1,
            false,
        ),
    ]
}

/// Restores Windows default MPO behavior by removing the optional workaround keys.
pub fn mpo_enable_ops() -> Vec<RegEntrySpec> {
    vec![
        RegEntrySpec::delete(
            Hive::Hklm,
            r"SOFTWARE\Microsoft\Windows\Dwm",
            "OverlayTestMode",
        ),
        RegEntrySpec::delete(
            Hive::Hklm,
            r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers",
            "DisableOverlays",
        ),
    ]
}

pub fn fso_disable_ops() -> Vec<RegEntrySpec> {
    [
        ("GameDVR_DXGIHonorFSEWindowsCompatible", 1),
        ("GameDVR_HonorUserFSEBehaviorMode", 0),
        ("GameDVR_FSEBehaviorMode", 2),
        ("GameDVR_FSEBehavior", 2),
        ("GameDVR_DSEBehavior", 2),
    ]
    .into_iter()
    .map(|(name, val)| RegEntrySpec::dword(Hive::Hkcu, GAME_CONFIG_KEY, name, val, true))
    .collect()
}

pub fn fso_enable_ops() -> Vec<RegEntrySpec> {
    [
        "GameDVR_DXGIHonorFSEWindowsCompatible",
        "GameDVR_HonorUserFSEBehaviorMode",
        "GameDVR_FSEBehaviorMode",
        "GameDVR_FSEBehavior",
        "GameDVR_DSEBehavior",
    ]
    .into_iter()
    .map(|name| RegEntrySpec::dword(Hive::Hkcu, GAME_CONFIG_KEY, name, 0, true))
    .collect()
}

fn game_bar_ops(enabled: u32) -> Vec<RegEntrySpec> {
    vec![
        RegEntrySpec::dword(
            Hive::Hklm,
            GAME_DVR_POLICY_KEY,
            "AllowGameDVR",
            enabled,
            true,
        ),
        RegEntrySpec::dword(Hive::Hkcu, GAME_DVR_KEY, "AppCaptureEnabled", enabled, true),
        RegEntrySpec::dword(
            Hive::Hkcu,
            GAME_DVR_KEY,
            "AudioCaptureEnabled",
            enabled,
            true,
        ),
        RegEntrySpec::dword(
            Hive::Hkcu,
            GAME_DVR_KEY,
            "MicrophoneCaptureEnabled",
            enabled,
            true,
        ),
        RegEntrySpec::dword(
            Hive::Hkcu,
            GAME_DVR_KEY,
            "CursorCaptureEnabled",
            enabled,
            true,
        ),
        RegEntrySpec::dword(
            Hive::Hkcu,
            GAME_DVR_KEY,
            "HistoricalCaptureEnabled",
            enabled,
            true,
        ),
        RegEntrySpec::dword(
            Hive::Hkcu,
            GAME_CONFIG_KEY,
            "GameDVR_Enabled",
            enabled,
            true,
        ),
    ]
}

pub fn game_bar_disable_ops() -> Vec<RegEntrySpec> {
    game_bar_ops(0)
}

pub fn game_bar_enable_ops() -> Vec<RegEntrySpec> {
    game_bar_ops(1)
}

fn game_mode_ops(enabled: u32) -> Vec<RegEntrySpec> {
    vec![
        RegEntrySpec::dword(Hive::Hkcu, GAME_BAR_KEY, "AllowAutoGameMode", enabled, true),
        RegEntrySpec::dword(
            Hive::Hkcu,
            GAME_BAR_KEY,
            "AutoGameModeEnabled",
            enabled,
            true,
        ),
    ]
}

pub fn game_mode_disable_ops() -> Vec<RegEntrySpec> {
    game_mode_ops(0)
}

pub fn game_mode_enable_ops() -> Vec<RegEntrySpec> {
    game_mode_ops(1)
}

pub fn hags_enable_ops() -> Vec<RegEntrySpec> {
    vec![RegEntrySpec::dword(
        Hive::Hklm,
        HAGS_KEY,
        "HwSchMode",
        2,
        true,
    )]
}

pub fn hags_disable_ops() -> Vec<RegEntrySpec> {
    vec![RegEntrySpec::dword(
        Hive::Hklm,
        HAGS_KEY,
        "HwSchMode",
        1,
        true,
    )]
}

pub fn win32_priority_separation_ops(value: u32) -> Vec<RegEntrySpec> {
    vec![RegEntrySpec::dword(
        Hive::Hklm,
        PRIORITY_CONTROL_KEY,
        "Win32PrioritySeparation",
        value,
        true,
    )]
}

pub fn clock_interrupts_core0_ops() -> Vec<RegEntrySpec> {
    vec![RegEntrySpec::dword(
        Hive::Hklm,
        KERNEL_SESSION_KEY,
        "SerializeTimerExpiration",
        1,
        true,
    )]
}

fn service_subkey(service: &str) -> String {
    format!(r"SYSTEM\CurrentControlSet\Services\{service}")
}

pub fn services_safe_disable_ops() -> Vec<RegEntrySpec> {
    SAFE_SERVICES
        .iter()
        .map(|svc| RegEntrySpec::dword(Hive::Hklm, service_subkey(svc), "Start", 4, false))
        .collect()
}

pub fn services_full_disable_ops() -> Vec<RegEntrySpec> {
    LLC_SERVICE_DEFAULTS
        .iter()
        .map(|(svc, _)| RegEntrySpec::dword(Hive::Hklm, service_subkey(svc), "Start", 4, false))
        .collect()
}

pub fn services_restore_defaults_ops() -> Vec<RegEntrySpec> {
    LLC_SERVICE_DEFAULTS
        .iter()
        .map(|(svc, start)| {
            RegEntrySpec::dword(Hive::Hklm, service_subkey(svc), "Start", *start, false)
        })
        .collect()
}

pub fn mmcss_enable_ops() -> Vec<RegEntrySpec> {
    vec![RegEntrySpec::dword(
        Hive::Hklm,
        MMCSS_SERVICE_KEY,
        "Start",
        2,
        false,
    )]
}

pub fn mmcss_disable_ops() -> Vec<RegEntrySpec> {
    vec![RegEntrySpec::dword(
        Hive::Hklm,
        MMCSS_SERVICE_KEY,
        "Start",
        4,
        false,
    )]
}

pub fn mmcss_optimize_ops() -> Vec<RegEntrySpec> {
    let mut ops = vec![
        RegEntrySpec::dword(Hive::Hklm, MMCSS_PROFILE_KEY, "NoLazyMode", 0, true),
        RegEntrySpec::dword(
            Hive::Hklm,
            MMCSS_PROFILE_KEY,
            "NetworkThrottlingIndex",
            10,
            true,
        ),
        RegEntrySpec::dword(
            Hive::Hklm,
            MMCSS_PROFILE_KEY,
            "LazyModeTimeout",
            0xffff_ffff,
            true,
        ),
        RegEntrySpec::dword(
            Hive::Hklm,
            MMCSS_PROFILE_KEY,
            "SchedulerPeriod",
            1_000_000,
            true,
        ),
        RegEntrySpec::dword(
            Hive::Hklm,
            MMCSS_PROFILE_KEY,
            "IdleDetectionCycles",
            1,
            true,
        ),
        RegEntrySpec::dword(
            Hive::Hklm,
            MMCSS_PROFILE_KEY,
            "SchedulerTimerResolution",
            10_000,
            true,
        ),
    ];
    for task_key in [MMCSS_AUDIO_KEY, MMCSS_PRO_AUDIO_KEY, MMCSS_PLAYBACK_KEY] {
        ops.push(RegEntrySpec::dword(
            Hive::Hklm,
            task_key,
            "Priority",
            1,
            true,
        ));
        ops.push(RegEntrySpec::sz(
            Hive::Hklm,
            task_key,
            "Scheduling Category",
            "Medium",
            true,
        ));
        ops.push(RegEntrySpec::dword(
            Hive::Hklm,
            task_key,
            "Priority When Yielded",
            16,
            true,
        ));
    }
    ops
}

pub fn mmcss_fix_audio_stutters_ops() -> Vec<RegEntrySpec> {
    let mut ops = vec![RegEntrySpec::dword(
        Hive::Hklm,
        MMCSS_PROFILE_KEY,
        "SchedulerTimerResolution",
        1,
        true,
    )];
    for task_key in [MMCSS_AUDIO_KEY, MMCSS_PRO_AUDIO_KEY, MMCSS_PLAYBACK_KEY] {
        ops.push(RegEntrySpec::sz(
            Hive::Hklm,
            task_key,
            "Scheduling Category",
            "High",
            true,
        ));
        ops.push(RegEntrySpec::dword(
            Hive::Hklm,
            task_key,
            "Priority When Yielded",
            19,
            true,
        ));
    }
    ops
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MmcssStage {
    Disabled,
    Tuned,
    TunedAudio,
    StockOrCustom,
}

impl MmcssStage {
    pub fn label(self, ru: bool) -> &'static str {
        match (self, ru) {
            (Self::Disabled, true) => "Отключена (профиль NetAdapterCx)",
            (Self::Disabled, false) => "Disabled (NetAdapterCx profile)",
            (Self::Tuned, true) => "Оптимизированный профиль (Tuned)",
            (Self::Tuned, false) => "Tuned profile",
            (Self::TunedAudio, true) => "Приоритет звука (без заиканий)",
            (Self::TunedAudio, false) => "Tuned Audio (stutter fix)",
            (Self::StockOrCustom, true) => "Стандарт / пользовательский",
            (Self::StockOrCustom, false) => "Stock / custom",
        }
    }
}

pub fn detect_mmcss_stage(
    start: Option<u32>,
    tuned_applied: usize,
    tuned_total: usize,
    audio_applied: usize,
    audio_total: usize,
) -> MmcssStage {
    if start == Some(4) {
        MmcssStage::Disabled
    } else if audio_total > 0 && audio_applied == audio_total {
        MmcssStage::TunedAudio
    } else if tuned_total > 0 && tuned_applied == tuned_total {
        MmcssStage::Tuned
    } else {
        MmcssStage::StockOrCustom
    }
}

/// Safe Windows Update driver exclusion policy (U03).
/// Preserves Windows security updates while preventing silent GPU/NIC driver overwrites.
/// Note: `WindowsUpdate\UX\Settings` is SYSTEM/USO-ACL protected on Win11 25H2/26H2, so only
/// documented Policy + DriverSearching keys are written.
pub fn wu_drivers_exclude_ops() -> Vec<RegEntrySpec> {
    vec![
        RegEntrySpec::dword(
            Hive::Hklm,
            r"SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate",
            "ExcludeWUDriversInQualityUpdate",
            1,
            true,
        ),
        RegEntrySpec::dword(
            Hive::Hklm,
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\DriverSearching",
            "SearchOrderConfig",
            0,
            true,
        ),
    ]
}

pub fn wu_drivers_restore_ops() -> Vec<RegEntrySpec> {
    vec![
        RegEntrySpec::delete(
            Hive::Hklm,
            r"SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate",
            "ExcludeWUDriversInQualityUpdate",
        ),
        RegEntrySpec::dword(
            Hive::Hklm,
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\DriverSearching",
            "SearchOrderConfig",
            1,
            true,
        ),
    ]
}

pub const BLUETOOTH_SERVICES: &[&str] = &["bthserv", "BTAGService", "BthAvctpSvc"];

pub fn bluetooth_disable_ops() -> Vec<RegEntrySpec> {
    BLUETOOTH_SERVICES
        .iter()
        .map(|svc| RegEntrySpec::dword(Hive::Hklm, service_subkey(svc), "Start", 4, false))
        .collect()
}

pub fn bluetooth_enable_ops() -> Vec<RegEntrySpec> {
    BLUETOOTH_SERVICES
        .iter()
        .map(|svc| RegEntrySpec::dword(Hive::Hklm, service_subkey(svc), "Start", 3, false))
        .collect()
}

/// Disables Windows pointer acceleration (LLC V5 exact registry preset).
#[cfg_attr(not(windows), allow(dead_code))]
pub fn mouse_acceleration_disable_ops() -> Vec<RegEntrySpec> {
    let key = r"Control Panel\Mouse";
    vec![
        RegEntrySpec::sz(Hive::Hkcu, key, "MouseSpeed", "0", true),
        RegEntrySpec::sz(Hive::Hkcu, key, "MouseThreshold1", "0", true),
        RegEntrySpec::sz(Hive::Hkcu, key, "MouseThreshold2", "0", true),
    ]
}

/// Disables Windows Toast / Action Center / Security notifications (LLC V5 exact 14-key preset).
#[cfg_attr(not(windows), allow(dead_code))]
pub fn notifications_disable_ops() -> Vec<RegEntrySpec> {
    let push = r"SOFTWARE\Microsoft\Windows\CurrentVersion\PushNotifications";
    let settings = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Notifications\Settings";
    let policy_push = r"SOFTWARE\Policies\Microsoft\Windows\CurrentVersion\PushNotifications";
    let policy_explorer = r"SOFTWARE\Policies\Microsoft\Windows\Explorer";
    let explorer_policy = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Explorer";
    let policy_sec = r"SOFTWARE\Policies\Microsoft\Windows Defender Security Center\Notifications";
    let policy_acct = r"SOFTWARE\Policies\Microsoft\Windows\CurrentVersion\AccountNotifications";
    vec![
        RegEntrySpec::dword(Hive::Hkcu, push, "ToastEnabled", 0, true),
        RegEntrySpec::dword(
            Hive::Hkcu,
            settings,
            "NOC_GLOBAL_SETTING_TOASTS_ENABLED",
            0,
            true,
        ),
        RegEntrySpec::dword(
            Hive::Hkcu,
            policy_push,
            "NoToastApplicationNotification",
            1,
            true,
        ),
        RegEntrySpec::dword(
            Hive::Hklm,
            policy_push,
            "NoToastApplicationNotification",
            1,
            true,
        ),
        RegEntrySpec::dword(
            Hive::Hkcu,
            policy_push,
            "NoToastApplicationNotificationOnLockScreen",
            1,
            true,
        ),
        RegEntrySpec::dword(
            Hive::Hkcu,
            policy_push,
            "NoTileApplicationNotification",
            1,
            true,
        ),
        RegEntrySpec::dword(
            Hive::Hkcu,
            policy_push,
            "DisallowNotificationMirroring",
            1,
            true,
        ),
        RegEntrySpec::dword(
            Hive::Hklm,
            policy_push,
            "NoCloudApplicationNotification",
            1,
            true,
        ),
        RegEntrySpec::dword(
            Hive::Hkcu,
            policy_explorer,
            "DisableNotificationCenter",
            1,
            true,
        ),
        RegEntrySpec::dword(
            Hive::Hklm,
            policy_explorer,
            "DisableNotificationCenter",
            1,
            true,
        ),
        RegEntrySpec::dword(
            Hive::Hkcu,
            explorer_policy,
            "TaskbarNoNotification",
            1,
            true,
        ),
        RegEntrySpec::dword(Hive::Hklm, policy_sec, "DisableNotifications", 1, true),
        RegEntrySpec::dword(
            Hive::Hklm,
            policy_sec,
            "DisableEnhancedNotifications",
            1,
            true,
        ),
        RegEntrySpec::dword(
            Hive::Hkcu,
            policy_acct,
            "DisableAccountNotifications",
            1,
            true,
        ),
    ]
}

fn status(log: &Journal) -> String {
    format!(
        "Ошибок: {} · замечаний: {} · F1: описание перед применением",
        log.errors, log.warnings
    )
}

fn menu_entry(
    index: usize,
    text: &str,
    value: &str,
    summary: &str,
    effect: &str,
    r#where: &str,
    recommendation: &str,
) -> Entry {
    let mut entry = Entry::action(index, text, value);
    entry.help = Help {
        summary: summary.into(),
        effect: effect.into(),
        r#where: r#where.into(),
        recommendation: recommendation.into(),
        ..Default::default()
    };
    entry
}

fn log_and_show_apply(
    ui: &mut Ui,
    log: &mut Journal,
    event_code: &str,
    report: &ApplyReport,
) -> Result<()> {
    let level = if report.failed > 0 { "warning" } else { "info" };
    log.event(
        level,
        event_code,
        &format!("Применён пресет: {}", report.title),
        json!({
            "total": report.total,
            "created": report.created,
            "updated": report.updated,
            "deleted": report.deleted,
            "unchanged": report.unchanged,
            "failed": report.failed,
            "backup": report.backup_path.as_ref().map(|p| p.display().to_string()),
            "errors": report.errors,
        }),
    )?;
    let summary = registry::format_apply_summary(report);
    ui.text(&report.title, &summary, &status(log))
}

fn apply_and_report(
    ui: &mut Ui,
    log: &mut Journal,
    title: &str,
    event_code: &str,
    ops: &[RegEntrySpec],
) -> Result<()> {
    let mut store = WindowsRegistry::new();
    let report = registry::apply_with_backup(&mut store, title, ops, Some(&log.directory))?;
    log_and_show_apply(ui, log, event_code, &report)
}

pub fn filter_existing_ops(store: &impl RegStore, ops: Vec<RegEntrySpec>) -> Vec<RegEntrySpec> {
    ops.into_iter()
        .filter(|op| store.key_exists(op.hive, &op.subkey).unwrap_or(false))
        .collect()
}

fn format_restore_summary(report: &RestoreReport) -> String {
    let mut out = format!(
        "Откат: {}\nВосстановлено значений: {}\nУдалено созданных: {} · Пропущено: {} · Ошибок: {}",
        report.title, report.restored, report.deleted, report.skipped, report.failed
    );
    if !report.errors.is_empty() {
        out.push_str("\n\nОшибки:");
        for err in &report.errors {
            out.push_str(&format!("\n- {err}"));
        }
    }
    out
}

pub fn run_rollback_menu(ui: &mut Ui, root: &Path, log: &mut Journal) -> Result<()> {
    loop {
        let backups = registry::list_session_backups(root)?;
        if backups.is_empty() {
            return ui.text(
                "Откат реестра",
                "Резервные копии в logs/rust не найдены.",
                &status(log),
            );
        }

        let limited: Vec<PathBuf> = backups.into_iter().take(40).collect();
        let mut entries = Vec::with_capacity(limited.len() + 1);
        for (idx, path) in limited.iter().enumerate() {
            let file_name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("backup.json");
            let meta = fs::read_to_string(path)
                .ok()
                .and_then(|raw| serde_json::from_str::<BackupSnapshot>(&raw).ok());
            let (label, summary, effect) = match meta {
                Some(snap) => (
                    format!(
                        "{} · {} ({} зап.)",
                        snap.title,
                        file_name,
                        snap.entries.len()
                    ),
                    format!("Резервная копия «{}» от {}", snap.title, snap.created_at),
                    format!(
                        "Восстановит {} прежних значений реестра (или удалит созданные).",
                        snap.entries.len()
                    ),
                ),
                None => (
                    file_name.to_string(),
                    "Файл резервной копии JSON".to_string(),
                    "Попытка восстановления снимка реестра.".to_string(),
                ),
            };
            entries.push(menu_entry(
                idx,
                &label,
                file_name,
                &summary,
                &effect,
                &path.display().to_string(),
                "Выбери снимок, чтобы вернуть прежние значения реестра.",
            ));
        }
        let back_idx = entries.len();
        entries.push(Entry::action(back_idx, "Back", "back"));

        let Some(choice) = ui.choose("Откат реестра · Резервные копии", &entries, &status(log))?
        else {
            return Ok(());
        };
        if choice == back_idx {
            return Ok(());
        }
        let path = &limited[choice];
        let mut store = WindowsRegistry::new();
        let report = registry::restore_backup_file(&mut store, path)?;
        let level = if report.failed > 0 { "warning" } else { "info" };
        log.event(
            level,
            "registry_restored",
            &format!("Выполнен откат: {}", report.title),
            json!({
                "backup": path.display().to_string(),
                "restored": report.restored,
                "deleted": report.deleted,
                "skipped": report.skipped,
                "failed": report.failed,
                "errors": report.errors,
            }),
        )?;
        ui.text(
            "Результат отката",
            &format_restore_summary(&report),
            &status(log),
        )?;
    }
}

pub fn run_uac(ui: &mut Ui, root: &Path, log: &mut Journal) -> Result<()> {
    loop {
        let entries = vec![
            menu_entry(
                0,
                "Enable (Стандартный UAC)",
                "enable",
                "Включает запрос повышения прав администратора (EnableLUA=1).",
                "Записывает стандартные 10 значений Policies\\System (ConsentPromptBehaviorAdmin=5).",
                r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System",
                "Рекомендуется для повседневной работы.",
            ),
            menu_entry(
                1,
                "Disable (Отключить UAC)",
                "disable",
                "Отключает запросы UAC и политику виртуализации/подписи.",
                "Устанавливает все 10 параметров Policies\\System в 0. Требует перезагрузки.",
                r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System",
                "Перед изменением автоматически создаётся резервная копия.",
            ),
            menu_entry(
                2,
                "Откат из резервной копии",
                "rollback",
                "Восстановить прежние значения из backup-*.json.",
                "Открывает список сохранённых резервных копий.",
                "logs/rust",
                "Безопасный возврат к предыдущим значениям.",
            ),
            Entry::action(3, "Back", "back"),
        ];
        let Some(choice) = ui.choose("UAC · Rust", &entries, &status(log))? else {
            return Ok(());
        };
        match choice {
            0 => apply_and_report(ui, log, "UAC Enable", "uac_enable", &uac_enable_ops())?,
            1 => apply_and_report(ui, log, "UAC Disable", "uac_disable", &uac_disable_ops())?,
            2 => run_rollback_menu(ui, root, log)?,
            _ => return Ok(()),
        }
    }
}

pub fn run_fso(ui: &mut Ui, root: &Path, log: &mut Journal) -> Result<()> {
    loop {
        let entries = vec![
            menu_entry(
                0,
                "Enable FSO (По умолчанию Windows)",
                "enable",
                "Включает Fullscreen Optimization (все 5 параметров GameConfigStore = 0).",
                "Сбрасывает глобальные флаги совместимости FSO.",
                r"HKCU\System\GameConfigStore",
                "Начни с Enable; отключай при проблемах конкретной игры.",
            ),
            menu_entry(
                1,
                "Disable FSO (Отключить FSO глобально)",
                "disable",
                "Отключает Fullscreen Optimization через глобальный пресет GameConfigStore.",
                "Записывает DXGIHonorFSEWindowsCompatible=1, FSE/DSEBehaviorMode=2.",
                r"HKCU\System\GameConfigStore",
                "Проверяй разницу в конкретной игре; резервная копия сохраняется.",
            ),
            menu_entry(
                2,
                "Откат из резервной копии",
                "rollback",
                "Восстановить прежние значения из backup-*.json.",
                "Открывает список сохранённых резервных копий.",
                "logs/rust",
                "Безопасный возврат.",
            ),
            Entry::action(3, "Back", "back"),
        ];
        let Some(choice) = ui.choose("Fullscreen Optimization · Rust", &entries, &status(log))?
        else {
            return Ok(());
        };
        match choice {
            0 => apply_and_report(ui, log, "FSO Enable", "fso_enable", &fso_enable_ops())?,
            1 => apply_and_report(ui, log, "FSO Disable", "fso_disable", &fso_disable_ops())?,
            2 => run_rollback_menu(ui, root, log)?,
            _ => return Ok(()),
        }
    }
}

pub fn run_gamebar_and_gamemode(ui: &mut Ui, root: &Path, log: &mut Journal) -> Result<()> {
    loop {
        let entries = vec![
            menu_entry(
                0,
                "Disable Game Bar",
                "gamebar_disable",
                "Отключает запись, оверлей и политику GameDVR (7 параметров = 0).",
                "Запрещает AllowGameDVR и фоновую запись экрана/звука.",
                r"HKLM\...\Policies\Microsoft\Windows\GameDVR; HKCU\...\GameDVR; GameConfigStore",
                "Рекомендуется отключить, если не используешь захват Xbox Game Bar.",
            ),
            menu_entry(
                1,
                "Enable Game Bar",
                "gamebar_enable",
                "Разрешает Game Bar и захват GameDVR (7 параметров = 1).",
                "Включает AllowGameDVR и флаги захвата.",
                r"HKLM\...\Policies\Microsoft\Windows\GameDVR; HKCU\...\GameDVR; GameConfigStore",
                "Выбирай, если нужен оверлей Xbox или запись клипов.",
            ),
            menu_entry(
                2,
                "Disable Game Mode",
                "gamemode_disable",
                "Отключает игровой режим Windows (AllowAutoGameMode=0, AutoGameModeEnabled=0).",
                "Выключает приоритезацию игрового режима.",
                r"HKCU\SOFTWARE\Microsoft\GameBar",
                "Обычно Game Mode лучше оставить включённым (особенно на гибридных CPU).",
            ),
            menu_entry(
                3,
                "Enable Game Mode",
                "gamemode_enable",
                "Включает игровой режим Windows (AllowAutoGameMode=1, AutoGameModeEnabled=1).",
                "Активирует стандартный игровой режим Windows.",
                r"HKCU\SOFTWARE\Microsoft\GameBar",
                "Рекомендуется для большинства систем.",
            ),
            menu_entry(
                4,
                "Откат из резервной копии",
                "rollback",
                "Восстановить прежние значения из backup-*.json.",
                "Открывает список сохранённых резервных копий.",
                "logs/rust",
                "Безопасный возврат.",
            ),
            Entry::action(5, "Back", "back"),
        ];
        let Some(choice) = ui.choose("Gamebar and Game Mode · Rust", &entries, &status(log))?
        else {
            return Ok(());
        };
        match choice {
            0 => apply_and_report(
                ui,
                log,
                "Disable Game Bar",
                "gamebar_disable",
                &game_bar_disable_ops(),
            )?,
            1 => apply_and_report(
                ui,
                log,
                "Enable Game Bar",
                "gamebar_enable",
                &game_bar_enable_ops(),
            )?,
            2 => apply_and_report(
                ui,
                log,
                "Disable Game Mode",
                "gamemode_disable",
                &game_mode_disable_ops(),
            )?,
            3 => apply_and_report(
                ui,
                log,
                "Enable Game Mode",
                "gamemode_enable",
                &game_mode_enable_ops(),
            )?,
            4 => run_rollback_menu(ui, root, log)?,
            _ => return Ok(()),
        }
    }
}

pub fn run_hags(ui: &mut Ui, root: &Path, log: &mut Journal) -> Result<()> {
    loop {
        let entries = vec![
            menu_entry(
                0,
                "Enable HAGS (HwSchMode = 2)",
                "enable",
                "Включает Hardware-Accelerated GPU Scheduling.",
                "Записывает HwSchMode=2. Требуется перезагрузка Windows.",
                r"HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers",
                "Необходим для DLSS Frame Generation; сравни в своих играх.",
            ),
            menu_entry(
                1,
                "Disable HAGS (HwSchMode = 1)",
                "disable",
                "Отключает Hardware-Accelerated GPU Scheduling.",
                "Записывает HwSchMode=1. Требуется перезагрузка Windows.",
                r"HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers",
                "Полезно при статтерах или проблемах захвата/оверлеев.",
            ),
            menu_entry(
                2,
                "Откат из резервной копии",
                "rollback",
                "Восстановить прежние значения из backup-*.json.",
                "Открывает список сохранённых резервных копий.",
                "logs/rust",
                "Безопасный возврат.",
            ),
            Entry::action(3, "Back", "back"),
        ];
        let Some(choice) = ui.choose("HAGS · Rust", &entries, &status(log))? else {
            return Ok(());
        };
        match choice {
            0 => apply_and_report(ui, log, "HAGS Enable", "hags_enable", &hags_enable_ops())?,
            1 => apply_and_report(ui, log, "HAGS Disable", "hags_disable", &hags_disable_ops())?,
            2 => run_rollback_menu(ui, root, log)?,
            _ => return Ok(()),
        }
    }
}

pub fn run_win32_priority_separation(ui: &mut Ui, _root: &Path, log: &mut Journal) -> Result<()> {
    loop {
        let entries = vec![
            menu_entry(
                0,
                "0x18 (24) · LLC",
                "0x18",
                "Длинный фиксированный квант без увеличения доли активного окна.",
                "Записывает Win32PrioritySeparation = 0x18 (24).",
                r"HKLM\SYSTEM\CurrentControlSet\Control\PriorityControl",
                "Основной пресет LLC.",
            ),
            Entry::action(1, "Назад", "back"),
        ];
        let Some(choice) = ui.choose("Win32PrioritySeparation · LLC", &entries, &status(log))?
        else {
            return Ok(());
        };
        match choice {
            0 => apply_and_report(
                ui,
                log,
                "Win32PrioritySeparation 0x18",
                "win32_priority_18",
                &win32_priority_separation_ops(0x18),
            )?,
            _ => return Ok(()),
        }
    }
}

pub fn run_clock_interrupts(ui: &mut Ui, _root: &Path, log: &mut Journal) -> Result<()> {
    loop {
        let entries = vec![
            menu_entry(
                0,
                "Clock Interrupts - Core 0 (SerializeTimerExpiration = 1)",
                "core0",
                "Сериализация истечения таймеров ядра (оригинальный параметр LLC).",
                "Записывает SerializeTimerExpiration = 1.",
                r"HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\kernel",
                "Экспериментальный параметр; проверяй стабильность после перезагрузки.",
            ),
            Entry::action(1, "Назад", "back"),
        ];
        let Some(choice) = ui.choose("Clock Interrupts · LLC", &entries, &status(log))? else {
            return Ok(());
        };
        match choice {
            0 => apply_and_report(
                ui,
                log,
                "Clock Interrupts Core 0",
                "clock_interrupts_core0",
                &clock_interrupts_core0_ops(),
            )?,
            _ => return Ok(()),
        }
    }
}

pub fn run_services(ui: &mut Ui, root: &Path, log: &mut Journal) -> Result<()> {
    loop {
        let entries = vec![
            menu_entry(
                0,
                "Safe Gaming Services (безопасный минимум — не ломает PnP/GameInput)",
                "safe",
                "Отключает только 11 безопасных служб (Themes, Spooler, WSearch, edgeupdate, RmSvc, SessionEnv, rdpbus, NdisVirtualBus, AMD).",
                "Записывает Start=4 только для существующих ключей; не трогает bam, MsRPC, vdrvroot, umbus, CompositeBus, vid, GameInputSvc.",
                r"HKLM\SYSTEM\CurrentControlSet\Services\<service>\Start",
                "Рекомендуемый вариант: не нарушает PnP, RPC и Xbox GameInput.",
            ),
            menu_entry(
                1,
                "Full LLC Preset (все 19 служб из LLC — как в оригинале)",
                "full",
                "Оригинальный пресет LLC: отключает все 19 служб из списка.",
                "Записывает Start=4 только для существующих ключей из 19 служб LLC.",
                r"HKLM\SYSTEM\CurrentControlSet\Services\<service>\Start",
                "Осторожно: отключение GameInputSvc, bam, MsRPC и шинных драйверов может нарушить часть функций.",
            ),
            menu_entry(
                2,
                "Restore Default Start Types (вернуть 19 служб к Start по умолчанию)",
                "restore",
                "Возвращает табличные значения Start (0/1/2/3) всем 19 службам из LLC.",
                "Применяет значения по умолчанию к существующим службам.",
                r"HKLM\SYSTEM\CurrentControlSet\Services\<service>\Start",
                "Используй для восстановления штатных параметров запуска служб.",
            ),
            menu_entry(
                3,
                "Откат из резервной копии",
                "rollback",
                "Восстановить прежние значения из backup-*.json.",
                "Открывает список сохранённых резервных копий.",
                "logs/rust",
                "Возвращает точные значения до применения пресета.",
            ),
            Entry::action(4, "Back", "back"),
        ];
        let Some(choice) = ui.choose("Services · Rust", &entries, &status(log))? else {
            return Ok(());
        };
        let (title, code, ops) = match choice {
            0 => (
                "Safe Gaming Services",
                "services_safe_disable",
                services_safe_disable_ops(),
            ),
            1 => (
                "Full LLC Services Disable",
                "services_full_disable",
                services_full_disable_ops(),
            ),
            2 => (
                "Restore Service Defaults",
                "services_restore_defaults",
                services_restore_defaults_ops(),
            ),
            3 => {
                run_rollback_menu(ui, root, log)?;
                continue;
            }
            _ => return Ok(()),
        };
        let mut store = WindowsRegistry::new();
        let existing = filter_existing_ops(&store, ops);
        if existing.is_empty() {
            log.event(
                "info",
                code,
                "Ни одна из служб пресета не найдена в реестре",
                json!({"title": title}),
            )?;
            ui.text(
                title,
                "Ни одна из служб этого пресета не обнаружена в реестре.",
                &status(log),
            )?;
        } else {
            let report =
                registry::apply_with_backup(&mut store, title, &existing, Some(&log.directory))?;
            log_and_show_apply(ui, log, code, &report)?;
        }
    }
}

pub fn run_mmcss(ui: &mut Ui, _root: &Path, log: &mut Journal) -> Result<()> {
    loop {
        let entries = vec![
            menu_entry(
                0,
                "Enable MMCSS (Start = 2)",
                "enable",
                "Разрешает автоматический запуск службы MMCSS.",
                "Записывает Services\\MMCSS\\Start = 2 (только если ключ существует).",
                r"HKLM\SYSTEM\CurrentControlSet\Services\MMCSS",
                "Рекомендуется оставить включённым для стабильного звука.",
            ),
            menu_entry(
                1,
                "Disable MMCSS (Start = 4)",
                "disable",
                "Отключает службу MMCSS.",
                "Записывает Services\\MMCSS\\Start = 4.",
                r"HKLM\SYSTEM\CurrentControlSet\Services\MMCSS",
                "Отключение может вызвать щелчки звука или падение производительности аудио.",
            ),
            menu_entry(
                2,
                "Optimize MMCSS (SystemProfile + Audio/Pro Audio/Playback)",
                "optimize",
                "Применяет профиль LLC к SystemProfile (NetworkThrottlingIndex=10, SchedulerPeriod=1000000) и задачам Audio.",
                "Записывает 6 параметров SystemProfile и 9 параметров задач Audio / Pro Audio / Playback.",
                MMCSS_PROFILE_KEY,
                "Основной пресет оптимизации MMCSS из LLC.",
            ),
            menu_entry(
                3,
                "Fix Audio Stutters (SchedulerTimerResolution=1, Category=High)",
                "fix_audio",
                "Уменьшает квант таймера планировщика и повышает приоритет аудио-задач до High.",
                "Записывает SchedulerTimerResolution=1 и Scheduling Category=High, Priority When Yielded=19.",
                MMCSS_PROFILE_KEY,
                "Используй при реальных заиканиях и треске звука.",
            ),
            Entry::action(4, "Назад", "back"),
        ];
        let Some(choice) = ui.choose("MMCSS · LLC", &entries, &status(log))? else {
            return Ok(());
        };
        match choice {
            0 => apply_and_report(ui, log, "MMCSS Enable", "mmcss_enable", &mmcss_enable_ops())?,
            1 => apply_and_report(
                ui,
                log,
                "MMCSS Disable",
                "mmcss_disable",
                &mmcss_disable_ops(),
            )?,
            2 => apply_and_report(
                ui,
                log,
                "Optimize MMCSS",
                "mmcss_optimize",
                &mmcss_optimize_ops(),
            )?,
            3 => apply_and_report(
                ui,
                log,
                "Fix Audio Stutters",
                "mmcss_fix_audio",
                &mmcss_fix_audio_stutters_ops(),
            )?,
            _ => return Ok(()),
        }
    }
}

pub fn handle_route(ui: &mut Ui, root: &Path, route: &str, log: &mut Journal) -> Result<bool> {
    match route {
        "uac" => run_uac(ui, root, log)?,
        "fullscreenOptimization" => run_fso(ui, root, log)?,
        "gamebarAndGameMode" => run_gamebar_and_gamemode(ui, root, log)?,
        "hags" => run_hags(ui, root, log)?,
        "win32PrioritySeparation" => run_win32_priority_separation(ui, root, log)?,
        "clockInterrupts" => run_clock_interrupts(ui, root, log)?,
        "services" => run_services(ui, root, log)?,
        "mmcss" => run_mmcss(ui, root, log)?,
        "rollback" | "__rollback" => run_rollback_menu(ui, root, log)?,
        _ => return Ok(false),
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::{MockRegistry, RegAction, RegValue};

    #[test]
    fn mpo_workaround_uses_only_two_existing_display_keys() {
        let ops = mpo_disable_ops();
        let mut mock = MockRegistry::new();
        assert_eq!(ops.len(), 2);
        for (op, (name, target)) in ops
            .iter()
            .zip([("OverlayTestMode", 5), ("DisableOverlays", 1)])
        {
            assert_eq!(op.name, name);
            assert_eq!(op.hive, Hive::Hklm);
            assert_eq!(
                op.action,
                RegAction::Set {
                    value: RegValue::Dword(target),
                    create_key: false
                }
            );
            mock.seed_key(op.hive, &op.subkey);
        }
        let report = registry::apply_with_backup(&mut mock, "MPO", &ops, None).unwrap();
        assert_eq!(report.verified, 2);
        assert_eq!(report.failed, 0);
    }

    #[test]
    fn uac_presets_have_exact_counts_and_values() {
        let disable = uac_disable_ops();
        let enable = uac_enable_ops();
        assert_eq!(disable.len(), 10);
        assert_eq!(enable.len(), 10);

        for op in &disable {
            assert_eq!(op.hive, Hive::Hklm);
            assert_eq!(op.subkey, UAC_KEY);
            assert_eq!(
                op.action,
                RegAction::Set {
                    value: RegValue::Dword(0),
                    create_key: true
                }
            );
        }

        let map: std::collections::BTreeMap<_, _> = enable
            .iter()
            .map(|op| match &op.action {
                RegAction::Set {
                    value: RegValue::Dword(v),
                    ..
                } => (op.name.as_str(), *v),
                _ => panic!("expected dword"),
            })
            .collect();
        assert_eq!(map["EnableLUA"], 1);
        assert_eq!(map["ConsentPromptBehaviorAdmin"], 5);
        assert_eq!(map["ConsentPromptBehaviorUser"], 3);
        assert_eq!(map["PromptOnSecureDesktop"], 1);
        assert_eq!(map["FilterAdministratorToken"], 0);
        assert_eq!(map["EnableSecureUIAPaths"], 1);
    }

    #[test]
    fn fso_gamebar_hags_priority_and_clock_presets_match_llc() {
        let fso_off = fso_disable_ops();
        assert_eq!(fso_off.len(), 5);
        assert_eq!(
            fso_off[0],
            RegEntrySpec::dword(
                Hive::Hkcu,
                GAME_CONFIG_KEY,
                "GameDVR_DXGIHonorFSEWindowsCompatible",
                1,
                true
            )
        );
        assert_eq!(
            fso_off[2],
            RegEntrySpec::dword(
                Hive::Hkcu,
                GAME_CONFIG_KEY,
                "GameDVR_FSEBehaviorMode",
                2,
                true
            )
        );
        assert_eq!(fso_enable_ops().len(), 5);

        assert_eq!(game_bar_disable_ops().len(), 7);
        assert_eq!(game_bar_enable_ops().len(), 7);
        assert_eq!(game_mode_disable_ops().len(), 2);
        assert_eq!(game_mode_enable_ops().len(), 2);

        assert_eq!(
            hags_enable_ops(),
            vec![RegEntrySpec::dword(
                Hive::Hklm,
                HAGS_KEY,
                "HwSchMode",
                2,
                true
            )]
        );
        assert_eq!(
            hags_disable_ops(),
            vec![RegEntrySpec::dword(
                Hive::Hklm,
                HAGS_KEY,
                "HwSchMode",
                1,
                true
            )]
        );

        assert_eq!(
            win32_priority_separation_ops(0x18),
            vec![RegEntrySpec::dword(
                Hive::Hklm,
                PRIORITY_CONTROL_KEY,
                "Win32PrioritySeparation",
                0x18,
                true
            )]
        );
        assert_eq!(clock_interrupts_core0_ops().len(), 1);
    }

    #[test]
    fn services_presets_never_create_keys_and_safe_excludes_risky() {
        let safe = services_safe_disable_ops();
        let full = services_full_disable_ops();
        let restore = services_restore_defaults_ops();

        assert_eq!(safe.len(), 11);
        assert_eq!(full.len(), 19);
        assert_eq!(restore.len(), 19);

        for op in safe.iter().chain(full.iter()).chain(restore.iter()) {
            assert!(matches!(
                op.action,
                RegAction::Set {
                    create_key: false,
                    ..
                }
            ));
        }

        for risky in [
            "bam",
            "MsRPC",
            "vdrvroot",
            "umbus",
            "CompositeBus",
            "vid",
            "GameInputSvc",
        ] {
            assert!(
                !safe.iter().any(|op| op.subkey.ends_with(risky)),
                "safe preset must not contain {risky}"
            );
            assert!(
                full.iter().any(|op| op.subkey.ends_with(risky)),
                "full preset must contain {risky}"
            );
        }

        let mut mock = MockRegistry::new();
        mock.seed_key(Hive::Hklm, &service_subkey("Themes"));
        mock.seed_key(Hive::Hklm, &service_subkey("WSearch"));
        let filtered = filter_existing_ops(&mock, safe);
        assert_eq!(filtered.len(), 2);
    }

    #[test]
    fn mmcss_presets_have_exact_counts_and_values() {
        assert_eq!(mmcss_enable_ops().len(), 1);
        assert_eq!(mmcss_disable_ops().len(), 1);
        assert_eq!(mmcss_optimize_ops().len(), 15);
        assert_eq!(mmcss_fix_audio_stutters_ops().len(), 7);
        assert!(mmcss_optimize_ops().contains(&RegEntrySpec::dword(
            Hive::Hklm,
            MMCSS_PROFILE_KEY,
            "NetworkThrottlingIndex",
            10,
            true
        )));
    }

    #[test]
    fn classify_driver_bytes_distinguishes_netadaptercx_and_ndis() {
        use crate::network::{
            detect_driver_stack_from_bytes as classify_driver_bytes, DriverStack,
        };
        assert_eq!(
            classify_driver_bytes(b"\x00\x01NetAdapterCx.sys\x00"),
            DriverStack::NetAdapterCx
        );
        assert_eq!(
            classify_driver_bytes(b"MZ...netadapter_wdf..."),
            DriverStack::NetAdapterCx
        );
        assert_eq!(
            classify_driver_bytes(b"MZ...NDIS680...rt640x64.sys"),
            DriverStack::Ndis
        );
        assert_eq!(classify_driver_bytes(b""), DriverStack::Unknown);
    }

    #[test]
    fn llc_v5_mouse_acceleration_and_notifications_presets_match() {
        let mouse_off = mouse_acceleration_disable_ops();
        assert_eq!(mouse_off.len(), 3);
        assert!(mouse_off
            .iter()
            .all(|op| op.hive == Hive::Hkcu && op.subkey == r"Control Panel\Mouse"));

        let notif_off = notifications_disable_ops();
        assert_eq!(notif_off.len(), 14);
        let mut mock = MockRegistry::new();
        let report = registry::apply_with_backup(&mut mock, "Mouse + Notif", &mouse_off, None)
            .expect("apply mouse_off");
        assert_eq!(report.failed, 0);
        assert_eq!(report.verified, 3);
        assert!(report.verify_mismatches.is_empty());
    }

    #[test]
    fn mmcss_stage_wu_drivers_and_bluetooth_ops_work_cleanly() {
        assert_eq!(
            detect_mmcss_stage(Some(4), 0, 15, 0, 7),
            MmcssStage::Disabled
        );
        assert_eq!(detect_mmcss_stage(Some(2), 15, 15, 0, 7), MmcssStage::Tuned);
        assert_eq!(
            detect_mmcss_stage(Some(2), 8, 15, 7, 7),
            MmcssStage::TunedAudio
        );
        assert_eq!(
            detect_mmcss_stage(Some(2), 0, 15, 0, 7),
            MmcssStage::StockOrCustom
        );

        let mut mock = MockRegistry::new();
        for svc in BLUETOOTH_SERVICES {
            mock.seed(
                Hive::Hklm,
                &format!(r"SYSTEM\CurrentControlSet\Services\{svc}"),
                "Start",
                RegValue::Dword(3),
            );
        }
        let bt_off =
            registry::apply_with_backup(&mut mock, "BT off", &bluetooth_disable_ops(), None)
                .unwrap();
        assert_eq!(bt_off.failed, 0);
        assert_eq!(bt_off.verified, 3);
        let bt_on =
            registry::apply_with_backup(&mut mock, "BT on", &bluetooth_enable_ops(), None).unwrap();
        assert_eq!(bt_on.failed, 0);

        let wu_ops = wu_drivers_exclude_ops();
        assert!(
            !wu_ops
                .iter()
                .any(|o| o.subkey.to_ascii_lowercase().contains("ux\\settings")),
            "UX\\Settings is SYSTEM-ACL protected on Win11 25H2/26H2"
        );
        let wu_ex = registry::apply_with_backup(&mut mock, "WU ex", &wu_ops, None).unwrap();
        assert_eq!(wu_ex.failed, 0);
        assert_eq!(wu_ex.verified, 2);
        let wu_re =
            registry::apply_with_backup(&mut mock, "WU re", &wu_drivers_restore_ops(), None)
                .unwrap();
        assert_eq!(wu_re.failed, 0);

        mock.seed_key(Hive::Hklm, r"SOFTWARE\Microsoft\Windows\Dwm");
        mock.seed_key(
            Hive::Hklm,
            r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers",
        );
        let mpo_off =
            registry::apply_with_backup(&mut mock, "MPO off", &mpo_disable_ops(), None).unwrap();
        assert_eq!(mpo_off.failed, 0);
        assert_eq!(mpo_off.verified, 2);
        let mpo_on =
            registry::apply_with_backup(&mut mock, "MPO on", &mpo_enable_ops(), None).unwrap();
        assert_eq!(mpo_on.failed, 0);
        assert_eq!(mpo_on.deleted, 2);
    }
}
