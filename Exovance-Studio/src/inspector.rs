//! Live, read-only PC hardware, deep driver metadata, and Windows Registry audit engine.
//! Never writes to the registry or spawns PowerShell/CMD windows.

use crate::{
    gpu::{self, DisplayAdapterSummary, GpuAdapterDetails},
    host,
    launchers::{self, DisplaySnapshot},
    model,
    network::{self, NetworkAdapter, NetworkMode},
    power,
    power_manager::{self, AuditItem, PowerBackend, SchemeSummary, WinPowerBackend},
    registry::{
        self, AuditSummary, Hive, RegEntryAudit, RegEntrySpec, RegStore, RegValue, WindowsRegistry,
    },
    tweaks::{self, LLC_SERVICE_DEFAULTS, SAFE_SERVICES},
};
use std::path::{Path, PathBuf};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TweakOrigin {
    Exovance,
    Llc,
    ExovanceAndLlc,
}

impl TweakOrigin {
    pub fn label(self, ru: bool) -> &'static str {
        match (self, ru) {
            (Self::Exovance, _) => "EXOVANCE",
            (Self::Llc, _) => "LLC",
            (Self::ExovanceAndLlc, _) => "EXOVANCE + LLC",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CpuInfo {
    pub name: String,
    pub vendor: String,
    pub physical_cores: usize,
    pub p_cores: usize,
    pub e_cores: usize,
    pub logical_threads: usize,
    pub base_mhz: Option<u32>,
    pub vbs_enabled: Option<u32>,
    pub hvci_enabled: Option<u32>,
}

impl CpuInfo {
    pub fn topology_label(&self) -> String {
        if self.p_cores > 0 && self.e_cores > 0 {
            format!(
                "{}C ({}P + {}E) / {}T",
                self.physical_cores, self.p_cores, self.e_cores, self.logical_threads
            )
        } else if self.physical_cores > 0 {
            format!("{}C / {}T", self.physical_cores, self.logical_threads)
        } else {
            format!("{}T", self.logical_threads)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OsInfo {
    pub product_name: String,
    pub display_version: String,
    pub build_number: String,
    pub build_num: u32,
    pub ubr: Option<u32>,
    pub windows_x64: bool,
    pub is_admin: bool,
}

impl OsInfo {
    pub fn full_build_string(&self) -> String {
        match self.ubr {
            Some(u) if !self.build_number.is_empty() => format!("{}.{u}", self.build_number),
            _ => self.build_number.clone(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FirmwareInfo {
    pub system_manufacturer: Option<String>,
    pub system_product: Option<String>,
    pub board_manufacturer: Option<String>,
    pub board_product: Option<String>,
    pub bios_version: Option<String>,
    pub bios_date: Option<String>,
    pub secure_boot_enabled: Option<u32>,
}

impl FirmwareInfo {
    pub fn motherboard_label(&self) -> String {
        let mfg = self.board_manufacturer.as_deref().unwrap_or("").trim();
        let prod = self.board_product.as_deref().unwrap_or("").trim();
        if !mfg.is_empty() && !prod.is_empty() {
            if prod
                .to_ascii_lowercase()
                .starts_with(&mfg.to_ascii_lowercase())
            {
                prod.to_string()
            } else {
                format!("{mfg} {prod}")
            }
        } else if !prod.is_empty() {
            prod.to_string()
        } else if let Some(sys) = &self.system_product {
            sys.clone()
        } else {
            "—".into()
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemDriverEntry {
    pub name: String,
    pub version: Option<String>,
    pub date: Option<String>,
    pub provider: Option<String>,
    pub inf_path: Option<String>,
    pub service: Option<String>,
    pub sys_file: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SubsystemDrivers {
    pub usb_xhci: Vec<SystemDriverEntry>,
    pub storage: Vec<SystemDriverEntry>,
    pub audio: Vec<SystemDriverEntry>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RamInfo {
    pub total_mb: u64,
    pub available_mb: u64,
    pub memory_load_pct: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TweakCategoryAudit {
    pub id: &'static str,
    pub origin: TweakOrigin,
    pub title_ru: &'static str,
    pub title_en: &'static str,
    pub what_ru: &'static str,
    pub what_en: &'static str,
    pub rows: Vec<RegEntryAudit>,
    pub summary: AuditSummary,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceStateRow {
    pub name: &'static str,
    pub default_start: u32,
    pub in_safe_list: bool,
    pub current_start: Option<u32>,
}

impl ServiceStateRow {
    pub fn start_mode_label(start: Option<u32>, ru: bool) -> &'static str {
        match (start, ru) {
            (Some(0), true) => "Загрузка (0)",
            (Some(0), false) => "Boot (0)",
            (Some(1), true) => "Система (1)",
            (Some(1), false) => "System (1)",
            (Some(2), true) => "Авто (2)",
            (Some(2), false) => "Auto (2)",
            (Some(3), true) => "Вручную (3)",
            (Some(3), false) => "Manual (3)",
            (Some(4), true) => "Отключена (4)",
            (Some(4), false) => "Disabled (4)",
            (Some(_), true) => "Другое",
            (Some(_), false) => "Other",
            (None, true) => "Не найдена",
            (None, false) => "Missing",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkAdapterAudit {
    pub moderation: Option<bool>,
    pub adapter: NetworkAdapter,
    pub original_llc_rows: Vec<RegEntryAudit>,
    pub powersaving_rows: Vec<RegEntryAudit>,
    pub original_llc_summary: AuditSummary,
    pub powersaving_summary: AuditSummary,
    pub green_eee_summary: AuditSummary,
    pub rsc_uso_on_summary: AuditSummary,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PowerLiveState {
    pub active_guid: Option<Uuid>,
    pub active_name: String,
    pub schemes: Vec<SchemeSummary>,
    pub hiberboot_enabled: Option<u32>,
    pub audit_items: Vec<AuditItem>,
    pub audit_passed: usize,
    pub audit_total: usize,
    pub idledisable_ac: Option<u32>,
    pub intsteer_ac: Option<u32>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupSummaryItem {
    pub path: PathBuf,
    pub title: String,
    pub created_at: String,
    pub entry_count: usize,
}

#[derive(Debug, Clone)]
pub struct FullPcSnapshot {
    pub nvidia: crate::nvidia::NvidiaAudit,
    pub mpo: Vec<RegEntryAudit>,
    pub health: crate::health::Health,
    pub audio: crate::audio::AudioEngineAudit,
    pub equipment: crate::equipment::Equipment,
    pub wu_drivers_excluded: Option<bool>,
    pub bluetooth_enabled: Option<bool>,
    pub intel_wifi_adapters: Vec<network::IntelWifiAdapter>,
    pub collected_at: String,
    pub cpu: CpuInfo,
    pub firmware: FirmwareInfo,
    pub os: OsInfo,
    pub ram: Option<RamInfo>,
    pub displays: Vec<DisplaySnapshot>,
    pub all_display_adapters: Vec<DisplayAdapterSummary>,
    pub gpu_adapters: Vec<GpuAdapterDetails>,
    pub win32_priority_separation: Option<u32>,
    pub hags_mode: Option<u32>,
    pub tdr_delay: Option<u32>,
    pub tdr_level: Option<u32>,
    pub categories: Vec<TweakCategoryAudit>,
    pub services: Vec<ServiceStateRow>,
    pub mmcss_start: Option<u32>,
    pub mmcss_audio_rows: Vec<RegEntryAudit>,
    pub network_adapters: Vec<NetworkAdapterAudit>,
    pub subsystems: SubsystemDrivers,
    pub power: PowerLiveState,
    pub backups: Vec<BackupSummaryItem>,
}

impl FullPcSnapshot {
    pub fn category(&self, id: &str) -> Option<&TweakCategoryAudit> {
        self.categories.iter().find(|c| c.id == id)
    }

    /// One target per registry value. Shared NDIS values occur in every NIC preview.
    pub fn registry_overview(&self) -> AuditSummary {
        let mut seen = std::collections::HashSet::new();
        let mut summary = AuditSummary::default();
        for row in self
            .categories
            .iter()
            .filter(|c| !matches!(c.id, "services_full" | "uac" | "notifications"))
            .flat_map(|c| &c.rows)
            .chain(self.gpu_adapters.iter().flat_map(|g| &g.key_audits))
            .chain(
                self.network_adapters
                    .iter()
                    .filter(|n| !n.adapter.is_usb_or_rndis)
                    .flat_map(|n| &n.original_llc_rows),
            )
        {
            if !seen.insert((
                row.hive,
                row.subkey.to_ascii_lowercase(),
                row.name.to_ascii_lowercase(),
            )) {
                continue;
            }
            summary.total += 1;
            match row.status {
                registry::RegDiffStatus::Applied => summary.applied += 1,
                registry::RegDiffStatus::NotApplied => summary.not_applied += 1,
                registry::RegDiffStatus::Drift => summary.drift += 1,
                registry::RegDiffStatus::AccessDenied => summary.access_denied += 1,
            }
        }
        summary
    }

    pub fn total_registry_audited(&self) -> (usize, usize) {
        let s = self.registry_overview();
        (s.applied, s.total)
    }
}

fn read_str(store: &impl RegStore, hive: Hive, subkey: &str, name: &str) -> Option<String> {
    match store.read_value(hive, subkey, name) {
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

fn read_dword(store: &impl RegStore, hive: Hive, subkey: &str, name: &str) -> Option<u32> {
    match store.read_value(hive, subkey, name) {
        Ok(Some(RegValue::Dword(v))) => Some(v),
        _ => None,
    }
}

#[cfg(windows)]
fn read_ram_info() -> Option<RamInfo> {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut mem: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    mem.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
    let ok = unsafe { GlobalMemoryStatusEx(&mut mem) };
    if ok == 0 {
        return None;
    }
    Some(RamInfo {
        total_mb: mem.ullTotalPhys / (1024 * 1024),
        available_mb: mem.ullAvailPhys / (1024 * 1024),
        memory_load_pct: mem.dwMemoryLoad,
    })
}

#[cfg(not(windows))]
fn read_ram_info() -> Option<RamInfo> {
    None
}

/// Reads physical core count and Hybrid P/E core split via GetLogicalProcessorInformationEx.
#[cfg(windows)]
fn read_cpu_core_topology() -> (usize, usize, usize) {
    use windows_sys::Win32::System::SystemInformation::{
        GetLogicalProcessorInformationEx, RelationProcessorCore,
        SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX,
    };
    let mut len: u32 = 0;
    unsafe {
        GetLogicalProcessorInformationEx(RelationProcessorCore, std::ptr::null_mut(), &mut len);
    }
    if len == 0 {
        return (0, 0, 0);
    }
    let mut buf = vec![0u64; (len as usize).div_ceil(8)];
    let ok = unsafe {
        GetLogicalProcessorInformationEx(
            RelationProcessorCore,
            buf.as_mut_ptr()
                .cast::<SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX>(),
            &mut len,
        )
    };
    if ok == 0 {
        return (0, 0, 0);
    }

    let mut total_cores = 0usize;
    let mut classes = Vec::new();
    let mut offset = 0usize;
    let base_ptr = buf.as_ptr().cast::<u8>();
    while offset + 8 <= len as usize {
        let ptr = unsafe {
            base_ptr
                .add(offset)
                .cast::<SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX>()
        };
        let entry = unsafe { &*ptr };
        if entry.Size == 0 || offset + (entry.Size as usize) > len as usize {
            break;
        }
        if entry.Relationship == RelationProcessorCore {
            total_cores += 1;
            let eff = unsafe { entry.Anonymous.Processor.EfficiencyClass };
            classes.push(eff);
        }
        offset += entry.Size as usize;
    }

    let max_eff = classes.iter().copied().max().unwrap_or(0);
    let min_eff = classes.iter().copied().min().unwrap_or(0);
    if max_eff > min_eff {
        let p_cores = classes.iter().filter(|&&c| c == max_eff).count();
        let e_cores = total_cores.saturating_sub(p_cores);
        (total_cores, p_cores, e_cores)
    } else {
        (total_cores, 0, 0)
    }
}

#[cfg(not(windows))]
fn read_cpu_core_topology() -> (usize, usize, usize) {
    (0, 0, 0)
}

pub fn decode_win32_priority_separation(val: u32, ru: bool) -> String {
    let quantum = match (val >> 4) & 0x3 {
        1 => {
            if ru {
                "Длинные"
            } else {
                "Long"
            }
        }
        2 => {
            if ru {
                "Короткие"
            } else {
                "Short"
            }
        }
        _ => {
            if ru {
                "По умолчанию"
            } else {
                "Default"
            }
        }
    };
    let interval = match (val >> 2) & 0x3 {
        1 => {
            if ru {
                "Переменные"
            } else {
                "Variable"
            }
        }
        2 => {
            if ru {
                "Фиксированные"
            } else {
                "Fixed"
            }
        }
        _ => {
            if ru {
                "По умолчанию"
            } else {
                "Default"
            }
        }
    };
    let boost = match val & 0x3 {
        0 => "1:1 (No Boost)",
        1 => "2:1 (Medium)",
        2 => "3:1 (High)",
        _ => "Default",
    };
    format!("0x{val:02X} ({val}) · {quantum} / {interval} / {boost}")
}

#[allow(clippy::too_many_arguments)]
fn audit_category(
    store: &impl RegStore,
    id: &'static str,
    origin: TweakOrigin,
    title_ru: &'static str,
    title_en: &'static str,
    what_ru: &'static str,
    what_en: &'static str,
    ops: Vec<RegEntrySpec>,
) -> TweakCategoryAudit {
    let rows = registry::inspect_ops(store, &ops);
    let summary = registry::summarize_audit(&rows);
    TweakCategoryAudit {
        id,
        origin,
        title_ru,
        title_en,
        what_ru,
        what_en,
        rows,
        summary,
    }
}

fn collect_power_state(
    store: &impl RegStore,
    backend: Option<&dyn PowerBackend>,
) -> PowerLiveState {
    let hiberboot_enabled = power::read_hiberboot_status(store);
    let Some(pb) = backend else {
        return PowerLiveState {
            hiberboot_enabled,
            ..Default::default()
        };
    };

    let active_guid = match pb.active_scheme() {
        Ok(id) => Some(id),
        Err(err) => {
            return PowerLiveState {
                hiberboot_enabled,
                error: Some(format!("{err:#}")),
                ..Default::default()
            };
        }
    };
    let schemes = pb.list_schemes().unwrap_or_default();
    let active_name = active_guid
        .and_then(|id| schemes.iter().find(|s| s.id == id).map(|s| s.name.clone()))
        .unwrap_or_else(|| {
            active_guid
                .map(|id| id.to_string())
                .unwrap_or_else(|| "Unknown".into())
        });

    let mut state = PowerLiveState {
        active_guid,
        active_name,
        schemes,
        hiberboot_enabled,
        ..Default::default()
    };

    if let Some(id) = active_guid {
        if let Ok(items) = power_manager::audit_scheme_dyn(pb, id) {
            state.audit_total = items.len();
            state.audit_passed = items.iter().filter(|i| i.ok).count();
            state.audit_items = items;
        }
        if let Ok((ac, _)) = pb.read_value(
            id,
            power_manager::SUB_PROCESSOR,
            power_manager::SET_IDLE_DISABLE,
        ) {
            state.idledisable_ac = ac;
        }
        if let Ok((ac, _)) = pb.read_value(
            id,
            power_manager::SUB_INTSTEER,
            power_manager::SET_INTSTEER_MODE,
        ) {
            state.intsteer_ac = ac;
        }
    }

    state
}

pub fn collect_backups(data_root: Option<&Path>) -> Vec<BackupSummaryItem> {
    let Some(root) = data_root else {
        return Vec::new();
    };
    let Ok(paths) = registry::list_session_backups(root) else {
        return Vec::new();
    };
    let mut out = Vec::with_capacity(paths.len());
    for path in paths.into_iter().take(60) {
        if let Ok(snap) = registry::read_backup_snapshot(&path) {
            out.push(BackupSummaryItem {
                path,
                title: snap.title,
                created_at: snap.created_at,
                entry_count: snap.entries.len(),
            });
        }
    }
    out
}

pub fn collect_live_snapshot(data_root: Option<&Path>) -> FullPcSnapshot {
    let store = WindowsRegistry::new();
    let backend = WinPowerBackend;
    let power_ref: Option<&dyn PowerBackend> = if cfg!(windows) { Some(&backend) } else { None };
    collect_snapshot_with_store(&store, power_ref, data_root, true)
}

fn collect_firmware_info(store: &impl RegStore) -> FirmwareInfo {
    let bios = r"HARDWARE\DESCRIPTION\System\BIOS";
    FirmwareInfo {
        system_manufacturer: read_str(store, Hive::Hklm, bios, "SystemManufacturer"),
        system_product: read_str(store, Hive::Hklm, bios, "SystemProductName"),
        board_manufacturer: read_str(store, Hive::Hklm, bios, "BaseBoardManufacturer"),
        board_product: read_str(store, Hive::Hklm, bios, "BaseBoardProduct"),
        bios_version: read_str(store, Hive::Hklm, bios, "BIOSVersion"),
        bios_date: read_str(store, Hive::Hklm, bios, "BIOSReleaseDate"),
        secure_boot_enabled: read_dword(
            store,
            Hive::Hklm,
            r"SYSTEM\CurrentControlSet\Control\SecureBoot\State",
            "UEFISecureBootEnabled",
        ),
    }
}

fn collect_class_drivers(
    store: &impl RegStore,
    class_guid: &str,
    filter: impl Fn(&str, Option<&str>) -> bool,
    limit: usize,
) -> Vec<SystemDriverEntry> {
    let root = format!(r"SYSTEM\CurrentControlSet\Control\Class\{class_guid}");
    let Ok(mut subkeys) = store.enum_subkeys(Hive::Hklm, &root) else {
        return Vec::new();
    };
    subkeys.sort();
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for sub in subkeys {
        if sub.len() != 4 || !sub.bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        let full = format!(r"{root}\{sub}");
        let Some(name_raw) = read_str(store, Hive::Hklm, &full, "DriverDesc") else {
            continue;
        };
        let name = model::clean(&name_raw);
        let inf_path = read_str(store, Hive::Hklm, &full, "InfPath");
        if !filter(&name, inf_path.as_deref()) {
            continue;
        }
        let version = read_str(store, Hive::Hklm, &full, "DriverVersion");
        let date = read_str(store, Hive::Hklm, &full, "DriverDate");
        let provider = read_str(store, Hive::Hklm, &full, "ProviderName");
        let service = read_str(store, Hive::Hklm, &full, "Service")
            .or_else(|| read_str(store, Hive::Hklm, &full, "AssociatedFilters"));
        let sys_file = service.as_deref().and_then(|svc| {
            let svc_key = format!(r"SYSTEM\CurrentControlSet\Services\{svc}");
            read_str(store, Hive::Hklm, &svc_key, "ImagePath").and_then(|img| {
                let norm = img.replace('/', "\\");
                norm.rsplit('\\')
                    .next()
                    .map(|f| f.trim_matches('"').to_string())
                    .filter(|f| !f.is_empty())
            })
        });
        let dedup_key = format!(
            "{}|{}",
            name.to_ascii_lowercase(),
            version.as_deref().unwrap_or("")
        );
        if !seen.insert(dedup_key) {
            continue;
        }
        out.push(SystemDriverEntry {
            name,
            version,
            date,
            provider,
            inf_path,
            service,
            sys_file,
        });
        if out.len() >= limit {
            break;
        }
    }
    out
}

fn collect_subsystem_drivers(store: &impl RegStore) -> SubsystemDrivers {
    // USB xHCI Host Controllers
    let usb_xhci = collect_class_drivers(
        store,
        "{36fc9e60-c465-11cf-8056-444553540000}",
        |name, inf| {
            let low = name.to_ascii_lowercase();
            let inf_low = inf.unwrap_or("").to_ascii_lowercase();
            low.contains("xhci")
                || low.contains("host controller")
                || low.contains("хост-контроллер")
                || inf_low.contains("usbxhci")
        },
        8,
    );
    // Storage Controllers (NVMe / AHCI / RAID)
    let storage = collect_class_drivers(
        store,
        "{4d36e97b-e325-11ce-bfc1-08002be10318}",
        |name, _| {
            let low = name.to_ascii_lowercase();
            !low.contains("storage spaces") && !low.contains("дисковых пространств")
        },
        8,
    );
    // Audio / Media Controllers
    let audio = collect_class_drivers(
        store,
        "{4d36e96c-e325-11ce-bfc1-08002be10318}",
        |name, _| !name.trim().is_empty(),
        8,
    );
    SubsystemDrivers {
        usb_xhci,
        storage,
        audio,
    }
}

pub fn collect_snapshot_with_store(
    store: &impl RegStore,
    power_backend: Option<&dyn PowerBackend>,
    data_root: Option<&Path>,
    include_live_hardware: bool,
) -> FullPcSnapshot {
    let cpu_key = r"HARDWARE\DESCRIPTION\System\CentralProcessor\0";
    let (physical_cores, p_cores, e_cores) = if include_live_hardware {
        read_cpu_core_topology()
    } else {
        (0, 0, 0)
    };
    let cpu = CpuInfo {
        name: read_str(store, Hive::Hklm, cpu_key, "ProcessorNameString")
            .unwrap_or_else(|| "Unknown CPU".into()),
        vendor: read_str(store, Hive::Hklm, cpu_key, "VendorIdentifier")
            .unwrap_or_else(|| "x86_64".into()),
        physical_cores,
        p_cores,
        e_cores,
        logical_threads: std::thread::available_parallelism()
            .map(usize::from)
            .unwrap_or(1),
        base_mhz: read_dword(store, Hive::Hklm, cpu_key, "~MHz"),
        vbs_enabled: read_dword(
            store,
            Hive::Hklm,
            r"SYSTEM\CurrentControlSet\Control\DeviceGuard",
            "EnableVirtualizationBasedSecurity",
        ),
        hvci_enabled: read_dword(
            store,
            Hive::Hklm,
            r"SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity",
            "Enabled",
        ),
    };

    let firmware = collect_firmware_info(store);
    let cv_key = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
    let mut product_name =
        read_str(store, Hive::Hklm, cv_key, "ProductName").unwrap_or_else(|| "Windows".into());
    let build_number =
        read_str(store, Hive::Hklm, cv_key, "CurrentBuildNumber").unwrap_or_default();
    let build_num = build_number.parse::<u32>().unwrap_or(0);
    if build_num >= 22000 && product_name.contains("Windows 10") {
        product_name = product_name.replace("Windows 10", "Windows 11");
    }
    let display_version = read_str(store, Hive::Hklm, cv_key, "DisplayVersion")
        .or_else(|| read_str(store, Hive::Hklm, cv_key, "ReleaseId"))
        .unwrap_or_default();
    let ubr = read_dword(store, Hive::Hklm, cv_key, "UBR");

    let os = OsInfo {
        product_name,
        display_version,
        build_number,
        build_num,
        ubr,
        windows_x64: host::windows_x64(),
        is_admin: host::is_admin(),
    };

    let ram = if include_live_hardware {
        read_ram_info()
    } else {
        None
    };
    let displays = if include_live_hardware {
        launchers::list_active_displays()
    } else {
        Vec::new()
    };

    let all_display_adapters = gpu::discover_all_display_adapters(store);
    let targets = gpu::discover_gpu_targets(store, None, None).unwrap_or_default();
    let gpu_adapters = targets
        .iter()
        .map(|t| gpu::inspect_gpu_adapter(store, t))
        .collect();

    let win32_priority_separation = read_dword(
        store,
        Hive::Hklm,
        r"SYSTEM\CurrentControlSet\Control\PriorityControl",
        "Win32PrioritySeparation",
    );
    let hags_mode = read_dword(
        store,
        Hive::Hklm,
        r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers",
        "HwSchMode",
    );
    let tdr_delay = read_dword(
        store,
        Hive::Hklm,
        r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers",
        "TdrDelay",
    );
    let tdr_level = read_dword(
        store,
        Hive::Hklm,
        r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers",
        "TdrLevel",
    );

    let categories = vec![
        audit_category(
            store,
            "hags",
            TweakOrigin::Llc,
            "HAGS (Аппаратное планирование GPU)",
            "HAGS (Hardware GPU Scheduling)",
            "HwSchMode=2 в GraphicsDrivers",
            "HwSchMode=2 in GraphicsDrivers",
            tweaks::hags_enable_ops(),
        ),
        audit_category(
            store,
            "fso",
            TweakOrigin::Llc,
            "FSO (Полноэкранные оптимизации выкл.)",
            "Fullscreen Optimizations Off",
            "GameConfigStore: отключение FSO",
            "GameConfigStore: disable FSO",
            tweaks::fso_disable_ops(),
        ),
        audit_category(
            store,
            "game_bar",
            TweakOrigin::Llc,
            "Game Bar / DVR (отключён)",
            "Game Bar / DVR Disabled",
            "Отключает оверлей и фоновую запись GameDVR",
            "Disables GameDVR overlay & capture",
            tweaks::game_bar_disable_ops(),
        ),
        audit_category(
            store,
            "game_mode",
            TweakOrigin::Llc,
            "Игровой режим Windows (выкл.)",
            "Windows Game Mode Disabled",
            "AllowAutoGameMode=0, AutoGameModeEnabled=0",
            "AllowAutoGameMode=0, AutoGameModeEnabled=0",
            tweaks::game_mode_disable_ops(),
        ),
        audit_category(
            store,
            "mouse_accel",
            TweakOrigin::Llc,
            "Акселерация мыши (отключена)",
            "Mouse Acceleration Disabled",
            "MouseSpeed=0, Threshold1=0, Threshold2=0 (LLC V5)",
            "MouseSpeed=0, Threshold1=0, Threshold2=0 (LLC V5)",
            tweaks::mouse_acceleration_disable_ops(),
        ),
        audit_category(
            store,
            "kernel",
            TweakOrigin::Llc,
            "Прерывания таймера · Core 0",
            "Clock interrupts · Core 0",
            "SerializeTimerExpiration = 1",
            "SerializeTimerExpiration = 1",
            tweaks::clock_interrupts_core0_ops(),
        ),
        audit_category(
            store,
            "mmcss",
            TweakOrigin::Llc,
            "MMCSS и приоритет аудио",
            "MMCSS & Audio Priority",
            "Multimedia\\SystemProfile + приоритеты Audio / Pro Audio",
            "Multimedia\\SystemProfile + Audio tasks",
            tweaks::mmcss_optimize_ops(),
        ),
        audit_category(
            store,
            "notifications",
            TweakOrigin::Llc,
            "Уведомления Windows (отключены)",
            "Windows Notifications Disabled",
            "Отключает Toast / Центр уведомлений / Security (LLC V5, 14 ключей)",
            "Disables Toast / Action Center / Security (LLC V5, 14 keys)",
            tweaks::notifications_disable_ops(),
        ),
        audit_category(
            store,
            "uac",
            TweakOrigin::Llc,
            "UAC (Контроль учётных записей выкл.)",
            "UAC Disabled",
            "EnableLUA=0 и политики Policies\\System",
            "EnableLUA=0 and Policies\\System",
            tweaks::uac_disable_ops(),
        ),
        audit_category(
            store,
            "services_safe",
            TweakOrigin::Exovance,
            "Службы · Основной набор (11)",
            "Services · Basic preset (11)",
            "Включает печать, индексирование и службы AMD",
            "Includes printing, search indexing and AMD services",
            tweaks::services_safe_disable_ops(),
        ),
        audit_category(
            store,
            "services_full",
            TweakOrigin::Llc,
            "Службы · Полный список LLC (19)",
            "Services · Full LLC List (19)",
            "Полный список из LLC CMD (вкл. bam, umbus, CompositeBus)",
            "Full LLC CMD service disable list",
            tweaks::services_full_disable_ops(),
        ),
    ];

    let services = LLC_SERVICE_DEFAULTS
        .iter()
        .map(|&(name, default_start)| {
            let subkey = format!(r"SYSTEM\CurrentControlSet\Services\{name}");
            let current_start = read_dword(store, Hive::Hklm, &subkey, "Start");
            ServiceStateRow {
                name,
                default_start,
                in_safe_list: SAFE_SERVICES.contains(&name),
                current_start,
            }
        })
        .collect();

    let wired = network::discover_wired_adapters(store).unwrap_or_default();
    let network_adapters = wired
        .into_iter()
        .map(|adapter| {
            let single = std::slice::from_ref(&adapter);

            let orig_ops = network::build_network_ops(single, NetworkMode::OriginalLlc);
            let original_llc_rows = registry::inspect_ops(store, &orig_ops);
            let original_llc_summary = registry::summarize_audit(&original_llc_rows);

            let ps_ops = network::build_network_ops(single, NetworkMode::PowersavingOff);
            let powersaving_rows = registry::inspect_ops(store, &ps_ops);
            let powersaving_summary = registry::summarize_audit(&powersaving_rows);

            let green_names = [
                "EnableGreenEthernet",
                "*EEE",
                "AdvancedEEE",
                "EEEPlus",
                "GigaLite",
                "EEELinkAdvertisement",
            ];
            let green_rows: Vec<RegEntryAudit> = powersaving_rows
                .iter()
                .filter(|r| green_names.contains(&r.name.as_str()))
                .cloned()
                .collect();
            let green_eee_summary = registry::summarize_audit(&green_rows);

            let rsc_names = [
                "*RscIPv4",
                "*RscIPv6",
                "ForceRscEnabled",
                "*UdpRsc",
                "*UsoIPv4",
                "*UsoIPv6",
            ];
            let rsc_rows: Vec<RegEntryAudit> = original_llc_rows
                .iter()
                .filter(|r| rsc_names.contains(&r.name.as_str()))
                .cloned()
                .collect();
            let rsc_uso_on_summary = registry::summarize_audit(&rsc_rows);

            NetworkAdapterAudit {
                moderation: network::moderation_state_with_store(store, &adapter),
                adapter,
                original_llc_rows,
                powersaving_rows,
                original_llc_summary,
                powersaving_summary,
                green_eee_summary,
                rsc_uso_on_summary,
            }
        })
        .collect();

    let subsystems = collect_subsystem_drivers(store);
    let power = collect_power_state(store, power_backend);
    let backups = collect_backups(data_root);
    let intel_wifi_adapters = network::discover_intel_wifi_adapters(store);
    let wu_policy = read_dword(
        store,
        Hive::Hklm,
        r"SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate",
        "ExcludeWUDriversInQualityUpdate",
    );
    let wu_search = read_dword(
        store,
        Hive::Hklm,
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\DriverSearching",
        "SearchOrderConfig",
    );
    let wu_drivers_excluded = Some(wu_policy == Some(1) && wu_search == Some(0));
    let bt_starts: Vec<Option<u32>> = tweaks::BLUETOOTH_SERVICES
        .iter()
        .map(|svc| {
            read_dword(
                store,
                Hive::Hklm,
                &format!(r"SYSTEM\CurrentControlSet\Services\{svc}"),
                "Start",
            )
        })
        .collect();
    let bluetooth_enabled = if bt_starts.iter().any(|s| s.is_some()) {
        Some(bt_starts.iter().any(|s| matches!(s, Some(v) if *v != 4)))
    } else {
        None
    };

    FullPcSnapshot {
        nvidia: if include_live_hardware
            && targets.iter().any(|g| g.vendor == gpu::GpuVendor::Nvidia)
        {
            crate::nvidia::scan()
        } else {
            Default::default()
        },
        mpo: registry::inspect_ops(store, &tweaks::mpo_disable_ops()),
        health: if include_live_hardware {
            crate::health::scan()
        } else {
            Default::default()
        },
        audio: if include_live_hardware {
            crate::audio::scan(store)
        } else {
            crate::audio::AudioEngineAudit {
                endpoints: crate::audio::scan_render_endpoints(store),
                ..Default::default()
            }
        },
        equipment: if include_live_hardware {
            crate::equipment::scan()
        } else {
            Default::default()
        },
        wu_drivers_excluded,
        bluetooth_enabled,
        intel_wifi_adapters,
        collected_at: chrono::Local::now().format("%H:%M:%S").to_string(),
        cpu,
        firmware,
        os,
        ram,
        displays,
        all_display_adapters,
        gpu_adapters,
        win32_priority_separation,
        hags_mode,
        tdr_delay,
        tdr_level,
        categories,
        services,
        mmcss_start: read_dword(store, Hive::Hklm, tweaks::MMCSS_SERVICE_KEY, "Start"),
        mmcss_audio_rows: registry::inspect_ops(store, &tweaks::mmcss_fix_audio_stutters_ops()),
        network_adapters,
        subsystems,
        power,
        backups,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::MockRegistry;

    #[test]
    fn wired_preview_keeps_separate_network_targets() {
        let mut reg = MockRegistry::new();
        let key = format!(r"{}\0001", network::NET_CLASS_KEY);
        for (k, v) in [
            ("Characteristics", RegValue::Dword(4)),
            ("*IfType", RegValue::Dword(6)),
            ("DriverDesc", RegValue::String("Ethernet".into())),
            ("NetCfgInstanceId", RegValue::String("test".into())),
        ] {
            reg.seed(Hive::Hklm, &key, k, v);
        }
        let snap = collect_snapshot_with_store(&reg, None, None, false);
        let nic = &snap.network_adapters[0];
        let rsc = |rows: &[RegEntryAudit]| {
            rows.iter()
                .find(|r| r.name == "*RscIPv4")
                .and_then(|r| r.target.clone())
        };
        assert_eq!(
            rsc(&nic.original_llc_rows),
            Some(RegValue::String("1".into()))
        );
        assert_eq!(rsc(&nic.powersaving_rows), None);
    }

    #[test]
    fn dashboard_counts_shared_keys_once_and_uses_llc() {
        let mut reg = MockRegistry::new();
        let before = collect_snapshot_with_store(&reg, None, None, false).registry_overview();
        for i in [1, 2] {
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
        let adapters = network::discover_wired_adapters(&reg).unwrap();
        assert_eq!(adapters.len(), 2);
        let ops = network::build_network_ops(&adapters, NetworkMode::OriginalLlc);
        registry::apply_with_backup(&mut reg, "LLC", &ops, None).unwrap();
        let mut snap = collect_snapshot_with_store(&reg, None, None, false);
        assert_eq!(snap.registry_overview().total, before.total + ops.len());
        assert_eq!(snap.registry_overview().applied, before.applied + ops.len());
        assert_eq!(snap.network_adapters[0].rsc_uso_on_summary.applied, 6);
        snap.network_adapters[0].original_llc_rows[0].status =
            registry::RegDiffStatus::AccessDenied;
        assert_eq!(snap.registry_overview().access_denied, 1);
    }

    #[test]
    fn mmcss_audio_and_standard_have_separate_match_counts() {
        let mut reg = crate::registry::MockRegistry::new();
        reg.seed_key(Hive::Hklm, tweaks::MMCSS_SERVICE_KEY);
        registry::apply_with_backup(&mut reg, "Standard", &tweaks::mmcss_optimize_ops(), None)
            .unwrap();
        registry::apply_with_backup(&mut reg, "Start", &tweaks::mmcss_enable_ops(), None).unwrap();
        let base = collect_snapshot_with_store(&reg, None, None, false);
        assert_eq!(base.mmcss_start, Some(2));
        assert_eq!(base.category("mmcss").unwrap().summary.applied, 15);
        assert_eq!(registry::summarize_audit(&base.mmcss_audio_rows).applied, 0);
        registry::apply_with_backup(
            &mut reg,
            "Audio",
            &tweaks::mmcss_fix_audio_stutters_ops(),
            None,
        )
        .unwrap();
        let audio = collect_snapshot_with_store(&reg, None, None, false);
        assert_eq!(audio.category("mmcss").unwrap().summary.applied, 8);
        assert_eq!(
            registry::summarize_audit(&audio.mmcss_audio_rows).applied,
            7
        );
        assert_eq!(audio.mmcss_start, Some(2));
    }

    #[test]
    fn collects_full_pc_and_registry_state_from_mock_store() {
        let mut reg = MockRegistry::new();
        reg.seed(
            Hive::Hklm,
            r"HARDWARE\DESCRIPTION\System\CentralProcessor\0",
            "ProcessorNameString",
            RegValue::String("Intel(R) Core(TM) i7-10700KF CPU @ 3.80GHz".into()),
        );
        reg.seed(
            Hive::Hklm,
            r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
            "ProductName",
            RegValue::String("Windows 10 Pro".into()),
        );
        reg.seed(
            Hive::Hklm,
            r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
            "CurrentBuildNumber",
            RegValue::String("26200".into()),
        );
        reg.seed(
            Hive::Hklm,
            r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
            "DisplayVersion",
            RegValue::String("25H2".into()),
        );
        reg.seed(
            Hive::Hklm,
            r"SYSTEM\CurrentControlSet\Control\PriorityControl",
            "Win32PrioritySeparation",
            RegValue::Dword(0x18),
        );
        reg.seed(
            Hive::Hklm,
            r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers",
            "HwSchMode",
            RegValue::Dword(2),
        );

        let snap = collect_snapshot_with_store(&reg, None, None, false);
        assert_eq!(snap.cpu.name, "Intel(R) Core(TM) i7-10700KF CPU @ 3.80GHz");
        assert_eq!(snap.os.product_name, "Windows 11 Pro");
        assert_eq!(snap.os.display_version, "25H2");
        assert_eq!(snap.win32_priority_separation, Some(0x18));
        assert_eq!(snap.hags_mode, Some(2));
        assert_eq!(snap.category("hags").unwrap().summary.applied, 1);
        assert_eq!(snap.category("fso").unwrap().summary.applied, 0);
        assert_eq!(snap.category("mouse_accel").unwrap().summary.total, 3);
        assert_eq!(snap.category("notifications").unwrap().summary.total, 14);
        assert!(decode_win32_priority_separation(0x18, true).contains("0x18"));
    }
}
