//! Read-only NVIDIA DRS inspection of the Base Profile. The desktop V5
//! reference is a selected set of DWORDs, not an installer or a game profile.
//! ABI, interface IDs and public enums: NVIDIA/nvapi (nvapi.h,
//! nvapi_interface.h, NvApiDriverSettings.h). The two ULL flags are
//! Inspector conventions documented in the bundled CustomSettingNames.xml.
use serde::Serialize;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct NvidiaAudit {
    pub power: Option<String>,
    pub shader_cache: Option<String>,
    pub low_latency: Option<String>,
    pub gsync: Option<String>,
    pub matched: usize,
    pub total: usize,
    pub unavailable: usize,
    pub error: Option<String>,
    pub settings: Vec<Setting>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Setting {
    pub name: &'static str,
    pub id: u32,
    pub expected: u32,
    pub current: Option<u32>,
    pub error: Option<String>,
}

// Laptop installers can override the power mode. These values only describe
// the desktop file. A mismatch does not imply a bad driver or a missing tweak.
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
            name,
            id,
            expected,
            current: result.as_ref().ok().copied(),
            error: result.err(),
        }
    });
    let [power, cache, limit, panel, flag, mode, app] = settings.each_ref().map(|s| s.current);
    NvidiaAudit {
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
    let error = match win::read() {
        Ok(audit) => return audit,
        Err(message) => message,
    };
    #[cfg(not(all(windows, target_arch = "x86_64")))]
    let error = "NVAPI requires Windows x64".to_owned();
    NvidiaAudit {
        error: Some(error),
        total: TARGETS.len(),
        unavailable: TARGETS.len(),
        ..Default::default()
    }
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
        } else {
            Err(format!("NVAPI {call} ({code})"))
        }
    }

    pub(super) fn read() -> Result<NvidiaAudit, String> {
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
        Ok(inspect(|id| {
            // SAFETY: DrsSetting consists exclusively of integer fields.
            let mut s: DrsSetting = unsafe { mem::zeroed() };
            s.version = (1 << 16) | mem::size_of::<DrsSetting>() as u32;
            // SAFETY: both handles stay valid for this synchronous query.
            check("GetSetting", unsafe { get(session.0, profile, id, &mut s) })?;
            if s.id != id || s.kind != 0 {
                return Err(format!("Unexpected NVDRS DWORD 0x{id:08X}"));
            }
            Ok(s.current[0])
        }))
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
}
