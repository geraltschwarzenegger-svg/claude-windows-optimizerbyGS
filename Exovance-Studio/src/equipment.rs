//! Read-only Windows desktop, display driver and audio endpoint inventory.
//! GDI observations are never promoted to registry write targets.
use serde::Serialize;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Equipment {
    pub monitors: Vec<Monitor>,
    pub gpus: Vec<Graphics>,
    pub outputs: Vec<String>,
    pub inputs: Vec<String>,
    pub errors: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Monitor {
    pub output: String,
    pub name: String,
    pub adapter: String,
    pub primary: bool,
    pub width: u32,
    pub height: u32,
    /// Zero means Windows reported the default rate rather than a number.
    pub hz: u32,
    /// Highest progressive rate at the current resolution and bit depth.
    pub max_hz: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Graphics {
    pub name: String,
    /// None means unknown version, not missing driver.
    pub driver: Option<String>,
    pub active: bool,
    pub basic: bool,
}

pub fn scan() -> Equipment {
    #[cfg(windows)]
    {
        let reg = crate::registry::WindowsRegistry::new();
        let mut result = Equipment::default();
        windows::displays(&mut result, &reg);
        inventory::audio(&mut result, &reg);
        result
    }
    #[cfg(not(windows))]
    Equipment::default()
}

#[cfg(any(windows, test))]
mod inventory {
    use super::*;
    use crate::registry::{Hive, RegStore, RegValue};

    pub const AUDIO: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices\Audio";
    pub const FRIENDLY: &str = "{a45c254e-df1c-4efd-8020-67d146a850e0},14";
    const DESC: &str = "{a45c254e-df1c-4efd-8020-67d146a850e0},2";

    fn string(reg: &impl RegStore, key: &str, name: &str) -> anyhow::Result<Option<String>> {
        match reg.read_value(Hive::Hklm, key, name)? {
            Some(RegValue::String(value) | RegValue::ExpandString(value)) => {
                let text: String = value
                    .chars()
                    .filter(|c| !c.is_control())
                    .take(256)
                    .collect();
                let text = text.trim();
                Ok((!text.is_empty()).then(|| text.to_owned()))
            }
            _ => Ok(None),
        }
    }

    fn endpoint(reg: &impl RegStore, key: &str) -> anyhow::Result<Option<String>> {
        match reg.read_value(Hive::Hklm, key, "DeviceState")? {
            Some(RegValue::Dword(state)) if state & 0xf == 1 => (),
            Some(RegValue::Dword(_)) => return Ok(None),
            _ => anyhow::bail!("DeviceState unavailable"),
        }
        let props = format!(r"{key}\Properties");
        if let Some(name) = string(reg, &props, FRIENDLY)? {
            return Ok(Some(name));
        }
        let name = string(reg, &props, DESC)?
            .ok_or_else(|| anyhow::anyhow!("Endpoint name unavailable"))?;
        Ok(Some(name))
    }

    pub fn audio(e: &mut Equipment, reg: &impl RegStore) {
        for (kind, out) in [("Render", &mut e.outputs), ("Capture", &mut e.inputs)] {
            let path = format!(r"{AUDIO}\{kind}");
            let Ok(keys) = reg.enum_subkeys(Hive::Hklm, &path) else {
                e.errors.push(format!("{kind}: MMDevices unavailable"));
                continue;
            };
            let mut failed = 0;
            for k in keys {
                match endpoint(reg, &format!(r"{path}\{k}")) {
                    Ok(Some(name)) => out.push(name),
                    Ok(None) => (),
                    Err(_) => failed += 1,
                }
            }
            out.sort();
            if failed > 0 {
                e.errors
                    .push(format!("{kind}: {failed} unreadable endpoints"));
            }
        }
    }

    // Several outputs on one adapter often have sibling four-digit keys
    // under the same Video GUID. A PCI hardware ID alone is not unique.
    pub fn adapter_id(key: &str, fallback: &str) -> String {
        if key.is_empty() {
            return fallback.to_ascii_lowercase();
        }
        let lower = key.to_ascii_lowercase();
        if let Some((parent, slot)) = lower.rsplit_once('\\') {
            if slot.len() == 4
                && slot.bytes().all(|b| b.is_ascii_digit())
                && parent.contains(r"\control\video\{")
                && parent.ends_with('}')
            {
                return parent.to_owned();
            }
        }
        lower
    }

    pub fn graphics(reg: &impl RegStore, device_key: &str, name: String, active: bool) -> Graphics {
        // DISPLAY_DEVICE.DeviceKey is usually the Video subkey, not a PCI class path.
        let root = r"\Registry\Machine\";
        let key = device_key
            .split_at_checked(root.len())
            .filter(|(prefix, _)| prefix.eq_ignore_ascii_case(root))
            .map(|(_, sub)| sub)
            .unwrap_or_default();
        let read = |field| {
            if key.is_empty() {
                None
            } else {
                string(reg, key, field).ok().flatten()
            }
        };
        let driver = read("DriverVersion");
        let basic = read("InfPath").is_some_and(|s| s.eq_ignore_ascii_case("basicdisplay.inf"))
            || name.eq_ignore_ascii_case("Microsoft Basic Display Adapter")
            || name.eq_ignore_ascii_case("Базовый видеоадаптер (Майкрософт)");
        Graphics {
            name,
            active,
            basic,
            driver,
        }
    }

    pub fn update_rate(m: &mut Monitor, bits: u32, mode: crate::launchers::DisplayMode) {
        if bits == mode.bits
            && m.width == mode.width
            && m.height == mode.height
            && mode.flags & 2 == 0
            && mode.refresh > 1
        {
            m.max_hz = m.max_hz.max(mode.refresh);
        }
    }
}

#[cfg(windows)]
mod windows {
    use super::*;
    use crate::{launchers::DisplayMode, registry::RegStore};
    use windows_sys::Win32::Graphics::Gdi::{
        EnumDisplayDevicesW, EnumDisplaySettingsExW, DEVMODEW, DISPLAY_DEVICEW,
        DISPLAY_DEVICE_ACTIVE, DISPLAY_DEVICE_ATTACHED_TO_DESKTOP, DISPLAY_DEVICE_MIRRORING_DRIVER,
        DISPLAY_DEVICE_PRIMARY_DEVICE, ENUM_CURRENT_SETTINGS,
    };

    fn text(raw: &[u16]) -> String {
        let end = raw.iter().position(|&n| n == 0).unwrap_or(raw.len());
        String::from_utf16_lossy(&raw[..end]).trim().to_owned()
    }

    fn device(parent: Option<&DISPLAY_DEVICEW>, index: u32) -> Option<DISPLAY_DEVICEW> {
        // SAFETY: cb describes our writable structure. The optional DeviceName
        // belongs to the caller's GDI record and stays alive during enumeration.
        let mut dev: DISPLAY_DEVICEW = unsafe { std::mem::zeroed() };
        dev.cb = std::mem::size_of::<DISPLAY_DEVICEW>() as u32;
        let name = parent.map_or(std::ptr::null(), |p| p.DeviceName.as_ptr());
        (unsafe { EnumDisplayDevicesW(name, index, &mut dev, 0) } != 0).then_some(dev)
    }

    fn mode(dev: &DISPLAY_DEVICEW, index: u32) -> Option<DisplayMode> {
        // SAFETY: initialized output with dmSize set and no driver extra bytes.
        let mut m: DEVMODEW = unsafe { std::mem::zeroed() };
        m.dmSize = std::mem::size_of::<DEVMODEW>() as u16;
        if unsafe { EnumDisplaySettingsExW(dev.DeviceName.as_ptr(), index, &mut m, 0) } == 0 {
            return None;
        }
        Some(DisplayMode {
            width: m.dmPelsWidth,
            height: m.dmPelsHeight,
            bits: m.dmBitsPerPel,
            refresh: m.dmDisplayFrequency,
            // SAFETY: EnumDisplaySettingsExW returned a display record, not a printer.
            flags: unsafe { m.Anonymous2.dmDisplayFlags },
        })
    }

    pub fn displays(e: &mut Equipment, reg: &impl RegStore) {
        let mut seen = std::collections::BTreeMap::<String, usize>::new();
        for index in 0..64 {
            let Some(dev) = device(None, index) else {
                break;
            };
            if dev.StateFlags & DISPLAY_DEVICE_MIRRORING_DRIVER != 0 {
                continue;
            }
            let active = dev.StateFlags & DISPLAY_DEVICE_ATTACHED_TO_DESKTOP != 0;
            let name = text(&dev.DeviceString);
            let key = text(&dev.DeviceKey);
            let identity = inventory::adapter_id(&key, &text(&dev.DeviceName));
            let gpu = inventory::graphics(reg, &key, name.clone(), active);
            if let Some(&j) = seen.get(&identity) {
                let found = &mut e.gpus[j];
                found.active |= active;
                found.basic |= gpu.basic;
                if found.driver.is_none() {
                    found.driver = gpu.driver;
                }
            } else {
                seen.insert(identity, e.gpus.len());
                e.gpus.push(gpu);
            }
            if !active {
                continue;
            }
            let Some(current) = mode(&dev, ENUM_CURRENT_SETTINGS) else {
                e.errors.push(format!(
                    "{}: display mode unavailable",
                    text(&dev.DeviceName)
                ));
                continue;
            };
            let mut display = Monitor {
                output: text(&dev.DeviceName),
                name: text(&dev.DeviceName),
                adapter: name,
                primary: dev.StateFlags & DISPLAY_DEVICE_PRIMARY_DEVICE != 0,
                width: current.width,
                height: current.height,
                hz: if current.refresh > 1 {
                    current.refresh
                } else {
                    0
                },
                max_hz: 0,
            };
            inventory::update_rate(&mut display, current.bits, current);
            for n in 0..4096 {
                let Some(candidate) = mode(&dev, n) else {
                    break;
                };
                inventory::update_rate(&mut display, current.bits, candidate);
            }
            let start = e.monitors.len();
            for n in 0..32 {
                let Some(child) = device(Some(&dev), n) else {
                    break;
                };
                if child.StateFlags & DISPLAY_DEVICE_ACTIVE == 0 {
                    continue;
                }
                let name = text(&child.DeviceString);
                if !name.is_empty() {
                    e.monitors.push(Monitor {
                        name,
                        ..display.clone()
                    });
                }
            }
            if start == e.monitors.len() {
                e.monitors.push(display)
            }
        }
        e.monitors.sort_by_key(|m| !m.primary);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::{Hive, MockRegistry, RegValue};

    #[test]
    fn current_resolution_excludes_interlaced_and_lower_resolution_rates() {
        let mut m = Monitor {
            width: 1920,
            height: 1080,
            ..Monitor::default()
        };
        for (width, flags, refresh) in
            [(1920, 0, 144), (1280, 0, 420), (1920, 2, 240), (1920, 0, 1)]
        {
            inventory::update_rate(
                &mut m,
                32,
                crate::launchers::DisplayMode {
                    width,
                    height: 1080,
                    refresh,
                    bits: 32,
                    flags,
                },
            );
        }
        assert_eq!(m.max_hz, 144);
    }

    #[test]
    fn active_audio_is_separated_and_unreadable_is_not_inactive() {
        let mut reg = MockRegistry::new();
        for (kind, id, state) in [
            ("Render", "Speaker", 1),
            ("Capture", "Microphone", 1),
            ("Render", "Unplugged", 8),
            ("Capture", "Disabled", 2),
        ] {
            let key = format!(r"{}\{kind}\{id}", inventory::AUDIO);
            reg.seed(Hive::Hklm, &key, "DeviceState", RegValue::Dword(state));
            reg.seed(
                Hive::Hklm,
                &format!(r"{key}\Properties"),
                inventory::FRIENDLY,
                RegValue::String(id.into()),
            );
        }
        reg.seed(
            Hive::Hklm,
            &format!(r"{}\Render\unknown", inventory::AUDIO),
            "DeviceState",
            RegValue::Dword(1),
        );
        let mut e = Equipment::default();
        inventory::audio(&mut e, &reg);
        assert_eq!(e.outputs, ["Speaker"]);
        assert_eq!(e.inputs, ["Microphone"]);
        assert_eq!(e.errors.len(), 1);
    }

    #[test]
    fn separate_display_heads_share_a_gpu_but_not_across_adapters() {
        let a = inventory::adapter_id(r"\Control\Video\{a}\0000", "display1");
        assert_eq!(
            a,
            inventory::adapter_id(r"\CONTROL\Video\{a}\0001", "display2")
        );
        assert_ne!(
            a,
            inventory::adapter_id(r"\Control\Video\{b}\0000", "display3")
        );
        assert_ne!(
            inventory::adapter_id("", "display1"),
            inventory::adapter_id("", "display2")
        );
    }

    #[test]
    fn ryzen_igpu_unknown_version_is_not_a_basic_driver() {
        let mut reg = MockRegistry::new();
        let key = r"\REGISTRY\MACHINE\System\Video\adapter";
        let amd = inventory::graphics(&reg, key, "AMD Radeon(TM) Graphics".into(), true);
        assert!(!amd.basic && amd.driver.is_none());
        reg.seed(
            Hive::Hklm,
            r"System\Video\adapter",
            "DriverVersion",
            RegValue::String("32.0.1.2".into()),
        );
        let amd = inventory::graphics(&reg, key, amd.name, true);
        assert_eq!(amd.driver.as_deref(), Some("32.0.1.2"));
        reg.seed(
            Hive::Hklm,
            r"System\Video\adapter",
            "InfPath",
            RegValue::String("basicdisplay.inf".into()),
        );
        assert!(inventory::graphics(&reg, key, amd.name, true).basic);
    }
}
