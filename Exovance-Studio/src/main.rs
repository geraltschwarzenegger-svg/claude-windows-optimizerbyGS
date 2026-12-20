#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]

mod backend;
mod bundle;
mod diagnostics;
mod equipment;
mod gpu;
#[cfg(windows)]
mod gui;
mod health;
mod host;
#[cfg_attr(not(windows), allow(dead_code))]
mod inspector;
mod journal;
mod launchers;
#[cfg(test)]
mod llc_parity;
mod model;
mod network;
mod nvidia;
mod power;
mod power_manager;
#[cfg_attr(not(windows), allow(dead_code))]
mod profile;
mod registry;
#[cfg_attr(not(windows), allow(dead_code))]
mod startup;
mod tweaks;
mod ui;
use crate::{
    bundle::Bundle,
    journal::Journal,
    model::{Entry, Reply},
};
use anyhow::{bail, Context, Result};
use clap::Parser;
use serde_json::json;
use std::{
    path::{Path, PathBuf},
    sync::mpsc::TryRecvError,
};

#[derive(Parser)]
#[command(
    name = "Exovance",
    version,
    about = "Exovance: нативная оптимизация Windows, схемы питания и системное меню"
)]
struct Args {
    #[arg(long, help = "Просмотр интерфейса без применения настроек")]
    demo: bool,
    #[arg(
        long,
        help = "Текстовый кадр интерфейса; не создаёт журнал и не запускает PowerShell"
    )]
    snapshot: bool,
    #[arg(
        long,
        help = "Проверка Windows, ресурсов и синтаксиса без применения настроек"
    )]
    check: bool,
    #[arg(long, help = "Список всех разделов в JSON, без изменения настроек")]
    list: bool,
    #[arg(
        long,
        help = "Диагностика ресурсов и схем питания в JSON; без применения настроек"
    )]
    diagnose: bool,
    #[arg(
        long,
        requires = "diagnose",
        value_name = "ABSOLUTE_JSON_PATH",
        help = "Сохранить диагностический отчёт в новый JSON-файл (без перезаписи)"
    )]
    diagnose_output: Option<PathBuf>,
    #[arg(long, help = "Внешний комплект ресурсов вместо встроенного")]
    root: Option<PathBuf>,
    #[arg(long, default_value_t = 116)]
    width: u16,
    #[arg(long, default_value_t = 36)]
    height: u16,
    #[arg(long, help = "Запустить классический терминальный интерфейс (TUI/CMD)")]
    tui: bool,
    #[arg(
        long,
        value_name = "ROUTE",
        help = "Открыть конкретный раздел напрямую в консольном режиме"
    )]
    section: Option<String>,
    #[arg(long, hide = true)]
    elevated_attempt: bool,
}

#[cfg(windows)]
fn attach_console_if_cli() {
    let has_cli_flag = std::env::args_os().skip(1).any(|arg| {
        let s = arg.to_string_lossy();
        matches!(
            s.as_ref(),
            "--snapshot"
                | "--check"
                | "--list"
                | "--diagnose"
                | "--tui"
                | "--section"
                | "-h"
                | "--help"
                | "-V"
                | "--version"
        )
    });
    if has_cli_flag {
        unsafe {
            windows_sys::Win32::System::Console::AttachConsole(
                windows_sys::Win32::System::Console::ATTACH_PARENT_PROCESS,
            );
        }
    }
}

fn status(log: &Journal) -> String {
    format!(
        "Ошибок: {} · замечаний: {} · F1: описание перед применением",
        log.errors, log.warnings
    )
}

