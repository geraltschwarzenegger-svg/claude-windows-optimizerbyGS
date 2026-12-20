use crate::{
    bundle::Bundle,
    host,
    journal::Journal,
    model::{Entry, Help},
    ui::Ui,
};
use anyhow::{bail, Context, Result};
use serde_json::json;
use std::{
    path::{Path, PathBuf},
    process::Command,
};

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

pub fn resolve_kit_app(root: &Path, relative: &str) -> Result<PathBuf> {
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

    pub fn apply_all() -> Result<Vec<String>> {
        let displays = attached_displays();
        if displays.is_empty() {
            bail!("Активные мониторы для настройки герцовки не найдены.");
        }

        let mut lines = Vec::new();
        let mut failed = false;
        for (name, desc) in displays {
            let wide = to_wide_null(&name);
            let result = set_maximum(&wide);
            let message = match result {
                Ok(summary) => summary,
                Err(err) => {
                    failed = true;
                    format!("{err:#}")
                }
            };
            lines.push(format!("{name} ({desc}): {message}"));
        }
        if failed {
            bail!("Не все мониторы подтверждены.\n{}", lines.join("\n"));
        }
        Ok(lines)
    }

    fn set_maximum(wide: &[u16]) -> Result<String> {
        let Some(current) = read_current_mode(wide) else {
            bail!("Текущий режим неизвестен. Изменения пропущены.");
        };
        let candidates = enumerate_modes(wide);
        let Some(best) = best_at_current_settings(Some(current), &candidates) else {
            bail!("Нет совместимых режимов для текущего разрешения и глубины цвета.");
        };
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
        verify_display_mode(best, read_current_mode(wide))?;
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
#[derive(Debug, Clone, PartialEq, Eq)]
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

/// Launches a bundled GUI tool or batch script (NVPI-R, Device Tweaker v2, Power Control Panel).
#[cfg_attr(not(windows), allow(dead_code))]
pub fn launch_tool_by_id(
    bundle: &mut Bundle,
    session_dir: &Path,
    tool_id: &str,
    log: &mut Journal,
) -> Result<String> {
    host::require_windows()?;
    match tool_id {
        "nvpi" => {
            let root = bundle.prepare(session_dir)?.to_path_buf();
            let exe = resolve_kit_app(&root, "Resources/NVIDIA-PROFILE-INSPECTOR/NVPI-R.exe")?;
            let work_dir = exe.parent().context("Каталог NVPI не найден")?;
            Command::new(&exe)
                .current_dir(work_dir)
                .spawn()
                .with_context(|| format!("Не удалось запустить {}", exe.display()))?;
            let msg = format!("Запущен NVIDIA Profile Inspector: {}", exe.display());
            log.event("info", "gui_launch_nvpi", &msg, json!({}))?;
            Ok(msg)
        }
        "device_tweaker" => {
            let root = bundle.prepare(session_dir)?.to_path_buf();
            spawn_batch(
                &root,
                "Exovance Device Tweaker v2",
                "DEVICE-TWEAKER-V2/RUN-EXOVANCE-V2.bat",
                log,
            )
        }
        "display_settings" | "sound_settings" | "personalization" | "datetime" | "updates" => {
            let page = match tool_id {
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
        "cmd_legacy_tui" => {
            let exe = std::env::current_exe().context("current_exe")?;
            let mut cmd = Command::new(&exe);
            cmd.arg("--tui");
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                use windows_sys::Win32::System::Threading::CREATE_NEW_CONSOLE;
                cmd.creation_flags(CREATE_NEW_CONSOLE);
            }
            cmd.spawn()
                .context("Не удалось открыть классический TUI/CMD режим")?;
            Ok("Запущен классический консольный режим Exovance (--tui) в отдельном окне.".into())
        }
        other => bail!("Неизвестная утилита: {other}"),
    }
}

/// Explicitly spawns an interactive PowerShell console window for a legacy CMD section
/// when the user chooses to run it in CMD mode.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn launch_legacy_section_in_cmd(
    bundle: &mut Bundle,
    session_dir: &Path,
    route: &str,
    log: &mut Journal,
) -> Result<String> {
    host::require_windows()?;
    let root = bundle.prepare(session_dir)?.to_path_buf();
    let exe = std::env::current_exe().context("current_exe")?;
    let mut cmd = Command::new(&exe);
    cmd.arg("--tui")
        .arg("--section")
        .arg(route)
        .arg("--root")
        .arg(&root);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        use windows_sys::Win32::System::Threading::CREATE_NEW_CONSOLE;
        cmd.creation_flags(CREATE_NEW_CONSOLE);
    }
    cmd.spawn()
        .with_context(|| format!("Не удалось открыть консольный раздел {route}"))?;
    let msg = format!(
        "Открыто окно консольного режима Exovance для раздела '{route}' (ресурсы: {})",
        root.display()
    );
    log.event(
        "info",
        "gui_legacy_cmd_launched",
        &msg,
        json!({"route": route}),
    )?;
    Ok(msg)
}

/// Applies the highest supported refresh rate on each active display using native Win32 GDI.
pub fn apply_highest_refresh_rate(log: &mut Journal) -> Result<String> {
    host::require_windows()?;
    #[cfg(windows)]
    {
        let lines = display_native::apply_all().inspect_err(|err| {
            let _ = log.event(
                "error",
                "display_refresh_unconfirmed",
                &format!("{err:#}"),
                json!({}),
            );
        })?;
        let summary = lines.join("\n");
        log.output(&summary)?;
        log.event(
            "info",
            "display_refresh_applied",
            "Выполнена настройка максимальной частоты обновления экрана",
            json!({"results": lines}),
        )?;
        Ok(summary)
    }
    #[cfg(not(windows))]
    {
        let _ = log;
        bail!("Требуется Windows x64")
    }
}

fn spawn_batch(root: &Path, title: &str, relative: &str, log: &mut Journal) -> Result<String> {
    host::require_windows()?;
    let bat_path = resolve_kit_app(root, relative)?;
    let work_dir = bat_path
        .parent()
        .context("Не удалось определить рабочий каталог сценария")?;
    let cmd_exe = host::system_program("cmd.exe")?;

    let mut command = Command::new(cmd_exe);
    command.arg("/c").arg(&bat_path).current_dir(work_dir);

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        use windows_sys::Win32::System::Threading::CREATE_NEW_CONSOLE;
        command.creation_flags(CREATE_NEW_CONSOLE);
    }

    command
        .spawn()
        .with_context(|| format!("Не удалось запустить {title}: {}", bat_path.display()))?;

    let msg = format!("Запущено в отдельном окне: {}", bat_path.display());
    log.event(
        "info",
        "launcher_batch_started",
        title,
        json!({"path": bat_path.display().to_string()}),
    )?;
    Ok(msg)
}

