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
use std::{
    fs::File,
    io::Read,
    path::{Path, PathBuf},
};

pub const NET_CLASS_KEY: &str =
    r"SYSTEM\CurrentControlSet\Control\Class\{4d36e972-e325-11ce-bfc1-08002be10318}";
pub const NDIS_PARAMS_KEY: &str = r"SYSTEM\CurrentControlSet\Services\NDIS\Parameters";

const NCF_VIRTUAL: u32 = 0x1;
const NCF_PHYSICAL: u32 = 0x4;
const IF_TYPE_ETHERNET_CSMACD: u32 = 6;
const MEDIA_UNSPECIFIED: u32 = 0;
const MEDIA_802_3: u32 = 14;
const BINARY_SCAN_LIMIT: usize = 1_048_576;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DriverStack {
    Unknown,
    Ndis,
    NetAdapterCx,
}

impl DriverStack {
    pub fn label(self) -> &'static str {
        match self {
            Self::Ndis => "NDIS",
            Self::Unknown => "—",
            Self::NetAdapterCx => "NetAdapterCx",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetworkMode {
    #[cfg_attr(not(windows), allow(dead_code))]
    ModerationOff,
    #[cfg_attr(not(windows), allow(dead_code))]
    ModerationOn,
    OriginalLlc,
    PowersavingOff,
    Revert,
}

impl NetworkMode {
    pub fn title(self) -> &'static str {
        match self {
            Self::ModerationOff => "Interrupt Moderation · Off",
            Self::ModerationOn => "Interrupt Moderation · On",
            Self::OriginalLlc => "Network: LLC CMD v2",
            Self::PowersavingOff => "Network: Powersaving Off Only",
            Self::Revert => "Network: Delete adapter preset and global NDIS values",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkAdapter {
    pub subkey_index: String,
    pub class_subkey: String,
    pub driver_desc: String,
    pub net_cfg_instance_id: String,
    pub component_id: String,
    pub service: String,
    pub driver_stack: DriverStack,
    pub driver_version: Option<String>,
    pub driver_date: Option<String>,
    pub provider_name: Option<String>,
    pub inf_path: Option<String>,
    pub sys_file: Option<String>,
    pub is_usb_or_rndis: bool,
    pub physical_media_type: Option<u32>,
    pub if_type: Option<u32>,
    pub characteristics: u32,
}

const POWERSAVING_STRINGS: &[(&str, &str)] = &[
    ("*DeviceSleepOnDisconnect", "0"),
    ("*WakeOnMagicPacket", "0"),
    ("*WakeOnPattern", "0"),
    ("*NicAutoPowerSaver", "0"),
    ("EEELinkAdvertisement", "0"),
    ("EnableModernStandby", "0"),
    ("EnablePowerManagement", "0"),
    ("EnablePME", "0"),
    ("ForceWakeFromMagicPacketOnModernStandby", "0"),
    ("WakeFromS5", "0"),
    ("WakeOn", "0"),
    ("WakeOnLink", "0"),
    ("LinkNegotiationProcess", "0"),
    ("WaitForValidPhyIDRead", "0"),
    ("WaitAutoNegComplete", "0"),
    ("SleepWhileWaiting", "0"),
    ("EnableETW", "0"),
    ("OBFFEnabled", "0"),
    ("ULPMode", "0"),
    ("I218DisablePLLShut", "1"),
    ("I218DisablePLLShutGiga", "1"),
    ("I219DisableK1Off", "1"),
    ("DisableDelayedPowerUp", "1"),
    ("*EEE", "0"),
    ("DisableIntelRST", "1"),
    ("ForceHostExitUlp", "1"),
    ("ForceLtrValue", "0"),
    ("EnableDisconnectedStandby", "0"),
    ("DMACoalescing", "0"),
    ("EnableWakeOnManagmentOnTCO", "0"),
    ("EnablePHYFlexibleSpeed", "0"),
    ("EnablePHYWakeUp", "0"),
    ("EnableD0PHYFlexibleSpeed", "0"),
    ("EnableSavePowerNow", "0"),
    ("AutoPowerSaveModeEnabled", "0"),
    ("SipsEnabled", "0"),
    ("WakeOnFastStartup", "0"),
    ("ReduceSpeedOnPowerDown", "0"),
    ("*EnableDynamicPowerGating", "0"),
    ("EnableD3ColdInS0", "0"),
    ("*SSIdleTimeout", "1"),
    ("*SSIdleTimeoutScreenOff", "1"),
    ("SSIdleTimeoutMS", "1"),
    ("LatencyToleranceReporting", "0"),
    ("*SelectiveSuspend", "0"),
    ("*IdleRestriction", "1"),
    ("AdvancedEEE", "0"),
    ("ASPM", "0"),
    ("CLKREQ", "0"),
    ("EEEPlus", "0"),
    ("EnableAspm", "0"),
    ("DynamicLTR", "0"),
    ("EnableGreenEthernet", "0"),
    ("GigaLite", "0"),
    ("PowerDownPll", "0"),
    ("PowerSavingMode", "0"),
    ("WolShutdownLinkSpeed", "2"),
    ("LTROBFF", "0"),
    ("S0MgcPkt", "0"),
    ("S5WakeOnLan", "0"),
];

const POWERSAVING_DWORDS: &[(&str, u32)] = &[
    ("HwOption", 0x00C0_0000),
    ("HwOptionV2", 0x0000_0004),
    ("HwOptionV3", 0x0004_0000),
];

const ORIGINAL_LLC_ADAPTER_STRINGS: &[(&str, &str)] = &[
    ("*EncapsulatedPacketTaskOffloadNvgre", "1"),
    ("*EncapsulatedPacketTaskOffloadVxlan", "1"),
    ("*EncapsulatedPacketTaskOffload", "1"),
    ("*IPChecksumOffloadIPv4", "3"),
    ("*LsoV1IPv4", "1"),
    ("*LsoV2IPv4", "1"),
    ("*LsoV2IPv6", "1"),
    ("*TCPChecksumOffloadIPv4", "3"),
    ("*TCPChecksumOffloadIPv6", "3"),
    ("*UDPChecksumOffloadIPv4", "3"),
    ("*UDPChecksumOffloadIPv6", "3"),
    ("*IPsecOffloadV1IPv4", "3"),
    ("*IPsecOffloadV2", "3"),
    ("*IPsecOffloadV2IPv4", "3"),
    ("*TCPConnectionOffloadIPv4", "1"),
    ("*TCPConnectionOffloadIPv6", "1"),
    ("*TCPUDPChecksumOffloadIPv4", "3"),
    ("*TCPUDPChecksumOffloadIPv6", "3"),
    ("*UsoIPv4", "1"),
    ("*UsoIPv6", "1"),
    ("TeredoOffload", "1"),
    ("*QoSOffload", "1"),
    ("*Rss", "1"),
    ("*NumRssQueues", "1"),
    ("RssV2", "1"),
    ("*VMQ", "0"),
    ("VMQSupported", "0"),
    ("*FlowControl", "0"),
    ("FecMode", "0"),
    ("*RscIPv4", "1"),
    ("*RscIPv6", "1"),
    ("ForceRscEnabled", "1"),
    ("*UdpRsc", "1"),
    ("*InterruptModeration", "0"),
    ("TxIntModeration", "0"),
    ("RxIntModeration", "0"),
    ("*JumboPacket", "1514"),
    ("DisableLLDP", "1"),
    ("*HeaderDataSplit", "1"),
    ("HDSplitAlways", "1"),
    ("*ReceiveBuffers", "4096"),
    ("StoreBadPackets", "0"),
    ("RecvCompletionMethod", "4"),
    ("AsyncReceiveIndicate", "2"),
    ("ThreadedDpcEnable", "0"),
    ("*TransmitBuffers", "4096"),
    ("DropHighlyFragmentedPacket", "1"),
    ("EnableCoalesce", "0"),
    ("TxThreadedDpcEnable", "0"),
    ("SendCompletionMethod", "2"),
    ("ThreadPoll", "200000"),
    ("*PacketCoalescing", "0"),
    ("*PacketDirect", "1"),
    ("*NdisPoll", "1"),
    ("*NetworkDirect", "0"),
    ("CongestionMonitoringEnable", "0"),
    ("*SRIOV", "0"),
];

const NDIS_PARAMETER_DWORDS: &[(&str, u32)] = &[
    ("DisableNDISWatchDog", 1),
    ("DisableNaps", 1),
    ("NoPauseOnSuspend", 1),
    ("DebugLoggingMode", 0),
    ("DisableWDIWatchdogForceBugcheck", 1),
    ("DisableReenumerationTimeoutBugcheck", 1),
    ("EnableNicAutoPowerSaverInSleepStudy", 0),
];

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

fn read_u32_flex(store: &impl RegStore, subkey: &str, name: &str) -> Option<u32> {
    match store.read_value(Hive::Hklm, subkey, name) {
        Ok(Some(RegValue::Dword(v))) => Some(v),
        Ok(Some(RegValue::String(s) | RegValue::ExpandString(s))) => {
            let trimmed = s.trim();
            if let Some(hex) = trimmed
                .strip_prefix("0x")
                .or_else(|| trimmed.strip_prefix("0X"))
            {
                u32::from_str_radix(hex, 16).ok()
            } else {
                trimmed.parse::<u32>().ok()
            }
        }
        _ => None,
    }
}

fn is_four_digit_subkey(name: &str) -> bool {
    name.len() == 4 && name.bytes().all(|b| b.is_ascii_digit())
}

/// Resolves a driver service `ImagePath` string into a normalized filesystem path.
pub fn resolve_driver_image_path(image_path: &str, system_root: &str) -> PathBuf {
    let mut resolved = image_path.trim().to_string();
    if resolved.is_empty() {
        return PathBuf::new();
    }

    if let Some(rest) = resolved.strip_prefix('"') {
        if let Some(end) = rest.find('"') {
            resolved = rest[..end].to_string();
        }
    } else if let Some(idx) = resolved.to_ascii_lowercase().find(".sys") {
        resolved.truncate(idx + 4);
    } else if let Some(first) = resolved.split_whitespace().next() {
        resolved = first.to_string();
    }

    let root = system_root.trim_end_matches(['\\', '/']);
    let lower = resolved.to_ascii_lowercase();
    if lower.starts_with(r"\systemroot\") || lower.starts_with("/systemroot/") {
        resolved = format!("{root}{}", &resolved[11..]);
    } else if lower.starts_with(r"\??\") {
        resolved = resolved[4..].to_string();
    } else if lower.starts_with(r"system32\") || lower.starts_with("system32/") {
        resolved = format!(r"{root}\{resolved}");
    } else if lower.contains("%systemroot%") {
        let mut out = String::with_capacity(resolved.len());
        let mut pos = 0;
        let bytes = resolved.as_bytes();
        while pos < bytes.len() {
            if resolved
                .get(pos..pos + 12)
                .is_some_and(|s| s.eq_ignore_ascii_case("%systemroot%"))
            {
                out.push_str(root);
                pos += 12;
            } else {
                let ch = resolved[pos..].chars().next().unwrap_or_default();
                out.push(ch);
                pos += ch.len_utf8();
            }
        }
        resolved = out;
    }

    PathBuf::from(resolved)
}

/// A bounded hint, not proof of the active stack. Missing metadata must not
/// silently classify the device as a legacy NDIS driver.
pub fn detect_driver_stack_from_bytes(bytes: &[u8]) -> DriverStack {
    let bytes = &bytes[..bytes.len().min(BINARY_SCAN_LIMIT)];
    let has = |needle: &[u8]| {
        bytes
            .windows(needle.len())
            .any(|part| part.eq_ignore_ascii_case(needle))
    };
    if has(b"netadaptercx") || has(b"netadapter_wdf") {
        DriverStack::NetAdapterCx
    } else if has(b"ndis.sys") || has(b"ndisminiport") || has(b"ndis_miniport") || has(b"ndis680") {
        DriverStack::Ndis
    } else {
        DriverStack::Unknown
    }
}

pub fn detect_driver_stack_from_file(path: &Path) -> DriverStack {
    let Ok(file) = File::open(path) else {
        return DriverStack::Unknown;
    };
    let mut buf = Vec::with_capacity(65_536);
    if file
        .take(BINARY_SCAN_LIMIT as u64)
        .read_to_end(&mut buf)
        .is_err()
    {
        return DriverStack::Unknown;
    }
    detect_driver_stack_from_bytes(&buf)
}

fn is_wired_ethernet_adapter(
    characteristics: u32,
    if_type: Option<u32>,
    physical_media: Option<u32>,
) -> bool {
    if (characteristics & NCF_PHYSICAL) == 0 || (characteristics & NCF_VIRTUAL) != 0 {
        return false;
    }
    if if_type.is_some_and(|v| v != IF_TYPE_ETHERNET_CSMACD) {
        return false;
    }
    if physical_media.is_some_and(|v| v != MEDIA_802_3 && v != MEDIA_UNSPECIFIED) {
        return false;
    }
    if_type == Some(IF_TYPE_ETHERNET_CSMACD) || physical_media == Some(MEDIA_802_3)
}

/// Discovers physical Wired Ethernet adapters directly from the network class registry tree.
pub fn discover_wired_adapters(store: &impl RegStore) -> Result<Vec<NetworkAdapter>> {
    if !store.key_exists(Hive::Hklm, NET_CLASS_KEY)? {
        return Ok(Vec::new());
    }
    let mut subkeys = store.enum_subkeys(Hive::Hklm, NET_CLASS_KEY)?;
    subkeys.sort();

    let system_root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    let mut adapters = Vec::new();

    for sub in subkeys {
        if !is_four_digit_subkey(&sub) {
            continue;
        }
        let class_subkey = format!(r"{NET_CLASS_KEY}\{sub}");
        let Some(characteristics) = read_u32_flex(store, &class_subkey, "Characteristics") else {
            continue;
        };
        let if_type = read_u32_flex(store, &class_subkey, "*IfType");
        let physical_media_type = read_u32_flex(store, &class_subkey, "*PhysicalMediaType");
        if !is_wired_ethernet_adapter(characteristics, if_type, physical_media_type) {
            continue;
        }

        let Some(driver_desc) = read_string(store, &class_subkey, "DriverDesc") else {
            continue;
        };
        let Some(net_cfg_instance_id) = read_string(store, &class_subkey, "NetCfgInstanceId")
        else {
            continue;
        };
        let component_id = read_string(store, &class_subkey, "ComponentId").unwrap_or_default();

        let ndi_key = format!(r"{class_subkey}\Ndi");
        let service = read_string(store, &ndi_key, "Service")
            .map(|s| s.trim_end_matches('.').trim().to_string())
            .unwrap_or_default();

        let (driver_stack, sys_file) = if service.is_empty() {
            (DriverStack::Unknown, None)
        } else {
            let svc_key = format!(r"SYSTEM\CurrentControlSet\Services\{service}");
            let image_path = read_string(store, &svc_key, "ImagePath").unwrap_or_default();
            let resolved = resolve_driver_image_path(&image_path, &system_root);
            let sys = resolved
                .file_name()
                .and_then(|n| n.to_str())
                .map(str::to_string);
            (detect_driver_stack_from_file(&resolved), sys)
        };
        let driver_version = read_string(store, &class_subkey, "DriverVersion");
        let driver_date = read_string(store, &class_subkey, "DriverDate");
        let provider_name = read_string(store, &class_subkey, "ProviderName");
        let inf_path = read_string(store, &class_subkey, "InfPath");
        let desc_clean = model::clean(&driver_desc);
        let desc_lc = desc_clean.to_ascii_lowercase();
        let comp_lc = component_id.to_ascii_lowercase();
        let is_usb_or_rndis = desc_lc.contains("remote ndis")
            || desc_lc.contains("rndis")
            || comp_lc.starts_with("usb\\");

        adapters.push(NetworkAdapter {
            subkey_index: sub,
            class_subkey,
            driver_desc: desc_clean,
            net_cfg_instance_id,
            component_id,
            service,
            driver_stack,
            driver_version,
            driver_date,
            provider_name,
            inf_path,
            sys_file,
            is_usb_or_rndis,
            physical_media_type,
            if_type,
            characteristics,
        });
    }

    // Put primary PCIe wired Ethernet adapters before USB / Remote NDIS tethering devices.
    adapters.sort_by_key(|a| (a.is_usb_or_rndis, a.subkey_index.clone()));

    Ok(adapters)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IntelWifiAdapter {
    pub subkey_index: String,
    pub class_subkey: String,
    pub driver_desc: String,
    pub roam_current: Option<String>,
    pub roam_low_value: Option<String>,
    pub roam_default_value: Option<String>,
    pub bg_scan_key: Option<String>,
    pub bg_scan_current: Option<String>,
}

impl IntelWifiAdapter {
    pub fn is_reduced(&self) -> bool {
        self.roam_low_value
            .as_deref()
            .is_some_and(|low| self.roam_current.as_deref() == Some(low))
    }
}

/// Discovers physical Intel Wi-Fi adapters (*IfType == 71) whose installed INF
/// exposes RoamAggressiveness in Ndi\Params. Never guesses unsupported keys.
pub fn discover_intel_wifi_adapters(store: &impl RegStore) -> Vec<IntelWifiAdapter> {
    let Ok(subkeys) = store.enum_subkeys(Hive::Hklm, NET_CLASS_KEY) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for sub in subkeys {
        if !is_four_digit_subkey(&sub) {
            continue;
        }
        let class_subkey = format!(r"{NET_CLASS_KEY}\{sub}");
        let characteristics = read_u32_flex(store, &class_subkey, "Characteristics").unwrap_or(0);
        if (characteristics & NCF_PHYSICAL) == 0 || (characteristics & NCF_VIRTUAL) != 0 {
            continue;
        }
        let if_type = read_u32_flex(store, &class_subkey, "*IfType");
        if if_type != Some(71) {
            continue;
        }
        let Some(desc) = read_string(store, &class_subkey, "DriverDesc") else {
            continue;
        };
        if !desc.to_ascii_lowercase().contains("intel") {
            continue;
        }
        let roam_enum = format!(r"{class_subkey}\Ndi\Params\RoamAggressiveness\enum");
        let roam_low_value = if read_string(store, &roam_enum, "1").is_some() {
            Some("1".to_owned())
        } else if read_string(store, &roam_enum, "0").is_some() {
            Some("0".to_owned())
        } else {
            None
        };
        let roam_default_value = read_string(
            store,
            &format!(r"{class_subkey}\Ndi\Params\RoamAggressiveness"),
            "default",
        )
        .or_else(|| Some("3".to_owned()));
        let roam_current = read_string(store, &class_subkey, "RoamAggressiveness");

        let mut bg_scan_key = None;
        let mut bg_scan_current = None;
        for cand in ["BgScanDisabled", "BGScan"] {
            if store
                .key_exists(Hive::Hklm, &format!(r"{class_subkey}\Ndi\Params\{cand}"))
                .unwrap_or(false)
            {
                bg_scan_key = Some(cand.to_owned());
                bg_scan_current = read_string(store, &class_subkey, cand);
                break;
            }
        }
        if roam_low_value.is_some() {
            out.push(IntelWifiAdapter {
                subkey_index: sub,
                class_subkey,
                driver_desc: desc,
                roam_current,
                roam_low_value,
                roam_default_value,
                bg_scan_key,
                bg_scan_current,
            });
        }
    }
    out.sort_by(|a, b| a.subkey_index.cmp(&b.subkey_index));
    out
}

pub fn intel_wifi_low_scan_ops(adapter: &IntelWifiAdapter, reduce: bool) -> Vec<RegEntrySpec> {
    let mut ops = Vec::new();
    let target_roam = if reduce {
        adapter.roam_low_value.as_deref()
    } else {
        adapter.roam_default_value.as_deref()
    };
    if let Some(val) = target_roam {
        ops.push(RegEntrySpec::sz(
            Hive::Hklm,
            &adapter.class_subkey,
            "RoamAggressiveness",
            val,
            false,
        ));
    }
    if let Some(bg_key) = &adapter.bg_scan_key {
        // BgScanDisabled: "1" disables scanning, "0" enables.
        // BGScan: "0" disables scanning, "1" enables.
        let val = if bg_key.eq_ignore_ascii_case("BgScanDisabled") {
            if reduce {
                "1"
            } else {
                "0"
            }
        } else if reduce {
            "0"
        } else {
            "1"
        };
        ops.push(RegEntrySpec::sz(
            Hive::Hklm,
            &adapter.class_subkey,
            bg_key,
            val,
            false,
        ));
    }
    ops
}

const INTERRUPT_MODERATION: &str = "*InterruptModeration";

/// A previous full preset can leave a synthetic value even on unsupported
/// adapters. Only expose a switch if the installed INF advertises both
/// options and its configured REG_SZ value is readable and unambiguous.
/// This is configuration, not a measurement of hardware interrupt rates.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn moderation_state_with_store(
    store: &impl RegStore,
    adapter: &NetworkAdapter,
) -> Option<bool> {
    if adapter.is_usb_or_rndis || !is_four_digit_subkey(&adapter.subkey_index) {
        return None;
    }
    let key = format!(r"{NET_CLASS_KEY}\{}", adapter.subkey_index);
    if !key.eq_ignore_ascii_case(&adapter.class_subkey)
        || !read_string(store, &key, "NetCfgInstanceId")?
            .eq_ignore_ascii_case(&adapter.net_cfg_instance_id)
    {
        return None;
    }
    let info = format!(r"{key}\Ndi\Params\{INTERRUPT_MODERATION}");
    if !read_string(store, &info, "type")?.eq_ignore_ascii_case("enum") {
        return None;
    }
    let options = format!(r"{info}\enum");
    read_string(store, &options, "0")?;
    read_string(store, &options, "1")?;
    match store
        .read_value(Hive::Hklm, &key, INTERRUPT_MODERATION)
        .ok()??
    {
        RegValue::String(value) if value == "0" => Some(false),
        RegValue::String(value) if value == "1" => Some(true),
        _ => None,
    }
}

/// Recheck support and the value behind the toggle after confirmation. A
/// stale card must not turn a no-op into a misleading successful change.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn moderation_change_is_valid(
    store: &impl RegStore,
    adapters: &[NetworkAdapter],
    mode: NetworkMode,
) -> bool {
    let desired = match mode {
        NetworkMode::ModerationOff => false,
        NetworkMode::ModerationOn => true,
        _ => return true,
    };
    matches!(adapters, [adapter] if moderation_state_with_store(store,adapter) == Some(!desired))
}

fn push_powersaving_ops(ops: &mut Vec<RegEntrySpec>, class_subkey: &str) {
    for &(name, val) in POWERSAVING_STRINGS {
        ops.push(RegEntrySpec::sz(Hive::Hklm, class_subkey, name, val, false));
    }
    for &(name, val) in POWERSAVING_DWORDS {
        ops.push(RegEntrySpec::dword(
            Hive::Hklm,
            class_subkey,
            name,
            val,
            false,
        ));
    }
}

fn push_ndis_ops(ops: &mut Vec<RegEntrySpec>) {
    for &(name, val) in NDIS_PARAMETER_DWORDS {
        ops.push(RegEntrySpec::dword(
            Hive::Hklm,
            NDIS_PARAMS_KEY,
            name,
            val,
            true,
        ));
    }
}

/// Builds the registry operations for the chosen network mode across all target adapters.
pub fn build_network_ops(adapters: &[NetworkAdapter], mode: NetworkMode) -> Vec<RegEntrySpec> {
    let mut ops = Vec::new();
    if adapters.is_empty() {
        return ops;
    }

    match mode {
        NetworkMode::ModerationOff | NetworkMode::ModerationOn => {
            if let [adapter] = adapters {
                if !adapter.is_usb_or_rndis {
                    ops.push(RegEntrySpec::sz(
                        Hive::Hklm,
                        &adapter.class_subkey,
                        INTERRUPT_MODERATION,
                        if mode == NetworkMode::ModerationOn {
                            "1"
                        } else {
                            "0"
                        },
                        false,
                    ));
                }
            }
        }
        NetworkMode::OriginalLlc => {
            push_ndis_ops(&mut ops);
            for adapter in adapters {
                for &(name, val) in ORIGINAL_LLC_ADAPTER_STRINGS {
                    ops.push(RegEntrySpec::sz(
                        Hive::Hklm,
                        &adapter.class_subkey,
                        name,
                        val,
                        false,
                    ));
                }
            }
        }
        NetworkMode::PowersavingOff => {
            for adapter in adapters {
                push_powersaving_ops(&mut ops, &adapter.class_subkey);
            }
        }
        NetworkMode::Revert => {
            for &(name, _) in NDIS_PARAMETER_DWORDS {
                ops.push(RegEntrySpec::delete(Hive::Hklm, NDIS_PARAMS_KEY, name));
            }
            for adapter in adapters {
                for &(name, _) in ORIGINAL_LLC_ADAPTER_STRINGS {
                    ops.push(RegEntrySpec::delete(
                        Hive::Hklm,
                        &adapter.class_subkey,
                        name,
                    ));
                }
                for &(name, _) in POWERSAVING_STRINGS {
                    ops.push(RegEntrySpec::delete(
                        Hive::Hklm,
                        &adapter.class_subkey,
                        name,
                    ));
                }
                for &(name, _) in POWERSAVING_DWORDS {
                    ops.push(RegEntrySpec::delete(
                        Hive::Hklm,
                        &adapter.class_subkey,
                        name,
                    ));
                }
            }
        }
    }

    ops
}

fn format_adapter_overview(adapters: &[NetworkAdapter]) -> String {
    adapters
        .iter()
        .map(|a| {
            format!(
                "{} [{} | {}]",
                a.driver_desc,
                a.driver_stack.label(),
                a.subkey_index
            )
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn apply_network_mode(
    ui: &mut Ui,
    mode: NetworkMode,
    log: &mut Journal,
    expected: &[NetworkAdapter],
) -> Result<()> {
    let mut store = WindowsRegistry::new();
    let adapters: Vec<_> = discover_wired_adapters(&store)?
        .into_iter()
        .filter(|a| !a.is_usb_or_rndis)
        .collect();
    if adapters.is_empty() {
        bail!("Физические проводные Ethernet-адаптеры не найдены.");
    }

    if adapters != expected {
        bail!("Изменился список сетевых адаптеров. Проверьте устройства ещё раз.");
    }
    let ops = build_network_ops(&adapters, mode);
    if ops.is_empty() || !moderation_change_is_valid(&store, &adapters, mode) {
        bail!("Нельзя подтвердить поддержку параметра или его текущее значение. Обновите список.");
    }
    let status = format!("Ошибок: {} · замечаний: {}", log.errors, log.warnings);

    let report = apply_with_backup(&mut store, mode.title(), &ops, Some(&log.directory))?;
    let summary = format_apply_summary(&report);
    log.output(&summary)?;

    let level = if report.failed > 0 { "warning" } else { "info" };
    log.event(
        level,
        "network_applied",
        mode.title(),
        json!({
            "adapters": adapters.iter().map(|a| json!({
                "name": a.driver_desc,
                "service": a.service,
                "net_cfg_instance_id": a.net_cfg_instance_id,
                "component_id": a.component_id,
                "if_type": a.if_type,
                "physical_media_type": a.physical_media_type,
                "characteristics": a.characteristics,
            })).collect::<Vec<_>>(),
            "total": report.total,
            "created": report.created,
            "updated": report.updated,
            "deleted": report.deleted,
            "unchanged": report.unchanged,
            "failed": report.failed,
            "backup": report.backup_path,
        }),
    )?;
    ui.text(mode.title(), &summary, &status)?;
    Ok(())
}

pub fn run_network_menu(ui: &mut Ui, _root: &Path, log: &mut Journal) -> Result<()> {
    loop {
        let store = WindowsRegistry::new();
        let adapters: Vec<_> = discover_wired_adapters(&store)
            .unwrap_or_default()
            .into_iter()
            .filter(|a| !a.is_usb_or_rndis)
            .collect();
        let title = if adapters.is_empty() {
            "Network - проводной Ethernet не найден".into()
        } else {
            format!("Network - {}", format_adapter_overview(&adapters))
        };
        let status = format!("Ошибок: {} · замечаний: {}", log.errors, log.warnings);

        let mut entries = vec![
            Entry::action(0, "LLC CMD v2", "llc"),
            Entry::action(1, "Powersaving Off Only", "powersaving"),
            Entry::action(2, "Delete adapter preset and global NDIS values", "revert"),
            Entry::action(3, "Back", "back"),
        ];
        entries[0].help = Help {
            summary: "Точный перенос пресета Network Optimization из Low-Latency-Corp-Menu v2.".into(),
            effect: "Записывает 57 параметров адаптера (включая *UdpRsc=1, *RscIPv4=1) и 7 DWORD в NDIS\\Parameters.".into(),
            r#where: format!(r"HKLM\{NET_CLASS_KEY}\NNNN и {NDIS_PARAMS_KEY}"),
            recommendation: "Используй для 1:1 совместимости со старым скриптом v2.".into(),
            ..Default::default()
        };
        entries[1].help = Help {
            summary: "Отключение только энергосбережения сетевого адаптера.".into(),
            effect:
                "Записывает 60 строковых параметров и 3 DWORD HwOption* в ключ класса адаптера."
                    .into(),
            r#where: format!(r"HKLM\{NET_CLASS_KEY}\NNNN"),
            recommendation: "Отключает EEE, Green Ethernet, Wake-on-LAN и Selective Suspend."
                .into(),
            ..Default::default()
        };
        entries[2].help = Help {
            summary: "Удаляет все параметры сети, записанные пресетом LLC и настройками питания.".into(),
            effect: "Удаляет 120 параметров адаптера и 7 DWORD в NDIS\\Parameters; значения по умолчанию не подставляются.".into(),
            r#where: format!(r"HKLM\{NET_CLASS_KEY}\NNNN · JSON-бэкап: {}", log.directory.display()),
            recommendation: "Также можно восстановить прежние значения из JSON-бэкапа в папке журнала.".into(),
            ..Default::default()
        };

        let Some(choice) = ui.choose(&title, &entries, &status)? else {
            return Ok(());
        };
        if choice == 3 {
            return Ok(());
        }

        let mode = match choice {
            0 => NetworkMode::OriginalLlc,
            1 => NetworkMode::PowersavingOff,
            2 => NetworkMode::Revert,
            _ => return Ok(()),
        };
        let warning = match mode {
            NetworkMode::ModerationOff | NetworkMode::ModerationOn => {
                "Может потребоваться перезапуск сетевого адаптера."
            }
            NetworkMode::OriginalLlc => "Изменятся общие параметры NDIS. Возможен разрыв связи.",
            NetworkMode::PowersavingOff => "Будут отключены энергосбережение и Wake-on-LAN.",
            NetworkMode::Revert => {
                "Будут удалены и параметры драйвера. Это не восстановление из копии."
            }
        };
        let confirmation = [
            Entry::action(0, "Отмена", "cancel"),
            Entry::action(
                1,
                &format!(
                    "{} · все проводные адаптеры ({})",
                    mode.title(),
                    adapters.len()
                ),
                "apply",
            ),
        ];
        if adapters.is_empty() {
            ui.text("Сеть", "Подходящих адаптеров нет.", &status)?;
            continue;
        }
        if ui.choose(&title, &confirmation, warning)? != Some(1) {
            continue;
        }
        if let Err(err) = apply_network_mode(ui, mode, log, &adapters) {
            log.event("error", "network_failed", &format!("{err:#}"), json!({}))?;
            ui.text("Ошибка сети", &format!("{err:#}"), &status)?;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::MockRegistry;

    fn seed_adapter(
        reg: &mut MockRegistry,
        slot: &str,
        desc: &str,
        chars: u32,
        if_type: Option<u32>,
        phys_media: Option<u32>,
    ) -> String {
        let key = format!(r"{NET_CLASS_KEY}\{slot}");
        reg.seed_key(Hive::Hklm, &key);
        reg.seed(
            Hive::Hklm,
            &key,
            "DriverDesc",
            RegValue::String(desc.into()),
        );
        reg.seed(
            Hive::Hklm,
            &key,
            "NetCfgInstanceId",
            RegValue::String(format!("{{00000000-0000-0000-0000-00000000{slot}}}")),
        );
        reg.seed(Hive::Hklm, &key, "Characteristics", RegValue::Dword(chars));
        if let Some(v) = if_type {
            reg.seed(Hive::Hklm, &key, "*IfType", RegValue::Dword(v));
        }
        if let Some(v) = phys_media {
            reg.seed(
                Hive::Hklm,
                &key,
                "*PhysicalMediaType",
                RegValue::String(v.to_string()),
            );
        }
        key
    }

    #[test]
    fn realtek_moderation_requires_driver_support_and_rechecks_after_reload() {
        let mut reg = MockRegistry::default();
        reg.seed_key(Hive::Hklm, NET_CLASS_KEY);
        let key = seed_adapter(
            &mut reg,
            "0002",
            "Realtek PCIe GbE",
            0x84,
            Some(6),
            Some(14),
        );
        let adapters = discover_wired_adapters(&reg).unwrap();
        let adapter = &adapters[0];
        let off = NetworkMode::ModerationOff;
        let on = NetworkMode::ModerationOn;
        reg.seed(
            Hive::Hklm,
            &key,
            INTERRUPT_MODERATION,
            RegValue::String("1".into()),
        );
        // Presence of a lone keyword is not proof of driver support.
        assert!(!moderation_change_is_valid(&reg, &adapters, off));
        let info = format!(r"{key}\Ndi\Params\{INTERRUPT_MODERATION}");
        reg.seed(Hive::Hklm, &info, "type", RegValue::String("Enum".into()));
        let options = format!(r"{info}\enum");
        reg.seed(
            Hive::Hklm,
            &options,
            "0",
            RegValue::String("Disabled".into()),
        );
        assert_eq!(moderation_state_with_store(&reg, adapter), None);
        reg.seed(
            Hive::Hklm,
            &options,
            "1",
            RegValue::String("Enabled".into()),
        );
        assert!(moderation_change_is_valid(&reg, &adapters, off));
        assert!(!moderation_change_is_valid(&reg, &adapters, on));
        let ops = build_network_ops(&adapters, off);
        assert_eq!(
            ops,
            vec![RegEntrySpec::sz(
                Hive::Hklm,
                &key,
                INTERRUPT_MODERATION,
                "0",
                false
            )]
        );
        assert_eq!(
            apply_with_backup(&mut reg, "N03", &ops, None)
                .unwrap()
                .verified,
            1
        );
        assert_eq!(moderation_state_with_store(&reg, adapter), Some(false));
        assert!(moderation_change_is_valid(&reg, &adapters, on));
        // A simulated driver reset is visible on the next read. Never
        // reapply automatically or report a stale cached toggle.
        reg.seed(
            Hive::Hklm,
            &key,
            INTERRUPT_MODERATION,
            RegValue::String("1".into()),
        );
        assert_eq!(moderation_state_with_store(&reg, adapter), Some(true));
        assert!(!moderation_change_is_valid(&reg, &adapters, on));
        reg.seed(Hive::Hklm, &key, INTERRUPT_MODERATION, RegValue::Dword(1));
        assert_eq!(moderation_state_with_store(&reg, adapter), None);
        reg.seed(
            Hive::Hklm,
            &key,
            INTERRUPT_MODERATION,
            RegValue::String("1".into()),
        );
        reg.seed(
            Hive::Hklm,
            &key,
            "NetCfgInstanceId",
            RegValue::String("another adapter".into()),
        );
        assert_eq!(moderation_state_with_store(&reg, adapter), None);
        let mut usb = adapter.clone();
        usb.is_usb_or_rndis = true;
        assert!(build_network_ops(&[usb], on).is_empty());
        assert!(build_network_ops(&[adapter.clone(), adapter.clone()], off).is_empty());
    }

    #[test]
    fn power_saving_values_match_both_cmd_menus() {
        use std::collections::BTreeMap;
        fn table<'a>(cmd: &'a str, marker: &str) -> BTreeMap<&'a str, &'a str> {
            cmd.split_once(marker)
                .unwrap()
                .1
                .split_once('}')
                .unwrap()
                .0
                .lines()
                .filter(|line| !line.trim().is_empty())
                .map(|line| {
                    let (key, value) = line.trim().split_once(" = ").unwrap();
                    (key.trim_matches('\''), value.trim_matches('\''))
                })
                .collect()
        }
        for cmd in [
            include_str!("../../Low-Latency-Corp-Menu_v2.cmd"),
            include_str!("../../Low-Latency-Corp-Menu_SPI_24H2_VisualizationFix.cmd"),
        ] {
            let strings = table(cmd, "$stringValues = [ordered]@{");
            assert_eq!(strings, POWERSAVING_STRINGS.iter().copied().collect());
            let dwords = table(cmd, "$dwordValues = [ordered]@{");
            assert_eq!(dwords.len(), POWERSAVING_DWORDS.len());
            for &(key, wanted) in POWERSAVING_DWORDS {
                let hex = dwords[key].strip_prefix("[uint32]0x").unwrap();
                assert_eq!(u32::from_str_radix(hex, 16).unwrap(), wanted);
            }
        }
    }

    #[test]
    fn unspecified_media_alone_does_not_identify_ethernet() {
        assert!(!is_wired_ethernet_adapter(
            NCF_PHYSICAL,
            None,
            Some(MEDIA_UNSPECIFIED)
        ));
        assert!(is_wired_ethernet_adapter(
            NCF_PHYSICAL,
            Some(6),
            Some(MEDIA_UNSPECIFIED)
        ));
    }

    #[test]
    fn discovers_only_physical_wired_ethernet_adapters() {
        let mut reg = MockRegistry::default();
        reg.seed_key(Hive::Hklm, NET_CLASS_KEY);

        // 0000: physical wired Ethernet -> included
        seed_adapter(
            &mut reg,
            "0000",
            "Intel(R) Ethernet Controller I226-V",
            0x84,
            Some(6),
            Some(14),
        );
        // 0001: physical Wi-Fi (IfType 71, PhysicalMedia 9) -> skipped
        seed_adapter(
            &mut reg,
            "0001",
            "Intel(R) Wi-Fi 6E AX211",
            0x84,
            Some(71),
            Some(9),
        );
        // 0002: virtual adapter (NCF_VIRTUAL = 0x1) -> skipped
        seed_adapter(
            &mut reg,
            "0002",
            "Hyper-V Virtual Ethernet Adapter",
            0x1 | 0x4,
            Some(6),
            Some(14),
        );
        // 0003: physical wired Ethernet with PhysicalMediaType = 0 -> included
        seed_adapter(
            &mut reg,
            "0003",
            "Realtek Gaming 2.5GbE Family Controller",
            0x4,
            Some(6),
            Some(0),
        );

        let found = discover_wired_adapters(&reg).unwrap();
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].subkey_index, "0000");
        assert_eq!(found[1].subkey_index, "0003");
        assert_eq!(found[0].driver_stack, DriverStack::Unknown);
    }

    #[test]
    fn missing_and_ambiguous_driver_evidence_stays_unknown() {
        assert_eq!(
            detect_driver_stack_from_file(Path::new("")),
            DriverStack::Unknown
        );
        assert_eq!(
            detect_driver_stack_from_bytes(b"Generic NetAdapter utility"),
            DriverStack::Unknown
        );
        assert_eq!(
            detect_driver_stack_from_bytes(b"NDIS.sys NetAdapterCx.sys"),
            DriverStack::NetAdapterCx
        );
    }

    #[test]
    fn detects_ndis_vs_netadaptercx_from_binary_bytes_and_paths() {
        assert_eq!(
            detect_driver_stack_from_bytes(b"MZ\x00\x00e1d68x64.sys\x00ndis.sys"),
            DriverStack::Ndis
        );
        assert_eq!(
            detect_driver_stack_from_bytes(b"MZ\x00\x00rtcx21x64\x00NetAdapterCx.sys"),
            DriverStack::NetAdapterCx
        );
        assert_eq!(
            detect_driver_stack_from_bytes(b"\xff\x00NETADAPTER_WDF\x00"),
            DriverStack::NetAdapterCx
        );

        let p1 = resolve_driver_image_path(
            r"\SystemRoot\System32\drivers\e2fnexpress.sys",
            r"C:\Windows",
        );
        assert_eq!(
            p1,
            PathBuf::from(r"C:\Windows\System32\drivers\e2fnexpress.sys")
        );
        let p2 = resolve_driver_image_path(
            r#""%SystemRoot%\System32\drivers\rt25cx21x64.sys" /arg"#,
            r"C:\Windows",
        );
        assert_eq!(
            p2,
            PathBuf::from(r"C:\Windows\System32\drivers\rt25cx21x64.sys")
        );
    }

    #[test]
    fn llc_keeps_rsc_and_uso_enabled_and_power_changes_separate() {
        assert_eq!(POWERSAVING_STRINGS.len(), 60);
        assert_eq!(POWERSAVING_DWORDS.len(), 3);
        assert_eq!(ORIGINAL_LLC_ADAPTER_STRINGS.len(), 57);
        assert_eq!(NDIS_PARAMETER_DWORDS.len(), 7);

        let mut reg = MockRegistry::default();
        reg.seed_key(Hive::Hklm, NET_CLASS_KEY);
        let nic_key = seed_adapter(
            &mut reg,
            "0000",
            "Realtek PCIe 2.5GbE",
            0x84,
            Some(6),
            Some(14),
        );
        let adapters = discover_wired_adapters(&reg).unwrap();

        let ps = build_network_ops(&adapters, NetworkMode::PowersavingOff);
        assert_eq!(ps.len(), 63);
        assert_eq!(
            apply_with_backup(&mut reg, "power", &ps, None)
                .unwrap()
                .failed,
            0
        );
        assert_eq!(
            reg.read_value(Hive::Hklm, &nic_key, "*UdpRsc").unwrap(),
            None
        );
        let llc_ops = build_network_ops(&adapters, NetworkMode::OriginalLlc);
        assert_eq!(llc_ops.len(), 64);
        let r2 = apply_with_backup(&mut reg, "LLC", &llc_ops, None).unwrap();
        assert_eq!(r2.failed, 0);
        for name in ["*RscIPv4", "*RscIPv6", "*UsoIPv4", "*UsoIPv6", "*Rss"] {
            assert_eq!(
                reg.read_value(Hive::Hklm, &nic_key, name).unwrap(),
                Some(RegValue::String("1".into()))
            );
        }
        assert_eq!(
            reg.read_value(Hive::Hklm, &nic_key, "HwOption").unwrap(),
            Some(RegValue::Dword(0x00C0_0000))
        );
        assert_eq!(
            reg.read_value(Hive::Hklm, &nic_key, "*UdpRsc").unwrap(),
            Some(RegValue::String("1".into()))
        );

        let revert_ops = build_network_ops(&adapters, NetworkMode::Revert);
        assert_eq!(revert_ops.len(), 127);
        let r3 = apply_with_backup(&mut reg, "Revert", &revert_ops, None).unwrap();
        assert_eq!(r3.failed, 0);
        assert_eq!(
            reg.read_value(Hive::Hklm, &nic_key, "*UdpRsc").unwrap(),
            None
        );
        assert_eq!(
            reg.read_value(Hive::Hklm, &nic_key, "HwOption").unwrap(),
            None
        );
        assert_eq!(
            reg.read_value(Hive::Hklm, NDIS_PARAMS_KEY, "DisableNDISWatchDog")
                .unwrap(),
            None
        );
    }

    #[test]
    fn discovers_intel_wifi_and_builds_roaming_ops_only_when_advertised() {
        let mut reg = MockRegistry::new();
        let wifi_key = format!(r"{NET_CLASS_KEY}\0003");
        for (name, val) in [
            ("Characteristics", RegValue::Dword(NCF_PHYSICAL)),
            ("*IfType", RegValue::Dword(71)),
            (
                "DriverDesc",
                RegValue::String("Intel(R) Wi-Fi 6E AX211 160MHz".into()),
            ),
            ("RoamAggressiveness", RegValue::String("3".into())),
        ] {
            reg.seed(Hive::Hklm, &wifi_key, name, val);
        }
        reg.seed(
            Hive::Hklm,
            &format!(r"{wifi_key}\Ndi\Params\RoamAggressiveness\enum"),
            "1",
            RegValue::String("Lowest".into()),
        );
        reg.seed(
            Hive::Hklm,
            &format!(r"{wifi_key}\Ndi\Params\RoamAggressiveness"),
            "default",
            RegValue::String("3".into()),
        );

        let found = discover_intel_wifi_adapters(&reg);
        assert_eq!(found.len(), 1);
        assert!(!found[0].is_reduced());
        let ops = intel_wifi_low_scan_ops(&found[0], true);
        assert_eq!(ops.len(), 1);
        let rep = apply_with_backup(&mut reg, "WiFi", &ops, None).unwrap();
        assert_eq!(rep.failed, 0);
        assert!(discover_intel_wifi_adapters(&reg)[0].is_reduced());

        // Verify inverted polarity between BGScan ("0" disables) and BgScanDisabled ("1" disables).
        let bg_adapter = IntelWifiAdapter {
            bg_scan_key: Some("BGScan".into()),
            ..found[0].clone()
        };
        let reduce_bg = intel_wifi_low_scan_ops(&bg_adapter, true);
        assert!(reduce_bg.iter().any(|op| {
            op.name == "BGScan"
                && matches!(
                    op.action,
                    crate::registry::RegAction::Set {
                        value: RegValue::String(ref v),
                        ..
                    } if v == "0"
                )
        }));
        let disabled_adapter = IntelWifiAdapter {
            bg_scan_key: Some("BgScanDisabled".into()),
            ..found[0].clone()
        };
        let reduce_dis = intel_wifi_low_scan_ops(&disabled_adapter, true);
        assert!(reduce_dis.iter().any(|op| {
            op.name == "BgScanDisabled"
                && matches!(
                    op.action,
                    crate::registry::RegAction::Set {
                        value: RegValue::String(ref v),
                        ..
                    } if v == "1"
                )
        }));
    }
}
