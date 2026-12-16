use crate::{
    journal::Journal,
    model::{self, Entry, Help},
    registry::{
        apply_with_backup, format_apply_summary, Hive, RegEntrySpec, RegStore, RegValue,
        WindowsRegistry,
    },
    ui::Ui,
};
use anyhow::{bail, Result};
use serde_json::json;
use std::{collections::HashSet, path::Path};

pub const DISPLAY_CLASS_GUID: &str = "{4d36e968-e325-11ce-bfc1-08002be10318}";
pub const ENUM_PREFIX: &str = r"SYSTEM\CurrentControlSet\Enum";
pub const CLASS_PREFIX: &str = r"SYSTEM\CurrentControlSet\Control\Class";
const NV_ENUM_KEY: &str = r"SYSTEM\CurrentControlSet\Services\nvlddmkm\Enum";
const AMD_ENUM_KEY: &str = r"SYSTEM\CurrentControlSet\Services\amdkmdag\Enum";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuVendor {
    Nvidia,
    Amd,
}

impl GpuVendor {
    pub fn label(self) -> &'static str {
        match self {
            Self::Nvidia => "NVIDIA",
            Self::Amd => "AMD",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GpuTarget {
    pub vendor: GpuVendor,
    pub name: String,
    pub instance_id: String,
    pub driver: String,
    pub class_subkey: String,
}

const NVIDIA_GPU_OPTIMIZE: &[(&str, u32)] = &[
    ("RMAERRForceDisable", 0x0000_0001),
    ("RMNoECCFuseCheck", 0x0000_0001),
    ("RMDisableRCOnDBE", 0x0000_0001),
    ("RM1441072", 0x0000_0001),
    ("RMAERRHandling", 0x0000_0000),
    ("RMChkSuppl200405980Driv", 0x13de_ed31),
    ("RmDisableACPI", 0x0000_03FF),
    ("RMDisableGpuASPMFlags", 0x0000_0003),
    ("RMPowerFeature", 0x5445_5555),
    ("RMPowerFeature2", 0x0555_5555),
    ("DisableDynamicPstate", 0x0000_0001),
    ("RMOPSB", 0x0000_2AA2),
    ("RmClkPowerOffDramPllWhenUnused", 0x0000_0000),
    ("RmMIONoPowerOff", 0x0000_0001),
    ("RMClkSlowDown", 0x0540_0000),
    ("RM2779240", 0x0000_0005),
    ("RmOverrideIdleSlowdownSettings", 0x0000_0000),
    ("RmPmgrPwrPolicyOverride", 0x0000_000F),
    ("RmPerfCfOverride", 0x0000_0001),
    ("RmRcWatchdog", 0x0000_0000),
    ("RMHdcpKeyglobZero", 0x0000_0001),
    ("RmThermPolicySwSlowdownOverride", 0x0000_0001),
    ("RmThermPolicyOverride", 0x0000_0001),
    ("RmPerfCfPolicyOverrides", 0x0000_0003),
    ("MaxPerfWithPerfMon", 0x0000_0000),
    ("RM572548", 0x0000_0001),
    ("PowerMizerEnable", 0x0000_0001),
    ("PowerMizerLevel", 0x0000_0001),
    ("PowerMizerLevelAC", 0x0000_0001),
    ("PowerMizerHardLevel", 0x0000_0001),
    ("PowerMizerHardLevelAC", 0x0000_0001),
    ("PowerMizerDefault", 0x0000_0001),
    ("PowerMizerDefaultAC", 0x0000_0001),
    ("DisableAsyncPstates", 0x0000_0001),
    ("RmOptp2LowerMclk", 0x0000_0000),
    ("VarBusLinkWidth", 0x0000_0002),
    ("RMDisableOptimalPowerForPadlinkPll", 0x0000_0001),
    ("RMGC6Feature", 0x000a_a800),
    ("RMGC6Parameters", 0x0000_003f),
    ("RMForceRtd3D3Hot", 0x0000_0002),
    ("RMElpgStateOnInit", 0x0000_0003),
    ("RmPgCtrlParameters", 0x1555_5155),
    ("RmDwbMscg", 0x0000_0001),
    ("RmDisableVblankMscg", 0x0000_0001),
    ("RmLpwrCtrlMsLtcParameters", 0x0000_0005),
    ("RmLpwrCtrlMsDifrSwAsrParameters", 0x0000_1555),
    ("RmLpwrCtrlMsDifrCgParameters", 0x0000_0555),
    ("RmPgCtrlDiParameters", 0x0000_0015),
    ("RmPgCtrlGrParameters", 0x5555_5554),
    ("RmLpwrCtrlGrRgParameters", 0x0545_5555),
    ("RMIntrDetailedLogs", 0x0000_0000),
    ("RMNvTelemetryCollection", 0x0000_0000),
    ("RMNvTelemetryTest", 0x0000_0000),
    ("RMNvLog", 0x0000_0000),
    ("RMPcieLtrOverride", 0x0000_8005),
    ("RmFbhubRelaxedOrderingOverride", 0x0000_04D5),
    ("RmEnableRmTaskWatchcat", 0x0000_0000),
    ("RmGlobalPoisonOverride", 0x0000_0002),
    ("RmDisableGlobalCeUtils", 0x0000_0001),
    ("RMDiWakeupTimer", 0x8000_0000),
    ("RMOnDemandVBlank", 0x0000_0001),
    ("DP2X_IGNORE_CABLE_ID_CAPS", 0x0000_0001),
    ("EnableRS2FlipCollapse", 0x0000_0001),
    ("EnableRS2ImmediateFlipCompletionReporting", 0x0000_0001),
    ("RMNoECCFBScrub", 0x0000_0001),
    ("RMDisableScrubOnFree", 0x0000_0001),
    ("RMDisableAsyncMemScrub", 0x0000_0001),
    ("RMDisableFastScrubber", 0x0000_0001),
    ("RMUcodeEncryption", 0x0001_5555),
];

const AMD_GPU_OPTIMIZE: &[(&str, u32)] = &[
    ("DalDisableClockGating", 0x0000_0001),
    ("DisableAcpPowerGating", 0x0000_0001),
    ("DisableCpPowerGating", 0x0000_0001),
    ("DisableDrmdmaPowerGating", 0x0000_0001),
    ("DisableDynamicGfxMGPowerGating", 0x0000_0001),
    ("DisableUVDPowerGatingDynamic", 0x0000_0001),
    ("DisableAllClockGating", 0x0000_0001),
    ("DisableGDSPowerGating", 0x0000_0001),
    ("DisableGfxCGPowerGating", 0x0000_0001),
    ("DisableGfxClockGating", 0x0000_0001),
    ("DisableGfxCoarseGrainClockGating", 0x0000_0001),
    ("DisableGfxMediumGrainClockGating", 0x0000_0001),
    ("DisableGFXPipelinePowerGating", 0x0000_0001),
    ("DisableGmcPowerGating", 0x0000_0001),
    ("DisableHdpClockPowerGating", 0x0000_0001),
    ("DisableHdpMGClockGating", 0x0000_0001),
    ("DisableMcMediumGrainClockGating", 0x0000_0001),
    ("DisableNbioMediumGrainClockGating", 0x0000_0001),
    ("DisablePowerGating", 0x0000_0001),
    ("DisableQuickGfxMGPowerGating", 0x0000_0001),
    ("DisableRomMediumGrainClockGating", 0x0000_0001),
    ("DisableRomMGCGClockGating", 0x0000_0001),
    ("DisableSamuClockGating", 0x0000_0001),
    ("DisableSAMUPowerGating", 0x0000_0001),
    ("DisableStaticGfxMGPowerGating", 0x0000_0001),
    ("DisableSysClockGating", 0x0000_0001),
    ("DisableUVDPowerGating", 0x0000_0001),
    ("DisableVceClockGating", 0x0000_0001),
    ("DisableVCEPowerGating", 0x0000_0001),
    ("DisableXdmaPowerGating", 0x0000_0001),
    ("DisableXdmaSclkGating", 0x0000_0001),
    ("PP_DisableThermalManagement", 0x0000_0001),
    ("EnableUlps", 0x0000_0000),
    ("DisableSdmaMGCG", 0x0000_0001),
    ("DisableSdmaMGLS", 0x0000_0001),
    ("DalDisableDSC", 0x0000_0001),
    ("DalDisableFEC", 0x0000_0001),
    ("DalDisableIdlePowerOptimizations", 0x0000_0001),
    ("DisableGfxCpLightSleep", 0x0000_0001),
    ("DisableGfxRlcLightSleep", 0x0000_0001),
    ("DisableHdpLightSleep", 0x0000_0001),
    ("DisableMcMGCG", 0x0000_0001),
    ("PP_GPUPowerDownEnabled", 0x0000_0000),
    ("DisableMcLightSleep", 0x0000_0001),
    ("DisableBifLightSleep", 0x0000_0001),
    ("DisableBifMGCG", 0x0000_0001),
    ("DisableDrmLightSleep", 0x0000_0001),
    ("DisableGfxCoarseGrainLightSleep", 0x0000_0001),
    ("DisableGfxMediumGrainLightSleep", 0x0000_0001),
    ("DisableNbioMediumGrainLightSleep", 0x0000_0001),
    ("DisableXdmaLightSleep", 0x0000_0001),
    ("DisableVceLightSleep", 0x0000_0001),
    ("EnableVcePllSpreadSpectrum", 0x0000_0000),
    ("EnableSpreadSpectrum", 0x0000_0000),
    ("ECCMode", 0x0000_0000),
    ("EnableDfDramScrub", 0x0000_0000),
    ("KMD_EnableContextBasedPowerManagement", 0x0000_0000),
    ("DisableAspmL0s", 0x0000_0001),
    ("DisableAspmL1", 0x0000_0001),
    ("DisableAspmSWL1", 0x0000_0001),
    ("KMD_EnableMSHWS", 0x0000_0001),
    ("KMD_EnableHWS", 0x0000_0001),
    ("EnableGfxClockGatingThruSmu", 0x0000_0000),
    ("EnableSysClockGatingThruSmu", 0x0000_0000),
    ("DisableDrmdmaMGCG", 0x0000_0001),
    ("DisableDrmMGCG", 0x0000_0001),
    ("DisableGfxCGTS", 0x0000_0001),
    ("DisableGfxCGTS_LS", 0x0000_0001),
    ("DisableGfxMGCGPerfMon", 0x0000_0001),
    ("KMD_RTPMEnabled", 0x0000_0000),
    ("KMD_EnableUvdRTPM", 0x0000_0000),
    ("KMD_EnableVcnRTPM", 0x0000_0000),
    ("KMD_EnableVpeRTPM", 0x0000_0000),
    ("PP_EnableHardwareThermalProtection", 0x0000_0000),
    ("DalEnableFreesyncPowerOptimization", 0x0000_0000),
    ("DalPSRPowerOpt", 0x0000_0000),
    ("DalReplayPowerOpt", 0x0000_0000),
    ("DalMemLowPowerSupport", 0x0000_0000),
    ("DalDisableMemLowPower", 0x0000_0001),
    ("DalDisableIPS", 0x0000_0001),
    ("DalDisableIPSInVideoPlayBack", 0x0000_0001),
    ("DalDisableDppPG", 0x0000_0001),
    ("DalDisableHubpPG", 0x0000_0001),
    ("DalDisableMpcOtgPG", 0x0000_0001),
    ("DalDisableDscPG", 0x0000_0001),
    ("EnableUvdClockGating", 0x0000_0000),
    ("EnableVceSwClockGating", 0x0000_0000),
    ("EnableCoolerMasterRGB", 0x0000_0000),
    ("IRQMgrDisableIHClockGating", 0x0000_0001),
    ("KmdEnableHwFlipQueue", 0x0000_0001),
    ("KMD_EnableHWSHighPriorityQueue", 0x0000_0001),
    ("KMD_EnableInternalLargePage", 0x0000_0001),
    ("KMD_EnableLargePageSupport", 0x0000_0001),
    ("PP_EnableULV", 0x0000_0000),
    ("PP_DisableULV", 0x0000_0001),
    ("DalDisableDcc", 0x0000_0001),
    ("PP_ForceHighDPMLevel", 0x0000_0001),
    ("DalDisableZ10", 0x0000_0001),
    ("DisableClkReqSupport", 0x0000_0001),
    ("KMD_EnableUTCL1LargePage", 0x0000_0001),
    ("KMD_EnableAllSDMAEngines", 0x0000_0001),
    ("DisablePllOffInL1", 0x0000_0001),
    ("EnablePllOffInL1", 0x0000_0000),
    ("DalDisableStutter", 0x0000_0001),
    ("DisableLTR", 0x0000_0000),
    ("BGM_EnableLTR", 0x0000_0001),
    ("DisableLTREnforcement", 0x0000_0000),
    ("DisableLTRNoSnoopRequirement", 0x0000_0000),
    ("DisableLTRSnoopRequirement", 0x0000_0000),
    ("DisableLTRStrap", 0x0000_0000),
    ("BGM_LTRWithSnoop", 0x0000_0001),
    ("BGM_LTRWithNoSnoop", 0x0000_0001),
    ("BGM_LTRMaxSnoopLatencyScale", 0x0000_0000),
    ("BGM_LTRMaxSnoopLatencyValue", 0x0000_0001),
    ("BGM_LTRMaxNoSnoopLatencyScale", 0x0000_0000),
    ("BGM_LTRMaxNoSnoopLatencyValue", 0x0000_0001),
    ("BGM_LTRSnoopL0Latency", 0x0000_0001),
    ("BGM_LTRSnoopL1Latency", 0x0000_0001),
    ("BGM_LTRNoSnoopL0Latency", 0x0000_0001),
    ("BGM_LTRNoSnoopL1Latency", 0x0000_0001),
];

const AMD_LEGACY_TYPO_NAME: &str = "KMD_EnableAllSDMAEngines=1";

fn detect_vendor_from_pnp_id(pnp_id: &str) -> Option<GpuVendor> {
    let upper = pnp_id.to_ascii_uppercase();
    if upper.starts_with(r"PCI\VEN_10DE&") {
        Some(GpuVendor::Nvidia)
    } else if upper.starts_with(r"PCI\VEN_1002&") {
        Some(GpuVendor::Amd)
    } else {
        None
    }
}

pub fn is_valid_display_driver_rel(driver: &str) -> bool {
    let Some((guid, index)) = driver.split_once('\\') else {
        return false;
    };
    guid.eq_ignore_ascii_case(DISPLAY_CLASS_GUID)
        && index.len() == 4
        && index.bytes().all(|b| b.is_ascii_digit())
}

pub fn is_valid_gpu_class_subkey(subkey: &str) -> bool {
    let prefix = format!(r"{CLASS_PREFIX}\");
    if subkey.len() <= prefix.len() {
        return false;
    }
    let (head, tail) = subkey.split_at(prefix.len());
    head.eq_ignore_ascii_case(&prefix) && is_valid_display_driver_rel(tail)
}

fn read_string(store: &impl RegStore, subkey: &str, name: &str) -> Option<String> {
    match store.read_value(Hive::Hklm, subkey, name) {
        Ok(Some(RegValue::String(s) | RegValue::ExpandString(s))) => {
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

fn read_service_enum_ids(store: &impl RegStore, enum_key: &str) -> Vec<String> {
    if !store.key_exists(Hive::Hklm, enum_key).unwrap_or(false) {
        return Vec::new();
    }
    let count = match store.read_value(Hive::Hklm, enum_key, "Count") {
        Ok(Some(RegValue::Dword(n))) => n.min(64),
        _ => 16,
    };
    let mut ids = Vec::new();
    for idx in 0..count {
        let Some(val) = read_string(store, enum_key, &idx.to_string()) else {
            break;
        };
        ids.push(val);
    }
    ids
}

#[cfg(windows)]
fn active_display_device_prefixes() -> Vec<String> {
    use windows_sys::Win32::Graphics::Gdi::{
        EnumDisplayDevicesW, DISPLAY_DEVICEW, DISPLAY_DEVICE_MIRRORING_DRIVER,
    };

    let mut prefixes = Vec::new();
    for idx in 0..32u32 {
        let mut dev: DISPLAY_DEVICEW = unsafe { std::mem::zeroed() };
        dev.cb = std::mem::size_of::<DISPLAY_DEVICEW>() as u32;
        let ok = unsafe { EnumDisplayDevicesW(std::ptr::null(), idx, &mut dev, 0) };
        if ok == 0 {
            break;
        }
        if (dev.StateFlags & DISPLAY_DEVICE_MIRRORING_DRIVER) != 0 {
            continue;
        }
        let end = dev
            .DeviceID
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(dev.DeviceID.len());
        let id = String::from_utf16_lossy(&dev.DeviceID[..end]);
        let trimmed = id.trim();
        if trimmed.to_ascii_uppercase().starts_with(r"PCI\VEN_") {
            prefixes.push(trimmed.to_ascii_uppercase());
        }
    }
    prefixes
}

fn scan_pci_enum_ids(store: &impl RegStore, vendor: Option<GpuVendor>) -> Vec<String> {
    let pci_root = format!(r"{ENUM_PREFIX}\PCI");
    let Ok(devices) = store.enum_subkeys(Hive::Hklm, &pci_root) else {
        return Vec::new();
    };
    let mut ids = Vec::new();
    for dev in devices {
        let upper = dev.to_ascii_uppercase();
        let matches_vendor = match vendor {
            Some(GpuVendor::Nvidia) => upper.starts_with("VEN_10DE&"),
            Some(GpuVendor::Amd) => upper.starts_with("VEN_1002&"),
            None => upper.starts_with("VEN_10DE&") || upper.starts_with("VEN_1002&"),
        };
        if !matches_vendor {
            continue;
        }
        let dev_key = format!(r"{pci_root}\{dev}");
        let Ok(instances) = store.enum_subkeys(Hive::Hklm, &dev_key) else {
            continue;
        };
        for inst in instances {
            ids.push(format!(r"PCI\{dev}\{inst}"));
        }
    }
    ids
}

fn resolve_gpu_target(
    store: &impl RegStore,
    pnp_id: &str,
    vendor_filter: Option<GpuVendor>,
) -> Result<Option<GpuTarget>> {
    let Some(vendor) = detect_vendor_from_pnp_id(pnp_id) else {
        return Ok(None);
    };
    if vendor_filter.is_some_and(|wanted| wanted != vendor) {
        return Ok(None);
    }

    let enum_key = format!(r"{ENUM_PREFIX}\{pnp_id}");
    let Some(class_guid) = read_string(store, &enum_key, "ClassGUID") else {
        return Ok(None);
    };
    if !class_guid.eq_ignore_ascii_case(DISPLAY_CLASS_GUID) {
        return Ok(None);
    }

    let Some(driver) = read_string(store, &enum_key, "Driver") else {
        return Ok(None);
    };
    if !is_valid_display_driver_rel(&driver) {
        return Ok(None);
    }

    let class_subkey = format!(r"{CLASS_PREFIX}\{driver}");
    if !store.key_exists(Hive::Hklm, &class_subkey)? {
        return Ok(None);
    }

    let raw_name = read_string(store, &class_subkey, "DriverDesc")
        .or_else(|| read_string(store, &enum_key, "FriendlyName"))
        .or_else(|| read_string(store, &enum_key, "DeviceDesc"))
        .unwrap_or_else(|| format!("{} GPU", vendor.label()));

    Ok(Some(GpuTarget {
        vendor,
        name: model::clean(&raw_name),
        instance_id: pnp_id.to_string(),
        driver,
        class_subkey,
    }))
}

fn collect_targets_from_ids(
    store: &impl RegStore,
    ids: &[String],
    vendor: Option<GpuVendor>,
) -> Result<Vec<GpuTarget>> {
    let mut seen_classes = HashSet::new();
    let mut targets = Vec::new();
    for id in ids {
        if let Some(target) = resolve_gpu_target(store, id, vendor)? {
            let key = target.class_subkey.to_ascii_lowercase();
            if seen_classes.insert(key) {
                targets.push(target);
            }
        }
    }
    Ok(targets)
}

/// Discovers present NVIDIA and/or AMD PCI display adapters mapped to valid
/// `HKLM\SYSTEM\CurrentControlSet\Control\Class\{4d36e968-...}\NNNN` keys.
pub fn discover_gpu_targets(
    store: &impl RegStore,
    present_pnp_ids: Option<&[String]>,
    vendor: Option<GpuVendor>,
) -> Result<Vec<GpuTarget>> {
    if let Some(ids) = present_pnp_ids {
        return collect_targets_from_ids(store, ids, vendor);
    }

    let mut service_ids = Vec::new();
    if vendor.is_none_or(|v| v == GpuVendor::Nvidia) {
        service_ids.extend(read_service_enum_ids(store, NV_ENUM_KEY));
    }
    if vendor.is_none_or(|v| v == GpuVendor::Amd) {
        service_ids.extend(read_service_enum_ids(store, AMD_ENUM_KEY));
    }
    let from_services = collect_targets_from_ids(store, &service_ids, vendor)?;
    if !from_services.is_empty() {
        return Ok(from_services);
    }

    let pci_ids = scan_pci_enum_ids(store, vendor);
    #[cfg(windows)]
    let pci_ids = {
        let active_prefixes = active_display_device_prefixes();
        if active_prefixes.is_empty() {
            pci_ids
        } else {
            let filtered: Vec<String> = pci_ids
                .iter()
                .filter(|id| {
                    let upper = id.to_ascii_uppercase();
                    active_prefixes
                        .iter()
                        .any(|prefix| upper.starts_with(prefix))
                })
                .cloned()
                .collect();
            if filtered.is_empty() {
                pci_ids
            } else {
                filtered
            }
        }
    };

    collect_targets_from_ids(store, &pci_ids, vendor)
}

/// Builds GPU registry operations bound to a verified display class subkey (`create_key = false`).
pub fn build_gpu_ops(
    vendor: GpuVendor,
    optimize: bool,
    class_subkey: &str,
) -> Result<Vec<RegEntrySpec>> {
    if !is_valid_gpu_class_subkey(class_subkey) {
        bail!("Недопустимый ключ драйвера GPU: {class_subkey}");
    }

    let entries = match vendor {
        GpuVendor::Nvidia => NVIDIA_GPU_OPTIMIZE,
        GpuVendor::Amd => AMD_GPU_OPTIMIZE,
    };

    let mut ops = Vec::with_capacity(entries.len() + 1);
    for &(name, value) in entries {
        if optimize {
            ops.push(RegEntrySpec::dword(
                Hive::Hklm,
                class_subkey,
                name,
                value,
                false,
            ));
        } else {
            ops.push(RegEntrySpec::delete(Hive::Hklm, class_subkey, name));
        }
    }

    if vendor == GpuVendor::Amd && !optimize {
        ops.push(RegEntrySpec::delete(
            Hive::Hklm,
            class_subkey,
            AMD_LEGACY_TYPO_NAME,
        ));
    }

    Ok(ops)
}

#[cfg_attr(not(windows), allow(dead_code))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GpuKeyGroup {
    PowerMizerAndPStates,
    PowerAndClockGating,
    FlipAndDisplay,
    PcieAndMemory,
    TelemetryAndLogs,
    RmAndAdvanced,
}

impl GpuKeyGroup {
    pub const ALL: [Self; 6] = [
        Self::PowerMizerAndPStates,
        Self::PowerAndClockGating,
        Self::FlipAndDisplay,
        Self::PcieAndMemory,
        Self::TelemetryAndLogs,
        Self::RmAndAdvanced,
    ];

    pub fn label(self, ru: bool) -> &'static str {
        match (self, ru) {
            (Self::PowerMizerAndPStates, true) => "PowerMizer / P-State",
            (Self::PowerMizerAndPStates, false) => "PowerMizer / P-State",
            (Self::PowerAndClockGating, true) => "Питание / Gating",
            (Self::PowerAndClockGating, false) => "Power / Clock Gating",
            (Self::FlipAndDisplay, true) => "Flip / Дисплей",
            (Self::FlipAndDisplay, false) => "Flip / Display",
            (Self::PcieAndMemory, true) => "PCIe / Память",
            (Self::PcieAndMemory, false) => "PCIe / Memory",
            (Self::TelemetryAndLogs, true) => "Телеметрия / Логи",
            (Self::TelemetryAndLogs, false) => "Telemetry / Logs",
            (Self::RmAndAdvanced, true) => "RM / Продвинутые",
            (Self::RmAndAdvanced, false) => "RM / Advanced",
        }
    }
}

#[cfg_attr(not(windows), allow(dead_code))]
pub fn gpu_entries(vendor: GpuVendor) -> &'static [(&'static str, u32)] {
    match vendor {
        GpuVendor::Nvidia => NVIDIA_GPU_OPTIMIZE,
        GpuVendor::Amd => AMD_GPU_OPTIMIZE,
    }
}

#[cfg_attr(not(windows), allow(dead_code))]
pub fn classify_gpu_key(vendor: GpuVendor, name: &str) -> GpuKeyGroup {
    let lower = name.to_ascii_lowercase();
    match vendor {
        GpuVendor::Nvidia => {
            if lower.contains("powermizer")
                || lower.contains("pstate")
                || lower.contains("mclk")
                || lower.contains("clkslowdown")
                || lower.contains("idleslowdown")
                || lower.contains("perfcf")
                || lower.contains("maxperf")
            {
                GpuKeyGroup::PowerMizerAndPStates
            } else if lower.contains("telemetry") || lower.contains("log") || lower.contains("hdcp")
            {
                GpuKeyGroup::TelemetryAndLogs
            } else if lower.contains("flip") || lower.contains("vblank") || lower.contains("dp2x_")
            {
                GpuKeyGroup::FlipAndDisplay
            } else if lower.contains("aspm")
                || lower.contains("pcie")
                || lower.contains("ltr")
                || lower.contains("fbhub")
                || lower.contains("scrub")
                || lower.contains("ecc")
                || lower.contains("buslink")
                || lower.contains("padlink")
                || lower.contains("drampll")
            {
                GpuKeyGroup::PcieAndMemory
            } else if lower.contains("power")
                || lower.contains("gc6")
                || lower.contains("rtd3")
                || lower.contains("elpg")
                || lower.contains("pgctrl")
                || lower.contains("lpwr")
                || lower.contains("mscg")
                || lower.contains("wakeup")
                || lower.contains("acpi")
                || lower.contains("pmgr")
            {
                GpuKeyGroup::PowerAndClockGating
            } else {
                GpuKeyGroup::RmAndAdvanced
            }
        }
        GpuVendor::Amd => {
            if lower.contains("dpm") || lower.contains("ulv") || lower.contains("ulps") {
                GpuKeyGroup::PowerMizerAndPStates
            } else if lower.contains("rgb") {
                GpuKeyGroup::TelemetryAndLogs
            } else if lower.starts_with("dal")
                || lower.contains("flip")
                || lower.contains("stutter")
                || lower.contains("freesync")
                || lower.contains("psr")
                || lower.contains("dsc")
            {
                GpuKeyGroup::FlipAndDisplay
            } else if lower.contains("aspm")
                || lower.contains("ltr")
                || lower.contains("bgm_")
                || lower.contains("ecc")
                || lower.contains("dram")
                || lower.contains("largepage")
                || lower.contains("sdma")
                || lower.contains("clkreq")
                || lower.contains("plloff")
            {
                GpuKeyGroup::PcieAndMemory
            } else if lower.contains("gating")
                || lower.contains("sleep")
                || lower.contains("power")
                || lower.contains("rtpm")
                || lower.contains("mgcg")
                || lower.contains("mgls")
                || lower.contains("cgts")
            {
                GpuKeyGroup::PowerAndClockGating
            } else {
                GpuKeyGroup::RmAndAdvanced
            }
        }
    }
}

#[cfg_attr(not(windows), allow(dead_code))]
pub fn gpu_key_description(vendor: GpuVendor, name: &str, ru: bool) -> &'static str {
    let lower = name.to_ascii_lowercase();
    if lower.starts_with("powermizer") {
        return if ru {
            "Режим управления производительностью и частотами NVIDIA PowerMizer"
        } else {
            "NVIDIA PowerMizer performance & clock policy"
        };
    }
    if lower.contains("disabledynamicpstate") || lower.contains("disableasyncpstates") {
        return if ru {
            "Отключает динамическое переключение P-State (убирает просадки частот)"
        } else {
            "Disables dynamic/async P-state switching for consistent clocks"
        };
    }
    if lower.contains("telemetry") || lower.contains("rmnvlog") || lower.contains("detailedlogs") {
        return if ru {
            "Отключает внутреннюю телеметрию и подробное логирование драйвера"
        } else {
            "Disables internal GPU driver telemetry and verbose logging"
        };
    }
    if lower.contains("flip") {
        return if ru {
            "Ускоряет обработку очереди кадров (Flip Queue / Immediate Flip Reporting)"
        } else {
            "Optimizes hardware frame flip queue and completion reporting"
        };
    }
    if lower.contains("aspm") || lower.contains("ltr") || lower.contains("bgm_") {
        return if ru {
            "Управление энергосбережением и задержкой шины PCIe (ASPM / LTR)"
        } else {
            "PCIe link power management and latency tolerance (ASPM / LTR)"
        };
    }
    if lower.contains("ulps") {
        return if ru {
            "Отключает AMD Ultra Low Power State для быстрого отклика GPU"
        } else {
            "Disables AMD Ultra Low Power State"
        };
    }
    if lower.contains("scrub") || lower.contains("ecc") {
        return if ru {
            "Отключает фоновую очистку/ECC-проверки видеопамяти VRAM"
        } else {
            "Disables background VRAM scrubbing / ECC fuse checks"
        };
    }
    if lower.contains("largepage") || lower.contains("sdma") || lower.contains("hws") {
        return if ru {
            "Включает аппаратное планирование KMD, крупные страницы и движки SDMA"
        } else {
            "Enables KMD hardware scheduling, large pages, and SDMA engines"
        };
    }
    if lower.contains("therm") || lower.contains("watchdog") || lower.contains("watchcat") {
        return if ru {
            "Параметр политики Watchdog / Thermal в драйвере GPU"
        } else {
            "GPU driver watchdog / thermal policy override"
        };
    }
    if lower.contains("gating")
        || lower.contains("sleep")
        || lower.contains("gc6")
        || lower.contains("elpg")
        || lower.contains("mscg")
        || lower.contains("pgctrl")
        || lower.contains("lpwr")
        || lower.contains("rtpm")
    {
        return if ru {
            "Отключает агрессивное отключение блоков питания/частот (Power/Clock Gating)"
        } else {
            "Disables aggressive GPU power/clock gating and light-sleep states"
        };
    }
    match (vendor, ru) {
        (GpuVendor::Nvidia, true) => "Параметр ядра NVIDIA Resource Manager (nvlddmkm)",
        (GpuVendor::Nvidia, false) => "NVIDIA Resource Manager (nvlddmkm) driver parameter",
        (GpuVendor::Amd, true) => "Параметр драйвера AMD Radeon KMD / DAL (amdkmdag)",
        (GpuVendor::Amd, false) => "AMD Radeon KMD / DAL (amdkmdag) driver parameter",
    }
}

/// Builds GPU registry operations for only the selected parameter names.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn build_gpu_ops_selected(
    vendor: GpuVendor,
    optimize: bool,
    class_subkey: &str,
    selected_names: &HashSet<String>,
) -> Result<Vec<RegEntrySpec>> {
    if !is_valid_gpu_class_subkey(class_subkey) {
        bail!("Недопустимый ключ драйвера GPU: {class_subkey}");
    }
    let entries = gpu_entries(vendor);
    let mut ops = Vec::new();
    for &(name, value) in entries {
        if !selected_names.contains(name) {
            continue;
        }
        if optimize {
            ops.push(RegEntrySpec::dword(
                Hive::Hklm,
                class_subkey,
                name,
                value,
                false,
            ));
        } else {
            ops.push(RegEntrySpec::delete(Hive::Hklm, class_subkey, name));
        }
    }
    Ok(ops)
}

