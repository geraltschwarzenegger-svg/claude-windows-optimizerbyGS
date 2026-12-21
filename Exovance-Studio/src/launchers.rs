use crate::{host, journal::Journal};
use anyhow::{bail, Context, Result};
#[cfg(windows)]
use serde_json::json;
#[cfg(test)]
use std::path::Path;
use std::process::Command;

#[cfg(any(windows, test))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DisplayMode {
    pub width: u32,
    pub height: u32,
    pub refresh: u32,
    pub bits: u32,
    pub flags: u32,
}

#[cfg(any(windows, test))]
impl DisplayMode {
    fn pixels(self) -> u64 {
        u64::from(self.width) * u64::from(self.height)
    }

    fn is_progressive(self) -> bool {
        (self.flags & 2) == 0
    }
}

/// Only explicit progressive modes are eligible. Win32 uses 0 and 1 for the default rate.
#[cfg(any(windows, test))]
pub fn select_best_display_mode(modes: &[DisplayMode]) -> Option<DisplayMode> {
    modes
        .iter()
        .copied()
        .filter(|m| {
            m.width >= 640 && m.height >= 480 && m.refresh > 1 && m.bits >= 24 && m.is_progressive()
        })
        .max_by_key(|m| (m.refresh, m.pixels(), m.width, m.height, m.bits))
}

/// A higher refresh rate must not alter resolution, pixel format or scan flags.
/// Do not infer the current mode when Windows could not report it.
#[cfg(any(windows, test))]
fn best_at_current_settings(
    current: Option<DisplayMode>,
    modes: &[DisplayMode],
) -> Option<DisplayMode> {
    let current = current?;
    if current.refresh <= 1 {
        return None;
    }
    let compatible: Vec<_> = modes
        .iter()
        .copied()
        .filter(|m| {
            (m.width, m.height, m.bits, m.flags)
                == (current.width, current.height, current.bits, current.flags)
                && m.refresh >= current.refresh
        })
        .collect();
    select_best_display_mode(&compatible)
}

#[cfg(any(windows, test))]
fn verify_display_mode(target: DisplayMode, readback: Option<DisplayMode>) -> Result<()> {
    match readback {
        Some(actual) if actual == target => Ok(()),
        Some(actual) => bail!(
            "Режим не подтверждён. Запрошено {}×{}, {} бит, {} Гц, флаги {}. Прочитано {}×{}, {} бит, {} Гц, флаги {}.",
            target.width, target.height, target.bits, target.refresh, target.flags,
            actual.width, actual.height, actual.bits, actual.refresh, actual.flags
        ),
        None => bail!("Не удалось прочитать режим после изменения частоты."),
    }
}

#[cfg(any(windows, test))]
pub fn format_disp_change_code(code: i32) -> &'static str {
    match code {
        0 => "DISP_CHANGE_SUCCESSFUL",
        1 => "DISP_CHANGE_RESTART",
        -1 => "DISP_CHANGE_FAILED",
        -2 => "DISP_CHANGE_BADMODE",
        -3 => "DISP_CHANGE_NOTUPDATED",
        -4 => "DISP_CHANGE_BADFLAGS",
        -5 => "DISP_CHANGE_BADPARAM",
        -6 => "DISP_CHANGE_BADDUALVIEW",
        _ => "DISP_CHANGE_UNKNOWN",
    }
}

#[cfg(test)]
pub fn resolve_kit_app(root: &Path, relative: &str) -> Result<std::path::PathBuf> {
    let fallback = relative.strip_prefix("Resources/");
    host::resolve_resource(root, relative, fallback)
}

#[cfg(windows)]
mod display_native {
    use super::{
        best_at_current_settings, format_disp_change_code, verify_display_mode, DisplayMode,
    };
    use anyhow::{bail, Result};
    use std::collections::HashSet;
    use windows_sys::Win32::Graphics::Gdi::{
        ChangeDisplaySettingsExW, EnumDisplayDevicesW, EnumDisplaySettingsExW, CDS_TEST,
        CDS_UPDATEREGISTRY, DEVMODEW, DISPLAY_DEVICEW, DISPLAY_DEVICE_ATTACHED_TO_DESKTOP,
        DISPLAY_DEVICE_MIRRORING_DRIVER, DISP_CHANGE_RESTART, DISP_CHANGE_SUCCESSFUL,
        DM_BITSPERPEL, DM_DISPLAYFLAGS, DM_DISPLAYFREQUENCY, DM_PELSHEIGHT, DM_PELSWIDTH,
        ENUM_CURRENT_SETTINGS,
    };

