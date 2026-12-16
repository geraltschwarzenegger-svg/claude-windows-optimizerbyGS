//! Per-PC desired profile persistence & Driver / Windows 25H2/26H2+ Update Watchdog.
//! Detects when NVIDIA/AMD GPU drivers, Realtek/Intel NIC drivers, or Windows updates
//! reset registry tweaks or shift Control\Class\NNNN indices, and builds a 1-click
//! resync plan targeting the NEW live PnP class subkeys.

use crate::{
    gpu::{self, GpuAdapterDetails, GpuVendor},
    inspector::{FullPcSnapshot, NetworkAdapterAudit},
    network::{self, NetworkMode},
    registry::{RegDiffStatus, RegEntrySpec},
    tweaks,
};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashSet},
    fs,
    path::{Path, PathBuf},
};
use uuid::Uuid;

pub const PROFILE_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GpuProfileTarget {
    pub vendor: String,
    pub name: String,
    pub matching_device_id: Option<String>,
    pub driver_version: Option<String>,
    pub driver_date: Option<String>,
    pub inf_path: Option<String>,
    pub class_subkey: String,
    pub selected_keys: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct NicProfileTarget {
    pub driver_desc: String,
    pub component_id: String,
    pub service: String,
    pub driver_version: Option<String>,
    pub driver_date: Option<String>,
    pub inf_path: Option<String>,
    pub class_subkey: String,
    pub mode: String, // "EsportsLowJitter" | "OriginalLlc" | "PowersavingOff"
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct PcProfile {
    pub schema_version: u32,
    pub saved_at: String,
    pub os_display_version: String,
    pub os_build_full: String,
    pub gpus: Vec<GpuProfileTarget>,
    pub nics: Vec<NicProfileTarget>,
    pub win32_priority_separation: Option<u32>,
    pub power_scheme_guid: Option<String>,
    pub power_scheme_name: Option<String>,
    pub categories: BTreeMap<String, bool>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GpuDriftAlert {
    pub name: String,
    pub old_version: String,
    pub new_version: String,
    pub old_branch: String,
    pub new_branch: String,
    pub driver_changed: bool,
    pub branch_shifted: bool,
    pub drifted_keys: usize,
    pub total_saved_keys: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NicDriftAlert {
    pub name: String,
    pub mode_label: String,
    pub old_version: String,
    pub new_version: String,
    pub old_branch: String,
    pub new_branch: String,
    pub driver_changed: bool,
    pub branch_shifted: bool,
    pub drifted_keys: usize,
    pub total_saved_keys: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProfileDriftReport {
    pub os_updated: bool,
    pub unresolved_devices: Vec<String>,
    pub old_os_build: String,
    pub new_os_build: String,
    pub gpu_alerts: Vec<GpuDriftAlert>,
    pub nic_alerts: Vec<NicDriftAlert>,
    pub drifted_categories: Vec<String>,
    pub win32_priority_drifted: bool,
    pub power_scheme_drifted: bool,
    pub total_drifted_keys: usize,
}

impl ProfileDriftReport {
    pub fn has_drift(&self) -> bool {
        self.os_updated
            || !self.unresolved_devices.is_empty()
            || self.total_drifted_keys > 0
            || self.power_scheme_drifted
            || self.win32_priority_drifted
            || !self.drifted_categories.is_empty()
            || self
                .gpu_alerts
                .iter()
                .any(|g| g.drifted_keys > 0 || g.driver_changed || g.branch_shifted)
            || self
                .nic_alerts
                .iter()
                .any(|n| n.drifted_keys > 0 || n.driver_changed || n.branch_shifted)
    }

    pub fn needs_reapply(&self) -> bool {
        self.total_drifted_keys > 0
            || self.power_scheme_drifted
            || self.win32_priority_drifted
            || !self.drifted_categories.is_empty()
            || self.gpu_alerts.iter().any(|g| g.drifted_keys > 0)
            || self.nic_alerts.iter().any(|n| n.drifted_keys > 0)
    }
}

#[derive(Debug, Clone, Default)]
pub struct ProfileResyncPlan {
    pub ops: Vec<RegEntrySpec>,
    pub run_esports_netsh: bool,
    pub restore_power_scheme: Option<Uuid>,
    pub summary_items: Vec<String>,
}

pub fn profile_path(data_root: &Path) -> PathBuf {
    data_root.join("profile.json")
}

pub fn load_profile(data_root: &Path) -> Option<PcProfile> {
    let path = profile_path(data_root);
    let raw = fs::read_to_string(path).ok()?;
    let parsed: PcProfile = serde_json::from_str(&raw).ok()?;
    if parsed.schema_version != PROFILE_SCHEMA_VERSION {
        return None;
    }
    Some(parsed)
}

pub fn save_profile(data_root: &Path, profile: &PcProfile) -> Result<PathBuf> {
    fs::create_dir_all(data_root)
        .with_context(|| format!("Не удалось создать папку профиля {}", data_root.display()))?;
    let path = profile_path(data_root);
    let tmp = data_root.join(format!("profile-{}.tmp", uuid::Uuid::new_v4()));
    let json = serde_json::to_string_pretty(profile)?;
    fs::write(&tmp, json.as_bytes())
        .with_context(|| format!("Не удалось записать {}", tmp.display()))?;
    fs::rename(&tmp, &path)
        .with_context(|| format!("Не удалось сохранить профиль {}", path.display()))?;
    Ok(path)
}

pub fn delete_profile(data_root: &Path) -> Result<()> {
    let path = profile_path(data_root);
    if path.exists() {
        fs::remove_file(&path)
            .with_context(|| format!("Не удалось удалить профиль {}", path.display()))?;
    }
    Ok(())
}

fn short_branch(class_subkey: &str) -> String {
    class_subkey
        .rsplit('\\')
        .next()
        .unwrap_or(class_subkey)
        .to_string()
}

pub fn parse_network_mode(s: &str) -> Option<NetworkMode> {
    match s {
        "EsportsLowJitter" => Some(NetworkMode::EsportsLowJitter),
        "OriginalLlc" => Some(NetworkMode::OriginalLlc),
        "PowersavingOff" => Some(NetworkMode::PowersavingOff),
        _ => None,
    }
}

fn find_live_gpu<'a>(
    saved: &GpuProfileTarget,
    live: &'a [GpuAdapterDetails],
) -> Option<&'a GpuAdapterDetails> {
    let mut candidates = live.iter().filter(|g| {
        g.target.vendor.label().eq_ignore_ascii_case(&saved.vendor)
            && match saved
                .matching_device_id
                .as_deref()
                .filter(|id| !id.is_empty())
            {
                Some(id) => g
                    .matching_device_id
                    .as_deref()
                    .is_some_and(|m| m.eq_ignore_ascii_case(id)),
                None => !saved.name.is_empty() && g.target.name.eq_ignore_ascii_case(&saved.name),
            }
    });
    let candidate = candidates.next()?;
    candidates.next().is_none().then_some(candidate)
}

fn find_live_nic<'a>(
    saved: &NicProfileTarget,
    live: &'a [NetworkAdapterAudit],
) -> Option<&'a NetworkAdapterAudit> {
    let mut candidates = live.iter().filter(|n| {
        !n.adapter.is_usb_or_rndis
            && if saved.component_id.is_empty() {
                !saved.driver_desc.is_empty()
                    && n.adapter
                        .driver_desc
                        .eq_ignore_ascii_case(&saved.driver_desc)
            } else {
                n.adapter
                    .component_id
                    .eq_ignore_ascii_case(&saved.component_id)
            }
    });
    let candidate = candidates.next()?;
    candidates.next().is_none().then_some(candidate)
}

/// Captures a complete desired PcProfile from whatever is currently active/applied on this PC.
pub fn capture_profile_from_snapshot(snap: &FullPcSnapshot) -> PcProfile {
    let mut profile = PcProfile {
        schema_version: PROFILE_SCHEMA_VERSION,
        saved_at: chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        os_display_version: snap.os.display_version.clone(),
        os_build_full: snap.os.full_build_string(),
        gpus: Vec::new(),
        nics: Vec::new(),
        win32_priority_separation: snap
            .win32_priority_separation
            .filter(|&value| value == 0x18),
        power_scheme_guid: snap.power.active_guid.map(|g| g.to_string()),
        power_scheme_name: if snap.power.active_name.is_empty() {
            None
        } else {
            Some(snap.power.active_name.clone())
        },
        categories: BTreeMap::new(),
    };

    for g in &snap.gpu_adapters {
        let applied_keys: Vec<String> = g
            .key_audits
            .iter()
            .filter(|k| k.status == RegDiffStatus::Applied)
            .map(|k| k.name.clone())
            .collect();
        if !applied_keys.is_empty() {
            profile.gpus.push(GpuProfileTarget {
                vendor: g.target.vendor.label().to_string(),
                name: g.target.name.clone(),
                matching_device_id: g.matching_device_id.clone(),
                driver_version: g.driver_version.clone(),
                driver_date: g.driver_date.clone(),
                inf_path: g.inf_path.clone(),
                class_subkey: g.target.class_subkey.clone(),
                selected_keys: applied_keys,
            });
        }
    }

    for n in snap
        .network_adapters
        .iter()
        .filter(|n| !n.adapter.is_usb_or_rndis)
    {
        let mode = if n.esports_summary.total > 0
            && n.esports_summary.applied * 10 >= n.esports_summary.total * 8
        {
            Some("EsportsLowJitter")
        } else if n.original_llc_summary.total > 0
            && n.original_llc_summary.applied * 10 >= n.original_llc_summary.total * 8
        {
            Some("OriginalLlc")
        } else if n.powersaving_summary.total > 0
            && n.powersaving_summary.applied * 10 >= n.powersaving_summary.total * 8
        {
            Some("PowersavingOff")
        } else {
            None
        };
        if let Some(m) = mode {
            profile.nics.push(NicProfileTarget {
                driver_desc: n.adapter.driver_desc.clone(),
                component_id: n.adapter.component_id.clone(),
                service: n.adapter.service.clone(),
                driver_version: n.adapter.driver_version.clone(),
                driver_date: n.adapter.driver_date.clone(),
                inf_path: n.adapter.inf_path.clone(),
                class_subkey: n.adapter.class_subkey.clone(),
                mode: m.to_string(),
            });
        }
    }

    for cat in &snap.categories {
        if cat.id == "services_full" {
            continue;
        }
        if cat.summary.total > 0 && cat.summary.applied == cat.summary.total {
            profile.categories.insert(cat.id.to_string(), true);
        }
    }

    profile
}

/// Refreshes stored driver/OS fingerprints inside an existing profile after a successful resync.
pub fn refresh_profile_fingerprints(profile: &mut PcProfile, snap: &FullPcSnapshot) {
    profile.saved_at = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    profile.os_display_version = snap.os.display_version.clone();
    profile.os_build_full = snap.os.full_build_string();

    for saved in &mut profile.gpus {
        if let Some(live) = find_live_gpu(saved, &snap.gpu_adapters) {
            saved.name = live.target.name.clone();
            saved.matching_device_id = live.matching_device_id.clone();
            saved.driver_version = live.driver_version.clone();
            saved.driver_date = live.driver_date.clone();
            saved.inf_path = live.inf_path.clone();
            saved.class_subkey = live.target.class_subkey.clone();
        }
    }
    for saved in &mut profile.nics {
        if let Some(live) = find_live_nic(saved, &snap.network_adapters) {
            saved.driver_desc = live.adapter.driver_desc.clone();
            saved.driver_version = live.adapter.driver_version.clone();
            saved.driver_date = live.adapter.driver_date.clone();
            saved.inf_path = live.adapter.inf_path.clone();
            saved.class_subkey = live.adapter.class_subkey.clone();
        }
    }
}

/// Evaluates driver updates, branch shifts, OS build updates, and reset registry keys.
pub fn evaluate_drift(profile: &PcProfile, snap: &FullPcSnapshot) -> ProfileDriftReport {
    let mut report = ProfileDriftReport {
        old_os_build: profile.os_build_full.clone(),
        new_os_build: snap.os.full_build_string(),
        ..Default::default()
    };

    if !profile.os_build_full.is_empty()
        && !report.new_os_build.is_empty()
        && profile.os_build_full != report.new_os_build
    {
        report.os_updated = true;
    }

    // 1. GPU Driver Watchdog
    for saved in &profile.gpus {
        let Some(live) = find_live_gpu(saved, &snap.gpu_adapters) else {
            report.unresolved_devices.push(saved.name.clone());
            continue;
        };
        let wanted: HashSet<&str> = saved.selected_keys.iter().map(String::as_str).collect();
        let drifted = live
            .key_audits
            .iter()
            .filter(|k| wanted.contains(k.name.as_str()) && k.status != RegDiffStatus::Applied)
            .count();

        let old_ver = saved.driver_version.clone().unwrap_or_else(|| "—".into());
        let new_ver = live.driver_version.clone().unwrap_or_else(|| "—".into());
        let old_branch = short_branch(&saved.class_subkey);
        let new_branch = short_branch(&live.target.class_subkey);
        let driver_changed = (saved.driver_version != live.driver_version
            && live.driver_version.is_some())
            || (saved.inf_path != live.inf_path && live.inf_path.is_some());
        let branch_shifted = !saved
            .class_subkey
            .eq_ignore_ascii_case(&live.target.class_subkey);

        if driver_changed || branch_shifted || drifted > 0 {
            report.total_drifted_keys += drifted;
            report.gpu_alerts.push(GpuDriftAlert {
                name: live.target.name.clone(),
                old_version: old_ver,
                new_version: new_ver,
                old_branch,
                new_branch,
                driver_changed,
                branch_shifted,
                drifted_keys: drifted,
                total_saved_keys: saved.selected_keys.len(),
            });
        }
    }

    // 2. NIC Driver Watchdog
    for saved in &profile.nics {
        let Some(live) = find_live_nic(saved, &snap.network_adapters) else {
            report.unresolved_devices.push(saved.driver_desc.clone());
            continue;
        };
        let Some(mode) = parse_network_mode(&saved.mode) else {
            continue;
        };
        let (applied, total, mode_label) = match mode {
            NetworkMode::EsportsLowJitter => (
                live.esports_summary.applied,
                live.esports_summary.total,
                "Esports Low-Jitter",
            ),
            NetworkMode::OriginalLlc => (
                live.original_llc_summary.applied,
                live.original_llc_summary.total,
                "Original LLC v2",
            ),
            NetworkMode::PowersavingOff => (
                live.powersaving_summary.applied,
                live.powersaving_summary.total,
                "Powersaving Off",
            ),
            NetworkMode::Revert => continue,
        };
        let drifted = total.saturating_sub(applied);
        let old_ver = saved.driver_version.clone().unwrap_or_else(|| "—".into());
        let new_ver = live
            .adapter
            .driver_version
            .clone()
            .unwrap_or_else(|| "—".into());
        let old_branch = short_branch(&saved.class_subkey);
        let new_branch = short_branch(&live.adapter.class_subkey);
        let driver_changed = saved.driver_version != live.adapter.driver_version
            && live.adapter.driver_version.is_some();
        let branch_shifted = !saved
            .class_subkey
            .eq_ignore_ascii_case(&live.adapter.class_subkey);

        if driver_changed || branch_shifted || drifted > 0 {
            report.total_drifted_keys += drifted;
            report.nic_alerts.push(NicDriftAlert {
                name: live.adapter.driver_desc.clone(),
                mode_label: mode_label.to_string(),
                old_version: old_ver,
                new_version: new_ver,
                old_branch,
                new_branch,
                driver_changed,
                branch_shifted,
                drifted_keys: drifted,
                total_saved_keys: total,
            });
        }
    }

    // 3. Win32PrioritySeparation
    if let Some(wanted_prio) = profile
        .win32_priority_separation
        .filter(|&value| value == 0x18)
    {
        if snap.win32_priority_separation != Some(wanted_prio) {
            report.win32_priority_drifted = true;
            report.total_drifted_keys += 1;
        }
    }

    // 4. Power Scheme
    if let Some(wanted_guid_str) = &profile.power_scheme_guid {
        if let Ok(wanted_guid) = Uuid::parse_str(wanted_guid_str) {
            if snap.power.active_guid.is_some() && snap.power.active_guid != Some(wanted_guid) {
                report.power_scheme_drifted = true;
            }
        }
    }

    // 5. System Categories
    for (cat_id, &wanted_enabled) in &profile.categories {
        if !wanted_enabled {
            continue;
        }
        if let Some(cat) = snap.category(cat_id) {
            let missing = cat.summary.total.saturating_sub(cat.summary.applied);
            if missing > 0 {
                report.drifted_categories.push(cat_id.clone());
                report.total_drifted_keys += missing;
            }
        }
    }

    report
}

fn ops_for_category(cat_id: &str) -> Option<Vec<RegEntrySpec>> {
    match cat_id {
        "hags" => Some(tweaks::hags_enable_ops()),
        "fso" => Some(tweaks::fso_disable_ops()),
        "game_bar" => Some(tweaks::game_bar_disable_ops()),
        "game_mode" => Some(tweaks::game_mode_disable_ops()),
        "mouse_accel" => Some(tweaks::mouse_acceleration_disable_ops()),
        "notifications" => Some(tweaks::notifications_disable_ops()),
        "kernel" => Some(tweaks::clock_interrupts_core0_ops()),
        "mmcss" => Some(tweaks::mmcss_optimize_ops()),
        "uac" => Some(tweaks::uac_disable_ops()),
        "services_safe" => Some(tweaks::services_safe_disable_ops()),
        _ => None,
    }
}

/// Builds the exact 1-click resync plan targeting the CURRENT active PnP subkeys.
pub fn build_resync_plan(profile: &PcProfile, snap: &FullPcSnapshot) -> ProfileResyncPlan {
    let mut plan = ProfileResyncPlan::default();

    // 1. GPU keys into live active class_subkey
    for saved in &profile.gpus {
        let Some(live) = find_live_gpu(saved, &snap.gpu_adapters) else {
            continue;
        };
        let wanted: HashSet<String> = saved.selected_keys.iter().cloned().collect();
        let drifted_names: HashSet<String> = live
            .key_audits
            .iter()
            .filter(|k| wanted.contains(&k.name) && k.status != RegDiffStatus::Applied)
            .map(|k| k.name.clone())
            .collect();
        if drifted_names.is_empty() {
            continue;
        }
        let vendor = if saved.vendor.eq_ignore_ascii_case("AMD") {
            GpuVendor::Amd
        } else {
            GpuVendor::Nvidia
        };
        if let Ok(ops) =
            gpu::build_gpu_ops_selected(vendor, true, &live.target.class_subkey, &drifted_names)
        {
            plan.summary_items.push(format!(
                "GPU {} [{}]: {} кл.",
                live.target.name,
                short_branch(&live.target.class_subkey),
                ops.len()
            ));
            plan.ops.extend(ops);
        }
    }

    // 2. NIC keys into live active class_subkey
    for saved in &profile.nics {
        let Some(live) = find_live_nic(saved, &snap.network_adapters) else {
            continue;
        };
        let Some(mode) = parse_network_mode(&saved.mode) else {
            continue;
        };
        let (applied, total) = match mode {
            NetworkMode::EsportsLowJitter => {
                (live.esports_summary.applied, live.esports_summary.total)
            }
            NetworkMode::OriginalLlc => (
                live.original_llc_summary.applied,
                live.original_llc_summary.total,
            ),
            NetworkMode::PowersavingOff => (
                live.powersaving_summary.applied,
                live.powersaving_summary.total,
            ),
            NetworkMode::Revert => continue,
        };
        if applied >= total {
            continue;
        }
        let ops = network::build_network_ops(std::slice::from_ref(&live.adapter), mode);
        plan.summary_items.push(format!(
            "NIC {} [{}]: {} кл.",
            live.adapter.driver_desc,
            short_branch(&live.adapter.class_subkey),
            ops.len()
        ));
        plan.ops.extend(ops);
        if mode == NetworkMode::EsportsLowJitter {
            plan.run_esports_netsh = true;
        }
    }

    // 3. Win32PrioritySeparation
    if let Some(wanted_prio) = profile
        .win32_priority_separation
        .filter(|&value| value == 0x18)
    {
        if snap.win32_priority_separation != Some(wanted_prio) {
            plan.ops
                .extend(tweaks::win32_priority_separation_ops(wanted_prio));
            plan.summary_items
                .push(format!("Win32PrioritySeparation = 0x{wanted_prio:02X}"));
        }
    }

    // 4. Restore the selected registry categories.
    for (cat_id, &wanted_enabled) in &profile.categories {
        if !wanted_enabled {
            continue;
        }
        let Some(cat) = snap.category(cat_id) else {
            continue;
        };
        if cat.summary.applied >= cat.summary.total {
            continue;
        }
        if let Some(ops) = ops_for_category(cat_id) {
            plan.summary_items
                .push(format!("{}: {} кл.", cat.title_ru, ops.len()));
            plan.ops.extend(ops);
        }
    }

    // 5. Power Scheme
    if let Some(wanted_guid_str) = &profile.power_scheme_guid {
        if let Ok(wanted_guid) = Uuid::parse_str(wanted_guid_str) {
            if snap.power.active_guid.is_some() && snap.power.active_guid != Some(wanted_guid) {
                plan.restore_power_scheme = Some(wanted_guid);
                plan.summary_items.push(format!(
                    "Питание: {}",
                    profile.power_scheme_name.as_deref().unwrap_or("Exovance")
                ));
            }
        }
    }

    plan
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        gpu::{CLASS_PREFIX, DISPLAY_CLASS_GUID, ENUM_PREFIX},
        inspector,
        registry::{apply_with_backup, Hive, MockRegistry, RegValue},
    };

    #[test]
    fn legacy_profile_only_resyncs_llc_clock_and_ignores_non_llc_quantum() {
        let reg = MockRegistry::new();
        let snap = inspector::collect_snapshot_with_store(&reg, None, None, false);
        let mut profile = PcProfile {
            win32_priority_separation: Some(0x26),
            ..Default::default()
        };
        profile.categories.insert("kernel".to_owned(), true);
        assert_eq!(snap.category("kernel").unwrap().summary.total, 1);
        assert_eq!(
            build_resync_plan(&profile, &snap).ops,
            tweaks::clock_interrupts_core0_ops()
        );
    }

    fn seed_nvidia_pc(reg: &mut MockRegistry, slot: &str, driver_ver: &str, build: &str, ubr: u32) {
        let pnp = r"PCI\VEN_10DE&DEV_2882&SUBSYS_000010DE&REV_A1\4&1234&0&0008";
        let enum_key = format!(r"{ENUM_PREFIX}\{pnp}");
        let driver_rel = format!(r"{DISPLAY_CLASS_GUID}\{slot}");
        let class_key = format!(r"{CLASS_PREFIX}\{driver_rel}");

        reg.seed(
            Hive::Hklm,
            r"HARDWARE\DESCRIPTION\System\CentralProcessor\0",
            "ProcessorNameString",
            RegValue::String("Intel Core i7-10700KF".into()),
        );
        reg.seed(
            Hive::Hklm,
            r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
            "ProductName",
            RegValue::String("Windows 11 Pro".into()),
        );
        reg.seed(
            Hive::Hklm,
            r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
            "DisplayVersion",
            RegValue::String(if build == "26300" { "26H2" } else { "25H2" }.into()),
        );
        reg.seed(
            Hive::Hklm,
            r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
            "CurrentBuildNumber",
            RegValue::String(build.into()),
        );
        reg.seed(
            Hive::Hklm,
            r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
            "UBR",
            RegValue::Dword(ubr),
        );

        reg.seed(
            Hive::Hklm,
            &enum_key,
            "ClassGUID",
            RegValue::String(DISPLAY_CLASS_GUID.into()),
        );
        reg.seed(
            Hive::Hklm,
            &enum_key,
            "Driver",
            RegValue::String(driver_rel),
        );
        reg.seed(
            Hive::Hklm,
            &enum_key,
            "DeviceDesc",
            RegValue::String("NVIDIA GeForce RTX 4060".into()),
        );

        reg.seed(
            Hive::Hklm,
            &class_key,
            "DriverDesc",
            RegValue::String("NVIDIA GeForce RTX 4060".into()),
        );
        reg.seed(
            Hive::Hklm,
            &class_key,
            "DriverVersion",
            RegValue::String(driver_ver.into()),
        );
        reg.seed(
            Hive::Hklm,
            &class_key,
            "MatchingDeviceId",
            RegValue::String(r"pci\ven_10de&dev_2882".into()),
        );
        reg.seed(
            Hive::Hklm,
            &class_key,
            "InfPath",
            RegValue::String(format!("oem{slot}.inf")),
        );
    }

    #[test]
    fn profile_ignores_replacement_and_ambiguous_adapters() {
        let mut reg = MockRegistry::new();
        seed_nvidia_pc(&mut reg, "0000", "32.0.15.9186", "26200", 4000);
        let slot = format!(r"{CLASS_PREFIX}\{DISPLAY_CLASS_GUID}\0000");
        let ops = gpu::build_gpu_ops(GpuVendor::Nvidia, true, &slot).unwrap();
        apply_with_backup(&mut reg, "GPU", &ops, None).unwrap();
        let mut snap = inspector::collect_snapshot_with_store(&reg, None, None, false);
        let saved = capture_profile_from_snapshot(&snap);
        let original = snap.gpu_adapters[0].clone();
        snap.gpu_adapters.push(original.clone());
        assert!(find_live_gpu(&saved.gpus[0], &snap.gpu_adapters).is_none());
        snap.gpu_adapters.pop();
        snap.gpu_adapters[0].matching_device_id = Some("other".into());
        snap.gpu_adapters[0].target.name = "Replacement".into();
        assert_eq!(
            evaluate_drift(&saved, &snap).unresolved_devices,
            vec![original.target.name]
        );
        assert!(build_resync_plan(&saved, &snap).ops.is_empty());
    }

    #[test]
    fn detects_nvidia_driver_update_and_branch_shift_and_resyncs_to_new_slot() {
        // 1. Initial PC on Win11 25H2 (26200.4000) with NVIDIA 591.86 in slot 0000
        let mut reg = MockRegistry::new();
        seed_nvidia_pc(&mut reg, "0000", "32.0.15.9186", "26200", 4000);
        let old_slot = format!(r"{CLASS_PREFIX}\{DISPLAY_CLASS_GUID}\0000");

        let gpu_ops = gpu::build_gpu_ops(GpuVendor::Nvidia, true, &old_slot).unwrap();
        apply_with_backup(&mut reg, "Initial GPU", &gpu_ops, None).unwrap();
        apply_with_backup(
            &mut reg,
            "Initial Win32Prio",
            &tweaks::win32_priority_separation_ops(0x18),
            None,
        )
        .unwrap();
        apply_with_backup(&mut reg, "Initial FSO", &tweaks::fso_disable_ops(), None).unwrap();

        let snap_before = inspector::collect_snapshot_with_store(&reg, None, None, false);
        let mut profile = capture_profile_from_snapshot(&snap_before);
        assert_eq!(profile.gpus.len(), 1);
        assert_eq!(profile.gpus[0].selected_keys.len(), 69);
        assert_eq!(profile.win32_priority_separation, Some(0x18));
        assert_eq!(profile.categories.get("fso"), Some(&true));
        assert!(!evaluate_drift(&profile, &snap_before).has_drift());

        // 2. Simulate NVIDIA clean driver update 591.86 -> 595.12 shifting slot 0000 -> 0001
        //    AND Windows update 25H2 (26200.4000) -> 26H2 (26300.10251) wiping FSO & Win32Priority!
        let mut reg_after = MockRegistry::new();
        seed_nvidia_pc(&mut reg_after, "0001", "32.0.15.9512", "26300", 10251);
        let snap_after = inspector::collect_snapshot_with_store(&reg_after, None, None, false);

        let drift = evaluate_drift(&profile, &snap_after);
        assert!(drift.has_drift());
        assert!(drift.needs_reapply());
        assert!(drift.os_updated);
        assert_eq!(drift.gpu_alerts.len(), 1);
        assert!(drift.gpu_alerts[0].driver_changed);
        assert!(drift.gpu_alerts[0].branch_shifted);
        assert_eq!(drift.gpu_alerts[0].old_branch, "0000");
        assert_eq!(drift.gpu_alerts[0].new_branch, "0001");
        assert_eq!(drift.gpu_alerts[0].drifted_keys, 69);
        assert!(drift.win32_priority_drifted);
        assert!(drift.drifted_categories.contains(&"fso".to_string()));

        // 3. Build 1-click resync plan: MUST write GPU keys into NEW slot 0001 (NOT dead 0000!)
        let plan = build_resync_plan(&profile, &snap_after);
        let new_slot = format!(r"{CLASS_PREFIX}\{DISPLAY_CLASS_GUID}\0001");
        assert!(plan.ops.iter().any(|op| op.subkey == new_slot));
        assert!(!plan.ops.iter().any(|op| op.subkey == old_slot));

        // 4. Execute resync and confirm drift drops to 0!
        let report = apply_with_backup(&mut reg_after, "Profile Resync", &plan.ops, None).unwrap();
        assert_eq!(report.failed, 0);
        assert!(report.verify_mismatches.is_empty());

        let snap_fixed = inspector::collect_snapshot_with_store(&reg_after, None, None, false);
        refresh_profile_fingerprints(&mut profile, &snap_fixed);
        let drift_after = evaluate_drift(&profile, &snap_fixed);
        assert!(!drift_after.has_drift());
        assert_eq!(drift_after.total_drifted_keys, 0);
    }

    #[test]
    fn profile_json_roundtrip_saves_and_loads_cleanly() {
        let dir = std::env::temp_dir().join(format!("exovance-profile-test-{}", Uuid::new_v4()));
        let mut p = PcProfile {
            schema_version: PROFILE_SCHEMA_VERSION,
            saved_at: "2026-12-16 09:00:00".into(),
            os_display_version: "26H2".into(),
            os_build_full: "26300.10251".into(),
            win32_priority_separation: Some(0x18),
            ..Default::default()
        };
        p.categories.insert("fso".into(), true);
        save_profile(&dir, &p).unwrap();
        let loaded = load_profile(&dir).unwrap();
        assert_eq!(loaded, p);
        delete_profile(&dir).unwrap();
        assert!(load_profile(&dir).is_none());
        let _ = fs::remove_dir_all(&dir);
    }
}