#[cfg_attr(not(windows), allow(dead_code))]
pub const DWM_KEY: &str = r"SOFTWARE\Microsoft\Windows\Dwm";

#[cfg_attr(not(windows), allow(dead_code))]
pub const GRAPHICS_DRIVERS_KEY: &str = r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers";

#[cfg_attr(not(windows), allow(dead_code))]
pub const DIRECTX_USER_PREFS_KEY: &str = r"Software\Microsoft\DirectX\UserGpuPreferences";

/// Windows 11 25H2 (Build 26200) and 26H2+ (Build 26300 / 28000+) ignore legacy Dwm\OverlayTestMode
/// and use GraphicsDrivers\DisableOverlays instead.
#[cfg_attr(not(windows), allow(dead_code))]
pub const WIN11_25H2_BUILD: u32 = 26200;

#[cfg_attr(not(windows), allow(dead_code))]
pub fn mpo_disable_ops() -> Vec<RegEntrySpec> {
    vec![RegEntrySpec::dword(
        Hive::Hklm,
        DWM_KEY,
        "OverlayTestMode",
        5,
        true,
    )]
}

#[cfg_attr(not(windows), allow(dead_code))]
pub fn mpo_enable_ops() -> Vec<RegEntrySpec> {
    vec![RegEntrySpec::delete(Hive::Hklm, DWM_KEY, "OverlayTestMode")]
}

