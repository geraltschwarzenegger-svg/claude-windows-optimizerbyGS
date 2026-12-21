//! NVIDIA DRS inspection and guarded V5 changes to the Base Profile.
//! Only public DWORDs, only after confirmation, using a fresh DRS session.
//! ABI, interface IDs and public enums: NVIDIA/nvapi (nvapi.h,
//! nvapi_interface.h, NvApiDriverSettings.h). The two ULL flags are
//! Inspector conventions documented in the bundled CustomSettingNames.xml.
use serde::Serialize;

#[cfg(any(test, all(windows, target_arch = "x86_64")))]
mod ids;
#[cfg(any(test, all(windows, target_arch = "x86_64")))]
mod plan;
#[cfg(all(windows, target_arch = "x86_64"))]
pub use plan::{apply_v5, clear_stale_backup, restore_plan, restore_v5};
#[cfg(all(windows, target_arch = "x86_64"))]
pub(super) static DRS_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum NvScaling {
    Default,
    FullScreen,
    AspectRatio,
    NoScaling,
}

impl NvScaling {
    /// Official NVAPI `_NV_SCALING` values from `nvapi.h`:
    /// 0 = DEFAULT, 2 = GPU_SCALING_TO_NATIVE (Full-screen),
    /// 3 = GPU_SCANOUT_TO_NATIVE (No scaling), 5 = ASPECT_SCALING_TO_NATIVE.
    pub fn to_nvapi(self) -> u32 {
        match self {
            Self::Default => 0,
            Self::FullScreen => 2,
            Self::NoScaling => 3,
            Self::AspectRatio => 5,
        }
    }

    pub fn from_nvapi(code: u32) -> Option<Self> {
        match code {
            0 => Some(Self::Default),
            2 => Some(Self::FullScreen),
            3 => Some(Self::NoScaling),
            5 => Some(Self::AspectRatio),
            _ => None,
        }
    }

