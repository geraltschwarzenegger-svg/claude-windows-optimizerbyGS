//! Read-only WASAPI IAudioClient3 engine period inspector and guarded audio
//! endpoint enhancements (SysFx) audit. Never spawns csc.exe or hidden tasks.
use crate::registry::{Hive, RegEntrySpec, RegStore, RegValue};
use serde::Serialize;

pub const AUDIO_RENDER_KEY: &str =
    r"SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices\Audio\Render";
pub const SYSFX_DISABLE_VALUE: &str = "{1da5d803-d492-4edd-8c23-e0c0ffee7f0e},5";
const FRIENDLY_PROP: &str = "{a45c254e-df1c-4efd-8020-67d146a850e0},14";
const DESC_PROP: &str = "{a45c254e-df1c-4efd-8020-67d146a850e0},2";
const IFACE_PROP: &str = "{b3f8fa53-0004-438e-9003-51a46e139bfc},6";

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct AudioEngineAudit {
    pub sample_rate: Option<u32>,
    pub default_frames: Option<u32>,
    pub fundamental_frames: Option<u32>,
    pub min_frames: Option<u32>,
    pub max_frames: Option<u32>,
    pub current_frames: Option<u32>,
    pub error: Option<String>,
    pub endpoints: Vec<AudioRenderEndpoint>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct AudioRenderEndpoint {
    pub guid: String,
    pub name: String,
    pub has_fx_key: bool,
    /// `Some(true)` means audio enhancements are disabled (`SysFx = 1`).
    pub enhancements_disabled: Option<bool>,
}

impl AudioEngineAudit {
    pub fn current_ms(&self) -> Option<f64> {
        frames_to_ms(self.current_frames?, self.sample_rate?)
    }

    pub fn min_ms(&self) -> Option<f64> {
        frames_to_ms(self.min_frames?, self.sample_rate?)
    }

    pub fn can_reduce(&self) -> bool {
        matches!(
            (self.current_frames, self.min_frames),
            (Some(cur), Some(min)) if min > 0 && min < cur
        )
    }

    pub fn summary_line(&self, ru: bool) -> String {
        if let (Some(cur), Some(min), Some(rate)) =
            (self.current_ms(), self.min_ms(), self.sample_rate)
        {
            if ru {
                format!(
                    "Сейчас {cur:.2} мс · минимум драйвера {min:.2} мс · {rate} Гц{}",
                    if self.can_reduce() {
                        " · доступно снижение"
                    } else {
                        " · уже минимальный период"
                    }
                )
            } else {
                format!(
                    "Current {cur:.2} ms · driver min {min:.2} ms · {rate} Hz{}",
                    if self.can_reduce() {
                        " · reducible"
                    } else {
                        " · already at minimum"
                    }
                )
            }
        } else if let Some(err) = &self.error {
            if ru {
                format!("Период WASAPI недоступен ({err})")
            } else {
                format!("WASAPI period unavailable ({err})")
            }
        } else if ru {
            "Размер буфера драйвера не определён.".to_owned()
        } else {
            "Audio driver engine period unknown.".to_owned()
        }
    }
}

pub fn frames_to_ms(frames: u32, sample_rate: u32) -> Option<f64> {
    if frames == 0 || sample_rate == 0 {
        return None;
    }
    Some((f64::from(frames) * 1000.0) / f64::from(sample_rate))
}

/// Reads active render audio endpoints and their SysFx enhancement flag.
pub fn scan_render_endpoints(reg: &impl RegStore) -> Vec<AudioRenderEndpoint> {
    let Ok(keys) = reg.enum_subkeys(Hive::Hklm, AUDIO_RENDER_KEY) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for guid in keys {
        let base = format!(r"{AUDIO_RENDER_KEY}\{guid}");
        let active = matches!(
            reg.read_value(Hive::Hklm, &base, "DeviceState"),
            Ok(Some(RegValue::Dword(s))) if (s & 0xf) == 1
        );
        if !active {
            continue;
        }
        let props = format!(r"{base}\Properties");
        let name = read_clean_str(reg, &props, FRIENDLY_PROP)
            .or_else(|| {
                let desc = read_clean_str(reg, &props, DESC_PROP);
                let iface = read_clean_str(reg, &props, IFACE_PROP);
                match (desc, iface) {
                    (Some(d), Some(i)) if !d.contains(&i) => Some(format!("{d} ({i})")),
                    (Some(d), _) => Some(d),
                    (None, Some(i)) => Some(i),
                    (None, None) => None,
                }
            })
            .unwrap_or_else(|| guid.clone());
        let fx_key = format!(r"{base}\FxProperties");
        let has_fx_key = reg.key_exists(Hive::Hklm, &fx_key).unwrap_or(false);
        let enhancements_disabled = if has_fx_key {
            match reg.read_value(Hive::Hklm, &fx_key, SYSFX_DISABLE_VALUE) {
                Ok(Some(RegValue::Dword(v))) => Some(v != 0),
                Ok(None) => Some(false),
                _ => None,
            }
        } else {
            None
        };
        out.push(AudioRenderEndpoint {
            guid,
            name,
            has_fx_key,
            enhancements_disabled,
        });
    }
    out.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.guid.cmp(&b.guid)));
    out
}