    fn to_wide_null(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn from_wide_z(buf: &[u16]) -> String {
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        String::from_utf16_lossy(&buf[..len])
    }

    fn zeroed_devmode() -> DEVMODEW {
        let mut mode: DEVMODEW = unsafe { std::mem::zeroed() };
        mode.dmSize = std::mem::size_of::<DEVMODEW>() as u16;
        mode
    }

    fn mode_from_devmode(mode: &DEVMODEW) -> DisplayMode {
        let flags = unsafe { mode.Anonymous2.dmDisplayFlags };
        DisplayMode {
            width: mode.dmPelsWidth,
            height: mode.dmPelsHeight,
            refresh: mode.dmDisplayFrequency,
            bits: mode.dmBitsPerPel,
            flags,
        }
    }

    fn read_current_mode(device_w: &[u16]) -> Option<DisplayMode> {
        let mut mode = zeroed_devmode();
        let ok = unsafe {
            EnumDisplaySettingsExW(device_w.as_ptr(), ENUM_CURRENT_SETTINGS, &mut mode, 0)
        };
        if ok == 0 {
            None
        } else {
            Some(mode_from_devmode(&mode))
        }
    }

    fn enumerate_modes(device_w: &[u16]) -> Vec<DisplayMode> {
        let mut modes = Vec::new();
        for idx in 0..4096u32 {
            let mut mode = zeroed_devmode();
            let ok = unsafe { EnumDisplaySettingsExW(device_w.as_ptr(), idx, &mut mode, 0) };
            if ok == 0 {
                break;
            }
            modes.push(mode_from_devmode(&mode));
        }
        modes
    }

    fn build_target_devmode(target: DisplayMode) -> DEVMODEW {
        let mut mode = zeroed_devmode();
        mode.dmFields =
            DM_BITSPERPEL | DM_PELSWIDTH | DM_PELSHEIGHT | DM_DISPLAYFLAGS | DM_DISPLAYFREQUENCY;
        mode.dmBitsPerPel = target.bits;
        mode.dmPelsWidth = target.width;
        mode.dmPelsHeight = target.height;
        mode.Anonymous2.dmDisplayFlags = target.flags;
        mode.dmDisplayFrequency = target.refresh;
        mode
    }

    fn attached_displays() -> Vec<(String, String)> {
        let mut attached = Vec::new();
        let mut seen = HashSet::new();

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
            let name = from_wide_z(&dev.DeviceName).trim().to_string();
            if name.is_empty() || !seen.insert(name.clone()) {
                continue;
            }
            let desc = from_wide_z(&dev.DeviceString).trim().to_string();
            if (dev.StateFlags & DISPLAY_DEVICE_ATTACHED_TO_DESKTOP) != 0 {
                attached.push((name, desc));
            }
        }
        attached
    }