    pub fn label(self, ru: bool) -> &'static str {
        match (self, ru) {
            (Self::Default, true) => "По умолчанию",
            (Self::Default, false) => "Default",
            (Self::FullScreen, true) => "На весь экран",
            (Self::FullScreen, false) => "Full-screen",
            (Self::AspectRatio, true) => "Формат изображения",
            (Self::AspectRatio, false) => "Aspect ratio",
            (Self::NoScaling, true) => "Без масштабирования",
            (Self::NoScaling, false) => "No scaling",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct NvidiaDisplayState {
    pub vibrance: Option<i32>,
    pub vibrance_min: i32,
    pub vibrance_max: i32,
    pub vibrance_default: i32,
    pub vrr_supported: Option<bool>,
    pub scaling: Option<NvScaling>,
    pub display_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct NvidiaAudit {
    pub driver: u32,
    pub power: Option<String>,
    pub shader_cache: Option<String>,
    pub low_latency: Option<String>,
    pub gsync: Option<String>,
    pub power_raw: Option<u32>,
    pub shader_cache_limit_raw: Option<u32>,
    pub gsync_enabled: Option<bool>,
    pub display: NvidiaDisplayState,
    pub matched: usize,
    pub total: usize,
    pub unavailable: usize,
    pub error: Option<String>,
    pub settings: Vec<Setting>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Setting {
    pub predefined: bool,
    pub restore_default: bool,
    pub name: &'static str,
    pub id: u32,
    pub expected: u32,
    pub current: Option<u32>,
    pub error: Option<String>,
}

// Laptop installers can override the power mode. These values only describe
// the desktop file. A mismatch does not imply a bad driver or a missing tweak.
#[cfg(any(test, all(windows, target_arch = "x86_64")))]
const TARGETS: [(&str, u32, u32); 7] = [
    ("Power management", 0x1057_eb71, 1),
    ("Shader cache", 0x0019_8fff, 1),
    ("Shader cache limit", 0x00ac_8497, u32::MAX),
    ("ULL panel", 0x0005_f543, 0),
    ("ULL driver flag", 0x1083_5000, 0),
    ("G-SYNC profile mode", 0x1194_f158, 0),
    ("G-SYNC app override", 0x10a8_79cf, 1),
];

#[cfg(any(test, all(windows, target_arch = "x86_64")))]
fn value(v: u32, names: &[&str]) -> String {
    names
        .get(v as usize)
        .map(|s| s.to_string())
        .unwrap_or_else(|| format!("0x{v:08X}"))
}

#[cfg(any(test, all(windows, target_arch = "x86_64")))]
fn inspect(mut get: impl FnMut(u32) -> Result<u32, String>) -> NvidiaAudit {
    let settings = TARGETS.map(|(name, id, expected)| {
        let result = get(id);
        Setting {
            predefined: false,
            restore_default: false,
            name,
            id,
            expected,
            current: result.as_ref().ok().copied(),
            error: result.err(),
        }
    });
    let [power, cache, limit, panel, flag, mode, app] = settings.each_ref().map(|s| s.current);
    NvidiaAudit {
        driver: 0,
        power: power.map(|v| {
            value(
                v,
                &[
                    "Adaptive",
                    "Prefer maximum performance",
                    "Driver controlled",
                    "Consistent performance",
                    "Prefer minimum",
                    "Optimal power",
                ],
            )
        }),
        shader_cache: match (cache, limit) {
            (Some(0), _) => Some("Off".into()),
            (Some(1), Some(u32::MAX)) => Some("Unlimited".into()),
            (Some(1), Some(0)) => Some("On · limit 0 (Off)".into()),
            (Some(1), Some(v)) => Some(format!("{v} MB")),
            (Some(1), None) => Some("On · ? MB".into()),
            _ => None,
        },
        // Keep the control panel selection and scheduler flag separate.
        // Neither one proves that a running game actually uses ULL.
        low_latency: panel.zip(flag).map(|(p, f)| {
            format!(
                "{} · FRL {}",
                value(p, &["Off", "On", "Ultra"]),
                value(f, &["Off", "On"])
            )
        }),
        gsync: mode.zip(app).map(|(m, a)| {
            format!(
                "{} · {}",
                value(m, &["Off", "Fullscreen", "Windowed + fullscreen"]),
                value(a, &["Allow", "Force off", "Disallow", "ULMB", "Fixed Hz"])
            )
        }),
        power_raw: power,
        shader_cache_limit_raw: limit,
        gsync_enabled: mode.zip(app).map(|(m, a)| m != 0 && a == 0),
        display: NvidiaDisplayState::default(),
        matched: settings
            .iter()
            .filter(|s| s.current == Some(s.expected))
            .count(),
        total: settings.len(),
        unavailable: settings.iter().filter(|s| s.current.is_none()).count(),
        settings: settings.into(),
        error: None,
    }
}

pub fn scan() -> NvidiaAudit {
    #[cfg(all(windows, target_arch = "x86_64"))]
    let error = match win::scan_with_display() {
        Ok(audit) => return audit,
        Err(message) => message,
    };
    #[cfg(not(all(windows, target_arch = "x86_64")))]
    let error = "NVAPI requires Windows x64".to_owned();
    NvidiaAudit {
        error: Some(error),
        total: 78,
        unavailable: 78,
        ..Default::default()
    }
}

/// Applies Digital Vibrance percentage (clamped to reported driver range) across active NVIDIA displays with readback verification.
pub fn set_vibrance(percent: i32) -> anyhow::Result<String> {
    #[cfg(all(windows, target_arch = "x86_64"))]
    {
        win::set_vibrance(percent).map_err(anyhow::Error::msg)
    }
    #[cfg(not(all(windows, target_arch = "x86_64")))]
    {
        let _ = percent;
        anyhow::bail!("NVAPI requires Windows x64")
    }
}

/// Applies GPU Scaling mode across active NVIDIA display targets with readback verification.
pub fn set_scaling(mode: NvScaling) -> anyhow::Result<String> {
    #[cfg(all(windows, target_arch = "x86_64"))]
    {
        win::set_scaling(mode).map_err(anyhow::Error::msg)
    }
    #[cfg(not(all(windows, target_arch = "x86_64")))]
    {
        let _ = mode;
        anyhow::bail!("NVAPI requires Windows x64")
    }
}

/// Applies a targeted set of documented public DWORD settings to the NVIDIA Base Profile,
/// saving the session and verifying exact readback. `None` restores driver default via DeleteSetting.
pub fn apply_drs_updates(label: &str, updates: &[(u32, Option<u32>)]) -> anyhow::Result<String> {
    #[cfg(all(windows, target_arch = "x86_64"))]
    {
        for &(id, _) in updates {
            anyhow::ensure!(
                ids::PUBLIC.iter().any(|&(known, _)| known == id),
                "Недопустимый идентификатор NVDRS 0x{id:08X}"
            );
        }
        win::apply_drs_updates(label, updates).map_err(anyhow::Error::msg)
    }
    #[cfg(not(all(windows, target_arch = "x86_64")))]
    {
        let _ = (label, updates);
        anyhow::bail!("NVAPI requires Windows x64")
    }
}

/// Documented public VRR/G-SYNC Base Profile DWORDs.
pub fn gsync_profile_updates(enable: bool) -> Vec<(u32, Option<u32>)> {
    if enable {
        vec![
            (0x1094_f157, Some(1)),
            (0x1094_f1f7, Some(1)),
            (0x1194_f158, Some(1)),
            (0x10a8_79cf, Some(0)),
            (0x10a8_79ac, Some(0)),
            (0x10a8_79ce, Some(1)),
        ]
    } else {
        vec![
            (0x1094_f157, Some(0)),
            (0x1094_f1f7, Some(0)),
            (0x1194_f158, Some(0)),
            (0x10a8_79cf, Some(1)),
            (0x10a8_79ac, Some(1)),
            (0x10a8_79ce, Some(0)),
        ]
    }
}

/// Documented Shader Disk Cache max size (`PS_SHADERDISKCACHE_MAX_SIZE`):
/// `unlimited = true` sets `0xFFFF_FFFF`; `false` sets `16384 MB` (`0x4000`, driver standard cap).
pub fn shader_cache_updates(unlimited: bool) -> Vec<(u32, Option<u32>)> {
    vec![
        (0x0019_8fff, Some(1)),
        (0x00ac_8497, Some(if unlimited { u32::MAX } else { 0x4000 })),
    ]
}

/// Documented GPU Power Management Mode (`PREFERRED_PSTATE`):
/// `prefer_max = true` -> 1 (Prefer maximum performance); `false` -> 5 (Optimal/Normal power).
pub fn gpu_power_drs_updates(prefer_max: bool) -> Vec<(u32, Option<u32>)> {
    vec![(0x1057_eb71, Some(if prefer_max { 1 } else { 5 }))]
}

#[cfg(all(windows, target_arch = "x86_64"))]
mod win {
    use super::*;
    use std::{ffi::c_void, mem, os::windows::ffi::OsStrExt, ptr};

    type Handle = *mut c_void;
    type Query = unsafe extern "C" fn(u32) -> Handle;
    type Init = unsafe extern "C" fn() -> i32;
    type Create = unsafe extern "C" fn(*mut Handle) -> i32;
    type SessionFn = unsafe extern "C" fn(Handle) -> i32;
    type Profile = unsafe extern "C" fn(Handle, *mut Handle) -> i32;
    type Get = unsafe extern "C" fn(Handle, Handle, u32, *mut DrsSetting) -> i32;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn LoadLibraryExW(name: *const u16, file: Handle, flags: u32) -> Handle;
        fn GetProcAddress(module: Handle, name: *const u8) -> Handle;
        fn FreeLibrary(module: Handle) -> i32;
    }

    // NVDRS_SETTING_V1 uses pack(4). Each union is the size of
    // NVDRS_BINARY_SETTING (one length DWORD and a 4096-byte payload).
    #[repr(C)]
    struct DrsSetting {
        version: u32,
        name: [u16; 2048],
        id: u32,
        kind: u32,
        location: u32,
        is_default: u32,
        has_default: u32,
        default_value: [u32; 1025],
        current: [u32; 1025],
    }
    const _: () = assert!(
        mem::size_of::<DrsSetting>() == 12320 && mem::offset_of!(DrsSetting, current) == 8220
    );

    struct Library(Handle);
    impl Drop for Library {
        fn drop(&mut self) {
            // SAFETY: this guard owns the LoadLibraryExW reference.
            unsafe {
                FreeLibrary(self.0);
            }
        }
    }

    struct Driver(Init);
    impl Drop for Driver {
        fn drop(&mut self) {
            // SAFETY: created only after a successful NvAPI_Initialize.
            unsafe {
                (self.0)();
            }
        }
    }

    struct Session(Handle, SessionFn);
    impl Drop for Session {
        fn drop(&mut self) {
            // SAFETY: only created for a valid session, before driver unload.
            unsafe {
                (self.1)(self.0);
            }
        }
    }

    fn check(call: &str, code: i32) -> Result<(), String> {
        if code == 0 {
            Ok(())
        } else if matches!(code, -137 | -175) {
            Err(format!("NVAPI {call} ({code}) • доступ запрещён. Для этой операции могут понадобиться права администратора."))
        } else {
            Err(format!("NVAPI {call} ({code})"))
        }
    }

    type Set = unsafe extern "C" fn(Handle, Handle, *mut DrsSetting) -> i32;
    type Delete = unsafe extern "C" fn(Handle, Handle, u32) -> i32;
    type Version = unsafe extern "C" fn(*mut u32, *mut u8) -> i32;
    type Write<'a> = &'a dyn Fn(&NvidiaAudit, &mut bool) -> Result<(), String>;
    pub(super) fn session<T>(
        run: impl FnOnce(NvidiaAudit, Write<'_>) -> Result<T, String>,
    ) -> Result<T, String> {
        session_inner(false, run)
    }

    pub(super) fn scan_with_display() -> Result<NvidiaAudit, String> {
        session_inner(true, |audit, _| Ok(audit))
    }

    fn session_inner<T>(
        include_display: bool,
        run: impl FnOnce(NvidiaAudit, Write<'_>) -> Result<T, String>,
    ) -> Result<T, String> {
        let path = crate::host::system_program("nvapi64.dll").map_err(|e| e.to_string())?;
        let path: Vec<_> = path.as_os_str().encode_wide().chain([0]).collect();
        const LOAD_LIBRARY_SEARCH_SYSTEM32: u32 = 0x800;
        // SAFETY: absolute OS system directory, no user input, restrict
        // dependency loading to System32. Never fall back to a relative DLL.
        let module =
            unsafe { LoadLibraryExW(path.as_ptr(), ptr::null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32) };
        if module.is_null() {
            return Err(format!("nvapi64.dll: {}", std::io::Error::last_os_error()));
        }
        let lib = Library(module);
        // SAFETY: the DLL stays loaded until after the session and API guards.
        let proc = unsafe { GetProcAddress(lib.0, c"nvapi_QueryInterface".as_ptr().cast()) };
        if proc.is_null() {
            return Err("NVAPI QueryInterface".into());
        }
        // SAFETY: named export and typed IDs below match the x64 NVAPI ABI.
        let query = unsafe { mem::transmute::<Handle, Query>(proc) };
        macro_rules! function {
            ($id:literal,$ty:ty) => {{
                // SAFETY: each ID is a compile-time constant paired with its
                // documented function type. No function is used after unload.
                let address = unsafe { query($id) };
                if address.is_null() {
                    return Err(format!("NVAPI interface 0x{:08X}", $id as u32));
                }
                unsafe { mem::transmute::<Handle, $ty>(address) }
            }};
        }
        let init = function!(0x0150_e828, Init);
        let unload = function!(0xd22b_dd7e, Init);
        // SAFETY: no arguments or buffers. The driver guard pairs init/unload.
        check("Initialize", unsafe { init() })?;
        let _driver = Driver(unload);
        let create = function!(0x0694_d52e, Create);
        let destroy = function!(0xdad9_cff8, SessionFn);
        let load = function!(0x375d_bd6b, SessionFn);
        let base = function!(0xda84_66a0, Profile);
        let get = function!(0x73bf_8338, Get);

        let mut handle = ptr::null_mut();
        // SAFETY: writable output handles are checked before use.
        check("CreateSession", unsafe { create(&mut handle) })?;
        if handle.is_null() {
            return Err("NVAPI null session".into());
        }
        let session = Session(handle, destroy);
        let mut profile = ptr::null_mut();
        // SAFETY: live session, mutable storage for DRS profile handle.
        check("LoadSettings", unsafe { load(session.0) })?;
        check("GetBaseProfile", unsafe { base(session.0, &mut profile) })?;
        if profile.is_null() {
            return Err("NVAPI null base profile".into());
        }
        let version = function!(0x2926_aaad, Version);
        let mut driver = 0;
        let mut branch = [0u8; 64];
        // SAFETY: NvAPI_ShortString contains exactly 64 chars.
        check("DriverVersion", unsafe {
            version(&mut driver, branch.as_mut_ptr())
        })?;
        let mut status = windows_sys::Win32::System::Power::SYSTEM_POWER_STATUS {
            ACLineStatus: 0,
            BatteryFlag: 255,
            BatteryLifePercent: 255,
            SystemStatusFlag: 0,
            BatteryLifeTime: 0,
            BatteryFullLifeTime: 0,
        };
        // SAFETY: caller provides writable SYSTEM_POWER_STATUS.
        let desktop =
            unsafe { windows_sys::Win32::System::Power::GetSystemPowerStatus(&mut status) } != 0
                && status.BatteryFlag == 128;
        let mut audit = plan::profile(driver, desktop, |id| {
            // SAFETY: DrsSetting consists exclusively of integer fields.
            let mut s: DrsSetting = unsafe { mem::zeroed() };
            s.version = (1 << 16) | mem::size_of::<DrsSetting>() as u32;
            // SAFETY: both handles stay valid for this synchronous query.
            check("GetSetting", unsafe { get(session.0, profile, id, &mut s) })?;
            if s.id != id || s.kind != 0 {
                return Err(format!("Unexpected NVDRS DWORD 0x{id:08X}"));
            }
            if !matches!(s.location, 0 | 2 | 3) || (s.location == 3 && s.is_default == 0) {
                return Err("Неизвестный источник параметра".to_owned());
            }
            Ok((s.current[0], s.is_default != 0))
        });
        if include_display {
            audit.display = scan_display_state_with_query(query);
        }
        run(audit, &|plan, saving| {
            let set = function!(0x577d_d202, Set);
            let delete = function!(0xe4a2_6362, Delete);
            let save = function!(0xfcbc_7e14, SessionFn);
            for item in &plan.settings {
                if item.error.is_some()
                    || item.current.is_none()
                    || item.current == Some(item.expected)
                {
                    continue;
                }
                let status = if item.restore_default {
                    // SAFETY: deletes only a confirmed override, restoring the
                    // original driver-provided value, never a fabricated zero.
                    unsafe { delete(session.0, profile, item.id) }
                } else {
                    // SAFETY: integer-only buffer with correct DRS ABI and type.
                    let mut row: DrsSetting = unsafe { mem::zeroed() };
                    row.version = (1 << 16) | mem::size_of::<DrsSetting>() as u32;
                    row.id = item.id;
                    row.current[0] = item.expected;
                    unsafe { set(session.0, profile, &mut row) }
                };
                // A failed operation drops the entire unsaved staging session.
                check(&format!("DRS 0x{:08X}", item.id), status)?;
            }
            *saving = true;
            // SAFETY: the session guard lives through this call.
            check("SaveSettings", unsafe { save(session.0) })
        })
    }

    struct NvApiCtx {
        // Rust drops struct fields in declaration order:
        // _driver (NvAPI_Unload) MUST drop BEFORE _lib (FreeLibrary)!
        _driver: Driver,
        _lib: Library,
        query: Query,
    }

    impl NvApiCtx {
        fn open() -> Result<Self, String> {
            let path = crate::host::system_program("nvapi64.dll").map_err(|e| e.to_string())?;
            let path: Vec<_> = path.as_os_str().encode_wide().chain([0]).collect();
            const LOAD_LIBRARY_SEARCH_SYSTEM32: u32 = 0x800;
            let module = unsafe {
                LoadLibraryExW(path.as_ptr(), ptr::null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32)
            };
            if module.is_null() {
                return Err(format!("nvapi64.dll: {}", std::io::Error::last_os_error()));
            }
            let lib = Library(module);
            let proc = unsafe { GetProcAddress(lib.0, c"nvapi_QueryInterface".as_ptr().cast()) };
            if proc.is_null() {
                return Err("NVAPI QueryInterface".into());
            }
            let query = unsafe { mem::transmute::<Handle, Query>(proc) };
            let init_ptr = unsafe { query(0x0150_e828) };
            let unload_ptr = unsafe { query(0xd22b_dd7e) };
            if init_ptr.is_null() || unload_ptr.is_null() {
                return Err("NVAPI Initialize/Unload unavailable".into());
            }
            let init = unsafe { mem::transmute::<Handle, Init>(init_ptr) };
            let unload = unsafe { mem::transmute::<Handle, Init>(unload_ptr) };
            check("Initialize", unsafe { init() })?;
            Ok(Self {
                _driver: Driver(unload),
                _lib: lib,
                query,
            })
        }
    }

    unsafe fn query_fn<F>(query: Query, id: u32) -> Result<F, String> {
        let addr = unsafe { query(id) };
        if addr.is_null() {
            return Err(format!("NVAPI interface 0x{id:08X}"));
        }
        Ok(unsafe { mem::transmute_copy::<Handle, F>(&addr) })
    }

    #[repr(C, align(4))]
    struct MonitorCapsBuf([u8; 68]);

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct DvcInfoEx {
        version: u32,
        current_level: i32,
        min_level: i32,
        max_level: i32,
        default_level: i32,
    }
    const _: () = assert!(mem::size_of::<DvcInfoEx>() == 20);

    type EnumDisp = unsafe extern "C" fn(u32, *mut Handle) -> i32;
    type DvcFn = unsafe extern "C" fn(Handle, u32, *mut DvcInfoEx) -> i32;
    type DispIdByName = unsafe extern "C" fn(*const u8, *mut u32) -> i32;
    type DispCaps = unsafe extern "C" fn(u32, *mut u8) -> i32;
    type GetDispCfg = unsafe extern "C" fn(*mut u32, *mut u8) -> i32;
    type SetDispCfg = unsafe extern "C" fn(u32, *mut u8, u32) -> i32;

    fn probe_vrr(query: Query) -> Option<bool> {
        let find: DispIdByName = unsafe { query_fn(query, 0xae45_7190) }.ok()?;
        let caps: DispCaps = unsafe { query_fn(query, 0x3b05_c7e1) }.ok()?;
        let mut seen: Option<bool> = None;
        for n in 1..=32 {
            let name = format!("\\\\.\\DISPLAY{n}\0");
            let mut disp_id = 0u32;
            if unsafe { find(name.as_ptr(), &mut disp_id) } != 0 {
                continue;
            }
            let mut aligned = MonitorCapsBuf([0u8; 68]);
            let buf = &mut aligned.0;
            let ver: u32 = 68 | (1 << 16);
            buf[0..4].copy_from_slice(&ver.to_le_bytes());
            buf[4..6].copy_from_slice(&(68u16).to_le_bytes());
            buf[8..12].copy_from_slice(&(0x1002u32).to_le_bytes());
            if unsafe { caps(disp_id, buf.as_mut_ptr()) } != 0 {
                continue;
            }
            if (buf[16] & 1) == 0 {
                continue;
            }
            let supported = (buf[17] & 1) != 0;
            if supported {
                return Some(true);
            }
            seen = Some(false);
        }
        seen
    }

    fn alloc_aligned(bytes: usize) -> Vec<u64> {
        vec![0u64; bytes.div_ceil(8)]
    }

    fn as_bytes_mut(buf: &mut [u64], byte_len: usize) -> &mut [u8] {
        debug_assert!(byte_len <= std::mem::size_of_val(buf));
        // SAFETY: `buf` is valid, uniquely borrowed, 8-byte aligned, and at least `byte_len` bytes long.
        unsafe { std::slice::from_raw_parts_mut(buf.as_mut_ptr().cast::<u8>(), byte_len) }
    }

    fn access_scaling(query: Query, want: Option<NvScaling>) -> Result<Vec<NvScaling>, String> {
        const PATH_SZ: usize = 48;
        const TARGET_SZ: usize = 24;
        const DETAIL_SZ: usize = 128;
        const SOURCE_SZ: usize = 32;

        let get_cfg: GetDispCfg = unsafe { query_fn(query, 0x11ab_ccf8) }?;
        let set_cfg: SetDispCfg = unsafe { query_fn(query, 0x5d8c_f8de) }?;

        let mut count = 0u32;
        check("GetDisplayConfig(count)", unsafe {
            get_cfg(&mut count, ptr::null_mut())
        })?;
        if count == 0 || count > 32 {
            return Err("Активные пути вывода NVIDIA не найдены".into());
        }

        let path_count = count as usize;
        let paths_len = path_count * PATH_SZ;
        let mut paths_aligned = alloc_aligned(paths_len);
        let path_ver: u32 = (PATH_SZ as u32) | (2 << 16);
        {
            let paths = as_bytes_mut(&mut paths_aligned, paths_len);
            for i in 0..path_count {
                paths[i * PATH_SZ..i * PATH_SZ + 4].copy_from_slice(&path_ver.to_le_bytes());
            }
        }
        check("GetDisplayConfig(paths)", unsafe {
            get_cfg(&mut count, paths_aligned.as_mut_ptr().cast::<u8>())
        })?;
        let actual_paths = (count as usize).min(path_count);

        let mut target_bufs: Vec<Vec<u64>> = Vec::with_capacity(actual_paths);
        let mut source_bufs: Vec<Vec<u64>> = Vec::with_capacity(actual_paths);
        let mut detail_bufs: Vec<Vec<u64>> = Vec::new();
        let detail_ver: u32 = (DETAIL_SZ as u32) | (1 << 16);

        {
            let paths = as_bytes_mut(&mut paths_aligned, paths_len);
            for i in 0..actual_paths {
                let base = i * PATH_SZ;
                let t_cnt = (u32::from_le_bytes(paths[base + 8..base + 12].try_into().unwrap())
                    as usize)
                    .min(16);
                let t_len = t_cnt.max(1) * TARGET_SZ;
                let mut t_buf = alloc_aligned(t_len);
                let s_buf = alloc_aligned(SOURCE_SZ);
                {
                    let t_bytes = as_bytes_mut(&mut t_buf, t_len);
                    for k in 0..t_cnt {
                        let mut d_buf = alloc_aligned(DETAIL_SZ);
                        as_bytes_mut(&mut d_buf, DETAIL_SZ)[0..4]
                            .copy_from_slice(&detail_ver.to_le_bytes());
                        let d_ptr = d_buf.as_mut_ptr() as usize;
                        t_bytes[k * TARGET_SZ + 8..k * TARGET_SZ + 16]
                            .copy_from_slice(&d_ptr.to_le_bytes());
                        detail_bufs.push(d_buf);
                    }
                }
                let t_ptr = t_buf.as_mut_ptr() as usize;
                let s_ptr = s_buf.as_ptr() as usize;
                paths[base + 16..base + 24].copy_from_slice(&t_ptr.to_le_bytes());
                paths[base + 24..base + 32].copy_from_slice(&s_ptr.to_le_bytes());
                target_bufs.push(t_buf);
                source_bufs.push(s_buf);
            }
        }

        check("GetDisplayConfig(detail)", unsafe {
            get_cfg(&mut count, paths_aligned.as_mut_ptr().cast::<u8>())
        })?;
        let actual_paths = (count as usize).min(actual_paths);

        let mut modes = Vec::new();
        let mut changed = false;
        let mut d_idx = 0usize;
        {
            let paths = as_bytes_mut(&mut paths_aligned, paths_len);
            for i in 0..actual_paths {
                let base = i * PATH_SZ;
                let t_cnt = (u32::from_le_bytes(paths[base + 8..base + 12].try_into().unwrap())
                    as usize)
                    .min(16);
                let flags = u32::from_le_bytes(paths[base + 32..base + 36].try_into().unwrap());
                let is_non_nv = (flags & 1) != 0;
                for _ in 0..t_cnt {
                    let Some(d_aligned) = detail_bufs.get_mut(d_idx) else {
                        break;
                    };
                    d_idx += 1;
                    if is_non_nv {
                        continue;
                    }
                    let d_buf = as_bytes_mut(d_aligned, DETAIL_SZ);
                    let raw = u32::from_le_bytes(d_buf[8..12].try_into().unwrap());
                    if let Some(target_mode) = want {
                        let want_raw = target_mode.to_nvapi();
                        if raw != want_raw {
                            d_buf[8..12].copy_from_slice(&want_raw.to_le_bytes());
                            changed = true;
                        }
                        modes.push(target_mode);
                    } else if let Some(parsed) = NvScaling::from_nvapi(raw) {
                        modes.push(parsed);
                    }
                }
            }
        }

        if changed {
            // Flag 1 = NV_DISPLAYCONFIG_VALIDATE_ONLY; Flag 2 = NV_DISPLAYCONFIG_SAVE_TO_PERSISTENCE
            check("SetDisplayConfig(validate)", unsafe {
                set_cfg(
                    actual_paths as u32,
                    paths_aligned.as_mut_ptr().cast::<u8>(),
                    1,
                )
            })?;
            check("SetDisplayConfig", unsafe {
                set_cfg(
                    actual_paths as u32,
                    paths_aligned.as_mut_ptr().cast::<u8>(),
                    2,
                )
            })?;
        }
        // Keep buffers alive strictly past SetDisplayConfig.
        drop(detail_bufs);
        drop(target_bufs);
        drop(source_bufs);
        Ok(modes)
    }

    fn scan_display_state_with_query(query: Query) -> NvidiaDisplayState {
        let mut state = NvidiaDisplayState {
            vrr_supported: probe_vrr(query),
            scaling: access_scaling(query, None)
                .ok()
                .and_then(|v| v.into_iter().next()),
            ..Default::default()
        };
        if let (Ok(each), Ok(get_dvc)) = (
            unsafe { query_fn::<EnumDisp>(query, 0x9abd_d40d) },
            unsafe { query_fn::<DvcFn>(query, 0x0e45_002d) },
        ) {
            for i in 0..16u32 {
                let mut h = ptr::null_mut();
                if unsafe { each(i, &mut h) } != 0 || h.is_null() {
                    break;
                }
                let mut info = DvcInfoEx {
                    version: (mem::size_of::<DvcInfoEx>() as u32) | (1 << 16),
                    current_level: 0,
                    min_level: 0,
                    max_level: 0,
                    default_level: 0,
                };
                if unsafe { get_dvc(h, 0, &mut info) } == 0 && info.max_level > info.min_level {
                    state.display_count += 1;
                    if state.vibrance.is_none() {
                        state.vibrance = Some(info.current_level);
                        state.vibrance_min = info.min_level;
                        state.vibrance_max = info.max_level;
                        state.vibrance_default = info.default_level;
                    }
                }
            }
        }
        state
    }

    pub(super) fn set_vibrance(percent: i32) -> Result<String, String> {
        let ctx = NvApiCtx::open()?;
        let each: EnumDisp = unsafe { query_fn(ctx.query, 0x9abd_d40d) }?;
        let get_dvc: DvcFn = unsafe { query_fn(ctx.query, 0x0e45_002d) }?;
        let set_dvc: DvcFn = unsafe { query_fn(ctx.query, 0x4a82_c2b1) }?;

        let mut updated = 0usize;
        let mut verified_levels = Vec::new();
        for i in 0..16u32 {
            let mut h = ptr::null_mut();
            if unsafe { each(i, &mut h) } != 0 || h.is_null() {
                break;
            }
            let mut info = DvcInfoEx {
                version: (mem::size_of::<DvcInfoEx>() as u32) | (1 << 16),
                current_level: 0,
                min_level: 0,
                max_level: 0,
                default_level: 0,
            };
            if unsafe { get_dvc(h, 0, &mut info) } != 0 || info.max_level <= info.min_level {
                continue;
            }
            let clamped = percent.clamp(info.min_level, info.max_level);
            if info.current_level != clamped {
                info.current_level = clamped;
                check("SetDVCLevelEx", unsafe { set_dvc(h, 0, &mut info) })?;
            }
            let mut readback = DvcInfoEx {
                version: (mem::size_of::<DvcInfoEx>() as u32) | (1 << 16),
                current_level: -1,
                min_level: 0,
                max_level: 0,
                default_level: 0,
            };
            check("GetDVCInfoEx(verify)", unsafe {
                get_dvc(h, 0, &mut readback)
            })?;
            if readback.current_level != clamped {
                return Err(format!(
                    "Проверка насыщенности не пройдена: запрошено {clamped}%, прочитано {}%",
                    readback.current_level
                ));
            }
            updated += 1;
            verified_levels.push(readback.current_level);
        }
        if updated == 0 {
            return Err("Активные дисплеи NVIDIA с поддержкой Digital Vibrance не найдены".into());
        }
        Ok(format!(
            "NVIDIA Digital Vibrance: подтверждено {}% (дисплеев: {updated}).",
            verified_levels[0]
        ))
    }

    pub(super) fn set_scaling(mode: NvScaling) -> Result<String, String> {
        let ctx = NvApiCtx::open()?;
        let applied = access_scaling(ctx.query, Some(mode))?;
        if applied.is_empty() {
            return Err("Активные выходы NVIDIA не найдены".into());
        }
        let readback = access_scaling(ctx.query, None)?;
        if readback.iter().all(|&m| m == mode) && !readback.is_empty() {
            Ok(format!(
                "NVIDIA Масштабирование: подтверждено «{}» (выходов: {}).",
                mode.label(true),
                readback.len()
            ))
        } else {
            Err(format!(
                "Проверка масштабирования не пройдена: ожидалось «{}», прочитано {:?}",
                mode.label(true),
                readback
            ))
        }
    }

    pub(super) fn apply_drs_updates(
        label: &str,
        updates: &[(u32, Option<u32>)],
    ) -> Result<String, String> {
        let _lock = super::DRS_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let ctx = NvApiCtx::open()?;
        let create: Create = unsafe { query_fn(ctx.query, 0x0694_d52e) }?;
        let destroy: SessionFn = unsafe { query_fn(ctx.query, 0xdad9_cff8) }?;
        let load: SessionFn = unsafe { query_fn(ctx.query, 0x375d_bd6b) }?;
        let base: Profile = unsafe { query_fn(ctx.query, 0xda84_66a0) }?;
        let get: Get = unsafe { query_fn(ctx.query, 0x73bf_8338) }?;
        let set: Set = unsafe { query_fn(ctx.query, 0x577d_d202) }?;
        let delete: Delete = unsafe { query_fn(ctx.query, 0xe4a2_6362) }?;
        let save: SessionFn = unsafe { query_fn(ctx.query, 0xfcbc_7e14) }?;

        let mut handle = ptr::null_mut();
        check("CreateSession", unsafe { create(&mut handle) })?;
        if handle.is_null() {
            return Err("NVAPI null session".into());
        }
        let session = Session(handle, destroy);
        let mut profile = ptr::null_mut();
        check("LoadSettings", unsafe { load(session.0) })?;
        check("GetBaseProfile", unsafe { base(session.0, &mut profile) })?;
        if profile.is_null() {
            return Err("NVAPI null base profile".into());
        }

        for &(id, value) in updates {
            let status = if let Some(val) = value {
                let mut row: DrsSetting = unsafe { mem::zeroed() };
                row.version = (1 << 16) | mem::size_of::<DrsSetting>() as u32;
                row.id = id;
                row.current[0] = val;
                unsafe { set(session.0, profile, &mut row) }
            } else {
                let s = unsafe { delete(session.0, profile, id) };
                if s == -160 {
                    0
                } else {
                    s
                }
            };
            check(&format!("DRS 0x{id:08X}"), status)?;
        }
        check("SaveSettings", unsafe { save(session.0) })?;

        // Reload and verify every updated DWORD.
        check("LoadSettings(verify)", unsafe { load(session.0) })?;
        for &(id, expected) in updates {
            if let Some(want) = expected {
                let mut row: DrsSetting = unsafe { mem::zeroed() };
                row.version = (1 << 16) | mem::size_of::<DrsSetting>() as u32;
                check("GetSetting(verify)", unsafe {
                    get(session.0, profile, id, &mut row)
                })?;
                if row.current[0] != want {
                    return Err(format!(
                        "{label}: параметр 0x{id:08X} не подтверждён (ожидалось 0x{want:08X}, прочитано 0x{:08X})",
                        row.current[0]
                    ));
                }
            }
        }
        Ok(format!(
            "NVIDIA • {label}: применено и подтверждено ({}). Перезапустите игру.",
            updates.len()
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selected_reference_matches_the_shipped_nip() {
        let xml = include_str!("../../Resources/NVIDIA-PROFILE-INSPECTOR/LLC-OPTIMIZED-V5.nip");
        for (name, id, want) in TARGETS {
            let tag = format!("<SettingID>{id}</SettingID>");
            let records: Vec<_> = xml
                .split("<ProfileSetting>")
                .skip(1)
                .filter(|r| r.contains(&tag))
                .collect();
            assert_eq!(records.len(), 1, "{name}");
            assert!(records[0].contains("<ValueType>Dword</ValueType>"));
            assert!(
                records[0].contains(&format!("<SettingValue>{want}</SettingValue>")),
                "{name}"
            );
        }
    }

    #[test]
    fn desktop_reference_matches_only_selected_dwords() {
        let a = inspect(|id| Ok(TARGETS.iter().find(|t| t.1 == id).unwrap().2));
        assert_eq!((a.matched, a.total, a.unavailable), (7, 7, 0));
        assert_eq!(a.power.as_deref(), Some("Prefer maximum performance"));
        assert_eq!(a.shader_cache.as_deref(), Some("Unlimited"));
        assert_eq!(a.gsync.as_deref(), Some("Off · Force off"));
        assert_eq!(a.low_latency.as_deref(), Some("Off · FRL Off"));
    }
    #[test]
    fn missing_drs_settings_are_never_counted_as_zeroes() {
        let a = inspect(|id| match id {
            0x1057_eb71 => Ok(0),
            0x0019_8fff => Ok(0),
            0x0005_f543 => Ok(2),
            0x1083_5000 => Ok(1),
            _ => Err("unsupported".into()),
        });
        assert_eq!((a.matched, a.total, a.unavailable), (0, 7, 3));
        assert_eq!(a.power.as_deref(), Some("Adaptive"));
        assert_eq!(a.shader_cache.as_deref(), Some("Off"));
        assert_eq!(a.low_latency.as_deref(), Some("Ultra · FRL On"));
        assert!(a.gsync.is_none());
    }

    #[test]
    fn scaling_and_drs_update_helpers_only_use_public_whitelisted_ids() {
        for mode in [
            NvScaling::Default,
            NvScaling::FullScreen,
            NvScaling::AspectRatio,
            NvScaling::NoScaling,
        ] {
            assert_eq!(NvScaling::from_nvapi(mode.to_nvapi()), Some(mode));
            assert!(!mode.label(true).is_empty() && !mode.label(false).is_empty());
        }
        assert_eq!(NvScaling::Default.to_nvapi(), 0);
        assert_eq!(NvScaling::FullScreen.to_nvapi(), 2);
        assert_eq!(NvScaling::NoScaling.to_nvapi(), 3);
        assert_eq!(NvScaling::AspectRatio.to_nvapi(), 5);
        assert_eq!(NvScaling::from_nvapi(1), None);
        assert_eq!(NvScaling::from_nvapi(99), None);

        for updates in [
            gsync_profile_updates(true),
            gsync_profile_updates(false),
            shader_cache_updates(true),
            shader_cache_updates(false),
            gpu_power_drs_updates(true),
            gpu_power_drs_updates(false),
        ] {
            assert!(!updates.is_empty());
            for (id, _) in updates {
                assert!(
                    ids::PUBLIC.iter().any(|&(known, _)| known == id),
                    "0x{id:08X} must be in PUBLIC whitelist"
                );
            }
        }
    }
}