fn spawn_exe(
    root: &Path,
    title: &str,
    relative: &str,
    args: &[PathBuf],
    extra_flag: Option<&str>,
    wait: bool,
    log: &mut Journal,
) -> Result<String> {
    host::require_windows()?;
    let exe_path = resolve_kit_app(root, relative)?;
    let work_dir = exe_path
        .parent()
        .context("Не удалось определить рабочий каталог приложения")?;

    let mut command = Command::new(&exe_path);
    command.current_dir(work_dir);
    if let Some(flag) = extra_flag {
        command.arg(flag);
    }
    for arg in args {
        command.arg(arg);
    }

    if wait {
        let status = command
            .status()
            .with_context(|| format!("Не удалось запустить {}", exe_path.display()))?;
        let code = status.code();
        if !status.success() {
            bail!("{title}: процесс завершился с кодом {code:?}");
        }
        let msg = format!(
            "Завершено с кодом 0: {}\nПроверь окно результата приложения, если оно отображалось.",
            exe_path.display()
        );
        log.event(
            "warning",
            "launcher_exe_finished",
            title,
            json!({"path": exe_path.display().to_string(), "exit_code": code}),
        )?;
        Ok(msg)
    } else {
        command
            .spawn()
            .with_context(|| format!("Не удалось запустить {}", exe_path.display()))?;
        let msg = format!("Запущено: {}", exe_path.display());
        log.event(
            "info",
            "launcher_exe_started",
            title,
            json!({"path": exe_path.display().to_string()}),
        )?;
        Ok(msg)
    }
}

fn run_device_tweaker_submenu(ui: &mut Ui, root: &Path, log: &mut Journal) -> Result<()> {
    loop {
        let status = format!("Ошибок: {} · замечаний: {}", log.errors, log.warnings);
        let entries = vec![
            Entry::action(0, "Launch Exovance v2", "dt_v2"),
            Entry::action(1, "Launch original Device Tweaker", "dt_orig"),
            Entry::action(2, "Back", "back"),
        ];
        let Some(choice) = ui.choose("Exovance Device Tweaker v2", &entries, &status)? else {
            return Ok(());
        };
        let res = match choice {
            0 => spawn_batch(
                root,
                "Exovance Device Tweaker v2",
                "DEVICE-TWEAKER-V2/RUN-EXOVANCE-V2.bat",
                log,
            ),
            1 => spawn_batch(
                root,
                "Device Tweaker - Launch DT",
                "Resources/DEVICE-TWEAKER/RUN-DEVICE-TWEAKER.bat",
                log,
            ),
            _ => return Ok(()),
        };
        match res {
            Ok(msg) => ui.text("Device Tweaker", &msg, &status)?,
            Err(err) => {
                log.event("error", "launcher_failed", &format!("{err:#}"), json!({}))?;
                ui.text("Ошибка запуска", &format!("{err:#}"), &status)?;
            }
        }
    }
}

