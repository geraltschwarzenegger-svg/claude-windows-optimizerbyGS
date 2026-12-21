//! Native, read-only diagnostic report. This module never applies system tweaks.
use crate::{
    bundle::Bundle,
    gpu, host, inspector, network,
    power::{self, PowerCommand},
    profile,
    registry::{self, Hive, RegStore, RegValue, WindowsRegistry},
    startup,
};
use anyhow::{bail, Context, Result};
use serde_json::{json, Value};
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::Path,
};

fn read_dword_opt(store: &impl RegStore, subkey: &str, name: &str) -> Option<u32> {
    match store.read_value(Hive::Hklm, subkey, name) {
        Ok(Some(RegValue::Dword(v))) => Some(v),
        _ => None,
    }
}

fn collect_kernel_tweaks(store: &impl RegStore) -> Value {
    json!({
        "Win32PrioritySeparation": read_dword_opt(
            store,
            r"SYSTEM\CurrentControlSet\Control\PriorityControl",
            "Win32PrioritySeparation",
        ),
        "HwSchMode": read_dword_opt(
            store,
            r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers",
            "HwSchMode",
        ),
        "EnableLUA": read_dword_opt(
            store,
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System",
            "EnableLUA",
        ),
        "AllowGameDVR": read_dword_opt(
            store,
            r"SOFTWARE\Policies\Microsoft\Windows\GameDVR",
            "AllowGameDVR",
        ),
        "SerializeTimerExpiration": read_dword_opt(
            store,
            r"SYSTEM\CurrentControlSet\Control\Session Manager\kernel",
            "SerializeTimerExpiration",
        ),
        "GlobalTimerResolutionRequests": read_dword_opt(
            store,
            r"SYSTEM\CurrentControlSet\Control\Session Manager\kernel",
            "GlobalTimerResolutionRequests",
        ),
        "DisablePageCombining": read_dword_opt(
            store,
            r"SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management",
            "DisablePageCombining",
        ),
        "VbsEnabled": read_dword_opt(
            store,
            r"SYSTEM\CurrentControlSet\Control\DeviceGuard",
            "EnableVirtualizationBasedSecurity",
        ),
        "HvciEnabled": read_dword_opt(
            store,
            r"SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity",
            "Enabled",
        ),
    })
}

fn collect_gpu_targets(store: &impl RegStore) -> Vec<Value> {
    gpu::discover_gpu_targets(store, None, None)
        .unwrap_or_default()
        .into_iter()
        .map(|target| {
            let info = gpu::inspect_gpu_adapter(store, &target);
            json!({
                "driver_version":info.driver_version,
                "driver_date":info.driver_date,
                "provider":info.provider_name,
                "inf_path":info.inf_path,
                "sys_file":info.sys_file,
                "vram_bytes":info.vram_bytes,
                "registry_matches":info.summary.applied,
                "registry_total":info.summary.total,
                "registry_unreadable":info.summary.access_denied,
                "vendor": target.vendor.label(),
                "name": target.name,
                "instance_id": target.instance_id,
                "driver": target.driver,
                "class_subkey": target.class_subkey,
            })
        })
        .collect()
}

/// Collects diagnostic data without spawning PowerShell or requesting elevation.
/// The power command abstraction is used for read-only operations.
pub fn collect(bundle: &Bundle, runner: &mut impl PowerCommand) -> Value {
    let store = WindowsRegistry::new();
    let mut report = collect_with_store(bundle, runner, &store);
    let snap = inspector::collect_live_snapshot(None);
    add_audit(&mut report, &snap);
    if let Ok(root) = host::data_root() {
        let run = startup::scan(&root);
        report["startup_run"] = startup_counts(&run);
        report["profile"] = if let Some(saved) = profile::load_profile(&root) {
            let drift = profile::evaluate_drift(&saved, &snap);
            json!({"status":"loaded","schema":saved.schema_version,
                "changed_keys":drift.total_drifted_keys,"unresolved_devices":drift.unresolved_devices.len(),
                "power_scheme_changed":drift.power_scheme_drifted,"os_updated":drift.os_updated})
        } else if profile::profile_path(&root).try_exists().unwrap_or(true) {
            json!({"status":"unreadable_or_unsupported"})
        } else {
            json!({"status":"not_saved"})
        };
    }
    report
}

