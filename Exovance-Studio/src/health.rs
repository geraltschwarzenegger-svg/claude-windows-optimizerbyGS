//! Read-only Windows diagnostics plus guarded system actions (AC overlay,
//! memory compression, timezone, Windows Update service recovery).
//! Never disables Windows security or triggers automatic reboots.
use crate::{
    cleaner::DiskSpace,
    registry::{Hive, RegEntrySpec, RegStore, RegValue},
};
use serde::Serialize;

pub const AC_OVERLAY_BEST_PERF: &str = "ded574b5-45a0-4f42-8737-46345c09c238";
pub const AC_OVERLAY_BALANCED: &str = "00000000-0000-0000-0000-000000000000";
const POWER_SCHEMES_KEY: &str = r"SYSTEM\CurrentControlSet\Control\Power\User\PowerSchemes";
const SECURE_BOOT_STATE_KEY: &str = r"SYSTEM\CurrentControlSet\Control\SecureBoot\State";
const SECURE_BOOT_SERVICING_KEY: &str = r"SYSTEM\CurrentControlSet\Control\SecureBoot\Servicing";
const BTH_DEVICES_KEY: &str = r"SYSTEM\CurrentControlSet\Services\BTHPORT\Parameters\Devices";
const TIME_ZONES_KEY: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Time Zones";
const CURRENT_TZ_KEY: &str = r"SYSTEM\CurrentControlSet\Control\TimeZoneInformation";

const WU_SERVICES: [(&str, u32); 5] = [
    ("wuauserv", 3),
    ("UsoSvc", 2),
    ("BITS", 3),
    ("CryptSvc", 2),
    ("BFE", 2),
];

