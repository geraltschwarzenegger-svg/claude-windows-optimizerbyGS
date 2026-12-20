//! Per-PC desired profile persistence & Driver / Windows 25H2/26H2+ Update Watchdog.
//! Detects when NVIDIA/AMD GPU drivers, Realtek/Intel NIC drivers, or Windows updates
//! reset registry tweaks or shift Control\Class\NNNN indices, and builds a 1-click
//! resync plan targeting the NEW live PnP class subkeys.

use crate::{
    gpu::{self, GpuAdapterDetails},
    inspector::{FullPcSnapshot, NetworkAdapterAudit},
    network::{self, NetworkMode},
    registry::{RegDiffStatus, RegEntryAudit, RegEntrySpec},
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

// v1 inferred NIC modes at an 80% match and did not store device instance IDs.
// Keep reading those files, but never guess a device when restoring an old profile.
pub const PROFILE_SCHEMA_VERSION: u32 = 2;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GpuProfileTarget {
    #[serde(default)]
    pub instance_id: Option<String>,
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
    #[serde(default)]
    pub net_cfg_instance_id: Option<String>,
    pub driver_desc: String,
    pub component_id: String,
    pub service: String,
    pub driver_version: Option<String>,
    pub driver_date: Option<String>,
    pub inf_path: Option<String>,
    pub class_subkey: String,
    pub mode: String, // "OriginalLlc" | "PowersavingOff"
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

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProfileResyncPlan {
    pub ops: Vec<RegEntrySpec>,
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
    if !(1..=PROFILE_SCHEMA_VERSION).contains(&parsed.schema_version) {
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
        "OriginalLlc" => Some(NetworkMode::OriginalLlc),
        "PowersavingOff" => Some(NetworkMode::PowersavingOff),
        _ => None,
    }
}

fn find_live_gpu<'a>(
    saved: &GpuProfileTarget,
    live: &'a [GpuAdapterDetails],
) -> Option<&'a GpuAdapterDetails> {
    let instance = saved
        .instance_id
        .as_deref()
        .filter(|v| !v.trim().is_empty())?;
    let mut candidates = live.iter().filter(|g| {
        g.target.instance_id.eq_ignore_ascii_case(instance)
            && g.target.vendor.label().eq_ignore_ascii_case(&saved.vendor)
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
    let instance = saved
        .net_cfg_instance_id
        .as_deref()
        .filter(|v| !v.trim().is_empty())?;
    let mut candidates = live.iter().filter(|n| {
        !n.adapter.is_usb_or_rndis
            && n.adapter.net_cfg_instance_id.eq_ignore_ascii_case(instance)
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
                instance_id: Some(g.target.instance_id.clone()),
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
        let mode = if n.original_llc_summary.total > 0
            && n.original_llc_summary.applied == n.original_llc_summary.total
        {
            Some("OriginalLlc")
        } else if n.powersaving_summary.total > 0
            && n.powersaving_summary.applied == n.powersaving_summary.total
        {
            Some("PowersavingOff")
        } else {
            None
        };
        if let Some(m) = mode {
            profile.nics.push(NicProfileTarget {
                net_cfg_instance_id: Some(n.adapter.net_cfg_instance_id.clone()),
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

    if !snap.mmcss_audio_rows.is_empty()
        && snap
            .mmcss_audio_rows
            .iter()
            .all(|row| row.status == RegDiffStatus::Applied)
    {
        profile.categories.insert("mmcss_audio".into(), true);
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
            saved.service = live.adapter.service.clone();
            saved.driver_version = live.adapter.driver_version.clone();
            saved.driver_date = live.adapter.driver_date.clone();
            saved.inf_path = live.adapter.inf_path.clone();
            saved.class_subkey = live.adapter.class_subkey.clone();
        }
    }
}

/// Use the same live rows for the indicator and the actual writes. Profiles contain
/// registry targets and a scheme GUID, but no snapshot of global netsh settings.
pub fn evaluate_drift(profile: &PcProfile, snap: &FullPcSnapshot) -> ProfileDriftReport {
    reconcile(profile, snap).0
}

pub fn build_resync_plan(profile: &PcProfile, snap: &FullPcSnapshot) -> ProfileResyncPlan {
    reconcile(profile, snap).1
}

// Every preset is generated from code, never from arbitrary registry paths in JSON.
// A failed read is not a request to create or overwrite a value.
fn pending_ops(ops: Vec<RegEntrySpec>, rows: &[RegEntryAudit]) -> Option<Vec<RegEntrySpec>> {
    if rows.len() != ops.len() || rows.is_empty() {
        return None;
    }
    let mut pending = Vec::new();
    for (op, row) in ops.into_iter().zip(rows) {
        if row.hive != op.hive || row.subkey != op.subkey || row.name != op.name {
            return None;
        }
        match row.status {
            RegDiffStatus::Applied => (),
            RegDiffStatus::AccessDenied => return None,
            RegDiffStatus::NotApplied | RegDiffStatus::Drift => pending.push(op),
        }
    }
    Some(pending)
}

fn reconcile(
    profile: &PcProfile,
    snap: &FullPcSnapshot,
) -> (ProfileDriftReport, ProfileResyncPlan) {
    let mut plan = ProfileResyncPlan::default();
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
        let wanted: HashSet<_> = saved.selected_keys.iter().cloned().collect();
        let rows: Vec<_> = live
            .key_audits
            .iter()
            .filter(|k| wanted.contains(&k.name))
            .collect();
        if rows.len() != wanted.len()
            || rows.iter().any(|r| r.status == RegDiffStatus::AccessDenied)
        {
            report.unresolved_devices.push(saved.name.clone());
            continue;
        }
        let missing: HashSet<_> = rows
            .iter()
            .filter(|r| r.status != RegDiffStatus::Applied)
            .map(|r| r.name.clone())
            .collect();
        let drifted = missing.len();
        if drifted > 0 {
            let Ok(ops) = gpu::build_gpu_ops_selected(
                live.target.vendor,
                true,
                &live.target.class_subkey,
                &missing,
            ) else {
                report.unresolved_devices.push(saved.name.clone());
                continue;
            };
            plan.summary_items.push(format!(
                "GPU {} [{}]: {} кл.",
                live.target.name,
                short_branch(&live.target.class_subkey),
                ops.len()
            ));
            plan.ops.extend(ops);
        }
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
            report.unresolved_devices.push(saved.driver_desc.clone());
            continue;
        };
        let (rows, mode_label) = match mode {
            NetworkMode::OriginalLlc => (&live.original_llc_rows, "Original LLC v2"),
            NetworkMode::PowersavingOff => (&live.powersaving_rows, "Powersaving Off"),
            NetworkMode::ModerationOff | NetworkMode::ModerationOn | NetworkMode::Revert => {
                continue
            }
        };
        let total = rows.len();
        let ops = network::build_network_ops(std::slice::from_ref(&live.adapter), mode);
        let Some(pending) = pending_ops(ops, rows) else {
            report.unresolved_devices.push(saved.driver_desc.clone());
            continue;
        };
        let drifted = pending.len();
        if drifted > 0 {
            plan.summary_items.push(format!(
                "NIC {} [{}]: {} кл.",
                live.adapter.driver_desc,
                short_branch(&live.adapter.class_subkey),
                drifted
            ));
            plan.ops.extend(pending);
        }
        let old_ver = saved.driver_version.clone().unwrap_or_else(|| "—".into());
        let new_ver = live
            .adapter
            .driver_version
            .clone()
            .unwrap_or_else(|| "—".into());
        let old_branch = short_branch(&saved.class_subkey);
        let new_branch = short_branch(&live.adapter.class_subkey);
        let driver_changed = (saved.driver_version != live.adapter.driver_version
            && live.adapter.driver_version.is_some())
            || (saved.inf_path != live.adapter.inf_path && live.adapter.inf_path.is_some())
            || (!live.adapter.service.is_empty()
                && !saved.service.eq_ignore_ascii_case(&live.adapter.service));
        let branch_shifted = !saved
            .class_subkey
            .eq_ignore_ascii_case(&live.adapter.class_subkey);

        if driver_changed || branch_shifted || drifted > 0 {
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
            plan.ops
                .extend(tweaks::win32_priority_separation_ops(wanted_prio));
            plan.summary_items
                .push(format!("Win32PrioritySeparation = 0x{wanted_prio:02X}"));
        }
    }

    // 4. Never report success after a failed active-scheme read.
    if let Some(raw) = &profile.power_scheme_guid {
        match (Uuid::parse_str(raw), snap.power.active_guid) {
            (Ok(wanted), Some(active)) if active == wanted => (),
            (Ok(wanted), Some(_)) if snap.power.schemes.iter().any(|s| s.id == wanted) => {
                report.power_scheme_drifted = true;
                plan.restore_power_scheme = Some(wanted);
                plan.summary_items.push(format!(
                    "Питание: {}",
                    profile.power_scheme_name.as_deref().unwrap_or(raw)
                ));
            }
            _ => report.unresolved_devices.push(format!("Power · {raw}")),
        }
    }

    // 5. System categories. The two MMCSS presets have conflicting targets.
    let conflicting_audio = profile.categories.get("mmcss") == Some(&true)
        && profile.categories.get("mmcss_audio") == Some(&true);
    for (id, &enabled) in &profile.categories {
        if !enabled {
            continue;
        }
        let (title, rows) = if id == "mmcss_audio" {
            ("Fix Audio Stutters", &snap.mmcss_audio_rows)
        } else if let Some(cat) = snap.category(id) {
            (cat.title_ru, &cat.rows)
        } else {
            report.unresolved_devices.push(id.clone());
            continue;
        };
        if (conflicting_audio && matches!(id.as_str(), "mmcss" | "mmcss_audio"))
            || (id == "services_safe"
                && rows
                    .iter()
                    .any(|r| !matches!(r.current, Some(crate::registry::RegValue::Dword(_)))))
        {
            report.unresolved_devices.push(id.clone());
            continue;
        }
        let Some(pending) = ops_for_category(id).and_then(|ops| pending_ops(ops, rows)) else {
            report.unresolved_devices.push(id.clone());
            continue;
        };
        if !pending.is_empty() {
            report.drifted_categories.push(id.clone());
            plan.summary_items
                .push(format!("{}: {} кл.", title, pending.len()));
            plan.ops.extend(pending);
        }
    }
    // Shared NDIS values are audited per NIC, but written and backed up once.
    let mut seen = HashSet::new();
    plan.ops.retain(|op| {
        seen.insert((
            op.hive,
            op.subkey.to_ascii_lowercase(),
            op.name.to_ascii_lowercase(),
        ))
    });
    report.total_drifted_keys = plan.ops.len();
    (report, plan)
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
        "mmcss_audio" => Some(tweaks::mmcss_fix_audio_stutters_ops()),
        "uac" => Some(tweaks::uac_disable_ops()),
        "services_safe" => Some(tweaks::services_safe_disable_ops()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        gpu::{GpuVendor, CLASS_PREFIX, DISPLAY_CLASS_GUID, ENUM_PREFIX},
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

    fn wired_pc(count: u8) -> MockRegistry {
        let mut reg = MockRegistry::new();
        for i in 1..=count {
            let key = format!(r"{}\{i:04}", network::NET_CLASS_KEY);
            for (name, value) in [
                ("Characteristics", RegValue::Dword(4)),
                ("*IfType", RegValue::Dword(6)),
                ("DriverDesc", RegValue::String("Ethernet".into())),
                ("NetCfgInstanceId", RegValue::String(format!("nic-{i}"))),
            ] {
                reg.seed(Hive::Hklm, &key, name, value);
            }
        }
        reg
    }

    fn snapshot(reg: &MockRegistry) -> FullPcSnapshot {
        inspector::collect_snapshot_with_store(reg, None, None, false)
    }

    #[test]
    fn exact_llc_mode_is_preserved_when_power_saving_is_off() {
        let mut reg = wired_pc(1);
        let adapters = network::discover_wired_adapters(&reg).unwrap();
        for mode in [NetworkMode::OriginalLlc, NetworkMode::PowersavingOff] {
            let ops = network::build_network_ops(&adapters, mode);
            apply_with_backup(&mut reg, "NIC", &ops, None).unwrap();
        }
        let snap = snapshot(&reg);
        let profile = capture_profile_from_snapshot(&snap);
        assert_eq!(profile.nics[0].mode, "OriginalLlc");
        assert!(!evaluate_drift(&profile, &snap).has_drift());
        assert!(build_resync_plan(&profile, &snap).ops.is_empty());
    }

    #[test]
    fn same_model_nics_are_bound_by_instance_and_global_ndis_is_written_once() {
        let mut reg = wired_pc(2);
        let adapters = network::discover_wired_adapters(&reg).unwrap();
        let ops = network::build_network_ops(&adapters, NetworkMode::OriginalLlc);
        apply_with_backup(&mut reg, "NIC", &ops, None).unwrap();
        let profile = capture_profile_from_snapshot(&snapshot(&reg));
        assert_eq!(profile.nics.len(), 2);
        reg.seed(
            Hive::Hklm,
            &ops[0].subkey,
            &ops[0].name,
            RegValue::Dword(42),
        );
        reg.seed(
            Hive::Hklm,
            &adapters[1].class_subkey,
            "*RscIPv4",
            RegValue::String("0".into()),
        );
        let mut snap = snapshot(&reg);
        let (report, plan) = reconcile(&profile, &snap);
        assert_eq!(report.total_drifted_keys, 2);
        assert_eq!(plan.ops.len(), 2);
        assert_eq!(plan.ops[0], ops[0]);
        assert_eq!(plan.ops[1].subkey, adapters[1].class_subkey);
        snap.network_adapters[1].adapter.net_cfg_instance_id = "replacement".into();
        let (report, plan) = reconcile(&profile, &snap);
        assert_eq!(report.unresolved_devices.len(), 1);
        assert_eq!(plan.ops, vec![ops[0].clone()]);
    }

    #[test]
    fn retired_esports_profile_cannot_change_network_settings() {
        let mut reg = wired_pc(1);
        let adapters = network::discover_wired_adapters(&reg).unwrap();
        let ops = network::build_network_ops(&adapters, NetworkMode::OriginalLlc);
        apply_with_backup(&mut reg, "NIC", &ops, None).unwrap();
        let mut profile = capture_profile_from_snapshot(&snapshot(&reg));
        profile.nics[0].mode = "EsportsLowJitter".to_string();
        let (report, plan) = reconcile(&profile, &snapshot(&wired_pc(1)));
        assert_eq!(report.unresolved_devices.len(), 1);
        assert!(plan.ops.is_empty());
    }

    #[test]
    fn v1_profiles_keep_system_targets_but_never_guess_device_ids() {
        let mut reg = wired_pc(1);
        seed_nvidia_pc(&mut reg, "0000", "32.0.15.9186", "26200", 4000);
        let adapters = network::discover_wired_adapters(&reg).unwrap();
        let ops = network::build_network_ops(&adapters, NetworkMode::OriginalLlc);
        apply_with_backup(&mut reg, "NIC", &ops, None).unwrap();
        let class = format!(r"{CLASS_PREFIX}\{DISPLAY_CLASS_GUID}\0000");
        let gpu = gpu::build_gpu_ops(GpuVendor::Nvidia, true, &class).unwrap();
        apply_with_backup(&mut reg, "GPU", &gpu, None).unwrap();
        let mut json =
            serde_json::to_value(capture_profile_from_snapshot(&snapshot(&reg))).unwrap();
        json["schema_version"] = 1.into();
        json["nics"][0]
            .as_object_mut()
            .unwrap()
            .remove("net_cfg_instance_id");
        json["gpus"][0]
            .as_object_mut()
            .unwrap()
            .remove("instance_id");
        json["categories"]["kernel"] = true.into();
        let profile: PcProfile = serde_json::from_value(json).unwrap();
        let mut clean = wired_pc(1);
        seed_nvidia_pc(&mut clean, "0000", "32.0.15.9186", "26200", 4000);
        let (report, plan) = reconcile(&profile, &snapshot(&clean));
        assert_eq!(report.unresolved_devices.len(), 2);
        assert_eq!(plan.ops, tweaks::clock_interrupts_core0_ops());
    }

    #[test]
    fn audio_profile_restores_only_changed_values_and_refuses_unreadable_targets() {
        let mut reg = MockRegistry::new();
        let ops = tweaks::mmcss_fix_audio_stutters_ops();
        apply_with_backup(&mut reg, "Audio", &ops, None).unwrap();
        let mut snap = snapshot(&reg);
        let profile = capture_profile_from_snapshot(&snap);
        assert_eq!(profile.categories.get("mmcss_audio"), Some(&true));
        assert!(!profile.categories.contains_key("mmcss"));
        snap.mmcss_audio_rows[0].status = RegDiffStatus::Drift;
        assert_eq!(build_resync_plan(&profile, &snap).ops, vec![ops[0].clone()]);
        snap.mmcss_audio_rows[0].status = RegDiffStatus::AccessDenied;
        let (report, plan) = reconcile(&profile, &snap);
        assert!(plan.ops.is_empty() && report.has_drift() && !report.needs_reapply());
    }

    #[test]
    fn unavailable_power_scheme_never_reports_success_or_attempts_activation() {
        let mut snap = snapshot(&MockRegistry::new());
        let target = Uuid::new_v4();
        let profile = PcProfile {
            power_scheme_guid: Some(target.to_string()),
            ..Default::default()
        };
        for active in [None, Some(Uuid::new_v4())] {
            snap.power.active_guid = active;
            let (report, plan) = reconcile(&profile, &snap);
            assert!(report.has_drift() && !report.needs_reapply());
            assert!(plan.restore_power_scheme.is_none());
        }
        snap.power
            .schemes
            .push(crate::power_manager::SchemeSummary {
                id: target,
                name: "Saved".into(),
                active: false,
            });
        assert_eq!(
            build_resync_plan(&profile, &snap).restore_power_scheme,
            Some(target)
        );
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