    pub fn apply_display(expected: &super::DisplaySnapshot) -> Result<String> {
        if !list_displays().contains(expected) {
            bail!("Экран или список режимов изменился. Обновите данные и выберите экран ещё раз.");
        }
        let wide = &to_wide_null(&expected.device_name);
        let Some(current) = read_current_mode(wide) else {
            bail!("Текущий режим неизвестен. Изменения пропущены.");
        };
        let candidates = enumerate_modes(wide);
        let Some(best) = best_at_current_settings(Some(current), &candidates) else {
            bail!("Нет совместимых режимов для текущего разрешения и глубины цвета.");
        };
        if (current.width, current.height, current.refresh, best.refresh)
            != (
                expected.current_width,
                expected.current_height,
                expected.current_hz,
                expected.best_hz,
            )
        {
            bail!("Режим изменился после подтверждения");
        }
        if current == best {
            return Ok(format!(
                "Уже активен максимум {}×{} при {} Гц",
                best.width, best.height, best.refresh
            ));
        }
        let mode = build_target_devmode(best);
        let test_rc = unsafe {
            ChangeDisplaySettingsExW(
                wide.as_ptr(),
                &mode,
                std::ptr::null_mut(),
                CDS_TEST,
                std::ptr::null_mut(),
            )
        };
        if test_rc != DISP_CHANGE_SUCCESSFUL {
            bail!(
                "Драйвер отклонил режим на CDS_TEST ({}: {test_rc})",
                format_disp_change_code(test_rc)
            );
        }
        if read_current_mode(wide) != Some(current) {
            bail!("Исходный режим экрана изменился. Обновите список мониторов.");
        }
        // CDS_UPDATEREGISTRY applies immediately. Do not issue a global reset:
        // that would also reapply saved modes to unrelated monitors.
        let rc = unsafe {
            ChangeDisplaySettingsExW(
                wide.as_ptr(),
                &mode,
                std::ptr::null_mut(),
                CDS_UPDATEREGISTRY,
                std::ptr::null_mut(),
            )
        };
        if rc == DISP_CHANGE_RESTART {
            bail!(
                "Запрошено {} Гц. Нужна перезагрузка и повторная проверка.",
                best.refresh
            );
        }
        if rc != DISP_CHANGE_SUCCESSFUL {
            bail!("Ошибка применения ({}: {rc})", format_disp_change_code(rc));
        }
        let after = read_current_mode(wide);
        if let Err(e) = verify_display_mode(best, after) {
            if after == Some(current) {
                bail!("{e}. Сохранён исходный режим.");
            }
            if after.is_none() || read_current_mode(wide) != after {
                bail!("{e}. Состояние нестабильно, откат не подтверждён.");
            }
            let previous = build_target_devmode(current);
            let rc = unsafe {
                ChangeDisplaySettingsExW(
                    wide.as_ptr(),
                    &previous,
                    std::ptr::null_mut(),
                    CDS_UPDATEREGISTRY,
                    std::ptr::null_mut(),
                )
            };
            if rc == DISP_CHANGE_SUCCESSFUL && read_current_mode(wide) == Some(current) {
                bail!("{e}. Исходный режим восстановлен.");
            }
            bail!("{e}. Восстановление не подтверждено ({rc}).");
        }
        Ok(format!(
            "Подтверждено {}×{} при {} Гц",
            best.width, best.height, best.refresh
        ))
    }

    pub fn list_displays() -> Vec<super::DisplaySnapshot> {
        let displays = attached_displays();
        let mut out = Vec::new();
        for (name, desc) in displays {
            let wide = to_wide_null(&name);
            let current = read_current_mode(&wide);
            let candidates = enumerate_modes(&wide);
            let best = best_at_current_settings(current, &candidates);
            out.push(super::DisplaySnapshot {
                device_name: name,
                description: desc,
                current_width: current.map(|m| m.width).unwrap_or(0),
                current_height: current.map(|m| m.height).unwrap_or(0),
                current_hz: current.map(|m| m.refresh).unwrap_or(0),
                best_hz: best.map(|m| m.refresh).unwrap_or(0),
            });
        }
        out
    }
}

#[cfg_attr(not(windows), allow(dead_code))]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DisplaySnapshot {
    pub device_name: String,
    pub description: String,
    pub current_width: u32,
    pub current_height: u32,
    pub current_hz: u32,
    pub best_hz: u32,
}

#[cfg_attr(not(windows), allow(dead_code))]
pub fn list_active_displays() -> Vec<DisplaySnapshot> {
    #[cfg(windows)]
    {
        display_native::list_displays()
    }
    #[cfg(not(windows))]
    {
        Vec::new()
    }
}