// Don't export Run entry names, commands, fingerprints or error strings.
fn startup_counts(run: &startup::StartupReport) -> Value {
    let compared = run.baseline_exists && run.errors.is_empty();
    json!({"entries":run.total,"errors":run.errors.len(),"baseline":run.baseline_exists,
        "added":compared.then_some(run.added.len()),"changed":compared.then_some(run.changed.len()),
        "removed":compared.then_some(run.removed.len())})
}

fn module_audit(id: &str, rows: &[registry::RegEntryAudit]) -> Value {
    let s = registry::summarize_audit(rows);
    let differences = rows
        .iter()
        .filter(|r| r.status != registry::RegDiffStatus::Applied)
        .map(|r| {
            // Values can contain unexpected text. Only report numeric current settings.
            let current = match r.current.as_ref() {
                Some(RegValue::Dword(v)) => Some(u64::from(*v)),
                Some(RegValue::Qword(v)) => Some(*v),
                Some(RegValue::String(v)) => v.parse::<u64>().ok(),
                _ => None,
            };
            json!({"name":r.name,"key":r.subkey,"hive":r.hive,"status":r.status,
               "current_numeric":current,"target":r.target.as_ref().map(RegValue::display_short)})
        })
        .collect::<Vec<_>>();
    json!({"module":id,"total":s.total,"applied":s.applied,"unreadable":s.access_denied,
        "differences":differences})
}

fn add_audit(report: &mut Value, snap: &inspector::FullPcSnapshot) {
    report["os"] = json!({
        "product_name": snap.os.product_name,
        "display_version": snap.os.display_version,
        "build": snap.os.full_build_string(),
    });
    report["equipment"] = json!(snap.equipment);
    report["health"] = json!(snap.health);
    report["audio"] = json!(snap.audio);
    report["displays"] = json!(snap
        .displays
        .iter()
        .map(|d| json!({
            "device": d.device_name,
            "description": d.description,
            "width": d.current_width,
            "height": d.current_height,
            "current_hz": d.current_hz,
            "best_hz": d.best_hz,
        }))
        .collect::<Vec<_>>());
    report["wu_drivers_excluded"] = json!(snap.wu_drivers_excluded);
    report["bluetooth_enabled"] = json!(snap.bluetooth_enabled);
    let mmcss_cat = snap.category("mmcss");
    let audio_sum = registry::summarize_audit(&snap.mmcss_audio_rows);
    let mmcss_stage = crate::tweaks::detect_mmcss_stage(
        snap.mmcss_start,
        mmcss_cat.map_or(0, |c| c.summary.applied),
        mmcss_cat.map_or(0, |c| c.summary.total),
        audio_sum.applied,
        audio_sum.total,
    );
    report["mmcss"] = json!({
        "start": snap.mmcss_start,
        "stage": mmcss_stage.label(false),
    });
    report["nvidia_base_profile"] = json!(snap.nvidia);
    report["mpo_workaround"] = module_audit("mpo", &snap.mpo);
    report["ethernet_moderation"] = json!(snap
        .network_adapters
        .iter()
        .filter(|n| !n.adapter.is_usb_or_rndis)
        .map(|n| json!({"adapter":n.adapter.driver_desc,"enabled":n.moderation}))
        .collect::<Vec<_>>());
    let s = snap.registry_overview();
    let mut modules = snap
        .categories
        .iter()
        .filter(|c| !matches!(c.id, "services_full" | "uac" | "notifications"))
        .map(|c| module_audit(c.id, &c.rows))
        .collect::<Vec<_>>();
    modules.extend(
        snap.gpu_adapters
            .iter()
            .map(|g| module_audit("gpu", &g.key_audits)),
    );
    modules.extend(
        snap.network_adapters
            .iter()
            .filter(|n| !n.adapter.is_usb_or_rndis)
            .map(|n| module_audit("ethernet_llc", &n.original_llc_rows)),
    );
    report["registry_audit"] = json!({"unique_total":s.total,"applied":s.applied,"missing":s.not_applied,
        "different":s.drift,"unreadable":s.access_denied,"modules":modules});
    let power = &snap.power;
    let items = power
        .audit_items
        .iter()
        .map(|i| {
            let readable = i.ac.is_some() && (!i.check_dc || i.dc.is_some());
            json!({"name":i.expectation,"setting":i.setting.to_string(),"ac":i.ac,"dc":i.dc,
            "check_dc":i.check_dc,"expected":i.expected,"matches":readable.then_some(i.ok)})
        })
        .collect::<Vec<_>>();
    report["power"]["audit"] = json!({"scheme_guid":power.active_guid.map(|id|id.to_string()),
        "error":power.error,"passed":power.audit_passed,"total":power.audit_total,"items":items});
}

