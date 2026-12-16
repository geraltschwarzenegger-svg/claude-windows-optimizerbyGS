use crate::{
    journal::Journal,
    model::{Entry, Help},
    registry::{
        self, ApplyReport, BackupSnapshot, Hive, RegEntrySpec, RegStore, RegValue, RestoreReport,
        WindowsRegistry,
    },
    ui::Ui,
};
use anyhow::Result;
use serde_json::json;
use std::{
    fs::{self, File},
    io::Read,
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
const MEMORY_MGMT_KEY: &str = r"SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management";
const MMCSS_SERVICE_KEY: &str = r"SYSTEM\CurrentControlSet\Services\MMCSS";
const MMCSS_PROFILE_KEY: &str =
    r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile";
const MMCSS_AUDIO_KEY: &str =
    r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Audio";
const MMCSS_PRO_AUDIO_KEY: &str =
    r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Pro Audio";
const MMCSS_PLAYBACK_KEY: &str =
    r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Playback";
const NIC_CLASS_KEY: &str =
    r"SYSTEM\CurrentControlSet\Control\Class\{4d36e972-e325-11ce-bfc1-08002be10318}";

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DriverStack {
    Ndis,
    NetAdapterCx,
}

impl DriverStack {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ndis => "NDIS",
            Self::NetAdapterCx => "NetAdapterCx",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NicStackInfo {
    pub class_subkey: String,
    pub driver_desc: String,
    pub service: String,
    pub image_path: Option<String>,
    pub stack: DriverStack,
}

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

pub fn global_timer_resolution_ops() -> Vec<RegEntrySpec> {
    vec![RegEntrySpec::dword(
        Hive::Hklm,
        KERNEL_SESSION_KEY,
        "GlobalTimerResolutionRequests",
        1,
        true,
    )]
}

pub fn disable_page_combining_ops() -> Vec<RegEntrySpec> {
    vec![RegEntrySpec::dword(
        Hive::Hklm,
        MEMORY_MGMT_KEY,
        "DisablePageCombining",
        1,
        true,
    )]
}

pub fn kernel_latency_bundle_ops() -> Vec<RegEntrySpec> {
    vec![
        RegEntrySpec::dword(
            Hive::Hklm,
            KERNEL_SESSION_KEY,
            "SerializeTimerExpiration",
            1,
            true,
        ),
        RegEntrySpec::dword(
            Hive::Hklm,
            KERNEL_SESSION_KEY,
            "GlobalTimerResolutionRequests",
            1,
            true,
        ),
        RegEntrySpec::dword(Hive::Hklm, MEMORY_MGMT_KEY, "DisablePageCombining", 1, true),
    ]
}

pub fn clock_interrupts_restore_ops() -> Vec<RegEntrySpec> {
    vec![
        RegEntrySpec::delete(Hive::Hklm, KERNEL_SESSION_KEY, "SerializeTimerExpiration"),
        RegEntrySpec::delete(
            Hive::Hklm,
            KERNEL_SESSION_KEY,
            "GlobalTimerResolutionRequests",
        ),
        RegEntrySpec::delete(Hive::Hklm, MEMORY_MGMT_KEY, "DisablePageCombining"),
    ]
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

pub fn mmcss_disable_network_throttling_ops() -> Vec<RegEntrySpec> {
    vec![RegEntrySpec::dword(
        Hive::Hklm,
        MMCSS_PROFILE_KEY,
        "NetworkThrottlingIndex",
        0xffff_ffff,
        true,
    )]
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

/// Restores Windows default pointer acceleration (1 / 6 / 10).
#[cfg_attr(not(windows), allow(dead_code))]
pub fn mouse_acceleration_enable_ops() -> Vec<RegEntrySpec> {
    let key = r"Control Panel\Mouse";
    vec![
        RegEntrySpec::sz(Hive::Hkcu, key, "MouseSpeed", "1", true),
        RegEntrySpec::sz(Hive::Hkcu, key, "MouseThreshold1", "6", true),
        RegEntrySpec::sz(Hive::Hkcu, key, "MouseThreshold2", "10", true),
    ]
}

/// Disables Windows Toast / Action Center / Security notifications (LLC V5 exact 14-key preset).
#[cfg_attr(not(windows), allow(dead_code))]
pub fn notifications_disable_ops() -> Vec<RegEntrySpec> {
    let push = r"SOFTWARE\Microsoft\Windows\CurrentVersion\PushNotifications";
    let settings = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Notifications\Settings";
    let policy_push = r"SOFTWARE\Policies\Microsoft\Windows\CurrentVersion\PushNotifications";
    let policy_explorer = r"SOFTWARE\Policies\Microsoft\Windows\Explorer";
    let adv_explorer = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
    let policy_sec = r"SOFTWARE\Policies\Microsoft\Windows Defender Security Center\Notifications";
    let policy_acct = r"SOFTWARE\Policies\Microsoft\Windows\System";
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
        RegEntrySpec::dword(Hive::Hkcu, adv_explorer, "TaskbarNoNotification", 1, true),
        RegEntrySpec::dword(Hive::Hklm, policy_sec, "DisableNotifications", 1, true),
        RegEntrySpec::dword(
            Hive::Hklm,
            policy_sec,
            "DisableEnhancedNotifications",
            1,
            true,
        ),
        RegEntrySpec::dword(
            Hive::Hklm,
            policy_acct,
            "DisableAccountNotifications",
            1,
            true,
        ),
    ]
}

/// Restores Windows notifications defaults by removing the 14 notification policy overrides.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn notifications_enable_ops() -> Vec<RegEntrySpec> {
    let push = r"SOFTWARE\Microsoft\Windows\CurrentVersion\PushNotifications";
    let settings = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Notifications\Settings";
    let policy_push = r"SOFTWARE\Policies\Microsoft\Windows\CurrentVersion\PushNotifications";
    let policy_explorer = r"SOFTWARE\Policies\Microsoft\Windows\Explorer";
    let adv_explorer = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
    let policy_sec = r"SOFTWARE\Policies\Microsoft\Windows Defender Security Center\Notifications";
    let policy_acct = r"SOFTWARE\Policies\Microsoft\Windows\System";
    vec![
        RegEntrySpec::dword(Hive::Hkcu, push, "ToastEnabled", 1, true),
        RegEntrySpec::dword(
            Hive::Hkcu,
            settings,
            "NOC_GLOBAL_SETTING_TOASTS_ENABLED",
            1,
            true,
        ),
        RegEntrySpec::delete(Hive::Hkcu, policy_push, "NoToastApplicationNotification"),
        RegEntrySpec::delete(Hive::Hklm, policy_push, "NoToastApplicationNotification"),
        RegEntrySpec::delete(
            Hive::Hkcu,
            policy_push,
            "NoToastApplicationNotificationOnLockScreen",
        ),
        RegEntrySpec::delete(Hive::Hkcu, policy_push, "NoTileApplicationNotification"),
        RegEntrySpec::delete(Hive::Hkcu, policy_push, "DisallowNotificationMirroring"),
        RegEntrySpec::delete(Hive::Hklm, policy_push, "NoCloudApplicationNotification"),
        RegEntrySpec::delete(Hive::Hkcu, policy_explorer, "DisableNotificationCenter"),
        RegEntrySpec::delete(Hive::Hklm, policy_explorer, "DisableNotificationCenter"),
        RegEntrySpec::delete(Hive::Hkcu, adv_explorer, "TaskbarNoNotification"),
        RegEntrySpec::delete(Hive::Hklm, policy_sec, "DisableNotifications"),
        RegEntrySpec::delete(Hive::Hklm, policy_sec, "DisableEnhancedNotifications"),
        RegEntrySpec::delete(Hive::Hklm, policy_acct, "DisableAccountNotifications"),
    ]
}

pub fn classify_driver_bytes(bytes: &[u8]) -> DriverStack {
    if bytes
        .windows(10)
        .any(|window| window.eq_ignore_ascii_case(b"NetAdapter"))
    {
        DriverStack::NetAdapterCx
    } else {
        DriverStack::Ndis
    }
}

fn find_ascii_case_insensitive(haystack: &str, needle: &str) -> Option<usize> {
    let n = needle.as_bytes();
    if n.is_empty() || haystack.len() < n.len() {
        return None;
    }
    haystack
        .as_bytes()
        .windows(n.len())
        .position(|w| w.eq_ignore_ascii_case(n))
}

fn strip_prefix_ignore_ascii_case<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    let head = text.get(..prefix.len())?;
    if head.eq_ignore_ascii_case(prefix) {
        Some(&text[prefix.len()..])
    } else {
        None
    }
}

fn replace_ignore_ascii_case(text: &str, needle: &str, replacement: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(idx) = find_ascii_case_insensitive(rest, needle) {
        out.push_str(&rest[..idx]);
        out.push_str(replacement);
        rest = &rest[idx + needle.len()..];
    }
    out.push_str(rest);
    out
}

fn resolve_driver_image_path(raw: &str) -> PathBuf {
    let trimmed = raw.trim();
    let mut path_str = if let Some(rest) = trimmed.strip_prefix('"') {
        match rest.find('"') {
            Some(end) => &rest[..end],
            None => rest,
        }
    } else if let Some(idx) = find_ascii_case_insensitive(trimmed, ".sys") {
        &trimmed[..idx + 4]
    } else {
        trimmed.split_whitespace().next().unwrap_or(trimmed)
    }
    .to_string();

    let system_root = std::env::var("SystemRoot")
        .or_else(|_| std::env::var("windir"))
        .unwrap_or_else(|_| r"C:\Windows".to_string());

    if let Some(rest) = strip_prefix_ignore_ascii_case(&path_str, r"\??\") {
        path_str = rest.to_string();
    }
    if let Some(rest) = strip_prefix_ignore_ascii_case(&path_str, r"\SystemRoot") {
        path_str = format!("{system_root}{rest}");
    } else if strip_prefix_ignore_ascii_case(&path_str, "System32").is_some() {
        return PathBuf::from(&system_root).join(&path_str);
    }
    path_str = replace_ignore_ascii_case(&path_str, "%SystemRoot%", &system_root);

    PathBuf::from(path_str)
}

fn read_reg_text(store: &impl RegStore, hive: Hive, subkey: &str, name: &str) -> Option<String> {
    match store.read_value(hive, subkey, name).ok().flatten()? {
        RegValue::String(s) | RegValue::ExpandString(s) => {
            let trimmed = s.trim();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_string())
            }
        }
        _ => None,
    }
}