fn run_section(ui: &mut ui::Ui, root: &Path, route: &str, log: &mut Journal) -> Result<()> {
    log.event(
        "info",
        "section_started",
        "Открыт раздел Windows",
        json!({"route": route, "engine": "Windows PowerShell 5.1"}),
    )?;
    let mut worker = backend::Backend::start(root, &log.directory, route)?;
    let mut disconnected = false;
    loop {
        for _ in 0..64 {
            match worker.events.try_recv() {
                Ok(backend::Event::Output(line)) => log.output(&line)?,
                Ok(backend::Event::PipeError(message)) => {
                    bail!("Ошибка связи с движком: {message}");
                }
                Ok(backend::Event::Request(request)) => {
                    let mut reply = Reply {
                        id: request.id,
                        ..Default::default()
                    };
                    match request.kind.as_str() {
                        "status" => {
                            let level = match request.level.as_str() {
                                "error" => "error",
                                "warning" => "warning",
                                _ => "info",
                            };
                            log.event(
                                level,
                                "windows_status",
                                &request.title,
                                json!({"route": route}),
                            )?;
                            continue;
                        }
                        "menu" => {
                            let selection = ui.choose_at(
                                &request.title,
                                &request.entries,
                                &status(log),
                                request.selected,
                            )?;
                            reply.cancelled = selection.is_none();
                            reply.index = selection.unwrap_or(0);
                            log.event(
                                "info",
                                "menu_choice",
                                "Выбор пункта",
                                json!({"title": request.title, "index": selection}),
                            )?;
                        }
                        "input" => {
                            let input = ui.input(
                                &request.title,
                                &format!(
                                    "{}\n\nВвод передаётся действующему разделу Windows. Esc возвращает пустой ответ и отменяет подтверждение.",
                                    log.tail
                                        .iter()
                                        .rev()
                                        .take(14)
                                        .cloned()
                                        .collect::<Vec<_>>()
                                        .into_iter()
                                        .rev()
                                        .collect::<Vec<_>>()
                                        .join("\n")
                                ),
                            )?;
                            reply.cancelled = input.is_none();
                            reply.text = input.unwrap_or_default();
                            // Prompt answers are not copied to logs (paths or other private data may be entered).
                            log.event(
                                "info",
                                "prompt_answered",
                                "Запрос ввода обработан",
                                json!({"cancelled": reply.cancelled}),
                            )?;
                        }
                        "pause" => {
                            ui.text(&request.title, &log.tail.join("\n"), &status(log))?;
                        }
                        _ => bail!("Неизвестный запрос движка"),
                    }
                    worker.reply(&reply)?;
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    disconnected = true;
                    break;
                }
            }
        }
        if disconnected {
            if let Some(exit) = worker.child.try_wait()? {
                if !exit.success() {
                    bail!(
                        "Раздел Windows завершился с кодом {:?}; проверь вывод и powershell.txt",
                        exit.code()
                    );
                }
                log.event(
                    "info",
                    "section_closed",
                    "Раздел закрыт. Код 0 не подтверждает успешность каждого изменения.",
                    json!({"route": route, "exit_code": exit.code()}),
                )?;
                return Ok(());
            }
        }
        ui.busy("Выполнение раздела Windows", &log.tail, &status(log))?;
    }
}

fn overview(bundle: &Bundle) -> String {
    let source = bundle.external().map_or_else(
        || "встроены в EXE".to_string(),
        |root| root.display().to_string(),
    );
    let mut text = format!(
        "Exovance Studio {}\nРесурсы: {source}\nWindows x64: {}\nАдминистратор: {}\n\nНативный Rust GUI + Live Registry: GPU Registry Studio (69 NVIDIA / 120 AMD + HAGS, чтение TDR),\nUAC, FSO, GameBar/Game Mode, Win32PrioritySeparation, Clock Interrupts (Core 0),\nServices, MMCSS, Сеть (NDIS/NetAdapterCx, LLC CMD),\nPower v2/Arsenza + Manager, Display Highest Hz, лаунчеры Apps и JSON-откат с проверкой чтения.\nОпционально в окне CMD работают: QOL, Autostart, Powersaving, Drivers и Auto.\n",
        env!("CARGO_PKG_VERSION"),
        host::windows_x64(),
        host::is_admin()
    );
    for (name, available) in [
        (
            "Device Tweaker v2",
            bundle.contains("DEVICE-TWEAKER-V2/RUN-EXOVANCE-V2.bat"),
        ),
        (
            "Схема Exovance v2",
            bundle.contains("POWER-PLAN/EXOVANCE.pow")
                || bundle.contains("Resources/POWER-PLAN/EXOVANCE.pow"),
        ),
        (
            "Схема Arsenza v2.3",
            bundle.contains("POWER-PLAN/arsenza.pow")
                || bundle.contains("Resources/POWER-PLAN/arsenza.pow"),
        ),
        (
            "NVIDIA Profile Inspector",
            bundle.contains("Resources/NVIDIA-PROFILE-INSPECTOR/NVPI-R.exe"),
        ),
    ] {
        let state = if available {
            "доступно"
        } else {
            "отсутствует"
        };
        text.push_str(&format!("\n{name}: {state}"));
    }
    text
}

fn main() -> std::process::ExitCode {
    #[cfg(windows)]
    attach_console_if_cli();
    let args = Args::parse();
    match run(args) {
        Ok(code) => std::process::ExitCode::from(code),
        Err(error) => {
            eprintln!("Exovance: {error:#}");
            std::process::ExitCode::FAILURE
        }
    }
}