/// Collects diagnostic data using an explicit read-only registry store.
pub fn collect_with_store(
    bundle: &Bundle,
    runner: &mut impl PowerCommand,
    store: &impl RegStore,
) -> Value {
    let resources = [
        ("LLC Balanced", &["POWER-PLAN/LLC_Balanced.pow"][..]),
        ("LLC Ultimate", &["POWER-PLAN/LLC_Ultimate.pow"][..]),
        (
            "NVIDIA V5",
            &["Resources/NVIDIA-PROFILE-INSPECTOR/LLC-OPTIMIZED-V5.nip"][..],
        ),
        (
            "Exovance power plan",
            &[
                "Resources/POWER-PLAN/EXOVANCE.pow",
                "POWER-PLAN/EXOVANCE.pow",
            ][..],
        ),
        (
            power::ARSENZA.name,
            &["Resources/POWER-PLAN/arsenza.pow", "POWER-PLAN/arsenza.pow"][..],
        ),
    ]
    .into_iter()
    .map(|(name, paths)| {
        json!({
            "name": name,
            "present": paths.iter().any(|relative| bundle.contains(relative)),
        })
    })
    .collect::<Vec<_>>();

    let ethernet = match network::discover_wired_adapters(store) {
        Ok(adapters) => json!({"adapters":adapters.iter().map(|a|json!({
            "name":a.driver_desc,
            "service":a.service,
            "driver_version":a.driver_version,
            "driver_date":a.driver_date,
            "provider":a.provider_name,
            "inf_path":a.inf_path,
            "sys_file":a.sys_file,
            "stack_hint":(a.driver_stack!=network::DriverStack::Unknown).then(||a.driver_stack.label()),
            "usb_or_rndis":a.is_usb_or_rndis,
        })).collect::<Vec<_>>()}),
        Err(error) => json!({"adapters":[],"error":error.to_string()}),
    };
    let mut errors = Vec::new();
    let schemes = match power::list(runner) {
        Ok(rows) => rows
            .into_iter()
            .map(|row| {
                json!({
                    "guid": row.id.to_string(),
                    "name": row.name,
                    "marked_active": row.active,
                })
            })
            .collect::<Vec<_>>(),
        Err(error) => {
            errors.push(format!("powercfg /list: {error:#}"));
            Vec::new()
        }
    };
    let active_guid = match power::active(runner) {
        Ok(id) => Some(id.to_string()),
        Err(error) => {
            errors.push(format!("Active power scheme: {error:#}"));
            None
        }
    };

    json!({
        "schema_version": 1,
        "application": "Exovance Studio",
        "version": env!("CARGO_PKG_VERSION"),
        "collected_at": chrono::Utc::now().to_rfc3339(),
        "windows_x64": host::windows_x64(),
        "elevated": host::is_admin(),
        "resource_root": bundle.external(),
        "resource_source": if bundle.external().is_some() { "external" } else { "embedded" },
        "resources": resources,
        "power_manager": "built-in",
        "ethernet": ethernet,
        "power": {
            "active_guid": active_guid,
            "schemes": schemes,
            "errors": errors,
        },
        "kernel_tweaks": collect_kernel_tweaks(store),
        "gpu_targets": collect_gpu_targets(store),
        "note": "Read-only diagnostics. No settings were applied. This is not an FPS, DPC or input-latency benchmark.",
    })
}