/// Build-aware MPO disable: uses `GraphicsDrivers\DisableOverlays=1` on Windows 11 25H2/26H2+
/// (Build >= 26200) and cleans up legacy `OverlayTestMode`, or uses `OverlayTestMode=5` on older builds.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn mpo_disable_ops_for_build(build_num: u32) -> Vec<RegEntrySpec> {
    if build_num >= WIN11_25H2_BUILD {
        vec![
            RegEntrySpec::dword(Hive::Hklm, GRAPHICS_DRIVERS_KEY, "DisableOverlays", 1, true),
            RegEntrySpec::delete(Hive::Hklm, DWM_KEY, "OverlayTestMode"),
        ]
    } else {
        mpo_disable_ops()
    }
}

/// Build-aware MPO restore: removes both modern `DisableOverlays` and legacy `OverlayTestMode`.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn mpo_enable_ops_for_build(build_num: u32) -> Vec<RegEntrySpec> {
    if build_num >= WIN11_25H2_BUILD {
        vec![
            RegEntrySpec::delete(Hive::Hklm, GRAPHICS_DRIVERS_KEY, "DisableOverlays"),
            RegEntrySpec::delete(Hive::Hklm, DWM_KEY, "OverlayTestMode"),
        ]
    } else {
        mpo_enable_ops()
    }
}