fn classify_driver_file(path: &Path) -> DriverStack {
    let Ok(file) = File::open(path) else {
        return DriverStack::Ndis;
    };
    let mut buf = Vec::new();
    if file.take(1_048_576).read_to_end(&mut buf).is_err() {
        return DriverStack::Ndis;
    }
    classify_driver_bytes(&buf)
}

pub fn detect_nic_stacks(store: &impl RegStore) -> Vec<NicStackInfo> {
    let mut subkeys = store
        .enum_subkeys(Hive::Hklm, NIC_CLASS_KEY)
        .unwrap_or_default();
    subkeys.sort();

    let mut out = Vec::new();
    for sub in subkeys {
        let adapter_key = format!(r"{NIC_CLASS_KEY}\{sub}");
        let ndi_key = format!(r"{adapter_key}\Ndi");
        let Some(service_raw) = read_reg_text(store, Hive::Hklm, &ndi_key, "Service") else {
            continue;
        };
        let service = service_raw.trim_end_matches('.').trim().to_string();
        if service.is_empty() {
            continue;
        }
        let driver_desc = read_reg_text(store, Hive::Hklm, &adapter_key, "DriverDesc")
            .unwrap_or_else(|| service.clone());
        let image_path = read_reg_text(store, Hive::Hklm, &service_subkey(&service), "ImagePath");
        let stack = match &image_path {
            Some(raw) => classify_driver_file(&resolve_driver_image_path(raw)),
            None => DriverStack::Ndis,
        };
        out.push(NicStackInfo {
            class_subkey: sub,
            driver_desc,
            service,
            image_path,
            stack,
        });
    }
    out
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

fn filter_existing_ops(store: &impl RegStore, ops: Vec<RegEntrySpec>) -> Vec<RegEntrySpec> {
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

pub fn run_win32_priority_separation(ui: &mut Ui, root: &Path, log: &mut Journal) -> Result<()> {
    loop {
        let entries = vec![
            menu_entry(
                0,
                "0x18 (24) - Low Latency Corp (Fixed Short, High Foreground)",
                "0x18",
                "Стандартный выбор LLC: фиксированный короткий квант с высоким приоритетом активного окна.",
                "Записывает Win32PrioritySeparation = 0x18 (24).",
                r"HKLM\SYSTEM\CurrentControlSet\Control\PriorityControl",
                "Основной пресет LLC.",
            ),
            menu_entry(
                1,
                "0x26 (38) - Short Variable High Foreground Boost",
                "0x26",
                "Классический игровой вариант: короткий переменный квант с максимальным бустом.",
                "Записывает Win32PrioritySeparation = 0x26 (38).",
                r"HKLM\SYSTEM\CurrentControlSet\Control\PriorityControl",
                "Альтернатива для тестирования плавности frametime.",
            ),
            menu_entry(
                2,
                "0x02 (2) - Windows Default",
                "0x02",
                "Стандартное значение планировщика Windows по умолчанию.",
                "Записывает Win32PrioritySeparation = 0x02 (2).",
                r"HKLM\SYSTEM\CurrentControlSet\Control\PriorityControl",
                "Используй для возврата к поведению Windows по умолчанию.",
            ),
            menu_entry(
                3,
                "Откат из резервной копии",
                "rollback",
                "Восстановить прежние значения из backup-*.json.",
                "Открывает список сохранённых резервных копий.",
                "logs/rust",
                "Безопасный возврат.",
            ),
            Entry::action(4, "Back", "back"),
        ];
        let Some(choice) = ui.choose("Win32PrioritySeparation · Rust", &entries, &status(log))?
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
            1 => apply_and_report(
                ui,
                log,
                "Win32PrioritySeparation 0x26",
                "win32_priority_26",
                &win32_priority_separation_ops(0x26),
            )?,
            2 => apply_and_report(
                ui,
                log,
                "Win32PrioritySeparation Default (0x02)",
                "win32_priority_02",
                &win32_priority_separation_ops(0x02),
            )?,
            3 => run_rollback_menu(ui, root, log)?,
            _ => return Ok(()),
        }
    }
}

pub fn run_clock_interrupts(ui: &mut Ui, root: &Path, log: &mut Journal) -> Result<()> {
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
            menu_entry(
                1,
                "GlobalTimerResolutionRequests = 1 (Win11 22H2+)",
                "global_timer",
                "Распространение запросов разрешения таймера на все процессы в Windows 11 22H2+.",
                "Записывает GlobalTimerResolutionRequests = 1.",
                r"HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\kernel",
                "Документированный параметр Win11 22H2+ для утилит 0.5 мс таймера.",
            ),
            menu_entry(
                2,
                "DisablePageCombining = 1 (Memory Management)",
                "page_combining",
                "Отключает фоновое объединение страниц памяти в ядре.",
                "Записывает DisablePageCombining = 1.",
                r"HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management",
                "Может снизить фоновые скачки DPC ценой чуть большего расхода RAM.",
            ),
            menu_entry(
                3,
                "Kernel Latency Bundle (Все 3 параметра = 1)",
                "bundle",
                "Объединённый набор: SerializeTimerExpiration, GlobalTimerResolutionRequests и DisablePageCombining.",
                "Записывает все 3 параметра ядра и памяти в 1.",
                r"HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\{kernel, Memory Management}",
                "Рекомендуется протестировать и сравнить с базой; откат удалит созданные ключи.",
            ),
            menu_entry(
                4,
                "Restore Defaults (Удалить необязательные параметры)",
                "restore",
                "Удаляет SerializeTimerExpiration, GlobalTimerResolutionRequests и DisablePageCombining.",
                "Удаляет указанные параметры из реестра (при отсутствии не меняет систему).",
                r"HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\{kernel, Memory Management}",
                "Возвращает поведение ядра Windows к состоянию по умолчанию.",
            ),
            menu_entry(
                5,
                "Откат из резервной копии",
                "rollback",
                "Восстановить прежние значения из backup-*.json.",
                "Открывает список сохранённых резервных копий.",
                "logs/rust",
                "Безопасный возврат.",
            ),
            Entry::action(6, "Back", "back"),
        ];
        let Some(choice) = ui.choose("Clock Interrupts & Kernel · Rust", &entries, &status(log))?
        else {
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
            1 => apply_and_report(
                ui,
                log,
                "GlobalTimerResolutionRequests",
                "global_timer_resolution",
                &global_timer_resolution_ops(),
            )?,
            2 => apply_and_report(
                ui,
                log,
                "DisablePageCombining",
                "disable_page_combining",
                &disable_page_combining_ops(),
            )?,
            3 => apply_and_report(
                ui,
                log,
                "Kernel Latency Bundle",
                "kernel_latency_bundle",
                &kernel_latency_bundle_ops(),
            )?,
            4 => apply_and_report(
                ui,
                log,
                "Restore Clock & Kernel Defaults",
                "clock_interrupts_restore",
                &clock_interrupts_restore_ops(),
            )?,
            5 => run_rollback_menu(ui, root, log)?,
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

pub fn run_mmcss(ui: &mut Ui, root: &Path, log: &mut Journal) -> Result<()> {
    loop {
        let nics = detect_nic_stacks(&WindowsRegistry::new());
        let nic_summary = if nics.is_empty() {
            "NIC: не обнаружено".to_string()
        } else {
            nics.iter()
                .map(|n| format!("{} [{}]", n.driver_desc, n.stack.as_str()))
                .collect::<Vec<_>>()
                .join(", ")
        };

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
            menu_entry(
                4,
                "Disable Network Throttling (NetworkThrottlingIndex = 0xffffffff)",
                "net_throttle_off",
                "Полностью отключает сетевое троттлирование мультимедиа-планировщика.",
                "Записывает NetworkThrottlingIndex = 0xffffffff.",
                MMCSS_PROFILE_KEY,
                "Полезно для тестов, если фоновое аудио конкурирует с сетевым трафиком.",
            ),
            menu_entry(
                5,
                "Проверить стек NIC (NDIS vs NetAdapterCx)",
                "detect_nic",
                &format!("Обнаруженные адаптеры: {nic_summary}"),
                "Читает драйверы сетевых адаптеров из реестра и проверяет бинарник .sys на NetAdapterCx.",
                NIC_CLASS_KEY,
                "Только чтение — реестр не изменяется.",
            ),
            menu_entry(
                6,
                "Откат из резервной копии",
                "rollback",
                "Восстановить прежние значения из backup-*.json.",
                "Открывает список сохранённых резервных копий.",
                "logs/rust",
                "Безопасный возврат.",
            ),
            Entry::action(7, "Back", "back"),
        ];
        let Some(choice) = ui.choose("MMCSS · Rust", &entries, &status(log))? else {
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
            4 => apply_and_report(
                ui,
                log,
                "Disable MMCSS Network Throttling",
                "mmcss_net_throttling_off",
                &mmcss_disable_network_throttling_ops(),
            )?,
            5 => {
                let text = if nics.is_empty() {
                    "Сетевые адаптеры с Ndi\\Service не обнаружены.".to_string()
                } else {
                    nics.iter()
                        .map(|n| {
                            format!(
                                "[{}] {} ({})\n   Служба: {}\n   Драйвер: {}",
                                n.class_subkey,
                                n.driver_desc,
                                n.stack.as_str(),
                                n.service,
                                n.image_path.as_deref().unwrap_or("<нет ImagePath>")
                            )
                        })
                        .collect::<Vec<_>>()
                        .join("\n\n")
                };
                ui.text("Стек сетевых адаптеров", &text, &status(log))?;
            }
            6 => run_rollback_menu(ui, root, log)?,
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
    use crate::registry::{MockRegistry, RegAction};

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
        assert_eq!(kernel_latency_bundle_ops().len(), 3);
        assert_eq!(clock_interrupts_restore_ops().len(), 3);
        assert!(matches!(
            clock_interrupts_restore_ops()[0].action,
            RegAction::DeleteValue
        ));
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
        assert_eq!(
            mmcss_disable_network_throttling_ops(),
            vec![RegEntrySpec::dword(
                Hive::Hklm,
                MMCSS_PROFILE_KEY,
                "NetworkThrottlingIndex",
                0xffff_ffff,
                true
            )]
        );
    }

    #[test]
    fn classify_driver_bytes_distinguishes_netadaptercx_and_ndis() {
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
        assert_eq!(classify_driver_bytes(b""), DriverStack::Ndis);
    }

    #[test]
    fn detect_nic_stacks_reads_mock_registry_and_driver_binary() {
        let tmp = std::env::temp_dir().join(format!("exovance-nic-test-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&tmp).unwrap();
        let cx_sys = tmp.join("rtcx21x64.sys");
        let ndis_sys = tmp.join("e1d68x64.sys");
        fs::write(&cx_sys, b"MZ\x90\x00NetAdapterCx\x00").unwrap();
        fs::write(&ndis_sys, b"MZ\x90\x00NDIS_MINIPORT\x00").unwrap();

        let mut reg = MockRegistry::new();
        reg.seed(
            Hive::Hklm,
            &format!(r"{NIC_CLASS_KEY}\0001"),
            "DriverDesc",
            RegValue::String("Realtek Gaming 2.5GbE".into()),
        );
        reg.seed(
            Hive::Hklm,
            &format!(r"{NIC_CLASS_KEY}\0001\Ndi"),
            "Service",
            RegValue::String("rtcx21".into()),
        );
        reg.seed(
            Hive::Hklm,
            &service_subkey("rtcx21"),
            "ImagePath",
            RegValue::ExpandString(cx_sys.display().to_string()),
        );

        reg.seed(
            Hive::Hklm,
            &format!(r"{NIC_CLASS_KEY}\0002"),
            "DriverDesc",
            RegValue::String("Intel I219-V".into()),
        );
        reg.seed(
            Hive::Hklm,
            &format!(r"{NIC_CLASS_KEY}\0002\Ndi"),
            "Service",
            RegValue::String("e1dexpress".into()),
        );
        reg.seed(
            Hive::Hklm,
            &service_subkey("e1dexpress"),
            "ImagePath",
            RegValue::String(ndis_sys.display().to_string()),
        );
        reg.seed_key(Hive::Hklm, &format!(r"{NIC_CLASS_KEY}\Properties"));

        let stacks = detect_nic_stacks(&reg);
        assert_eq!(stacks.len(), 2);
        assert_eq!(stacks[0].class_subkey, "0001");
        assert_eq!(stacks[0].stack, DriverStack::NetAdapterCx);
        assert_eq!(stacks[1].class_subkey, "0002");
        assert_eq!(stacks[1].stack, DriverStack::Ndis);

        fs::remove_dir_all(tmp).unwrap();
    }

    #[test]
    fn llc_v5_mouse_acceleration_and_notifications_presets_match() {
        let mouse_off = mouse_acceleration_disable_ops();
        let mouse_on = mouse_acceleration_enable_ops();
        assert_eq!(mouse_off.len(), 3);
        assert_eq!(mouse_on.len(), 3);
        assert!(mouse_off
            .iter()
            .all(|op| op.hive == Hive::Hkcu && op.subkey == r"Control Panel\Mouse"));

        let notif_off = notifications_disable_ops();
        let notif_on = notifications_enable_ops();
        assert_eq!(notif_off.len(), 14);
        assert_eq!(notif_on.len(), 14);

        let mut mock = MockRegistry::new();
        let report = registry::apply_with_backup(&mut mock, "Mouse + Notif", &mouse_off, None)
            .expect("apply mouse_off");
        assert_eq!(report.failed, 0);
        assert_eq!(report.verified, 3);
        assert!(report.verify_mismatches.is_empty());
    }
}