/// Never overwrites an existing report. Requires an explicit absolute .json path.
pub fn save_new(path: &Path, content: &str) -> Result<()> {
    if !path.is_absolute()
        || path
            .extension()
            .and_then(|ext| ext.to_str())
            .is_none_or(|ext| !ext.eq_ignore_ascii_case("json"))
    {
        bail!("Укажи абсолютный путь нового .json файла");
    }

    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .with_context(|| format!("Не удалось создать отчёт: {}", path.display()))?;
    if let Err(error) = writeln!(file, "{content}") {
        drop(file);
        let _ = fs::remove_file(path);
        return Err(error).context("Не удалось записать диагностический отчёт");
    }
    file.sync_all()
        .context("Не удалось сохранить диагностический отчёт")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::MockRegistry;
    use anyhow::bail;

    const GUID: &str = "8b24b027-1dee-4c65-8f35-5d5d91e51d87";

    struct FakePower {
        calls: Vec<String>,
        fail: bool,
    }

    impl PowerCommand for FakePower {
        fn command(&mut self, args: &[String]) -> Result<String> {
            self.calls.push(args.join(" "));
            if self.fail {
                bail!("simulated read error");
            }
            match args.first().map(String::as_str) {
                Some("/list") | Some("/getactivescheme") => {
                    Ok(format!("Power Scheme GUID: {GUID} (Exovance v2) *"))
                }
                _ => bail!("Unexpected or modifying command"),
            }
        }
    }

    #[test]
    fn reads_only_the_two_allowed_power_commands() {
        let mut runner = FakePower {
            calls: Vec::new(),
            fail: false,
        };
        let report = collect(&Bundle::default(), &mut runner);
        assert_eq!(runner.calls, ["/list", "/getactivescheme"]);
        assert_eq!(report["power"]["active_guid"], GUID);
        assert_eq!(report["power"]["schemes"][0]["name"], "Exovance v2");
        assert!(report["resources"]
            .as_array()
            .unwrap()
            .iter()
            .any(|resource| resource["name"] == "Exovance v2.3 (Arsenza)"
                && resource["present"] == true));
        assert_eq!(report["schema_version"], 1);
        assert_eq!(report["power_manager"], "built-in");
        assert!(report["resources"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r["present"] == true));
        assert!(report["power"]["errors"].as_array().unwrap().is_empty());
    }

    #[test]
    fn read_errors_are_reported_and_never_trigger_writes() {
        let mut runner = FakePower {
            calls: Vec::new(),
            fail: true,
        };
        let report = collect(&Bundle::default(), &mut runner);
        assert_eq!(runner.calls, ["/list", "/getactivescheme"]);
        assert!(report["power"]["active_guid"].is_null());
        assert_eq!(report["power"]["errors"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn collects_kernel_tweaks_and_gpu_targets_from_store() {
        let mut store = MockRegistry::default();
        store.seed(
            Hive::Hklm,
            r"SYSTEM\CurrentControlSet\Control\PriorityControl",
            "Win32PrioritySeparation",
            RegValue::Dword(0x18),
        );
        store.seed(
            Hive::Hklm,
            r"SYSTEM\CurrentControlSet\Control\DeviceGuard",
            "EnableVirtualizationBasedSecurity",
            RegValue::Dword(0),
        );
        let pnp = r"PCI\VEN_10DE&DEV_2684&SUBSYS_000010DE&REV_A1\4&1234&0&0008";
        store.seed(
            Hive::Hklm,
            r"SYSTEM\CurrentControlSet\Services\nvlddmkm\Enum",
            "0",
            RegValue::String(pnp.into()),
        );
        store.seed(
            Hive::Hklm,
            &format!(r"SYSTEM\CurrentControlSet\Enum\{pnp}"),
            "ClassGUID",
            RegValue::String(gpu::DISPLAY_CLASS_GUID.into()),
        );
        store.seed(
            Hive::Hklm,
            &format!(r"SYSTEM\CurrentControlSet\Enum\{pnp}"),
            "Driver",
            RegValue::String(format!(r"{}\0000", gpu::DISPLAY_CLASS_GUID)),
        );
        store.seed(
            Hive::Hklm,
            &format!(r"SYSTEM\CurrentControlSet\Enum\{pnp}"),
            "FriendlyName",
            RegValue::String("NVIDIA GeForce RTX 4090".into()),
        );
        store.seed_key(
            Hive::Hklm,
            &format!(
                r"SYSTEM\CurrentControlSet\Control\Class\{}\0000",
                gpu::DISPLAY_CLASS_GUID
            ),
        );

        store.seed(
            Hive::Hklm,
            &format!(r"{}\{}\0000", gpu::CLASS_PREFIX, gpu::DISPLAY_CLASS_GUID),
            "DriverVersion",
            RegValue::String("32.0.15.9186".into()),
        );
        let nic = format!(r"{}\0001", network::NET_CLASS_KEY);
        for (name, value) in [
            ("DriverDesc", RegValue::String("Realtek".into())),
            ("NetCfgInstanceId", RegValue::String("example".into())),
            ("Characteristics", RegValue::Dword(4)),
            ("*IfType", RegValue::Dword(6)),
            ("DriverVersion", RegValue::String("1.2.3.4".into())),
        ] {
            store.seed(Hive::Hklm, &nic, name, value);
        }
        let mut runner = FakePower {
            calls: Vec::new(),
            fail: false,
        };
        let report = collect_with_store(&Bundle::default(), &mut runner, &store);
        assert_eq!(report["kernel_tweaks"]["Win32PrioritySeparation"], 0x18);
        assert_eq!(report["kernel_tweaks"]["VbsEnabled"], 0);
        assert!(report["kernel_tweaks"]["EnableLUA"].is_null());
        assert_eq!(report["gpu_targets"][0]["name"], "NVIDIA GeForce RTX 4090");
        assert_eq!(
            report["gpu_targets"][0]["driver_version"],
            "591.86 (32.0.15.9186)"
        );
        assert_eq!(
            report["ethernet"]["adapters"][0]["driver_version"],
            "1.2.3.4"
        );
        assert!(report["ethernet"]["adapters"][0]["stack_hint"].is_null());
    }

    #[test]
    fn audit_counts_agree_with_overview_and_missing_data_is_not_success() {
        let snap = inspector::collect_snapshot_with_store(
            &crate::registry::MockRegistry::new(),
            None,
            None,
            false,
        );
        let mut report = json!({});
        add_audit(&mut report, &snap);
        let s = snap.registry_overview();
        assert!(s.total > 0);
        let a = &report["registry_audit"];
        assert_eq!(a["unique_total"], s.total);
        assert_eq!(a["applied"], s.applied);
        assert_eq!(
            s.total,
            s.applied + s.not_applied + s.drift + s.access_denied
        );
        assert_eq!(report["power"]["audit"]["scheme_guid"], Value::Null);
        assert!(report["audio"].is_object());
        assert!(report["displays"].is_array());
        assert!(report["mmcss"].is_object());
        assert!(report["os"].is_object());
        let mod_ids: Vec<&str> = a["modules"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|m| m["module"].as_str())
            .collect();
        assert!(!mod_ids.contains(&"uac"));
        assert!(!mod_ids.contains(&"notifications"));
        let mut startup = startup::StartupReport::default();
        startup.entries.push("private command".into());
        let data = startup_counts(&startup);
        assert!(!data.to_string().contains("private"));
        assert_eq!(data["removed"], Value::Null);
    }

    #[test]
    fn output_is_new_only_and_requires_json_extension() {
        let root =
            std::env::temp_dir().join(format!("exovance-diagnostics-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&root).unwrap();
        let path = root.join("report.json");
        save_new(&path, "{}").unwrap();
        assert!(save_new(&path, "changed").is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "{}\n");
        assert!(save_new(&root.join("report.txt"), "{}").is_err());
        fs::remove_dir_all(root).unwrap();
    }
}