#[cfg_attr(not(windows), allow(dead_code))]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DirectXGlobalSettings {
    pub raw: Option<String>,
    pub swap_effect_upgrade: Option<bool>,
    pub vrr_optimize: Option<bool>,
    pub auto_hdr: Option<bool>,
}

/// Parses Windows 11 `DirectXUserGlobalSettings` semicolon-separated key=value tokens.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn parse_directx_global_settings(raw: Option<String>) -> DirectXGlobalSettings {
    let mut out = DirectXGlobalSettings {
        raw: raw.clone(),
        ..Default::default()
    };
    let Some(s) = raw else {
        return out;
    };
    for part in s.split(';') {
        let trimmed = part.trim();
        let Some((k, v)) = trimmed.split_once('=') else {
            continue;
        };
        let enabled = match v.trim() {
            "1" => Some(true),
            "0" => Some(false),
            _ => None,
        };
        if k.eq_ignore_ascii_case("SwapEffectUpgradeEnable") {
            out.swap_effect_upgrade = enabled;
        } else if k.eq_ignore_ascii_case("VRROptimizeEnable") {
            out.vrr_optimize = enabled;
        } else if k.eq_ignore_ascii_case("AutoHDREnable") {
            out.auto_hdr = enabled;
        }
    }
    out
}