fn read_clean_str(reg: &impl RegStore, subkey: &str, name: &str) -> Option<String> {
    match reg.read_value(Hive::Hklm, subkey, name) {
        Ok(Some(RegValue::String(s) | RegValue::ExpandString(s))) => {
            let clean: String = s.chars().filter(|c| !c.is_control()).take(160).collect();
            let clean = clean.trim();
            (!clean.is_empty()).then(|| clean.to_owned())
        }
        _ => None,
    }
}

/// Builds guarded registry operations to toggle Windows audio enhancements (SysFx)
/// on a single confirmed active render endpoint.
pub fn sysfx_toggle_ops(endpoint: &AudioRenderEndpoint, disable: bool) -> Vec<RegEntrySpec> {
    if !endpoint.has_fx_key {
        return Vec::new();
    }
    let fx_key = format!(r"{AUDIO_RENDER_KEY}\{}\FxProperties", endpoint.guid);
    vec![RegEntrySpec::dword(
        Hive::Hklm,
        fx_key,
        SYSFX_DISABLE_VALUE,
        u32::from(disable),
        false,
    )]
}

pub fn scan(reg: &impl RegStore) -> AudioEngineAudit {
    let mut audit = probe_wasapi();
    audit.endpoints = scan_render_endpoints(reg);
    audit
}

#[cfg(not(windows))]
fn probe_wasapi() -> AudioEngineAudit {
    AudioEngineAudit {
        error: Some("Windows only".into()),
        ..Default::default()
    }
}

#[cfg(windows)]
fn probe_wasapi() -> AudioEngineAudit {
    use std::{
        sync::mpsc,
        thread,
        time::{Duration, Instant},
    };
    let (tx, rx) = mpsc::sync_channel(1);
    let _ = thread::Builder::new()
        .name("studio-wasapi".into())
        .spawn(move || {
            let _ = tx.send(win::probe());
        });
    let deadline = Instant::now() + Duration::from_millis(1200);
    rx.recv_timeout(deadline.saturating_duration_since(Instant::now()))
        .unwrap_or_else(|_| AudioEngineAudit {
            error: Some("WASAPI timeout".into()),
            ..Default::default()
        })
}

