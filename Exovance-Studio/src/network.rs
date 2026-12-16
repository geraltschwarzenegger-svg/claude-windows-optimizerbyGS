use crate::{
    host,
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
    EsportsLowJitter,
    OriginalLlc,
    PowersavingOff,
    Revert,
}

impl NetworkMode {
    pub fn title(self) -> &'static str {
        match self {
            Self::EsportsLowJitter => "Network: Esports Low-Jitter",
            Self::OriginalLlc => "Network: Original LLC Preset (v2)",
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

fn esports_adapter_value<'a>(name: &str, original_val: &'a str) -> &'a str {
    match name {
        "*RscIPv4" | "*RscIPv6" | "ForceRscEnabled" | "*UdpRsc" | "*UsoIPv4" | "*UsoIPv6" => "0",
        _ => original_val,
    }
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
        NetworkMode::EsportsLowJitter => {
            push_ndis_ops(&mut ops);
            for adapter in adapters {
                push_powersaving_ops(&mut ops, &adapter.class_subkey);
                for &(name, val) in ORIGINAL_LLC_ADAPTER_STRINGS {
                    ops.push(RegEntrySpec::sz(
                        Hive::Hklm,
                        &adapter.class_subkey,
                        name,
                        esports_adapter_value(name, val),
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

pub fn apply_esports_netsh(log: &mut Journal) -> Vec<Result<String, String>> {
    let mut notes = Vec::new();
    if !cfg!(windows) {
        return notes;
    }
    let commands: [&[&str]; 2] = [
        &["int", "udp", "set", "global", "uro=disabled"],
        &["int", "tcp", "set", "global", "rsc=disabled"],
    ];
    for cmd in commands {
        let args: Vec<String> = cmd.iter().map(|s| (*s).to_string()).collect();
        let display = format!("netsh.exe {}", args.join(" "));
        match host::run("netsh.exe", &args) {
            Ok(out) => {
                let msg = format!("{display}: OK {}", out.trim());
                let _ = log.output(&msg);
                notes.push(Ok(msg));
            }
            Err(err) => {
                let msg = format!("{display}: {err:#}");
                let _ = log.event("warning", "network_netsh_skipped", &msg, json!({}));
                notes.push(Err(msg));
            }
        }
    }
    notes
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

fn apply_network_mode(ui: &mut Ui, mode: NetworkMode, log: &mut Journal) -> Result<()> {
    let mut store = WindowsRegistry::new();
    let adapters: Vec<_> = discover_wired_adapters(&store)?
        .into_iter()
        .filter(|a| !a.is_usb_or_rndis)
        .collect();
    if adapters.is_empty() {
        bail!("Физические проводные Ethernet-адаптеры не найдены.");
    }

    let ops = build_network_ops(&adapters, mode);
    let status = format!("Ошибок: {} · замечаний: {}", log.errors, log.warnings);

    let report = apply_with_backup(&mut store, mode.title(), &ops, Some(&log.directory))?;
    let mut summary = format_apply_summary(&report);
    log.output(&summary)?;

    let mut netsh_failed = false;
    if mode == NetworkMode::EsportsLowJitter && report.failed == 0 {
        let netsh_notes: Vec<_> = apply_esports_netsh(log)
            .into_iter()
            .map(|note| {
                netsh_failed |= note.is_err();
                note.unwrap_or_else(|err| err)
            })
            .collect();
        if !netsh_notes.is_empty() {
            summary.push_str("\n\nnetsh:\n");
            summary.push_str(&netsh_notes.join("\n"));
        }
    }

    let level = if report.failed > 0 || netsh_failed {
        "warning"
    } else {
        "info"
    };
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
            Entry::action(0, "Esports Low-Jitter", "esports"),
            Entry::action(1, "Original LLC Preset (Verbatim v2)", "llc"),
            Entry::action(2, "Powersaving Off Only", "powersaving"),
            Entry::action(3, "Delete adapter preset and global NDIS values", "revert"),
            Entry::action(4, "Back", "back"),
        ];
        entries[0].help = Help {
            summary: "Оптимизация NDIS/адаптера с отключением энергосбережения и UDP RSC/URO/USO.".into(),
            effect: "Отключает энергосбережение (63 ключа), задаёт NDIS\\Parameters, отключает Interrupt Moderation, Packet Coalescing, RSC/URO/USO и сохраняет checksum/RSS.".into(),
            r#where: format!(r"HKLM\{NET_CLASS_KEY}\NNNN и {NDIS_PARAMS_KEY}"),
            recommendation: "Рекомендуемый профиль для соревновательных онлайн-игр. Создаёт JSON-бэкап в папке журнала.".into(),
            ..Default::default()
        };
        entries[1].help = Help {
            summary: "Точный перенос пресета Network Optimization из Low-Latency-Corp-Menu v2.".into(),
            effect: "Записывает 57 параметров адаптера (включая *UdpRsc=1, *RscIPv4=1) и 7 DWORD в NDIS\\Parameters.".into(),
            r#where: format!(r"HKLM\{NET_CLASS_KEY}\NNNN и {NDIS_PARAMS_KEY}"),
            recommendation: "Используй для 1:1 совместимости со старым скриптом v2.".into(),
            ..Default::default()
        };
        entries[2].help = Help {
            summary: "Отключение только энергосбережения сетевого адаптера.".into(),
            effect:
                "Записывает 60 строковых параметров и 3 DWORD HwOption* в ключ класса адаптера."
                    .into(),
            r#where: format!(r"HKLM\{NET_CLASS_KEY}\NNNN"),
            recommendation:
                "Безопасно отключает EEE, Green Ethernet, Wake-on-LAN и Selective Suspend.".into(),
            ..Default::default()
        };
        entries[3].help = Help {
            summary: "Удаляет все параметры сети, записанные обоими пресетами и энергосбережением.".into(),
            effect: "Удаляет 120 параметров адаптера и 7 DWORD в NDIS\\Parameters; значения по умолчанию не подставляются.".into(),
            r#where: format!(r"HKLM\{NET_CLASS_KEY}\NNNN · JSON-бэкап: {}", log.directory.display()),
            recommendation: "Также можно восстановить прежние значения из JSON-бэкапа в папке журнала.".into(),
            ..Default::default()
        };

        let Some(choice) = ui.choose(&title, &entries, &status)? else {
            return Ok(());
        };
        if choice == 4 {
            return Ok(());
        }

        let mode = match choice {
            0 => NetworkMode::EsportsLowJitter,
            1 => NetworkMode::OriginalLlc,
            2 => NetworkMode::PowersavingOff,
            3 => NetworkMode::Revert,
            _ => return Ok(()),
        };
        if let Err(err) = apply_network_mode(ui, mode, log) {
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
    fn esports_mode_disables_rsc_and_uso_while_llc_enables_and_revert_deletes_all() {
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

        let esports_ops = build_network_ops(&adapters, NetworkMode::EsportsLowJitter);
        // 7 NDIS + 60 ps strings + 3 ps dwords + 57 adapter strings = 127
        assert_eq!(esports_ops.len(), 127);
        let r1 = apply_with_backup(&mut reg, "Esports", &esports_ops, None).unwrap();
        assert_eq!(r1.failed, 0);
        assert_eq!(
            reg.read_value(Hive::Hklm, &nic_key, "*UdpRsc").unwrap(),
            Some(RegValue::String("0".into()))
        );
        assert_eq!(
            reg.read_value(Hive::Hklm, &nic_key, "*RscIPv4").unwrap(),
            Some(RegValue::String("0".into()))
        );
        assert_eq!(
            reg.read_value(Hive::Hklm, &nic_key, "*UsoIPv4").unwrap(),
            Some(RegValue::String("0".into()))
        );
        assert_eq!(
            reg.read_value(Hive::Hklm, &nic_key, "*Rss").unwrap(),
            Some(RegValue::String("1".into()))
        );
        assert_eq!(
            reg.read_value(Hive::Hklm, &nic_key, "HwOption").unwrap(),
            Some(RegValue::Dword(0x00C0_0000))
        );

        let llc_ops = build_network_ops(&adapters, NetworkMode::OriginalLlc);
        assert_eq!(llc_ops.len(), 64);
        let r2 = apply_with_backup(&mut reg, "LLC", &llc_ops, None).unwrap();
        assert_eq!(r2.failed, 0);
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
}