/// Updates a single token inside `DirectXUserGlobalSettings` while preserving all other tokens.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn set_directx_global_flag_ops(
    current_raw: Option<&str>,
    key: &str,
    enabled: bool,
) -> Vec<RegEntrySpec> {
    let mut pairs: Vec<(String, String)> = Vec::new();
    let mut replaced = false;
    let new_val = if enabled { "1" } else { "0" };

    if let Some(raw) = current_raw {
        for part in raw.split(';') {
            let trimmed = part.trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Some((k, v)) = trimmed.split_once('=') {
                if k.trim().eq_ignore_ascii_case(key) {
                    pairs.push((key.to_string(), new_val.to_string()));
                    replaced = true;
                } else {
                    pairs.push((k.trim().to_string(), v.trim().to_string()));
                }
            }
        }
    }
    if !replaced {
        pairs.push((key.to_string(), new_val.to_string()));
    }
    let mut serialized = pairs
        .into_iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join(";");
    serialized.push(';');

    vec![RegEntrySpec::sz(
        Hive::Hkcu,
        DIRECTX_USER_PREFS_KEY,
        "DirectXUserGlobalSettings",
        serialized,
        true,
    )]
}

#[cfg_attr(not(windows), allow(dead_code))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GpuAdapterDetails {
    pub target: GpuTarget,
    pub driver_version: Option<String>,
    pub driver_date: Option<String>,
    pub provider_name: Option<String>,
    pub inf_path: Option<String>,
    pub service_name: Option<String>,
    pub sys_file: Option<String>,
    pub matching_device_id: Option<String>,
    pub vram_bytes: Option<u64>,
    pub key_audits: Vec<crate::registry::RegEntryAudit>,
    pub summary: crate::registry::AuditSummary,
}

#[cfg_attr(not(windows), allow(dead_code))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisplayAdapterSummary {
    pub name: String,
    pub vendor_label: String,
    pub driver_version: Option<String>,
    pub driver_date: Option<String>,
    pub provider_name: Option<String>,
    pub inf_path: Option<String>,
    pub vram_bytes: Option<u64>,
    pub class_subkey: String,
    pub tunable: bool,
}

