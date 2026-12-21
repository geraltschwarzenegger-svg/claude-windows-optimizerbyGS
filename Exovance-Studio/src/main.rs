#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]

mod audio;
#[cfg(test)]
mod backend;
mod bundle;
mod cleaner;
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
mod prefs;
#[cfg_attr(not(windows), allow(dead_code))]
mod profile;
mod registry;
#[cfg_attr(not(windows), allow(dead_code))]
mod startup;
mod tweaks;
mod ui;
#[cfg(all(windows, test))]
mod win_sandbox;
#[cfg_attr(not(windows), allow(dead_code))]
mod wizard;
use crate::{bundle::Bundle, journal::Journal, model::Entry};
use anyhow::{bail, Context, Result};
use clap::Parser;
use serde_json::json;
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "Exovance",
    version,
    about = "Exovance: нативная оптимизация Windows, схемы питания и системное меню"
)]
struct Args {
    #[arg(long, help = "Просмотр интерфейса без применения настроек")]
    demo: bool,
    #[arg(long, requires="demo", hide=true, conflicts_with_all=["section","tui"])]
    demo_review: Option<PathBuf>,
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
    #[arg(long, hide = true, default_value_t = 0)]
    screen: usize,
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

fn overview(bundle: &Bundle) -> String {
    let source = bundle.external().map_or_else(
        || "встроены в EXE".to_string(),
        |root| root.display().to_string(),
    );
    let mut text = format!(
        "Exovance Studio {} · Rust\nРесурсы: {source}\nWindows x64: {}\nАдминистратор: {}\nСценарии CMD и встроенные программы отключены.\n",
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
        return Ok(u8::from(
            ![
                "POWER-PLAN/LLC_Balanced.pow",
                "POWER-PLAN/LLC_Ultimate.pow",
                "Resources/NVIDIA-PROFILE-INSPECTOR/LLC-OPTIMIZED-V5.nip",
            ]
            .iter()
            .all(|p| bundle.contains(p)),
        ));
    }
    if !args.demo {
        host::require_windows()?;
    }
    #[cfg(windows)]
    if !args.tui && args.section.is_none() {
        gui::run(args.root, args.demo, args.demo_review, args.screen)?;
        return Ok(0);
    }
    if args.section.is_some() {
        bail!("Запуск скриптов CMD отключён в нативной сборке.");
    }
    // Preserve the historic catalog and keyboard navigation as a read-only reference.
    args.demo = true;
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
    let mut previous = None;
    loop {
        let status = log
            .as_ref()
            .map(status)
            .unwrap_or("Архивный каталог · только чтение".into());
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
            let text = format!("{}\n\nАрхивный каталог в режиме чтения. Для доступных операций откройте графический интерфейс.\n\n{}",entry.text,entry.help.lines());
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
            other => {
                if tweaks::handle_route(&mut ui, data_dir, other, log)? {
                    Ok(())
                } else {
                    bail!("Архивный маршрут недоступен")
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