#[cfg(windows)]
mod win {
    use super::AudioEngineAudit;
    use std::{ffi::c_void, ptr};
    use windows_sys::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL,
        COINIT_MULTITHREADED,
    };

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Guid {
        data1: u32,
        data2: u16,
        data3: u16,
        data4: [u8; 8],
    }

    const CLSID_MM_DEVICE_ENUMERATOR: Guid = Guid {
        data1: 0xBCDE_0395,
        data2: 0xE52F,
        data3: 0x467C,
        data4: [0x8E, 0x3D, 0xC4, 0x57, 0x92, 0x91, 0x69, 0x2E],
    };
    const IID_IMM_DEVICE_ENUMERATOR: Guid = Guid {
        data1: 0xA956_64D2,
        data2: 0x9614,
        data3: 0x4F35,
        data4: [0xA7, 0x46, 0xDE, 0x8D, 0xB6, 0x36, 0x17, 0xE6],
    };
    const IID_IAUDIO_CLIENT3: Guid = Guid {
        data1: 0x7ED4_EE07,
        data2: 0x8E67,
        data3: 0x4CD4,
        data4: [0x8C, 0x1A, 0x2B, 0x7A, 0x59, 0x87, 0xAD, 0x42],
    };

    #[repr(C, packed(1))]
    struct WaveFormatEx {
        format_tag: u16,
        channels: u16,
        samples_per_sec: u32,
        avg_bytes_per_sec: u32,
        block_align: u16,
        bits_per_sample: u16,
        cb_size: u16,
    }

    struct ComObject(*mut c_void);
    impl Drop for ComObject {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe {
                    let vtbl = *(self.0 as *const *const *const c_void);
                    let release: unsafe extern "system" fn(*mut c_void) -> u32 =
                        std::mem::transmute(*vtbl.add(2));
                    release(self.0);
                }
            }
        }
    }

    struct CoTaskPtr(*mut c_void);
    impl Drop for CoTaskPtr {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe { CoTaskMemFree(self.0) };
            }
        }
    }

    struct ComGuard(bool);
    impl Drop for ComGuard {
        fn drop(&mut self) {
            if self.0 {
                unsafe { CoUninitialize() };
            }
        }
    }

    pub(super) fn probe() -> AudioEngineAudit {
        let hr = unsafe { CoInitializeEx(ptr::null(), COINIT_MULTITHREADED as u32) };
        let initialized = hr >= 0;
        let _com = ComGuard(initialized);
        if !initialized && hr != -2147417850i32 {
            // RPC_E_CHANGED_MODE (0x80010106) means COM already initialized on this thread.
            return AudioEngineAudit {
                error: Some(format!("CoInitializeEx 0x{:08X}", hr as u32)),
                ..Default::default()
            };
        }

        let clsid = CLSID_MM_DEVICE_ENUMERATOR;
        let iid_enum = IID_IMM_DEVICE_ENUMERATOR;
        let mut enum_raw: *mut c_void = ptr::null_mut();
        let hr = unsafe {
            CoCreateInstance(
                (&clsid as *const Guid).cast(),
                ptr::null_mut(),
                CLSCTX_ALL,
                (&iid_enum as *const Guid).cast(),
                &mut enum_raw,
            )
        };
        if hr < 0 || enum_raw.is_null() {
            return AudioEngineAudit {
                error: Some(format!("MMDeviceEnumerator 0x{:08X}", hr as u32)),
                ..Default::default()
            };
        }
        let enumerator = ComObject(enum_raw);

        // IMMDeviceEnumerator::GetDefaultAudioEndpoint is vtable index 4 (eRender=0, eConsole=0)
        let mut dev_raw: *mut c_void = ptr::null_mut();
        let hr = unsafe {
            let vtbl = *(enumerator.0 as *const *const *const c_void);
            let get_default: unsafe extern "system" fn(
                *mut c_void,
                u32,
                u32,
                *mut *mut c_void,
            ) -> i32 = std::mem::transmute(*vtbl.add(4));
            get_default(enumerator.0, 0, 0, &mut dev_raw)
        };
        if hr < 0 || dev_raw.is_null() {
            return AudioEngineAudit {
                error: Some(format!("No default render device (0x{:08X})", hr as u32)),
                ..Default::default()
            };
        }
        let device = ComObject(dev_raw);

        // IMMDevice::Activate is vtable index 3
        let mut client_raw: *mut c_void = ptr::null_mut();
        let hr = unsafe {
            let vtbl = *(device.0 as *const *const *const c_void);
            let activate: unsafe extern "system" fn(
                *mut c_void,
                *const Guid,
                u32,
                *const c_void,
                *mut *mut c_void,
            ) -> i32 = std::mem::transmute(*vtbl.add(3));
            activate(
                device.0,
                &IID_IAUDIO_CLIENT3,
                CLSCTX_ALL,
                ptr::null(),
                &mut client_raw,
            )
        };
        if hr < 0 || client_raw.is_null() {
            return AudioEngineAudit {
                error: Some(format!("IAudioClient3 unsupported (0x{:08X})", hr as u32)),
                ..Default::default()
            };
        }
        let client = ComObject(client_raw);

        // IAudioClient::GetMixFormat is vtable index 8
        let mut fmt_raw: *mut WaveFormatEx = ptr::null_mut();
        let hr = unsafe {
            let vtbl = *(client.0 as *const *const *const c_void);
            let get_mix: unsafe extern "system" fn(*mut c_void, *mut *mut WaveFormatEx) -> i32 =
                std::mem::transmute(*vtbl.add(8));
            get_mix(client.0, &mut fmt_raw)
        };
        if hr < 0 || fmt_raw.is_null() {
            return AudioEngineAudit {
                error: Some(format!("GetMixFormat 0x{:08X}", hr as u32)),
                ..Default::default()
            };
        }
        let _fmt_guard = CoTaskPtr(fmt_raw.cast());
        let mix_sample_rate = unsafe { ptr::addr_of!((*fmt_raw).samples_per_sec).read_unaligned() };

        // IAudioClient3 inherits IAudioClient2 (18 methods total: 0..17):
        // 18 = GetSharedModeEnginePeriod
        // 19 = GetCurrentSharedModeEnginePeriod
        let mut default_frames = 0u32;
        let mut fundamental_frames = 0u32;
        let mut min_frames = 0u32;
        let mut max_frames = 0u32;
        let hr_limits = unsafe {
            let vtbl = *(client.0 as *const *const *const c_void);
            let get_limits: unsafe extern "system" fn(
                *mut c_void,
                *const WaveFormatEx,
                *mut u32,
                *mut u32,
                *mut u32,
                *mut u32,
            ) -> i32 = std::mem::transmute(*vtbl.add(18));
            get_limits(
                client.0,
                fmt_raw,
                &mut default_frames,
                &mut fundamental_frames,
                &mut min_frames,
                &mut max_frames,
            )
        };

        let mut cur_fmt: *mut WaveFormatEx = ptr::null_mut();
        let mut current_frames = 0u32;
        let hr_cur = unsafe {
            let vtbl = *(client.0 as *const *const *const c_void);
            let get_cur: unsafe extern "system" fn(
                *mut c_void,
                *mut *mut WaveFormatEx,
                *mut u32,
            ) -> i32 = std::mem::transmute(*vtbl.add(19));
            get_cur(client.0, &mut cur_fmt, &mut current_frames)
        };
        let _cur_guard = CoTaskPtr(cur_fmt.cast());
        let sample_rate = if hr_cur >= 0 && !cur_fmt.is_null() {
            let cur_sr = unsafe { ptr::addr_of!((*cur_fmt).samples_per_sec).read_unaligned() };
            if cur_sr > 0 {
                cur_sr
            } else {
                mix_sample_rate
            }
        } else {
            mix_sample_rate
        };

        if hr_limits < 0 {
            return AudioEngineAudit {
                sample_rate: Some(sample_rate),
                error: Some(format!(
                    "GetSharedModeEnginePeriod 0x{:08X}",
                    hr_limits as u32
                )),
                ..Default::default()
            };
        }

        AudioEngineAudit {
            sample_rate: Some(sample_rate),
            default_frames: Some(default_frames),
            fundamental_frames: Some(fundamental_frames),
            min_frames: Some(min_frames),
            max_frames: Some(max_frames),
            current_frames: (hr_cur >= 0 && current_frames > 0)
                .then_some(current_frames)
                .or(Some(default_frames)),
            error: None,
            endpoints: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::{MockRegistry, RegAction};

    #[test]
    fn converts_frames_to_ms_and_checks_reducibility() {
        assert!((frames_to_ms(480, 48_000).unwrap() - 10.0).abs() < 1e-6);
        assert!((frames_to_ms(128, 48_000).unwrap() - 2.6666666).abs() < 1e-4);
        assert_eq!(frames_to_ms(0, 48_000), None);
        assert_eq!(frames_to_ms(480, 0), None);

        let audit = AudioEngineAudit {
            sample_rate: Some(48_000),
            default_frames: Some(480),
            fundamental_frames: Some(128),
            min_frames: Some(128),
            max_frames: Some(480),
            current_frames: Some(480),
            ..Default::default()
        };
        assert!(audit.can_reduce());
        assert!(audit.summary_line(true).contains("10.00 мс"));
        assert!(audit.summary_line(true).contains("2.67 мс"));

        let already_min = AudioEngineAudit {
            current_frames: Some(128),
            ..audit
        };
        assert!(!already_min.can_reduce());
    }

    #[test]
    fn scans_render_endpoints_and_builds_guarded_sysfx_ops() {
        let mut reg = MockRegistry::new();
        let active_key = format!(r"{AUDIO_RENDER_KEY}\{{aaa}}");
        reg.seed(Hive::Hklm, &active_key, "DeviceState", RegValue::Dword(1));
        reg.seed(
            Hive::Hklm,
            &format!(r"{active_key}\Properties"),
            FRIENDLY_PROP,
            RegValue::String("Headphones (USB DAC)".into()),
        );
        reg.seed_key(Hive::Hklm, &format!(r"{active_key}\FxProperties"));

        let inactive_key = format!(r"{AUDIO_RENDER_KEY}\{{bbb}}");
        reg.seed(Hive::Hklm, &inactive_key, "DeviceState", RegValue::Dword(8));

        let endpoints = scan_render_endpoints(&reg);
        assert_eq!(endpoints.len(), 1);
        assert_eq!(endpoints[0].name, "Headphones (USB DAC)");
        assert_eq!(endpoints[0].enhancements_disabled, Some(false));

        let disable = sysfx_toggle_ops(&endpoints[0], true);
        assert_eq!(disable.len(), 1);
        assert!(matches!(
            disable[0].action,
            RegAction::Set {
                value: RegValue::Dword(1),
                ..
            }
        ));

        let enable = sysfx_toggle_ops(&endpoints[0], false);
        assert_eq!(enable.len(), 1);
        assert!(matches!(
            enable[0].action,
            RegAction::Set {
                value: RegValue::Dword(0),
                ..
            }
        ));
    }
}
