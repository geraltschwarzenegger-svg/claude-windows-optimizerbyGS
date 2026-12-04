mod backend;
mod bundle;
mod diagnostics;
mod host;
mod journal;
mod model;
mod power;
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
    about = "Exovance: консольное меню Windows и управление схемами питания"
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
        json!({"route":route,"engine":"Windows PowerShell 5.1"}),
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
                                json!({"route":route}),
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
                                json!({"title":request.title,"index":selection}),
                            )?;
                        }
                        "input" => {
                            let input=ui.input(&request.title,&format!("{}\n\nВвод передаётся действующему разделу Windows. Esc возвращает пустой ответ и отменяет подтверждение.",log.tail.iter().rev().take(14).cloned().collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join("\n")))?;
                            reply.cancelled = input.is_none();
                            reply.text = input.unwrap_or_default();
                            // Prompt answers are not copied to logs (paths or other private data may be entered).
                            log.event(
                                "info",
                                "prompt_answered",
                                "Запрос ввода обработан",
                                json!({"cancelled":reply.cancelled}),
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
                    json!({"route":route,"exit_code":exit.code()}),
                )?;
                return Ok(());
            }
        }
        ui.busy("Выполнение раздела Windows", &log.tail, &status(log))?;
    }
}
fn native_power(ui: &mut ui::Ui, bundle: &mut Bundle, log: &mut Journal) -> Result<()> {
    loop {
        let mut entries = vec![
            Entry::action(0, "Список схем и активная схема", "list"),
            Entry::action(
                1,
                &format!("Активировать {}", power::EXOVANCE.name),
                "apply",
            ),
            Entry::action(
                5,
                &format!("Активировать {}", power::ARSENZA.name),
                "apply_arsenza",
            ),
            Entry::action(2, "Экспортировать активную схему", "export"),
            Entry::action(3, "Открыть Электропитание Windows", "control"),
            Entry::action(4, "Back", "back"),
        ];
        for (entry, profile) in entries[1..3]
            .iter_mut()
            .zip([power::EXOVANCE, power::ARSENZA])
        {
            entry.help = model::Help {
                summary: profile.description.into(),
                effect: "Сохранить активную схему. Импортировать выбранную схему при первом запуске и активировать её.".into(),
                r#where: format!("POWER-PLAN/{} · GUID {}", profile.filename, profile.id),
                recommendation: "Для подтверждения введи ПРИМЕНИТЬ.".into(),
                ..Default::default()
            };
        }
        let Some(choice) = ui.choose("Схемы питания · Rust", &entries, &status(log))?
        else {
            return Ok(());
        };
        let result = (|| -> Result<()> {
            match choice {
                0 => {
                    let rows = power::list(&mut power::WindowsPower)?;
                    let active = power::active(&mut power::WindowsPower)?;
                    log.event("info", "power_schemes_read", "Прочитан список схем", json!({"active":active.to_string(),"marked_active":rows.iter().filter(|row|row.active).map(|row|row.id.to_string()).collect::<Vec<_>>() }))?;
                    let text = rows
                        .iter()
                        .map(|row| {
                            format!(
                                "{} {}\n   {}",
                                if row.id == active { "●" } else { "○" },
                                row.name,
                                row.id
                            )
                        })
                        .collect::<Vec<_>>()
                        .join("\n\n");
                    ui.text(
                        "Схемы питания",
                        &text,
                        "Только чтение · активная схема отмечена ●",
                    )?;
                }
                1 | 5 => {
                    let profile = if choice == 1 {
                        power::EXOVANCE
                    } else {
                        power::ARSENZA
                    };
                    let prompt = format!(
                        "Будет активирована {}. Прежняя схема сохранится в папке журнала как power-before-<ID>.pow.\n\nВведи ПРИМЕНИТЬ для продолжения.",
                        profile.name
                    );
                    if ui.input("Подтвердить схему питания", &prompt)?.as_deref()
                        != Some("ПРИМЕНИТЬ")
                    {
                        log.event(
                            "info",
                            "power_cancelled",
                            "Активация схемы отменена",
                            json!({"guid": profile.id}),
                        )?;
                        return Ok(());
                    }
                    let source = power::source(bundle.prepare(&log.directory)?, profile)?;
                    power::activate(&mut power::WindowsPower, &source, profile, log)?;
                    ui.text(
                        "Схема применена",
                        &format!("Windows подтвердила активную схему {}.\nРезервная копия находится в папке журнала: {}", profile.name, log.directory.display()),
                        &status(log),
                    )?;
                }
                2 => {
                    if let Some(path) = ui.input(
                        "Экспорт схемы",
                        "Полный путь нового .pow файла. Существующий файл не перезаписывается.",
                    )? {
                        if path.trim().is_empty() {
                            return Ok(());
                        }
                        let path = PathBuf::from(path);
                        if path.exists() {
                            bail!("Файл уже существует; выбери другое имя.");
                        }
                        if !path.is_absolute()
                            || path
                                .extension()
                                .and_then(|s| s.to_str())
                                .is_none_or(|e| !e.eq_ignore_ascii_case("pow"))
                        {
                            bail!("Нужен абсолютный путь с расширением .pow");
                        }
                        let id = power::active(&mut power::WindowsPower)?;
                        host::run(
                            "powercfg.exe",
                            &[
                                "/export".into(),
                                path.to_string_lossy().into_owned(),
                                id.to_string(),
                            ],
                        )?;
                        if !path.is_file() || path.metadata()?.len() == 0 {
                            bail!("Файл экспорта не создан");
                        }
                        log.event(
                            "info",
                            "power_exported",
                            "Схема экспортирована",
                            json!({"guid":id.to_string(),"path":path.display().to_string()}),
                        )?;
                    }
                }
                3 => {
                    std::process::Command::new(host::system_program("control.exe")?)
                        .args(["/name", "Microsoft.PowerOptions"])
                        .spawn()?;
                }
                _ => return Ok(()),
            }
            Ok(())
        })();
        if choice == 4 {
            return Ok(());
        }
        if let Err(error) = result {
            log.event("error", "power_failed", &format!("{error:#}"), json!({}))?;
            ui.text("Ошибка схемы питания", &format!("{error:#}"), &status(log))?;
        }
    }
}
fn overview(bundle: &Bundle) -> String {
    let source = bundle.external().map_or_else(
        || "встроены в EXE".to_string(),
        |root| root.display().to_string(),
    );
    let mut text = format!(
        "Exovance Rust {}\nРесурсы: {source}\nWindows x64: {}\nАдминистратор: {}\n",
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
            "Схема Exovance",
            bundle.contains("POWER-PLAN/EXOVANCE.pow")
                || bundle.contains("Resources/POWER-PLAN/EXOVANCE.pow"),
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
            // A normal double-click opens a usable read-only preview instead of closing a console.
            args.demo = true;
        }
    }
    let mut ui = ui::Ui::new()?;
    let mut entries = model::catalog();
    entries.insert(
        entries.len() - 1,
        Entry::action(1000, "Открыть журнал текущего запуска", "__logs"),
    );
    let mut log = if args.demo {
        None
    } else {
        Some(Journal::create(&host::data_root()?)?)
    };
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
            } else {
                format!("{}\n\nДЕМОРЕЖИМ: выбор этого раздела не запускает PowerShell, утилиты и изменение настроек.\n\n{}",entry.text,entry.help.lines())
            };
            ui.text("Просмотр раздела", &text, &status)?;
            continue;
        }
        let log = log.as_mut().unwrap();
        let result = (|| match route {
            "__logs" => {
                log.event("info", "report_opened", "Открыт журнал", json!({}))?;
                std::process::Command::new(host::system_program("notepad.exe")?)
                    .arg(&log.report)
                    .spawn()
                    .map(|_| ())
                    .map_err(Into::into)
            }
            "powerPlan" => native_power(&mut ui, &mut bundle, log),
            _ => {
                let root = bundle.prepare(&log.directory)?;
                run_section(&mut ui, root, route, log)
            }
        })();
        if let Err(error) = result {
            log.event(
                "error",
                "section_failed",
                &format!("{error:#}"),
                json!({"route":route,"partial_changes_possible":true}),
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