#[cfg_attr(not(windows), allow(dead_code))]
fn read_vram_bytes(store: &impl RegStore, class_subkey: &str) -> Option<u64> {
    if let Ok(Some(val)) =
        store.read_value(Hive::Hklm, class_subkey, "HardwareInformation.qwMemorySize")
    {
        match val {
            RegValue::Qword(bytes) if bytes > 0 => return Some(bytes),
            RegValue::Binary(b) if b.len() >= 8 => {
                let bytes = u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]);
                if bytes > 0 {
                    return Some(bytes);
                }
            }
            RegValue::Dword(bytes) if bytes > 0 => return Some(u64::from(bytes)),
            _ => {}
        }
    }
    if let Ok(Some(val)) =
        store.read_value(Hive::Hklm, class_subkey, "HardwareInformation.MemorySize")
    {
        match val {
            RegValue::Dword(bytes) if bytes > 0 => return Some(u64::from(bytes)),
            RegValue::Binary(b) if b.len() >= 4 => {
                let bytes = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
                if bytes > 0 {
                    return Some(u64::from(bytes));
                }
            }
            _ => {}
        }
    }
    None
}

#[cfg_attr(not(windows), allow(dead_code))]
pub fn format_nvidia_driver_version(raw: &str) -> String {
    let parts: Vec<&str> = raw.split('.').collect();
    if parts.len() == 4 && parts[2].len() >= 2 && parts[3].len() == 4 {
        let major_tail = &parts[2][parts[2].len() - 1..];
        let minor_head = &parts[3][..2];
        let minor_tail = &parts[3][2..];
        return format!("{major_tail}{minor_head}.{minor_tail} ({raw})");
    }
    raw.to_string()
}

#[cfg_attr(not(windows), allow(dead_code))]
pub fn inspect_gpu_adapter(store: &impl RegStore, target: &GpuTarget) -> GpuAdapterDetails {
    let raw_version = read_string(store, &target.class_subkey, "DriverVersion");
    let driver_version = raw_version.map(|v| {
        if target.vendor == GpuVendor::Nvidia {
            format_nvidia_driver_version(&v)
        } else {
            v
        }
    });
    let driver_date = read_string(store, &target.class_subkey, "DriverDate");
    let provider_name = read_string(store, &target.class_subkey, "ProviderName");
    let inf_path = read_string(store, &target.class_subkey, "InfPath");
    let matching_device_id = read_string(store, &target.class_subkey, "MatchingDeviceId");
    let enum_key = format!(r"{ENUM_PREFIX}\{}", target.instance_id);
    let service_name = read_string(store, &enum_key, "Service").or_else(|| {
        Some(match target.vendor {
            GpuVendor::Nvidia => "nvlddmkm".into(),
            GpuVendor::Amd => "amdkmdag".into(),
        })
    });
    let sys_file = service_name.as_deref().and_then(|svc| {
        let svc_key = format!(r"SYSTEM\CurrentControlSet\Services\{svc}");
        let img = read_string(store, &svc_key, "ImagePath")?;
        img.rsplit(['\\', '/'])
            .next()
            .map(|s| s.trim_matches('"').to_string())
            .filter(|s| !s.is_empty())
    });
    let vram_bytes = read_vram_bytes(store, &target.class_subkey);

    let ops = build_gpu_ops(target.vendor, true, &target.class_subkey).unwrap_or_default();
    let key_audits = crate::registry::inspect_ops(store, &ops);
    let summary = crate::registry::summarize_audit(&key_audits);

    GpuAdapterDetails {
        target: target.clone(),
        driver_version,
        driver_date,
        provider_name,
        inf_path,
        service_name,
        sys_file,
        matching_device_id,
        vram_bytes,
        key_audits,
        summary,
    }
}

/// Discovers all display adapters under Display Class GUID (including Intel iGPU for visibility).
#[cfg_attr(not(windows), allow(dead_code))]
pub fn discover_all_display_adapters(store: &impl RegStore) -> Vec<DisplayAdapterSummary> {
    let class_root = format!(r"{CLASS_PREFIX}\{DISPLAY_CLASS_GUID}");
    let Ok(mut subkeys) = store.enum_subkeys(Hive::Hklm, &class_root) else {
        return Vec::new();
    };
    subkeys.sort();
    let mut out = Vec::new();
    for sub in subkeys {
        if sub.len() != 4 || !sub.bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        let full = format!(r"{class_root}\{sub}");
        let Some(name) = read_string(store, &full, "DriverDesc") else {
            continue;
        };
        let matching = read_string(store, &full, "MatchingDeviceId")
            .unwrap_or_default()
            .to_ascii_uppercase();
        let (vendor_label, tunable) = if matching.contains("VEN_10DE") {
            ("NVIDIA".to_string(), true)
        } else if matching.contains("VEN_1002") {
            ("AMD".to_string(), true)
        } else if matching.contains("VEN_8086") {
            ("Intel".to_string(), false)
        } else {
            ("Display".to_string(), false)
        };
        let driver_version = read_string(store, &full, "DriverVersion").map(|v| {
            if vendor_label == "NVIDIA" {
                format_nvidia_driver_version(&v)
            } else {
                v
            }
        });
        let driver_date = read_string(store, &full, "DriverDate");
        let provider_name = read_string(store, &full, "ProviderName");
        let inf_path = read_string(store, &full, "InfPath");
        let vram_bytes = read_vram_bytes(store, &full);
        out.push(DisplayAdapterSummary {
            name: model::clean(&name),
            vendor_label,
            driver_version,
            driver_date,
            provider_name,
            inf_path,
            vram_bytes,
            class_subkey: full,
            tunable,
        });
    }
    out
}