const ANTICHEAT_SERVICES: [&str; 6] = [
    "vgc",
    "vgk",
    "FACEIT",
    "EasyAntiCheat",
    "EasyAntiCheat_EOS",
    "BEService",
];

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Health {
    pub reserved_storage: Option<bool>,
    pub reserve_error: Option<String>,
    pub media_services: Vec<Service>,
    pub media_sessions: Option<usize>,
    pub disk: Option<DiskSpace>,
    pub secure_boot: Option<bool>,
    pub uefi_ca_2023: Option<String>,
    pub wu_services: Vec<Service>,
    pub anticheat_disabled: Vec<String>,
    pub memory_compression: Option<bool>,
    pub sysmain_start: Option<u32>,
    pub is_laptop: bool,
    pub on_ac_power: Option<bool>,
    pub ac_power_overlay: Option<String>,
    pub paired_bluetooth_count: usize,
    pub timezone_id: Option<String>,
    #[serde(skip)]
    pub available_timezones: Vec<(String, String)>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Service {
    pub name: String,
    pub start: Option<u32>,
    pub running: Option<bool>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RegistryHealthChecks {
    pub secure_boot: Option<bool>,
    pub uefi_ca_2023: Option<String>,
    pub anticheat_disabled: Vec<String>,
    pub sysmain_start: Option<u32>,
    pub ac_power_overlay: Option<String>,
    pub paired_bluetooth_count: usize,
    pub timezone_id: Option<String>,
    pub available_timezones: Vec<(String, String)>,
}

pub fn is_ac_overlay_best_perf(overlay: Option<&str>) -> bool {
    overlay.is_some_and(|v| v.trim().eq_ignore_ascii_case(AC_OVERLAY_BEST_PERF))
}

/// Returns guarded repair operations ONLY for disabled (`Start == 4`) Windows Update services.
pub fn broken_wu_repair_ops(health: &Health) -> Vec<RegEntrySpec> {
    let mut ops = Vec::new();
    for svc in &health.wu_services {
        if svc.start == Some(4) {
            if let Some(&(_, default_start)) =
                WU_SERVICES.iter().find(|&&(name, _)| name == svc.name)
            {
                ops.push(RegEntrySpec::dword(
                    Hive::Hklm,
                    format!(r"SYSTEM\CurrentControlSet\Services\{}", svc.name),
                    "Start",
                    default_start,
                    false,
                ));
            }
        }
    }
    ops
}

pub fn audit_registry_health(reg: &impl RegStore) -> RegistryHealthChecks {
    let secure_boot =
        match reg.read_value(Hive::Hklm, SECURE_BOOT_STATE_KEY, "UEFISecureBootEnabled") {
            Ok(Some(RegValue::Dword(v))) => Some(v != 0),
            _ => None,
        };
    let uefi_ca_2023 =
        match reg.read_value(Hive::Hklm, SECURE_BOOT_SERVICING_KEY, "UEFICA2023Status") {
            Ok(Some(RegValue::String(s))) if !s.trim().is_empty() => Some(s.trim().to_owned()),
            _ => match reg.read_value(
                Hive::Hklm,
                SECURE_BOOT_SERVICING_KEY,
                "WindowsUEFICA2023Capable",
            ) {
                Ok(Some(RegValue::Dword(2))) => Some("Updated (CA 2023)".into()),
                Ok(Some(RegValue::Dword(1))) => Some("Capable (pending)".into()),
                Ok(Some(RegValue::Dword(0))) => Some("Not updated".into()),
                _ => None,
            },
        };

    let mut anticheat_disabled = Vec::new();
    for name in ANTICHEAT_SERVICES {
        let key = format!(r"SYSTEM\CurrentControlSet\Services\{name}");
        if matches!(
            reg.read_value(Hive::Hklm, &key, "Start"),
            Ok(Some(RegValue::Dword(4)))
        ) {
            anticheat_disabled.push(name.to_owned());
        }
    }

    let sysmain_start = match reg.read_value(
        Hive::Hklm,
        r"SYSTEM\CurrentControlSet\Services\SysMain",
        "Start",
    ) {
        Ok(Some(RegValue::Dword(v @ 0..=4))) => Some(v),
        _ => None,
    };

    let ac_power_overlay =
        match reg.read_value(Hive::Hklm, POWER_SCHEMES_KEY, "ActiveOverlayAcPowerScheme") {
            Ok(Some(RegValue::String(s))) if !s.trim().is_empty() => Some(s.trim().to_owned()),
            _ => None,
        };

    let paired_bluetooth_count = reg
        .enum_subkeys(Hive::Hklm, BTH_DEVICES_KEY)
        .map(|k| k.len())
        .unwrap_or(0);

    let timezone_id = match reg.read_value(Hive::Hklm, CURRENT_TZ_KEY, "TimeZoneKeyName") {
        Ok(Some(RegValue::String(s))) if !s.trim().is_empty() => Some(s.trim().to_owned()),
        _ => None,
    };

    let mut available_timezones = Vec::new();
    if let Ok(keys) = reg.enum_subkeys(Hive::Hklm, TIME_ZONES_KEY) {
        for tz_id in keys {
            let sub = format!(r"{TIME_ZONES_KEY}\{tz_id}");
            let display = match reg.read_value(Hive::Hklm, &sub, "Display") {
                Ok(Some(RegValue::String(d))) if !d.trim().is_empty() => d.trim().to_owned(),
                _ => tz_id.clone(),
            };
            available_timezones.push((tz_id, display));
        }
        available_timezones.sort_by(|a, b| a.1.cmp(&b.1));
    }

    RegistryHealthChecks {
        secure_boot,
        uefi_ca_2023,
        anticheat_disabled,
        sysmain_start,
        ac_power_overlay,
        paired_bluetooth_count,
        timezone_id,
        available_timezones,
    }
}

#[cfg(not(windows))]
pub fn scan() -> Health {
    Health::default()
}

#[cfg(windows)]
pub fn scan() -> Health {
    win::scan()
}

pub fn set_ac_power_overlay(best_perf: bool) -> anyhow::Result<String> {
    #[cfg(windows)]
    {
        win::set_ac_power_overlay(best_perf)
    }
    #[cfg(not(windows))]
    {
        let _ = best_perf;
        anyhow::bail!("Windows only")
    }
}

pub fn set_memory_compression(enable: bool) -> anyhow::Result<String> {
    #[cfg(windows)]
    {
        win::set_memory_compression(enable)
    }
    #[cfg(not(windows))]
    {
        let _ = enable;
        anyhow::bail!("Windows only")
    }
}

pub fn set_timezone(tz_id: &str) -> anyhow::Result<String> {
    #[cfg(windows)]
    {
        win::set_timezone(tz_id)
    }
    #[cfg(not(windows))]
    {
        let _ = tz_id;
        anyhow::bail!("Windows only")
    }
}

#[cfg(any(windows, test))]
fn parse_reserve(output: &str) -> Option<bool> {
    let mut result = None;
    for line in output.lines() {
        let normalized = line.trim().trim_end_matches('.').to_lowercase();
        let value = match normalized.as_str() {
            "reserved storage is enabled"
            | "reserved storage state : enabled"
            | "reserved storage state: enabled"
            | "зарезервированное хранилище включено"
            | "состояние зарезервированного хранилища : включено"
            | "состояние зарезервированного хранилища: включено" => {
                true
            }
            "reserved storage is disabled"
            | "reserved storage state : disabled"
            | "reserved storage state: disabled"
            | "зарезервированное хранилище отключено"
            | "состояние зарезервированного хранилища : отключено"
            | "состояние зарезервированного хранилища: отключено" => {
                false
            }
            _ => continue,
        };
        if result.is_some_and(|prior| prior != value) {
            return None;
        }
        result = Some(value);
    }
    result
}

#[cfg(any(windows, test))]
fn parse_mmagent_bool(output: &str) -> Option<bool> {
    let trimmed = output.trim().to_ascii_lowercase();
    match trimmed.as_str() {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

#[cfg(windows)]
mod win {
    use super::*;
    use crate::{
        cleaner, host,
        registry::{Hive, RegStore, RegValue, WindowsRegistry},
    };
    use anyhow::{bail, ensure, Result};
    use std::{
        os::windows::process::CommandExt,
        process::{Command, Stdio},
        sync::{mpsc, Mutex},
        thread,
        time::{Duration, Instant},
    };
    use windows::{
        core::{HSTRING, PCWSTR},
        Media::Control::GlobalSystemMediaTransportControlsSessionManager as Sessions,
        Win32::System::{
            Services::*,
            WinRT::{RoInitialize, RoUninitialize, RO_INIT_MULTITHREADED},
        },
    };

    type Reserve = Result<bool, String>;
    static CACHE: Mutex<Option<(Instant, Reserve)>> = Mutex::new(None);
    static MEM_COMP_CACHE: Mutex<Option<(Instant, Option<bool>)>> = Mutex::new(None);

    fn run_with_timeout(
        path: &std::path::Path,
        args: &[&str],
        timeout: Duration,
    ) -> Result<String> {
        use std::io::Read;
        let mut child = Command::new(path)
            .args(args)
            .creation_flags(0x0800_0000)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;

        // Drain stdout & stderr concurrently so large output cannot deadlock the 4 KB Windows pipe.
        let mut out_pipe = child.stdout.take();
        let mut err_pipe = child.stderr.take();
        let out_thread = thread::spawn(move || {
            let mut buf = Vec::new();
            if let Some(ref mut p) = out_pipe {
                let _ = p.read_to_end(&mut buf);
            }
            buf
        });
        let err_thread = thread::spawn(move || {
            let mut buf = Vec::new();
            if let Some(ref mut p) = err_pipe {
                let _ = p.read_to_end(&mut buf);
            }
            buf
        });

        let deadline = Instant::now() + timeout;
        let status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(30)),
                _ => {
                    let _ = child.kill();
                    let _ = child.wait();
                    let _ = out_thread.join();
                    let _ = err_thread.join();
                    bail!("timeout");
                }
            }
        };
        let stdout_bytes = out_thread.join().unwrap_or_default();
        let stderr_bytes = err_thread.join().unwrap_or_default();
        let stdout_text = String::from_utf8_lossy(&stdout_bytes).into_owned();
        if status.success() {
            Ok(stdout_text)
        } else {
            let stderr_text = String::from_utf8_lossy(&stderr_bytes);
            let combined = format!("{} {}", stdout_text.trim(), stderr_text.trim());
            bail!("{status}: {}", combined.trim());
        }
    }

    fn reserve() -> Reserve {
        if !host::is_admin() {
            return Err("DISM: administrator required".into());
        }
        let mut entry = CACHE.lock().map_err(|_| "DISM: unavailable")?;
        if let Some((time, state)) = entry.as_ref() {
            if time.elapsed() < Duration::from_secs(60) {
                return state.clone();
            }
        }
        let result = read_reserve();
        // Do not cache transient errors/timeouts so the next refresh can recover.
        if result.is_ok() {
            *entry = Some((Instant::now(), result.clone()));
        }
        result
    }

    fn read_reserve() -> Reserve {
        let path = host::system_program("dism.exe").map_err(|_| "DISM: missing")?;
        let text = run_with_timeout(
            &path,
            &["/English", "/Online", "/Get-ReservedStorageState"],
            Duration::from_secs(12),
        )
        .map_err(|e| format!("DISM: {e}"))?;
        parse_reserve(&text).ok_or_else(|| "DISM: unknown response".into())
    }

    fn read_memory_compression_uncached() -> Option<bool> {
        if !host::is_admin() {
            return None;
        }
        let ps = host::system_program(r"WindowsPowerShell\v1.0\powershell.exe").ok()?;
        let text = run_with_timeout(
            &ps,
            &[
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "(Get-MMAgent).MemoryCompression",
            ],
            Duration::from_secs(6),
        )
        .ok()?;
        parse_mmagent_bool(&text)
    }

    fn memory_compression() -> Option<bool> {
        if !host::is_admin() {
            return None;
        }
        let mut entry = MEM_COMP_CACHE.lock().ok()?;
        if let Some((time, state)) = entry.as_ref() {
            if time.elapsed() < Duration::from_secs(30) {
                return *state;
            }
        }
        let val = read_memory_compression_uncached();
        if val.is_some() {
            *entry = Some((Instant::now(), val));
        }
        val
    }

    fn invalidate_mem_comp_cache() {
        if let Ok(mut entry) = MEM_COMP_CACHE.lock() {
            *entry = None;
        }
    }

    fn media_count() -> Option<usize> {
        unsafe { RoInitialize(RO_INIT_MULTITHREADED) }.ok()?;
        let count = (|| {
            let request = Sessions::RequestAsync().ok()?;
            let deadline = Instant::now() + Duration::from_millis(1200);
            while request.Status().ok()?.0 == 0 {
                if Instant::now() >= deadline {
                    let _ = request.Cancel();
                    return None;
                }
                thread::sleep(Duration::from_millis(15));
            }
            Some(request.GetResults().ok()?.GetSessions().ok()?.Size().ok()? as usize)
        })();
        unsafe { RoUninitialize() };
        count
    }

    struct Handle(SC_HANDLE);
    impl Drop for Handle {
        fn drop(&mut self) {
            let _ = unsafe { CloseServiceHandle(self.0) };
        }
    }

    fn running(manager: &Handle, name: &str) -> Option<bool> {
        let handle = Handle(
            unsafe { OpenServiceW(manager.0, &HSTRING::from(name), SERVICE_QUERY_STATUS) }.ok()?,
        );
        let mut status = SERVICE_STATUS::default();
        unsafe { QueryServiceStatus(handle.0, &mut status) }.ok()?;
        match status.dwCurrentState {
            SERVICE_RUNNING => Some(true),
            SERVICE_STOPPED => Some(false),
            _ => None,
        }
    }

    fn inspect_services(names: &[&str]) -> Vec<Service> {
        let manager = unsafe { OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), SC_MANAGER_CONNECT) }
            .ok()
            .map(Handle);
        let registry = WindowsRegistry::new();
        names
            .iter()
            .map(|&name| {
                let key = format!(r"SYSTEM\CurrentControlSet\Services\{name}");
                let start = match registry.read_value(Hive::Hklm, &key, "Start") {
                    Ok(Some(RegValue::Dword(value @ 0..=4))) => Some(value),
                    _ => None,
                };
                Service {
                    name: name.into(),
                    start,
                    running: manager.as_ref().and_then(|m| running(m, name)),
                }
            })
            .collect()
    }

    fn power_status() -> (bool, Option<bool>) {
        let mut status = windows_sys::Win32::System::Power::SYSTEM_POWER_STATUS {
            ACLineStatus: 255,
            BatteryFlag: 255,
            BatteryLifePercent: 255,
            SystemStatusFlag: 0,
            BatteryLifeTime: 0,
            BatteryFullLifeTime: 0,
        };
        let ok = unsafe { windows_sys::Win32::System::Power::GetSystemPowerStatus(&mut status) };
        if ok == 0 {
            return (false, None);
        }
        let is_laptop = status.BatteryFlag != 128 && status.BatteryFlag != 255;
        let on_ac = match status.ACLineStatus {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        };
        (is_laptop, on_ac)
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct WinGuid {
        data1: u32,
        data2: u16,
        data3: u16,
        data4: [u8; 8],
    }

    impl WinGuid {
        fn format_lower(&self) -> String {
            format!(
                "{:08x}-{:04x}-{:04x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
                self.data1,
                self.data2,
                self.data3,
                self.data4[0],
                self.data4[1],
                self.data4[2],
                self.data4[3],
                self.data4[4],
                self.data4[5],
                self.data4[6],
                self.data4[7],
            )
        }
    }

    /// Reads the live Windows power overlay via `powrprof.dll!PowerGetActualOverlayScheme`,
    /// which succeeds even without administrator rights on Windows 11 25H2/26H2.
    fn read_actual_overlay_scheme() -> Option<String> {
        use std::{ffi::c_void, os::windows::ffi::OsStrExt, ptr};
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn LoadLibraryExW(name: *const u16, file: *mut c_void, flags: u32) -> *mut c_void;
            fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
            fn FreeLibrary(module: *mut c_void) -> i32;
        }
        let path = host::system_program("powrprof.dll").ok()?;
        let wide: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
        const LOAD_LIBRARY_SEARCH_SYSTEM32: u32 = 0x800;
        let module =
            unsafe { LoadLibraryExW(wide.as_ptr(), ptr::null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32) };
        if module.is_null() {
            return None;
        }
        let result = (|| {
            let proc =
                unsafe { GetProcAddress(module, c"PowerGetActualOverlayScheme".as_ptr().cast()) };
            if proc.is_null() {
                return None;
            }
            type GetOverlayFn = unsafe extern "system" fn(*mut WinGuid) -> u32;
            let func: GetOverlayFn = unsafe { std::mem::transmute(proc) };
            let mut guid = WinGuid::default();
            if unsafe { func(&mut guid) } == 0 {
                Some(guid.format_lower())
            } else {
                None
            }
        })();
        unsafe { FreeLibrary(module) };
        result
    }

    pub(super) fn scan() -> Health {
        let (tx, rx) = mpsc::sync_channel(1);
        let _ = thread::Builder::new()
            .name("studio-media".into())
            .spawn(move || {
                let _ = tx.send(media_count());
            });
        let (mc_tx, mc_rx) = mpsc::sync_channel(1);
        let _ = thread::Builder::new()
            .name("studio-mmagent".into())
            .spawn(move || {
                let _ = mc_tx.send(memory_compression());
            });

        let until = Instant::now() + Duration::from_millis(1800);
        let reserve = reserve();
        let media_services =
            inspect_services(&["Audiosrv", "AudioEndpointBuilder", "MMCSS", "BthAvctpSvc"]);
        let wu_names: Vec<&str> = WU_SERVICES.iter().map(|&(n, _)| n).collect();
        let wu_services = inspect_services(&wu_names);
        let reg = WindowsRegistry::new();
        let checks = audit_registry_health(&reg);
        let (is_laptop, on_ac_power) = power_status();
        let ac_power_overlay = read_actual_overlay_scheme().or(checks.ac_power_overlay);

        Health {
            reserved_storage: reserve.as_ref().ok().copied(),
            reserve_error: reserve.err(),
            media_services,
            media_sessions: rx
                .recv_timeout(until.saturating_duration_since(Instant::now()))
                .ok()
                .flatten(),
            disk: cleaner::system_drive_space(),
            secure_boot: checks.secure_boot,
            uefi_ca_2023: checks.uefi_ca_2023,
            wu_services,
            anticheat_disabled: checks.anticheat_disabled,
            memory_compression: mc_rx
                .recv_timeout(Duration::from_millis(1800))
                .ok()
                .flatten(),
            sysmain_start: checks.sysmain_start,
            is_laptop,
            on_ac_power,
            ac_power_overlay,
            paired_bluetooth_count: checks.paired_bluetooth_count,
            timezone_id: checks.timezone_id,
            available_timezones: checks.available_timezones,
        }
    }

    pub(super) fn set_ac_power_overlay(best_perf: bool) -> Result<String> {
        let (is_laptop, on_ac) = power_status();
        ensure!(is_laptop, "Режим наложения AC предназначен для ноутбуков.");
        ensure!(
            on_ac == Some(true),
            "Ноутбук работает от батареи. Подключите зарядное устройство, чтобы изменить режим от сети."
        );
        let want = if best_perf {
            AC_OVERLAY_BEST_PERF
        } else {
            AC_OVERLAY_BALANCED
        };
        let pcfg = host::system_program("powercfg.exe")?;
        run_with_timeout(&pcfg, &["/overlaysetactive", want], Duration::from_secs(6))?;

        let reg = WindowsRegistry::new();
        let after = read_actual_overlay_scheme()
            .or_else(|| {
                match reg.read_value(Hive::Hklm, POWER_SCHEMES_KEY, "ActiveOverlayAcPowerScheme") {
                    Ok(Some(RegValue::String(s))) if !s.trim().is_empty() => {
                        Some(s.trim().to_owned())
                    }
                    _ => None,
                }
            })
            .unwrap_or_default();
        ensure!(
            after.eq_ignore_ascii_case(want),
            "Windows не подтвердила наложение питания AC (ожидалось {want}, прочитано '{after}'). Наложения работают только при активной стандартной схеме «Сбалансированная»."
        );
        Ok(if best_perf {
            "Режим питания от сети (AC Overlay): Максимальная производительность подтверждена."
                .into()
        } else {
            "Режим питания от сети (AC Overlay): Сбалансированный подтверждён.".into()
        })
    }

    pub(super) fn set_memory_compression(enable: bool) -> Result<String> {
        ensure!(
            host::is_admin(),
            "Для изменения сжатия памяти требуются права администратора."
        );
        let ps = host::system_program(r"WindowsPowerShell\v1.0\powershell.exe")?;
        let cmd = if enable {
            "Enable-MMAgent -MemoryCompression -ErrorAction Stop"
        } else {
            "Disable-MMAgent -MemoryCompression -ErrorAction Stop"
        };
        run_with_timeout(
            &ps,
            &["-NoProfile", "-NonInteractive", "-Command", cmd],
            Duration::from_secs(12),
        )?;
        invalidate_mem_comp_cache();
        let after = read_memory_compression_uncached();
        ensure!(
            after == Some(enable),
            "Сжатие памяти не подтвердилось после записи (прочитано {after:?})."
        );
        Ok(if enable {
            "Сжатие памяти включено и подтверждено (полный эффект после перезагрузки).".into()
        } else {
            "Сжатие памяти отключено и подтверждено (полный эффект после перезагрузки).".into()
        })
    }

    pub(super) fn set_timezone(tz_id: &str) -> Result<String> {
        let reg = WindowsRegistry::new();
        let valid = reg
            .enum_subkeys(Hive::Hklm, TIME_ZONES_KEY)
            .unwrap_or_default()
            .into_iter()
            .any(|k| k == tz_id);
        ensure!(valid, "Неизвестный часовой пояс Windows: {tz_id}");

        let tzutil = host::system_program("tzutil.exe")?;
        run_with_timeout(&tzutil, &["/s", tz_id], Duration::from_secs(6))?;
        let readback = run_with_timeout(&tzutil, &["/g"], Duration::from_secs(4))?;
        ensure!(
            readback.trim().eq_ignore_ascii_case(tz_id),
            "Часовой пояс не подтверждён (ожидалось '{tz_id}', прочитано '{}')",
            readback.trim()
        );
        let sync_note = match host::system_program("w32tm.exe") {
            Ok(w32tm) => match run_with_timeout(&w32tm, &["/resync"], Duration::from_secs(6)) {
                Ok(_) => " · время синхронизировано",
                Err(_) => " · служба времени не ответила (синхронизация при следующем сеансе)",
            },
            Err(_) => "",
        };
        Ok(format!("Часовой пояс подтверждён: {tz_id}{sync_note}."))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::MockRegistry;

    #[test]
    fn dism_reserve_is_independent_of_servicing_activity() {
        assert_eq!(
            parse_reserve(
                "Image Version: 10.0\r\nReserved storage is enabled.\r\nThe operation completed successfully."
            ),
            Some(true)
        );
        assert_eq!(
            parse_reserve(" Reserved Storage State : Disabled "),
            Some(false)
        );
        assert_eq!(parse_reserve("Reserved storage is disabled."), Some(false));
        assert_eq!(
            parse_reserve("Зарезервированное хранилище включено."),
            Some(true)
        );
        assert_eq!(
            parse_reserve("Состояние зарезервированного хранилища: отключено"),
            Some(false)
        );
    }

    #[test]
    fn unknown_and_conflicting_reserve_output_do_not_imply_disabled() {
        for value in [
            "",
            "Reserved storage is currently in use.",
            "Error: reserved storage is disabled.",
            "Reserved storage is disabled.\nReserved storage is enabled.",
        ] {
            assert_eq!(parse_reserve(value), None);
        }
    }

    #[test]
    fn audits_secure_boot_anticheat_and_wu_repair_safely() {
        let mut reg = MockRegistry::new();
        reg.seed(
            Hive::Hklm,
            SECURE_BOOT_STATE_KEY,
            "UEFISecureBootEnabled",
            RegValue::Dword(1),
        );
        reg.seed(
            Hive::Hklm,
            SECURE_BOOT_SERVICING_KEY,
            "WindowsUEFICA2023Capable",
            RegValue::Dword(2),
        );
        reg.seed(
            Hive::Hklm,
            r"SYSTEM\CurrentControlSet\Services\vgc",
            "Start",
            RegValue::Dword(4),
        );
        reg.seed(
            Hive::Hklm,
            r"SYSTEM\CurrentControlSet\Services\BTHPORT\Parameters\Devices\112233445566",
            "Name",
            RegValue::String("Mouse".into()),
        );
        reg.seed(
            Hive::Hklm,
            POWER_SCHEMES_KEY,
            "ActiveOverlayAcPowerScheme",
            RegValue::String(AC_OVERLAY_BEST_PERF.into()),
        );

        let checks = audit_registry_health(&reg);
        assert_eq!(checks.secure_boot, Some(true));
        assert_eq!(checks.uefi_ca_2023.as_deref(), Some("Updated (CA 2023)"));
        assert_eq!(checks.anticheat_disabled, vec!["vgc"]);
        assert_eq!(checks.paired_bluetooth_count, 1);
        assert!(is_ac_overlay_best_perf(checks.ac_power_overlay.as_deref()));

        let h = Health {
            wu_services: vec![
                Service {
                    name: "wuauserv".into(),
                    start: Some(4),
                    running: Some(false),
                },
                Service {
                    name: "BFE".into(),
                    start: Some(2),
                    running: Some(true),
                },
            ],
            ..Default::default()
        };
        let ops = broken_wu_repair_ops(&h);
        assert_eq!(ops.len(), 1);
        assert!(ops[0].subkey.ends_with("wuauserv"));
    }

    #[test]
    fn parses_mmagent_booleans_strictly() {
        assert_eq!(parse_mmagent_bool("True\r\n"), Some(true));
        assert_eq!(parse_mmagent_bool(" false "), Some(false));
        assert_eq!(parse_mmagent_bool("error"), None);
    }
}
