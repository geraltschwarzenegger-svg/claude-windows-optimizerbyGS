//! Static comparison only. Never invoke either menu or touch the Windows registry.
use crate::{
    gpu::{gpu_entries, GpuVendor},
    network::{self, NetworkMode},
    registry::{Hive, MockRegistry, RegAction, RegEntrySpec, RegValue},
    tweaks::*,
};
use std::collections::BTreeMap;

fn block<'a>(cmd: &'a str, name: &str) -> &'a str {
    cmd.split_once(&format!("\n${name} = @(\n"))
        .unwrap_or_else(|| panic!("missing array {name}"))
        .1
        .split_once("\n)")
        .unwrap()
        .0
}

fn fields(line: &str) -> BTreeMap<&str, &str> {
    line.split_once("@{")
        .unwrap()
        .1
        .split_once('}')
        .unwrap()
        .0
        .split(';')
        .filter_map(|v| v.split_once('='))
        .map(|(k, v)| (k.trim(), v.trim().trim_matches('\'')))
        .collect()
}

fn number(text: &str) -> u32 {
    if let Some(hex) = text.strip_prefix("0x") {
        u32::from_str_radix(hex, 16).unwrap()
    } else {
        text.parse().unwrap()
    }
}

fn compare_windows(cmd: &str) {
    let vars: BTreeMap<_, _> = cmd
        .lines()
        .filter_map(|line| line.split_once(" = '"))
        .filter(|(k, _)| k.starts_with('$') && k.ends_with("Key"))
        .map(|(k, v)| (k, v.trim_end_matches('\'')))
        .collect();
    let mut total = 0;
    for (name, ops) in [
        ("gameBarDisable", game_bar_disable_ops()),
        ("gameBarEnable", game_bar_enable_ops()),
        ("gameModeDisable", game_mode_disable_ops()),
        ("gameModeEnable", game_mode_enable_ops()),
        ("fsoEnable", fso_enable_ops()),
        ("fsoDisable", fso_disable_ops()),
        ("clockInterruptsCore0", clock_interrupts_core0_ops()),
        (
            "win32PrioritySeparation18Hex",
            win32_priority_separation_ops(0x18),
        ),
        ("hagsEnable", hags_enable_ops()),
        ("hagsDisable", hags_disable_ops()),
        ("mouseAccelerationDisable", mouse_acceleration_disable_ops()),
        ("uacDisable", uac_disable_ops()),
        ("uacEnable", uac_enable_ops()),
        ("notificationsDisable", notifications_disable_ops()),
        ("mmcssEnable", mmcss_enable_ops()),
        ("mmcssDisable", mmcss_disable_ops()),
        ("mmcssOptimize", mmcss_optimize_ops()),
        ("mmcssFixAudioStutters", mmcss_fix_audio_stutters_ops()),
    ] {
        let mut expected = Vec::new();
        for row in block(cmd, name).lines().filter(|l| !l.trim().is_empty()) {
            let f = fields(row);
            let key = f["Key"];
            let path = vars.get(key).copied().unwrap_or(key);
            let (root, sub) = path.split_once('\\').unwrap();
            let hive = match root {
                "HKLM" => Hive::Hklm,
                "HKCU" => Hive::Hkcu,
                _ => panic!("{root}"),
            };
            let create = f["CreateKey"] == "$true";
            expected.push(match f.get("Type").copied().unwrap_or("DWord") {
                "String" => RegEntrySpec::sz(hive, sub, f["Name"], f["Value"], create),
                "DWord" => RegEntrySpec::dword(hive, sub, f["Name"], number(f["Value"]), create),
                other => panic!("unsupported {other}"),
            });
        }
        assert_eq!(ops.len(), expected.len(), "{name}");
        total += ops.len();
        for mut op in ops {
            op.subkey.make_ascii_lowercase();
            let index = expected
                .iter()
                .position(|v| {
                    v.subkey.eq_ignore_ascii_case(&op.subkey)
                        && v.hive == op.hive
                        && v.name == op.name
                        && v.action == op.action
                })
                .unwrap_or_else(|| panic!("{name}: {op:?}"));
            expected.swap_remove(index);
        }
    }
    println!("Windows presets: {total} operations");
}

fn compare_devices(cmd: &str) {
    for (name, vendor) in [
        ("nvidiaGpuOptimize", GpuVendor::Nvidia),
        ("amdGpuOptimize", GpuVendor::Amd),
    ] {
        let expected: Vec<_> = block(cmd, name)
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(|row| {
                let f = fields(row);
                let key = match f["Name"] {
                    "KMD_EnableAllSDMAEngines=1" => "KMD_EnableAllSDMAEngines",
                    s => s,
                };
                (key, number(f["Value"]))
            })
            .collect();
        assert_eq!(gpu_entries(vendor), expected, "{name}");
    }
    let defaults: Vec<_> = block(cmd, "serviceDefaults")
        .lines()
        .map(|line| {
            let f = fields(line);
            (f["Service"], number(f["Start"]))
        })
        .collect();
    assert_eq!(LLC_SERVICE_DEFAULTS, defaults);
    let services: Vec<_> = block(cmd, "servicesToDisable")
        .lines()
        .map(|line| line.trim().trim_end_matches(',').trim_matches('\''))
        .collect();
    assert_eq!(
        services,
        defaults.iter().map(|(name, _)| *name).collect::<Vec<_>>()
    );

    let mut store = MockRegistry::new();
    let key = format!(r"{}\0000", network::NET_CLASS_KEY);
    for (k, v) in [
        ("Characteristics", RegValue::Dword(4)),
        ("*IfType", RegValue::Dword(6)),
        ("DriverDesc", RegValue::String("Fixture".into())),
        ("NetCfgInstanceId", RegValue::String("sample".into())),
    ] {
        store.seed(Hive::Hklm, &key, k, v);
    }
    let adapters = network::discover_wired_adapters(&store).unwrap();
    let ops = network::build_network_ops(&adapters, NetworkMode::OriginalLlc);
    let mut count = 0;
    for name in ["AdapterRegistrySettings", "NdisParameterDwordSettings"] {
        for row in block(cmd, name).lines().filter(|l| !l.trim().is_empty()) {
            let f = fields(row);
            let (path, value) = if name == "AdapterRegistrySettings" {
                (key.as_str(), RegValue::String(f["Value"].into()))
            } else {
                (
                    network::NDIS_PARAMS_KEY,
                    RegValue::Dword(number(f["Value"])),
                )
            };
            assert!(
                ops.iter().any(|op| op.hive == Hive::Hklm
                    && op.subkey == path
                    && op.name == f["Name"]
                    && matches!(&op.action,RegAction::Set{value:v,..} if v==&value)),
                "{}",
                f["Name"]
            );
            count += 1;
        }
    }
    assert_eq!(count, ops.len());
}

#[test]
fn windows_arrays_match_both_menus() {
    for source in menus() {
        compare_windows(&source);
    }
}

#[test]
fn gpu_network_and_service_arrays_match_both_menus() {
    for source in menus() {
        compare_devices(&source);
    }
}

fn menus() -> [String; 2] {
    [
        include_str!("../../Low-Latency-Corp-Menu_SPI_24H2_VisualizationFix.cmd"),
        include_str!("../../Low-Latency-Corp-Menu_v2.cmd"),
    ]
    .map(|s| s.replace("\r\n", "\n"))
}