fn gpu_menu_title(targets: &[GpuTarget]) -> String {
    if targets.is_empty() {
        return "GPU - не обнаружено".into();
    }
    let names = targets
        .iter()
        .map(|t| t.name.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    format!("GPU - {names}")
}

fn select_target(
    ui: &mut Ui,
    targets: &[GpuTarget],
    vendor: GpuVendor,
    status: &str,
) -> Result<Option<GpuTarget>> {
    if targets.is_empty() {
        bail!(
            "Активный PCI-адаптер {} с проверенным ключом драйвера не найден.",
            vendor.label()
        );
    }
    if targets.len() == 1 {
        return Ok(Some(targets[0].clone()));
    }
    let mut entries: Vec<Entry> = targets
        .iter()
        .enumerate()
        .map(|(i, target)| {
            Entry::action(
                i,
                &format!(
                    "{} | {} | {}",
                    target.name, target.instance_id, target.driver
                ),
                &target.driver,
            )
        })
        .collect();
    entries.push(Entry::action(targets.len(), "Cancel", "cancel"));
    let Some(choice) = ui.choose(
        &format!("{} - выбор целевого GPU", vendor.label()),
        &entries,
        status,
    )?
    else {
        return Ok(None);
    };
    if choice >= targets.len() {
        return Ok(None);
    }
    Ok(Some(targets[choice].clone()))
}

fn apply_gpu_action(
    ui: &mut Ui,
    vendor: GpuVendor,
    optimize: bool,
    log: &mut Journal,
) -> Result<()> {
    let mut store = WindowsRegistry::new();
    let targets = discover_gpu_targets(&store, None, Some(vendor))?;
    let status = format!("Ошибок: {} · замечаний: {}", log.errors, log.warnings);
    let Some(target) = select_target(ui, &targets, vendor, &status)? else {
        return Ok(());
    };

    let action_label = if optimize { "Optimize" } else { "Revert" };
    let title = format!("{action_label} {} GPU ({})", vendor.label(), target.name);
    let ops = build_gpu_ops(vendor, optimize, &target.class_subkey)?;

    // Re-verify target right before writing in case a driver update changed the class slot.
    let verified = discover_gpu_targets(
        &store,
        Some(std::slice::from_ref(&target.instance_id)),
        Some(vendor),
    )?;
    if !verified
        .iter()
        .any(|t| t.class_subkey.eq_ignore_ascii_case(&target.class_subkey))
    {
        bail!("Привязка драйвера GPU изменилась; открой раздел заново.");
    }

    let report = apply_with_backup(&mut store, &title, &ops, Some(&log.directory))?;
    let summary = format_apply_summary(&report);
    log.output(&summary)?;
    let level = if report.failed > 0 { "warning" } else { "info" };
    log.event(
        level,
        "gpu_registry_applied",
        &title,
        json!({
            "vendor": vendor.label(),
            "optimize": optimize,
            "class_subkey": target.class_subkey,
            "total": report.total,
            "created": report.created,
            "updated": report.updated,
            "deleted": report.deleted,
            "unchanged": report.unchanged,
            "failed": report.failed,
            "backup": report.backup_path,
        }),
    )?;
    ui.text(&title, &summary, &status)?;
    Ok(())
}

pub fn run_gpu_menu(ui: &mut Ui, _root: &Path, log: &mut Journal) -> Result<()> {
    loop {
        let store = WindowsRegistry::new();
        let targets = discover_gpu_targets(&store, None, None).unwrap_or_default();
        let title = gpu_menu_title(&targets);
        let status = format!("Ошибок: {} · замечаний: {}", log.errors, log.warnings);

        let mut entries = vec![
            Entry::action(0, "NVIDIA: Optimize NVIDIA GPU", "nv_opt"),
            Entry::action(1, "NVIDIA: Revert NVIDIA GPU Optimization", "nv_rev"),
            Entry::action(2, "AMD: Optimize AMD GPU", "amd_opt"),
            Entry::action(3, "AMD: Revert AMD GPU Optimization", "amd_rev"),
            Entry::action(4, "Back", "back"),
        ];
        entries[0].help = Help {
            summary: "Оптимизация параметров драйвера NVIDIA (69 DWORD-параметров).".into(),
            effect: "Отключает PowerMizer/ASPM/GC6 энергосбережение и телеметрию в ключе класса Display.".into(),
            r#where: format!(r"HKLM\{CLASS_PREFIX}\{DISPLAY_CLASS_GUID}\NNNN"),
            recommendation: "Перед записью создаётся JSON-резервная копия в папке журнала.".into(),
            ..Default::default()
        };
        entries[2].help = Help {
            summary: "Оптимизация параметров драйвера AMD (120 DWORD-параметров).".into(),
            effect: "Отключает ULPS/ClockGating/PowerGating/ASPM и включает HWS/SDMA.".into(),
            r#where: format!(r"HKLM\{CLASS_PREFIX}\{DISPLAY_CLASS_GUID}\NNNN"),
            recommendation: "Перед записью создаётся JSON-резервная копия в папке журнала.".into(),
            ..Default::default()
        };

        let Some(choice) = ui.choose(&title, &entries, &status)? else {
            return Ok(());
        };
        if choice == 4 {
            return Ok(());
        }

        let res = match choice {
            0 => apply_gpu_action(ui, GpuVendor::Nvidia, true, log),
            1 => apply_gpu_action(ui, GpuVendor::Nvidia, false, log),
            2 => apply_gpu_action(ui, GpuVendor::Amd, true, log),
            3 => apply_gpu_action(ui, GpuVendor::Amd, false, log),
            _ => return Ok(()),
        };
        if let Err(err) = res {
            log.event("error", "gpu_failed", &format!("{err:#}"), json!({}))?;
            ui.text("Ошибка GPU", &format!("{err:#}"), &status)?;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::MockRegistry;

    fn seed_gpu(
        reg: &mut MockRegistry,
        pnp_id: &str,
        driver_idx: &str,
        desc: &str,
        service_enum_key: Option<&str>,
    ) {
        let enum_key = format!(r"{ENUM_PREFIX}\{pnp_id}");
        let driver = format!(r"{DISPLAY_CLASS_GUID}\{driver_idx}");
        let class_key = format!(r"{CLASS_PREFIX}\{driver}");
        reg.seed_key(Hive::Hklm, &enum_key);
        reg.seed(
            Hive::Hklm,
            &enum_key,
            "ClassGUID",
            RegValue::String(DISPLAY_CLASS_GUID.into()),
        );
        reg.seed(Hive::Hklm, &enum_key, "Driver", RegValue::String(driver));
        reg.seed_key(Hive::Hklm, &class_key);
        reg.seed(
            Hive::Hklm,
            &class_key,
            "DriverDesc",
            RegValue::String(desc.into()),
        );
        if let Some(svc_key) = service_enum_key {
            reg.seed_key(Hive::Hklm, svc_key);
            reg.seed(Hive::Hklm, svc_key, "Count", RegValue::Dword(1));
            reg.seed(Hive::Hklm, svc_key, "0", RegValue::String(pnp_id.into()));
        }
    }

    #[test]
    fn nvidia_and_amd_preset_counts_and_sdma_fix() {
        assert_eq!(NVIDIA_GPU_OPTIMIZE.len(), 69);
        assert_eq!(AMD_GPU_OPTIMIZE.len(), 120);

        let class_key = format!(r"{CLASS_PREFIX}\{DISPLAY_CLASS_GUID}\0000");
        let nv_opt = build_gpu_ops(GpuVendor::Nvidia, true, &class_key).unwrap();
        let nv_rev = build_gpu_ops(GpuVendor::Nvidia, false, &class_key).unwrap();
        assert_eq!(nv_opt.len(), 69);
        assert_eq!(nv_rev.len(), 69);

        let amd_opt = build_gpu_ops(GpuVendor::Amd, true, &class_key).unwrap();
        let amd_rev = build_gpu_ops(GpuVendor::Amd, false, &class_key).unwrap();
        assert_eq!(amd_opt.len(), 120);
        assert_eq!(amd_rev.len(), 121);

        let mut reg = MockRegistry::default();
        reg.seed_key(Hive::Hklm, &class_key);
        // Simulate legacy typo value present before revert.
        reg.seed(
            Hive::Hklm,
            &class_key,
            AMD_LEGACY_TYPO_NAME,
            RegValue::Dword(1),
        );

        let opt_report = apply_with_backup(&mut reg, "AMD Opt", &amd_opt, None).unwrap();
        assert_eq!(opt_report.failed, 0);
        assert_eq!(
            reg.read_value(Hive::Hklm, &class_key, "KMD_EnableAllSDMAEngines")
                .unwrap(),
            Some(RegValue::Dword(1))
        );

        let rev_report = apply_with_backup(&mut reg, "AMD Rev", &amd_rev, None).unwrap();
        assert_eq!(rev_report.failed, 0);
        assert_eq!(
            reg.read_value(Hive::Hklm, &class_key, "KMD_EnableAllSDMAEngines")
                .unwrap(),
            None
        );
        assert_eq!(
            reg.read_value(Hive::Hklm, &class_key, AMD_LEGACY_TYPO_NAME)
                .unwrap(),
            None
        );
    }

    #[test]
    fn rejects_invalid_or_guessed_class_keys() {
        assert!(build_gpu_ops(
            GpuVendor::Nvidia,
            true,
            r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}\000",
        )
        .is_err());
        assert!(build_gpu_ops(
            GpuVendor::Amd,
            true,
            r"SYSTEM\CurrentControlSet\Control\Class\{4d36e972-e325-11ce-bfc1-08002be10318}\0000",
        )
        .is_err());
    }

    #[test]
    fn discovers_targets_from_service_enum_and_pci_fallback() {
        let mut reg = MockRegistry::default();
        let nv_pnp = r"PCI\VEN_10DE&DEV_2684&SUBSYS_000010DE&REV_A1\4&1234&0&0008";
        seed_gpu(
            &mut reg,
            nv_pnp,
            "0000",
            "NVIDIA GeForce RTX 4090",
            Some(NV_ENUM_KEY),
        );

        let targets = discover_gpu_targets(&reg, None, Some(GpuVendor::Nvidia)).unwrap();
        assert_eq!(targets.len(), 1);
        assert_eq!(targets[0].vendor, GpuVendor::Nvidia);
        assert_eq!(targets[0].name, "NVIDIA GeForce RTX 4090");
        assert_eq!(
            targets[0].class_subkey,
            format!(r"{CLASS_PREFIX}\{DISPLAY_CLASS_GUID}\0000")
        );

        // Fallback scan via Enum\PCI when no service Enum exists.
        let mut pci_only = MockRegistry::default();
        let amd_pnp = r"PCI\VEN_1002&DEV_744C&SUBSYS_00001002&REV_C8\6&ABCD&0&0000";
        seed_gpu(
            &mut pci_only,
            amd_pnp,
            "0001",
            "AMD Radeon RX 7900 XTX",
            None,
        );

        let amd_targets = discover_gpu_targets(&pci_only, None, Some(GpuVendor::Amd)).unwrap();
        assert_eq!(amd_targets.len(), 1);
        assert_eq!(amd_targets[0].vendor, GpuVendor::Amd);
        assert_eq!(amd_targets[0].driver, format!(r"{DISPLAY_CLASS_GUID}\0001"));
    }

    #[test]
    fn create_key_false_fails_if_class_key_missing() {
        let mut reg = MockRegistry::default();
        let missing = format!(r"{CLASS_PREFIX}\{DISPLAY_CLASS_GUID}\0099");
        let ops = build_gpu_ops(GpuVendor::Nvidia, true, &missing).unwrap();
        let report = apply_with_backup(&mut reg, "Missing", &ops, None).unwrap();
        assert_eq!(report.failed, 69);
        assert!(!reg.key_exists(Hive::Hklm, &missing).unwrap());
    }

    #[test]
    fn gpu_selected_subset_and_live_inspection_work() {
        let class_key = format!(r"{CLASS_PREFIX}\{DISPLAY_CLASS_GUID}\0000");
        let mut reg = MockRegistry::default();
        reg.seed_key(Hive::Hklm, &class_key);
        reg.seed(
            Hive::Hklm,
            &class_key,
            "DriverVersion",
            RegValue::String("32.0.15.6636".into()),
        );
        reg.seed(
            Hive::Hklm,
            &class_key,
            "HardwareInformation.qwMemorySize",
            RegValue::Qword(8 * 1024 * 1024 * 1024),
        );

        let mut selected = HashSet::new();
        selected.insert("PowerMizerEnable".to_string());
        selected.insert("RMNvTelemetryCollection".to_string());

        let ops = build_gpu_ops_selected(GpuVendor::Nvidia, true, &class_key, &selected).unwrap();
        assert_eq!(ops.len(), 2);
        let report = apply_with_backup(&mut reg, "GPU Subset", &ops, None).unwrap();
        assert_eq!(report.created, 2);
        assert_eq!(report.verified, 2);
        assert_eq!(report.failed, 0);

        let target = GpuTarget {
            vendor: GpuVendor::Nvidia,
            name: "NVIDIA GeForce RTX 4060".into(),
            instance_id: r"PCI\VEN_10DE&DEV_2882\0".into(),
            driver: format!(r"{DISPLAY_CLASS_GUID}\0000"),
            class_subkey: class_key,
        };
        let details = inspect_gpu_adapter(&reg, &target);
        assert_eq!(details.summary.total, 69);
        assert_eq!(details.summary.applied, 2);
        assert_eq!(details.summary.not_applied, 67);
        assert_eq!(
            details.driver_version.as_deref(),
            Some("566.36 (32.0.15.6636)")
        );
        assert_eq!(details.vram_bytes, Some(8 * 1024 * 1024 * 1024));
    }

    #[test]
    fn all_nvidia_and_amd_keys_have_groups_descriptions_and_backup_rollback() {
        for vendor in [GpuVendor::Nvidia, GpuVendor::Amd] {
            let entries = gpu_entries(vendor);
            assert!(!entries.is_empty());
            for &(name, _) in entries {
                let _grp = classify_gpu_key(vendor, name);
                assert!(!gpu_key_description(vendor, name, true).is_empty());
                assert!(!gpu_key_description(vendor, name, false).is_empty());
            }
        }

        let class_key = format!(r"{CLASS_PREFIX}\{DISPLAY_CLASS_GUID}\0000");
        let mut reg = MockRegistry::default();
        reg.seed_key(Hive::Hklm, &class_key);
        let root =
            std::env::temp_dir().join(format!("exovance-studio-gpu-{}", uuid::Uuid::new_v4()));
        let backup_dir = root.join("logs").join("rust").join("s1");

        let mut selected = HashSet::new();
        for &(name, _) in NVIDIA_GPU_OPTIMIZE.iter().take(10) {
            selected.insert(name.to_string());
        }
        let ops = build_gpu_ops_selected(GpuVendor::Nvidia, true, &class_key, &selected).unwrap();
        let report = apply_with_backup(&mut reg, "GPU 10 Keys", &ops, Some(&backup_dir)).unwrap();
        assert_eq!(report.created, 10);
        assert_eq!(report.verified, 10);
        assert_eq!(report.failed, 0);
        assert!(report.verify_mismatches.is_empty());

        let target = GpuTarget {
            vendor: GpuVendor::Nvidia,
            name: "NVIDIA GeForce RTX 4060".into(),
            instance_id: r"PCI\VEN_10DE&DEV_2882\0".into(),
            driver: format!(r"{DISPLAY_CLASS_GUID}\0000"),
            class_subkey: class_key,
        };
        assert_eq!(inspect_gpu_adapter(&reg, &target).summary.applied, 10);

        let restore =
            crate::registry::restore_backup_file(&mut reg, report.backup_path.as_deref().unwrap())
                .unwrap();
        assert_eq!(restore.deleted, 10);
        assert_eq!(restore.failed, 0);
        assert_eq!(inspect_gpu_adapter(&reg, &target).summary.applied, 0);

        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn build_aware_mpo_and_directx_global_settings_work_for_25h2_and_26h2() {
        // Legacy Win11 24H2 (26100) uses Dwm\OverlayTestMode=5
        let mpo_24h2 = mpo_disable_ops_for_build(26100);
        assert_eq!(mpo_24h2.len(), 1);
        assert_eq!(mpo_24h2[0].subkey, DWM_KEY);
        assert_eq!(mpo_24h2[0].name, "OverlayTestMode");

        // Win11 25H2 (26200) and 26H2+ (26300 / 28000) use GraphicsDrivers\DisableOverlays=1
        for build in [26200u32, 26300, 28000] {
            let mpo_modern = mpo_disable_ops_for_build(build);
            assert_eq!(mpo_modern.len(), 2);
            assert_eq!(mpo_modern[0].subkey, GRAPHICS_DRIVERS_KEY);
            assert_eq!(mpo_modern[0].name, "DisableOverlays");
            assert_eq!(
                mpo_modern[0].action,
                crate::registry::RegAction::Set {
                    value: RegValue::Dword(1),
                    create_key: true,
                }
            );
            assert_eq!(mpo_modern[1].subkey, DWM_KEY);
            assert_eq!(
                mpo_modern[1].action,
                crate::registry::RegAction::DeleteValue
            );
        }

        // DirectXUserGlobalSettings token-preserving update
        let raw = "VRROptimizeEnable=1;AutoHDREnable=0;";
        let parsed = parse_directx_global_settings(Some(raw.into()));
        assert_eq!(parsed.vrr_optimize, Some(true));
        assert_eq!(parsed.auto_hdr, Some(false));
        assert_eq!(parsed.swap_effect_upgrade, None);

        let ops = set_directx_global_flag_ops(Some(raw), "SwapEffectUpgradeEnable", true);
        assert_eq!(ops.len(), 1);
        let crate::registry::RegAction::Set {
            value: RegValue::String(updated),
            ..
        } = ops[0].action.clone()
        else {
            panic!("expected string");
        };
        let reparsed = parse_directx_global_settings(Some(updated));
        assert_eq!(reparsed.vrr_optimize, Some(true));
        assert_eq!(reparsed.auto_hdr, Some(false));
        assert_eq!(reparsed.swap_effect_upgrade, Some(true));
    }
}
