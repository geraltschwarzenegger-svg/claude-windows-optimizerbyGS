//! Synthetic hardware for the explicit --demo --demo-review scenario only.
use super::*;
pub(super) fn snapshot() -> FullPcSnapshot {
    let mut reg = registry::MockRegistry::new();
    for op in tweaks::game_bar_disable_ops() {
        if let registry::RegAction::Set { value, .. } = op.action {
            reg.seed(op.hive, &op.subkey, &op.name, value);
        }
    }
    let mut s = inspector::collect_snapshot_with_store(&reg, None, None, false);
    s.cpu.name = "Demo · 8 cores".into();
    s.cpu.physical_cores = 8;
    s.cpu.logical_threads = 16;
    s.power.active_name = "Windows Balanced".into();
    s.power.active_guid = Some(Uuid::nil());
    s.equipment.gpus.push(crate::equipment::Graphics {
        name: "NVIDIA GeForce RTX 4060".into(),
        driver: Some("32.0.15.9186".into()),
        active: true,
        basic: false,
    });
    s.equipment.monitors.push(crate::equipment::Monitor {
        name: "Generic PnP Monitor".into(),
        width: 1920,
        height: 1080,
        hz: 420,
        max_hz: 420,
        primary: true,
        output: "DISPLAY1".into(),
        adapter: String::new(),
    });
    s.equipment.outputs.push("Динамики (USB Audio)".into());
    s.equipment.inputs.push("Микрофон (USB Audio)".into());

    s.nvidia.shader_cache = Some("Unlimited".into());
    s.nvidia.gsync = Some("Off".into());
    s.nvidia.settings.push(nvidia::Setting {
        predefined: true,
        restore_default: false,
        name: "Power management",
        id: 0x1057_eb71,
        expected: 1,
        current: Some(0),
        error: None,
    });
    s.nvidia.total = 1;
    s.nvidia.power = Some("Adaptive".into());
    s.mmcss_start = Some(2);
    s.health.media_sessions = Some(1);
    s.health.reserved_storage = Some(true);
    for svc in &mut s.services {
        svc.current_start = Some(svc.default_start);
    }
    s
}