fn run(mut args: Args) -> Result<u8> {
    if [
        args.demo,
        args.snapshot,
        args.check,
        args.list,
        args.diagnose,
    ]
    .into_iter()
    .filter(|x| *x)
    .count()
        > 1
    {
        bail!("Используй один режим: --demo, --snapshot, --check, --list или --diagnose.");
    }
    if args.snapshot {
        print!("{}", ui::snapshot(args.width, args.height)?);
        return Ok(0);
    }
    if args.list {
        println!("{}", serde_json::to_string_pretty(&model::catalog())?);
        return Ok(0);
    }
    let mut bundle = Bundle::new(args.root.as_deref())?;
    if args.diagnose {
        host::require_windows()?;
        let report = diagnostics::collect(&bundle, &mut power::WindowsPower);
        let output = serde_json::to_string_pretty(&report)?;
        if let Some(path) = &args.diagnose_output {
            diagnostics::save_new(path, &output)?;
            println!("Диагностический отчёт сохранён: {}", path.display());
        } else {
            println!("{output}");
        }
        return Ok(0);
    }
    if args.check {
        println!("{}", overview(&bundle));
        if !host::windows_x64() {
            println!("Неподходящая ОС; изменения не выполнялись.");
            return Ok(2);
        }
        return Ok(backend::check(&mut bundle)?.try_into().unwrap_or(1));
    }
    if !args.demo {
        host::require_windows()?;
        if !host::is_admin() {
            if !args.elevated_attempt && host::relaunch_as_admin().unwrap_or(false) {
                return Ok(0);
            }
            // Fall back to read-only preview if UAC was declined.
            args.demo = true;
        }
    }
    #[cfg(windows)]
    if !args.tui && args.section.is_none() {
        gui::run(args.root, args.demo)?;
        return Ok(0);
    }
    let mut ui = ui::Ui::new()?;
    let mut entries = model::catalog();
    let insert_at = entries.len().saturating_sub(1);
    entries.insert(
        insert_at,
        Entry::action(
            1000,
            "Откат настроек из резервной копии (JSON)",
            "__rollback",
        ),
    );
    entries.insert(
        insert_at + 1,
        Entry::action(1001, "Открыть журнал текущего запуска", "__logs"),
    );
    let data_root = if args.demo {
        None
    } else {
        Some(host::data_root()?)
    };
    let mut log = match data_root.as_deref() {
        Some(root) => Some(Journal::create(root)?),
        None => None,
    };
    if let Some(ref direct_route) = args.section {
        if let Some(log) = log.as_mut() {
            let root = bundle.prepare(&log.directory)?;
            run_section(&mut ui, root, direct_route, log)?;
            return Ok(0);
        }
    }
    let mut previous = None;
    loop {
        let status = log
            .as_ref()
            .map(status)
            .unwrap_or("ПРОСМОТР · для изменений запусти от имени администратора".into());
        let Some(index) = ui.choose_at("Главное меню", &entries, &status, previous)?
        else {
            break;
        };
        previous = Some(index);
        let entry = entries
            .iter()
            .find(|e| e.index == index && e.selectable)
            .context("Неверный пункт меню")?;
        let route = entry.value.as_str().context("Неверный маршрут меню")?;
        if route == "exit" {
            break;
        }
        if route == "preflight" {
            ui.text("О программе", &overview(&bundle), &status)?;
            continue;
        }
        if args.demo {
            let text = if route == "__logs" {
                "В деморежиме журнал на диск не записывается.".into()
            } else if route == "__rollback" {
                "В деморежиме откат резервных копий отключён. Запусти EXE от имени администратора."
                    .into()
            } else {
                format!(
                    "{}\n\nДЕМОРЕЖИМ (нет прав Администратора): выбор этого раздела не изменяет настройки.\nПерезапусти EXE и нажми «Да» в окне UAC (или «Запуск от имени администратора»).\n\n{}",
                    entry.text,
                    entry.help.lines()
                )
            };
            ui.text("Просмотр раздела", &text, &status)?;
            continue;
        }
        let log = log.as_mut().unwrap();
        let data_dir = data_root.as_deref().unwrap();
        let result = (|| match route {
            "__logs" => {
                log.event("info", "report_opened", "Открыт журнал", json!({}))?;
                std::process::Command::new(host::system_program("notepad.exe")?)
                    .arg(&log.report)
                    .spawn()
                    .map(|_| ())
                    .map_err(Into::into)
            }
            "powerPlan" => power::run_power_menu(&mut ui, &mut bundle, log),
            "gpu" => gpu::run_gpu_menu(&mut ui, data_dir, log),
            "networkOptimization" => network::run_network_menu(&mut ui, data_dir, log),
            "apps" => launchers::run_apps_menu(&mut ui, &mut bundle, log),
            "activateWindows" => launchers::run_activate_windows_menu(&mut ui, &mut bundle, log),
            other => {
                if tweaks::handle_route(&mut ui, data_dir, other, log)? {
                    Ok(())
                } else {
                    let root = bundle.prepare(&log.directory)?;
                    run_section(&mut ui, root, other, log)
                }
            }
        })();
        if let Err(error) = result {
            log.event(
                "error",
                "section_failed",
                &format!("{error:#}"),
                json!({"route": route, "partial_changes_possible": true}),
            )?;
            ui.text(
                "Ошибка · проверь журнал",
                &format!("{error:#}\n\nЖурнал: {}", log.report.display()),
                &status_for(log),
            )?;
        }
    }
    if let Some(log) = log.as_mut() {
        log.event("info", "session_closed", "Меню закрыто", json!({}))?;
    }
    Ok(0)
}

fn status_for(log: &Journal) -> String {
    status(log)
}