fn run_nvpi_submenu(ui: &mut Ui, root: &Path, log: &mut Journal) -> Result<()> {
    loop {
        let status = format!("Ошибок: {} · замечаний: {}", log.errors, log.warnings);
        let mut entries = vec![
            Entry::action(0, "Import NvidiaV2.nip (global / Merge)", "nvpi_merge"),
            Entry::action(1, "Launch NVPI-R", "nvpi_launch"),
            Entry::action(2, "Back", "back"),
        ];
        entries[0].help = Help {
            summary: "Импорт профиля NvidiaV2.nip через NVIDIA Profile Inspector Revamped (-mergeImport).".into(),
            effect: "Объединяет 43 настройки глобального профиля драйвера NVIDIA (включая G-SYNC/VRR и ReBAR).".into(),
            r#where: "Resources/NVIDIA-PROFILE-INSPECTOR/NVPI-R.exe + NvidiaV2.nip".into(),
            recommendation: "Обязательно проверь окно результата NVPI-R; код возврата 0 не гарантирует применение каждого параметра.".into(),
            ..Default::default()
        };
        let Some(choice) = ui.choose("NVIDIA Profile Inspector Revamped", &entries, &status)?
        else {
            return Ok(());
        };
        let res = match choice {
            0 => (|| -> Result<String> {
                let nip = resolve_kit_app(root, "Resources/NVIDIA-PROFILE-INSPECTOR/NvidiaV2.nip")?;
                spawn_exe(
                    root,
                    "NVPI-R Merge Import",
                    "Resources/NVIDIA-PROFILE-INSPECTOR/NVPI-R.exe",
                    &[nip],
                    Some("-mergeImport"),
                    true,
                    log,
                )
            })(),
            1 => spawn_exe(
                root,
                "NVPI-R",
                "Resources/NVIDIA-PROFILE-INSPECTOR/NVPI-R.exe",
                &[],
                None,
                false,
                log,
            ),
            _ => return Ok(()),
        };
        match res {
            Ok(msg) => ui.text("NVIDIA Profile Inspector Revamped", &msg, &status)?,
            Err(err) => {
                log.event("error", "launcher_failed", &format!("{err:#}"), json!({}))?;
                ui.text("Ошибка NVPI-R", &format!("{err:#}"), &status)?;
            }
        }
    }
}