/// Launches a Windows Settings page, Control Panel applet, or MMC snap-in (read-only, no Journal required).
#[cfg_attr(not(windows), allow(dead_code))]
pub fn launch_tool_by_id(tool_id: &str) -> Result<String> {
    host::require_windows()?;
    match tool_id {
        "storage" | "apps" | "startup" | "bluetooth" | "printers" | "search" | "security"
        | "store" | "xbox" | "nvapp" | "themes" | "drivers" | "display_settings"
        | "sound_settings" | "personalization" | "datetime" | "updates" => {
            let page = match tool_id {
                "storage" => "ms-settings:storagesense",
                "apps" => "ms-settings:appsfeatures",
                "startup" => "ms-settings:startupapps",
                "bluetooth" => "ms-settings:bluetooth",
                "printers" => "ms-settings:printers",
                "search" => "ms-settings:search-windows",
                "security" => "windowsdefender:",
                "store" => "ms-windows-store:",
                "xbox" => "ms-windows-store://pdp/?ProductId=9MV0B5HZVK9Z",
                "nvapp" => "https://www.nvidia.com/en-us/software/nvidia-app/",
                "drivers" => "https://www.nvidia.com/en-us/drivers/",
                "themes" => "ms-settings:themes",
                "sound_settings" => "ms-settings:sound",
                "personalization" => "ms-settings:personalization",
                "datetime" => "ms-settings:dateandtime",
                "updates" => "ms-settings:windowsupdate",
                _ => "ms-settings:display",
            };
            let explorer = host::system_program("cmd.exe")?;
            // Only compile-time Settings URIs can be passed here.
            let mut command = Command::new(explorer);
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                command.creation_flags(0x0800_0000);
            }
            if !command
                .args(["/d", "/c", "start", "", page])
                .status()?
                .success()
            {
                bail!("Не удалось открыть параметры Windows");
            }
            Ok(format!("Windows · {page}"))
        }
        "nvidia_panel" => {
            let app = host::system_program("control.exe")?;
            Command::new(app)
                .args(["/name", "NVIDIA.Display"])
                .spawn()?;
            Ok("Запрошена панель управления NVIDIA. Для DCH может потребоваться приложение из Microsoft Store.".into())
        }
        "power_cpl" => {
            let control = host::system_program("control.exe")?;
            Command::new(control)
                .arg("powercfg.cpl")
                .spawn()
                .context("Не удалось открыть Электропитание Windows")?;
            Ok("Открыта панель Электропитание Windows (powercfg.cpl)".into())
        }
        "services" => {
            let mmc = host::system_program("mmc.exe")?;
            let msc = host::system_program("services.msc")?;
            Command::new(mmc)
                .arg(msc)
                .spawn()
                .context("Не удалось открыть Службы Windows (services.msc)")?;
            Ok("Открыта оснастка Службы Windows (services.msc)".into())
        }
        other => bail!("Неизвестная утилита: {other}"),
    }
}

/// Applies the highest supported refresh rate on a confirmed display output using native Win32 GDI.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn apply_highest_refresh_rate(log: &mut Journal, display: &DisplaySnapshot) -> Result<String> {
    host::require_windows()?;
    #[cfg(windows)]
    {
        log.event("info","display_before","Исходный режим",json!({"display":display.device_name,"width":display.current_width,"height":display.current_height,"hz":display.current_hz,"target":display.best_hz}))?;
        let summary = display_native::apply_display(display).inspect_err(|err| {
            let _ = log.event(
                "error",
                "display_refresh_unconfirmed",
                &format!("{err:#}"),
                json!({}),
            );
        })?;
        log.output(&summary)?;
        log.event(
            "info",
            "display_refresh_applied",
            "Выполнена настройка максимальной частоты обновления экрана",
            json!({"result":summary}),
        )?;
        Ok(summary)
    }
    #[cfg(not(windows))]
    {
        let _ = (log, display);
        bail!("Требуется Windows x64")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use uuid::Uuid;

    #[test]
    fn selects_highest_refresh_rate_with_resolution_and_progressive_tiebreakers() {
        let modes = vec![
            DisplayMode {
                width: 1920,
                height: 1080,
                refresh: 60,
                bits: 32,
                flags: 0,
            },
            DisplayMode {
                width: 2560,
                height: 1440,
                refresh: 240,
                bits: 32,
                flags: 2, // interlaced
            },
            DisplayMode {
                width: 2560,
                height: 1440,
                refresh: 240,
                bits: 32,
                flags: 0, // progressive
            },
            DisplayMode {
                width: 1280,
                height: 720,
                refresh: 360,
                bits: 16, // below 24bpp, filtered out
                flags: 0,
            },
            DisplayMode {
                width: 320,
                height: 240,
                refresh: 500,
                bits: 32, // below 640x480, filtered out
                flags: 0,
            },
        ];

        let best = select_best_display_mode(&modes).unwrap();
        assert_eq!(best.width, 2560);
        assert_eq!(best.height, 1440);
        assert_eq!(best.refresh, 240);
        assert_eq!(best.flags, 0);
    }

    #[test]
    fn refresh_requires_a_matching_active_mode_and_never_downgrades() {
        let current = DisplayMode {
            width: 2560,
            height: 1440,
            refresh: 144,
            bits: 32,
            flags: 0,
        };
        let higher = DisplayMode {
            refresh: 240,
            ..current
        };
        let rejected = [
            DisplayMode {
                width: 1920,
                height: 1080,
                refresh: 360,
                ..current
            },
            DisplayMode {
                bits: 24,
                refresh: 360,
                ..current
            },
            DisplayMode {
                flags: 2,
                refresh: 360,
                ..current
            },
            DisplayMode {
                refresh: 120,
                ..current
            },
            DisplayMode {
                refresh: 1,
                ..current
            },
        ];
        assert_eq!(best_at_current_settings(Some(current), &rejected), None);
        let mut modes = rejected.to_vec();
        modes.extend([current, higher]);
        assert_eq!(
            best_at_current_settings(Some(current), &modes),
            Some(higher)
        );
        assert_eq!(best_at_current_settings(Some(higher), &modes), Some(higher));
        assert_eq!(best_at_current_settings(None, &modes), None);
        assert_eq!(
            best_at_current_settings(
                Some(DisplayMode {
                    refresh: 1,
                    ..current
                }),
                &modes
            ),
            None
        );
    }

    #[test]
    fn refresh_verification_requires_exact_readback() {
        let target = DisplayMode {
            width: 1920,
            height: 1080,
            refresh: 240,
            bits: 32,
            flags: 0,
        };
        assert!(verify_display_mode(target, Some(target)).is_ok());
        for actual in [
            None,
            Some(DisplayMode {
                refresh: 60,
                ..target
            }),
            Some(DisplayMode { bits: 24, ..target }),
            Some(DisplayMode { flags: 2, ..target }),
            Some(DisplayMode {
                width: 1280,
                ..target
            }),
        ] {
            assert!(verify_display_mode(target, actual).is_err());
        }
    }

    #[test]
    fn disp_change_codes_map_cleanly() {
        assert_eq!(format_disp_change_code(0), "DISP_CHANGE_SUCCESSFUL");
        assert_eq!(format_disp_change_code(1), "DISP_CHANGE_RESTART");
        assert_eq!(format_disp_change_code(-2), "DISP_CHANGE_BADMODE");
        assert_eq!(format_disp_change_code(-99), "DISP_CHANGE_UNKNOWN");
    }

    #[test]
    fn resolves_kit_apps_from_resources_or_fallback() {
        let root = std::env::temp_dir().join(format!("exovance-launchers-{}", Uuid::new_v4()));
        let nvpi = root.join("Resources/NVIDIA-PROFILE-INSPECTOR");
        fs::create_dir_all(&nvpi).unwrap();
        fs::write(nvpi.join("NVPI-R.exe"), b"stub").unwrap();
        fs::write(nvpi.join("NvidiaV2.nip"), b"<xml/>").unwrap();

        let resolved =
            resolve_kit_app(&root, "Resources/NVIDIA-PROFILE-INSPECTOR/NVPI-R.exe").unwrap();
        assert!(resolved.is_file());
        assert!(resolve_kit_app(&root, "Resources/7ZIP/7-Zip.exe").is_err());

        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(not(windows))]
    #[test]
    fn highest_refresh_rate_requires_windows_on_non_windows() {
        let root = std::env::temp_dir().join(format!("exovance-hz-{}", Uuid::new_v4()));
        let mut log = Journal::create(&root).unwrap();
        assert!(apply_highest_refresh_rate(&mut log, &DisplaySnapshot::default()).is_err());
        drop(log);
        fs::remove_dir_all(root).unwrap();
    }
}