pub fn run_apps_menu(ui: &mut Ui, bundle: &mut Bundle, log: &mut Journal) -> Result<()> {
    let root = bundle.prepare(&log.directory)?.to_path_buf();
    let root = root.as_path();
    loop {
        let status = format!("Ошибок: {} · замечаний: {}", log.errors, log.warnings);
        let mut entries = vec![
            Entry::action(0, "Exovance Device Tweaker v2", "dt"),
            Entry::action(1, "Windows Defender Switcher", "wds"),
            Entry::action(2, "Windows Update Blocker", "wub"),
            Entry::action(3, "NVIDIA Profile Inspector Revamped", "nvpi"),
            Entry::action(4, "HIDUSBF", "hidusbf"),
            Entry::action(5, "7-Zip", "7zip"),
            Entry::action(6, "Chrome", "chrome"),
            Entry::action(7, "Power Scheme Manager (Нативный движок)", "psm"),
            Entry::action(8, "PresentMon CSV Plotter", "pmcsvp"),
            Entry::action(9, "Display: Set Highest Refresh Rate (Native Win32)", "hz"),
            Entry::action(10, "Back", "back"),
        ];
        entries[9].help = Help {
            summary: "Автоматическая установка максимальной частоты обновления (Гц) для активных мониторов.".into(),
            effect: "Вызывает Win32 GDI EnumDisplayDevicesW / EnumDisplaySettingsExW / ChangeDisplaySettingsExW (CDS_TEST + CDS_UPDATEREGISTRY).".into(),
            r#where: "Нативный Win32 API (без PowerShell Add-Type)".into(),
            recommendation: "Сохраняет текущее разрешение и глубину цвета. Проверяет результат на каждом активном экране.".into(),
            ..Default::default()
        };

        let Some(choice) = ui.choose("Приложения и утилиты", &entries, &status)?
        else {
            return Ok(());
        };
        if choice == 10 {
            return Ok(());
        }

        let res: Result<Option<String>> = match choice {
            0 => run_device_tweaker_submenu(ui, root, log).map(|()| None),
            1 => spawn_batch(
                root,
                "Windows Defender Switcher",
                "Resources/WINDOWS-DEFENDER/RUN-WDS.bat",
                log,
            )
            .map(Some),
            2 => spawn_batch(
                root,
                "Windows Update Blocker",
                "Resources/WINDOWS-UPDATES/RUN-WUB.bat",
                log,
            )
            .map(Some),
            3 => run_nvpi_submenu(ui, root, log).map(|()| None),
            4 => spawn_exe(
                root,
                "HIDUSBF",
                "Resources/HIDUSBF/DRIVER/SETUP.exe",
                &[],
                None,
                false,
                log,
            )
            .map(Some),
            5 => spawn_exe(
                root,
                "7-Zip",
                "Resources/7ZIP/7-Zip.exe",
                &[],
                None,
                false,
                log,
            )
            .map(Some),
            6 => spawn_exe(
                root,
                "Chrome",
                "Resources/CHROME/Chrome.exe",
                &[],
                None,
                false,
                log,
            )
            .map(Some),
            7 => crate::power_manager::run_power_manager_menu(ui, log).map(|()| None),
            8 => spawn_exe(
                root,
                "PresentMon CSV Plotter",
                "Resources/PRESENTMON-CSV-PLOTTER/PRESENTMON-CSV-PLOTTER.exe",
                &[],
                None,
                false,
                log,
            )
            .map(Some),
            9 => {
                let options = [
                    Entry::action(0, "Отмена", "cancel"),
                    Entry::action(1, "Повысить частоту на всех активных экранах", "apply"),
                ];
                if ui.choose(
                    "Максимальная частота при текущем разрешении",
                    &options,
                    "Экран может кратко погаснуть.",
                )? != Some(1)
                {
                    continue;
                }
                apply_highest_refresh_rate(log).map(Some)
            }
            _ => return Ok(()),
        };

        match res {
            Ok(Some(msg)) => ui.text("Приложения", &msg, &status)?,
            Ok(None) => {}
            Err(err) => {
                log.event("error", "apps_failed", &format!("{err:#}"), json!({}))?;
                ui.text("Ошибка приложения", &format!("{err:#}"), &status)?;
            }
        }
    }
}

pub fn run_activate_windows_menu(
    ui: &mut Ui,
    bundle: &mut Bundle,
    log: &mut Journal,
) -> Result<()> {
    let root = bundle.prepare(&log.directory)?.to_path_buf();
    let root = root.as_path();
    loop {
        let status = format!("Ошибок: {} · замечаний: {}", log.errors, log.warnings);
        let mut entries = vec![
            Entry::action(0, "Activate WIN", "activate_win"),
            Entry::action(1, "Back", "back"),
        ];
        entries[0].help = Help {
            summary: "Запуск сценария активации Windows из комплекта.".into(),
            effect: "Запускает Resources/ACTIVATE-WINDOWS/ACTIVATE-WINDOWS.bat в отдельном консольном окне.".into(),
            r#where: "Resources/ACTIVATE-WINDOWS/ACTIVATE-WINDOWS.bat".into(),
            recommendation: "Перед использованием проверь наличие сценария в комплекте.".into(),
            ..Default::default()
        };

        let Some(choice) = ui.choose("Активация Windows", &entries, &status)? else {
            return Ok(());
        };
        if choice == 1 {
            return Ok(());
        }
        if choice == 0 {
            match spawn_batch(
                root,
                "Activate Windows - Activate WIN",
                "Resources/ACTIVATE-WINDOWS/ACTIVATE-WINDOWS.bat",
                log,
            ) {
                Ok(msg) => ui.text("Активация Windows", &msg, &status)?,
                Err(err) => {
                    log.event(
                        "error",
                        "activate_windows_failed",
                        &format!("{err:#}"),
                        json!({}),
                    )?;
                    ui.text("Ошибка активации Windows", &format!("{err:#}"), &status)?;
                }
            }
        }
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
        assert!(apply_highest_refresh_rate(&mut log).is_err());
        drop(log);
        fs::remove_dir_all(root).unwrap();
    }
}
