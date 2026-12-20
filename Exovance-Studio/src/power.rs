use crate::{
    bundle::Bundle,
    host,
    journal::Journal,
    model::Help,
    registry::{Hive, RegStore, RegValue, WindowsRegistry},
    ui::Ui,
    Entry,
};
use anyhow::{bail, Context, Result};
use serde_json::json;
use std::path::{Path, PathBuf};
use uuid::Uuid;

#[derive(Clone, Copy)]
pub struct Profile {
    pub id: Uuid,
    pub name: &'static str,
    pub description: &'static str,
    pub filename: &'static str,
}

pub const EXOVANCE: Profile = Profile {
    id: uuid::uuid!("8b24b027-1dee-4c65-8f35-5d5d91e51d87"),
    name: "Exovance v2",
    description: "Made by Exovance",
    filename: "EXOVANCE.pow",
};

pub const ARSENZA: Profile = Profile {
    id: uuid::uuid!("0d59a286-e653-4dbc-9ecc-b463350b57b1"),
    name: "Exovance v2.3 (Arsenza)",
    description: "Based on arsenza's low latency (/@arsenza/)",
    filename: "arsenza.pow",
};

// Studio-specific GUIDs keep existing installs from other tools intact.
#[cfg_attr(not(windows), allow(dead_code))]
pub const IMPORT_BALANCED: Profile = Profile {
    id: uuid::uuid!("e300c26d-e9ac-4ded-a214-d93d92233479"),
    name: "LLC Balanced",
    description: "LLC Balanced · imported power plan",
    filename: "LLC_Balanced.pow",
};
#[cfg_attr(not(windows), allow(dead_code))]
pub const IMPORT_ULTIMATE: Profile = Profile {
    id: uuid::uuid!("b7a99bac-89ff-4cd7-9e97-d518a3ccdd43"),
    name: "LLC Ultimate",
    description: "LLC Ultimate · imported power plan",
    filename: "LLC_Ultimate.pow",
};
const WINDOWS_BALANCED: &str = "381b4222-f694-41f0-9685-ff5bb260df2e";
const LLC_BALANCED_ID: Uuid = uuid::uuid!("115e11f1-1a07-4865-ad47-ab7972aa6750");
const LLC_BALANCED_NAME: &str = "Balanced (LLC)";
const LLC_BALANCED_AC_SETTINGS: [(&str, &str, &str); 5] = [
    ("SUB_PROCESSOR", "PERFINCPOL", "2"),
    ("SUB_PROCESSOR", "PERFDECPOL", "1"),
    ("SUB_PROCESSOR", "CPMINCORES", "50"),
    ("SUB_PROCESSOR", "CPMINCORES1", "100"),
    ("SUB_PCIEXPRESS", "ASPM", "0"),
];

#[derive(Debug, Clone)]
pub struct Scheme {
    pub id: Uuid,
    pub name: String,
    pub active: bool,
}

pub fn parse_schemes(text: &str) -> Vec<Scheme> {
    text.lines()
        .filter_map(|line| {
            let (offset, id) = line
                .char_indices()
                .filter(|(_, c)| c.is_ascii_hexdigit())
                .find_map(|(offset, _)| {
                    let token = line.get(offset..offset + 36)?;
                    Uuid::parse_str(token).ok().map(|id| (offset, id))
                })?;
            let tail = line.get(offset + 36..)?.trim();
            let name = tail
                .find('(')
                .zip(tail.rfind(')'))
                .filter(|(open, close)| open < close)
                .map(|(a, b)| tail[a + 1..b].trim())
                .unwrap_or(tail.trim_end_matches('*').trim());
            Some(Scheme {
                id,
                name: crate::model::clean(name),
                active: tail.ends_with('*'),
            })
        })
        .collect()
}

pub trait PowerCommand {
    fn command(&mut self, args: &[String]) -> Result<String>;

    fn active_scheme(&mut self) -> Result<Uuid> {
        parse_schemes(&self.command(&args(&["/getactivescheme"]))?)
            .first()
            .map(|scheme| scheme.id)
            .context("Windows не сообщила GUID активной схемы")
    }
}

pub struct WindowsPower;
impl PowerCommand for WindowsPower {
    fn command(&mut self, args: &[String]) -> Result<String> {
        host::run("powercfg.exe", args)
    }

    #[cfg(windows)]
    fn active_scheme(&mut self) -> Result<Uuid> {
        use windows_sys::Win32::{Foundation::LocalFree, System::Power::PowerGetActiveScheme};

        let mut guid = std::ptr::null_mut();
        let status = unsafe { PowerGetActiveScheme(std::ptr::null_mut(), &mut guid) };
        if status != 0 {
            return Err(std::io::Error::from_raw_os_error(status as i32))
                .context("PowerGetActiveScheme");
        }
        if guid.is_null() {
            bail!("PowerGetActiveScheme не вернул GUID");
        }
        // PowerGetActiveScheme transfers the allocation to its caller.
        let guid_value = unsafe { *guid };
        unsafe { LocalFree(guid.cast()) };
        Ok(Uuid::from_fields(
            guid_value.data1,
            guid_value.data2,
            guid_value.data3,
            &guid_value.data4,
        ))
    }
}

fn args(words: &[&str]) -> Vec<String> {
    words.iter().map(|s| s.to_string()).collect()
}

pub fn list(runner: &mut impl PowerCommand) -> Result<Vec<Scheme>> {
    let list = parse_schemes(&runner.command(&args(&["/list"]))?);
    if list.is_empty() {
        bail!("Не удалось прочитать список схем; записи не выполнялись.");
    }
    Ok(list)
}

pub fn active(runner: &mut impl PowerCommand) -> Result<Uuid> {
    runner.active_scheme()
}

fn activation_plan(existing: bool, source: &Path, profile: Profile) -> Vec<Vec<String>> {
    let id = profile.id.to_string();
    let mut commands = Vec::new();
    if !existing {
        commands.push(vec![
            "/import".into(),
            source.to_string_lossy().into_owned(),
            id.clone(),
        ]);
    }
    commands.push(vec![
        "/changename".into(),
        id.clone(),
        profile.name.into(),
        profile.description.into(),
    ]);
    commands.push(vec!["/setactive".into(), id]);
    commands
}

fn backup_active_scheme(
    runner: &mut impl PowerCommand,
    before: Uuid,
    log: &mut Journal,
) -> Result<PathBuf> {
    let backup = log
        .directory
        .join(format!("power-before-{}.pow", Uuid::new_v4()));
    let export = vec![
        "/export".into(),
        backup.to_string_lossy().into_owned(),
        before.to_string(),
    ];
    log.event(
        "info",
        "power_backup_requested",
        "Сохранение прежней активной схемы",
        json!({"guid": before, "path": backup.display().to_string()}),
    )?;
    runner.command(&export)?;
    if !backup.is_file() || backup.metadata()?.len() == 0 {
        bail!("Резервная копия схемы не создана; импорт и активация отменены.");
    }
    Ok(backup)
}

pub fn read_hiberboot_status(store: &impl RegStore) -> Option<u32> {
    let subkey = r"SYSTEM\CurrentControlSet\Control\Session Manager\Power";
    match store.read_value(Hive::Hklm, subkey, "HiberbootEnabled") {
        Ok(Some(RegValue::Dword(v))) => Some(v),
        _ => None,
    }
}

fn check_hiberboot_and_log(log: &mut Journal) -> Result<()> {
    let hiberboot = read_hiberboot_status(&WindowsRegistry::new());
    if hiberboot == Some(1) {
        log.event(
            "warning",
            "power_hiberboot_enabled",
            "Обнаружен Fast Startup (HiberbootEnabled=1); для чистого применения схемы рекомендуется отключить быстрый запуск",
            json!({"hiberboot_enabled": 1}),
        )?;
    } else {
        log.event(
            "info",
            "power_hiberboot_checked",
            "Проверка Hiberboot завершена",
            json!({"hiberboot_enabled": hiberboot}),
        )?;
    }
    Ok(())
}

fn run_logged_power_command(
    runner: &mut impl PowerCommand,
    command: &[String],
    log: &mut Journal,
) -> Result<()> {
    log.event(
        "info",
        "power_command_requested",
        "Выполняется powercfg",
        json!({"arguments": command}),
    )?;
    log.output(&runner.command(command)?)
}

fn verify_activation(
    runner: &mut impl PowerCommand,
    name: &str,
    id: Uuid,
    before: Uuid,
    backup: &Path,
    log: &mut Journal,
) -> Result<()> {
    let after = active(runner)?;
    if after != id {
        bail!("Запрос выполнен, но Windows сообщила другую активную схему: {after}");
    }
    check_hiberboot_and_log(log)?;
    log.event(
        "info",
        "power_active_verified",
        &format!("Windows подтвердила активную схему {name}"),
        json!({"before": before, "after": after, "backup": backup.display().to_string()}),
    )
}

pub fn activate_llc_balanced(runner: &mut impl PowerCommand, log: &mut Journal) -> Result<()> {
    let schemes = list(runner)?;
    let existing = schemes.iter().find(|scheme| scheme.id == LLC_BALANCED_ID);
    if existing.is_some_and(|scheme| scheme.name != LLC_BALANCED_NAME) {
        bail!("GUID схемы Balanced (LLC) уже занят другой схемой.");
    }
    let before = active(runner)?;
    let backup = backup_active_scheme(runner, before, log)?;
    let id = LLC_BALANCED_ID.to_string();
    if existing.is_none() {
        run_logged_power_command(
            runner,
            &args(&["/duplicatescheme", WINDOWS_BALANCED, &id]),
            log,
        )?;
        let configured = (|| {
            for (subgroup, setting, value) in LLC_BALANCED_AC_SETTINGS {
                run_logged_power_command(
                    runner,
                    &args(&["/setacvalueindex", &id, subgroup, setting, value]),
                    log,
                )?;
            }
            // Name the copy once configuration is complete so a retry never activates a partial plan.
            run_logged_power_command(
                runner,
                &args(&[
                    "/changename",
                    &id,
                    LLC_BALANCED_NAME,
                    "Desktop AC profile from LLC Playbook 1.0",
                ]),
                log,
            )
        })();
        if let Err(error) = configured {
            if let Err(cleanup) = runner.command(&args(&["/delete", &id])) {
                return Err(error).context(format!(
                    "Не удалось удалить незавершённую схему {id}: {cleanup:#}"
                ));
            }
            return Err(error);
        }
    }
    run_logged_power_command(runner, &args(&["/setactive", &id]), log)?;
    verify_activation(
        runner,
        LLC_BALANCED_NAME,
        LLC_BALANCED_ID,
        before,
        &backup,
        log,
    )
}

/// A failed activation must never overwrite a plan chosen concurrently, or
/// remove a scheme that predated this invocation. Recovery deliberately
/// bypasses Journal: a full log volume can itself have caused the failure.
fn recover(runner: &mut impl PowerCommand, before: Uuid, id: Uuid, imported: bool) -> Result<()> {
    let now = active(runner)?;
    if now == id && now != before {
        runner.command(&args(&["/setactive", &before.to_string()]))?;
    } else if now != before {
        bail!("Извне выбрана схема {now}. Её не меняли.");
    }
    if active(runner)? != before {
        bail!("Windows не подтвердила возврат схемы {before}");
    }
    if imported && before != id && list(runner)?.iter().any(|s| s.id == id) {
        runner.command(&args(&["/delete", &id.to_string()]))?;
        if list(runner)?.iter().any(|s| s.id == id) {
            bail!("Схема {before} активна, но временный импорт {id} остался");
        }
    }
    Ok(())
}

fn checked_change(
    runner: &mut impl PowerCommand,
    before: Uuid,
    target: Uuid,
    name: &str,
    commands: Vec<Vec<String>>,
    log: &mut Journal,
) -> Result<()> {
    let backup = backup_active_scheme(runner, before, log)?;
    let mut imported = false;
    let mut attempted = false;
    let result = (|| -> Result<()> {
        for command in commands {
            if active(runner)? != before {
                bail!("Активная схема изменилась. Обновите план.");
            }
            if command[0] == "/import" {
                log.event(
                    "info",
                    "power_import",
                    "Импорт новой схемы питания",
                    json!({"guid":target}),
                )?;
                let output = runner.command(&command)?;
                imported = true;
                log.output(&output)?;
            } else {
                attempted |= command[0] == "/setactive";
                run_logged_power_command(runner, &command, log)?;
            }
        }
        verify_activation(runner, name, target, before, &backup, log)
    })();
    if let Err(e) = result {
        if !attempted && !imported {
            return Err(e);
        }
        match recover(runner, before, target, imported) {
            Ok(()) => bail!("{e:#}. Исходная схема {before} подтверждена."),
            Err(reason) => bail!(
                "{e:#}. Откат не подтверждён ({reason:#}). Копия схемы {before} сохранена в журнале."
            ),
        }
    }
    Ok(())
}

/// Restore by GUID, without rewriting the saved Windows or custom scheme.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn switch_back(
    runner: &mut impl PowerCommand,
    expected_current: Uuid,
    before: Uuid,
    log: &mut Journal,
) -> Result<()> {
    let schemes = list(runner)?;
    let target = schemes
        .iter()
        .find(|s| s.id == before)
        .context("Исходная схема недоступна. Автоматический импорт не выполнялся.")?;
    if active(runner)? != expected_current {
        bail!("Активная схема изменилась. Обновите план.");
    }
    if expected_current == before {
        return Ok(());
    }
    checked_change(
        runner,
        expected_current,
        before,
        &target.name,
        vec![args(&["/setactive", &before.to_string()])],
        log,
    )
}

pub fn activate(
    runner: &mut impl PowerCommand,
    source: &Path,
    profile: Profile,
    log: &mut Journal,
) -> Result<()> {
    let id = profile.id;
    let schemes = list(runner)?;
    let before = active(runner)?;
    let existing = schemes.iter().find(|s| s.id == id);
    let embedded: Option<&[u8]> = if id == IMPORT_BALANCED.id {
        Some(include_bytes!("../../POWER-PLAN/LLC_Balanced.pow"))
    } else if id == IMPORT_ULTIMATE.id {
        Some(include_bytes!("../../POWER-PLAN/LLC_Ultimate.pow"))
    } else {
        None
    };
    let mut commands = activation_plan(existing.is_some(), source, profile);
    if let Some(bytes) = embedded {
        if let Some(installed) = existing {
            if installed.name != profile.name {
                bail!("GUID {id} занят другой схемой. Существующую схему не меняли.");
            }
            if before == id {
                return Ok(());
            }
            // Reuse a previous installation including the user's edits.
            commands.retain(|c| c[0] == "/setactive");
        } else if before == id
            || std::fs::metadata(source)?.len() != bytes.len() as u64
            || std::fs::read(source)? != bytes
        {
            bail!(
                "Нельзя подтвердить источник {} или состояние схемы. Импорт отменён.",
                profile.filename
            );
        }
    }
    checked_change(runner, before, id, profile.name, commands, log)
}

pub fn source_file(root: &Path, filename: &str) -> Result<PathBuf> {
    let relative = format!("POWER-PLAN/{filename}");
    host::resolve_resource(root, &format!("Resources/{relative}"), Some(&relative))
}

pub fn run_power_menu(ui: &mut Ui, bundle: &mut Bundle, log: &mut Journal) -> Result<()> {
    loop {
        let status = format!("Ошибок: {} · замечаний: {}", log.errors, log.warnings);
        let mut entries = vec![
            Entry::action(
                0,
                &format!("Активировать {} (Рекомендовано)", EXOVANCE.name),
                "apply",
            ),
            Entry::action(
                1,
                "Power Scheme Manager (Аудит, сравнение схем и скрытые настройки)",
                "psm",
            ),
            Entry::action(
                2,
                &format!("Активировать {}", ARSENZA.name),
                "apply_arsenza",
            ),
            Entry::action(7, "Активировать Balanced (LLC)", "apply_llc"),
            Entry::action(3, "Список схем и активная схема", "list"),
            Entry::action(4, "Экспортировать активную схему в .pow", "export"),
            Entry::action(5, "Открыть Электропитание Windows", "control"),
            Entry::action(6, "Back", "back"),
        ];
        entries[0].help = Help {
            summary: format!("{} ({}) — стабильный десктопный профиль без лишнего нагрева.", EXOVANCE.name, EXOVANCE.description),
            effect: "Сохраняет текущую схему в журнал, импортирует EXOVANCE.pow (USB Selective Suspend=0, USB3 LPM=0, NVMe=0, Экран=0, Min CPU=100%, IDLEDISABLE=0) и активирует схему.".into(),
            r#where: format!("POWER-PLAN/{} · GUID {}", EXOVANCE.filename, EXOVANCE.id),
            recommendation: "Рекомендовано для игровых ПК. Нажми Enter для мгновенной активации (бэкап создаётся автоматически).".into(),
            ..Default::default()
        };
        entries[1].help = Help {
            summary: "Встроенный нативный Power Scheme Manager на powrprof.dll.".into(),
            effect: "Аудит активной схемы против эталона Exovance v2, сравнение двух схем (Diff), быстрые переключатели и просмотр/правка всех скрытых параметров Windows.".into(),
            r#where: "Win32 powrprof.dll + HKLM PowerSettings (бэкап JSON при раскрытии скрытых)".into(),
            recommendation: "Откройте после активации схемы или для проверки любой существующей схемы Windows.".into(),
            ..Default::default()
        };
        entries[2].help = Help {
            summary: ARSENZA.description.into(),
            effect: "Сохранить активную схему. Импортировать схему при первом запуске и активировать её.".into(),
            r#where: format!("POWER-PLAN/{} · GUID {}", ARSENZA.filename, ARSENZA.id),
            recommendation: "Нажми Enter для мгновенной активации (резервная копия сохранится автоматически).".into(),
            ..Default::default()
        };

        entries[3].help = Help {
            summary: "Десктопный профиль из LLC Playbook 1.0 на базе «Сбалансированной» Windows.".into(),
            effect: "Сохраняет активную схему. При первом запуске копирует «Сбалансированную» и меняет пять настроек питания от сети. Затем активирует Balanced (LLC).".into(),
            r#where: format!("Отдельная схема · GUID {LLC_BALANCED_ID}"),
            recommendation: "Нажми Enter для активации. Путь к резервной копии появится в журнале.".into(),
            ..Default::default()
        };

        let Some(choice) = ui.choose("Схемы питания · Rust", &entries, &status)?
        else {
            return Ok(());
        };
        if choice == 6 {
            return Ok(());
        }

        let result = (|| -> Result<()> {
            match choice {
                0 | 2 => {
                    let profile = if choice == 0 { EXOVANCE } else { ARSENZA };
                    let src = source_file(bundle.prepare(&log.directory)?, profile.filename)?;
                    activate(&mut WindowsPower, &src, profile, log)?;
                    ui.text(
                        "Схема применена",
                        &format!(
                            "Windows подтвердила активную схему {}.\nРезервная копия находится в папке журнала: {}",
                            profile.name,
                            log.directory.display()
                        ),
                        &status,
                    )?;
                }
                7 => {
                    activate_llc_balanced(&mut WindowsPower, log)?;
                    ui.text(
                        "Схема применена",
                        &format!("Windows подтвердила активную Balanced (LLC).\nРезервная копия находится в папке журнала: {}", log.directory.display()),
                        &status,
                    )?;
                }
                1 => {
                    crate::power_manager::run_power_manager_menu(ui, log)?;
                }
                3 => {
                    let rows = list(&mut WindowsPower)?;
                    let current = active(&mut WindowsPower)?;
                    log.event(
                        "info",
                        "power_schemes_read",
                        "Прочитан список схем",
                        json!({
                            "active": current.to_string(),
                            "marked_active": rows
                                .iter()
                                .filter(|row| row.active)
                                .map(|row| row.id.to_string())
                                .collect::<Vec<_>>()
                        }),
                    )?;
                    let mut text = rows
                        .iter()
                        .map(|row| {
                            format!(
                                "{} {}\n   {}",
                                if row.id == current { "●" } else { "○" },
                                row.name,
                                row.id
                            )
                        })
                        .collect::<Vec<_>>()
                        .join("\n\n");
                    if let Some(hb) = read_hiberboot_status(&WindowsRegistry::new()) {
                        text.push_str(&format!("\n\nHiberbootEnabled (Fast Startup): {hb}"));
                    }
                    ui.text(
                        "Схемы питания",
                        &text,
                        "Только чтение · активная схема отмечена ●",
                    )?;
                }
                4 => {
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
                        let id = active(&mut WindowsPower)?;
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
                            json!({"guid": id.to_string(), "path": path.display().to_string()}),
                        )?;
                    }
                }
                5 => {
                    std::process::Command::new(host::system_program("control.exe")?)
                        .args(["/name", "Microsoft.PowerOptions"])
                        .spawn()?;
                }
                _ => return Ok(()),
            }
            Ok(())
        })();

        if let Err(error) = result {
            log.event("error", "power_failed", &format!("{error:#}"), json!({}))?;
            ui.text("Ошибка схемы питания", &format!("{error:#}"), &status)?;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn llc_files_use_separate_guids_and_preserve_installed_schemes() {
        assert_ne!(IMPORT_BALANCED.id, IMPORT_ULTIMATE.id);
        for profile in [IMPORT_BALANCED, IMPORT_ULTIMATE] {
            assert_ne!(profile.id, LLC_BALANCED_ID);
            let dir = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
            let src = source_file(dir, profile.filename).unwrap();
            let bytes = std::fs::read(&src).unwrap();
            assert!(bytes.starts_with(b"regf") && bytes.len() >= 8192);
            let plan = activation_plan(false, &src, profile);
            assert_eq!(plan[0][0], "/import");
            assert_eq!(plan[0][2], profile.id.to_string());
            assert_eq!(plan.last().unwrap()[0], "/setactive");
            assert!(activation_plan(true, &src, profile)
                .iter()
                .all(|c| c[0] != "/import" && c[0] != "/delete"));
        }
    }

    #[test]
    fn localized_schemes_and_nested_parentheses_are_preserved() {
        let rows = parse_schemes("Схема электропитания: 8b24b027-1dee-4c65-8f35-5d5d91e51d87 (Exovance (мой ПК)) *\nHeading without a GUID");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].name, "Exovance (мой ПК)");
        assert!(rows[0].active);
    }

    #[test]
    fn reversed_parentheses_in_powercfg_output_do_not_panic() {
        let rows = parse_schemes("GUID: 8b24b027-1dee-4c65-8f35-5d5d91e51d87 ) broken ( *");
        assert_eq!(rows[0].name, ") broken (");
        assert!(rows[0].active);
    }

    #[test]
    fn existing_scheme_updates_description_without_reimporting_settings() {
        let plan = activation_plan(true, Path::new("test.pow"), EXOVANCE);
        assert_eq!(plan.len(), 2);
        assert_eq!(plan[0][0], "/changename");
        assert_eq!(plan[0][3], EXOVANCE.description);
    }

    #[test]
    fn path_with_spaces_and_shell_metacharacters_is_a_single_argument() {
        let source = Path::new("C:/Мой каталог/a & b.pow");
        let plan = activation_plan(false, source, EXOVANCE);
        assert_eq!(
            plan[0],
            vec![
                "/import",
                source.to_str().unwrap(),
                &EXOVANCE.id.to_string()
            ]
        );
    }

    #[test]
    fn arsenza_import_uses_its_own_guid_and_keeps_attribution() {
        let path = Path::new("arsenza.pow");
        let plans = activation_plan(false, path, ARSENZA);
        let id = ARSENZA.id.to_string();
        assert_ne!(ARSENZA.id, EXOVANCE.id);
        assert_eq!(plans[0], ["/import", "arsenza.pow", &id]);
        assert_eq!(
            plans[1],
            [
                "/changename",
                &id,
                "Exovance v2.3 (Arsenza)",
                ARSENZA.description
            ]
        );
        assert_eq!(plans[2], ["/setactive", &id]);
        assert!(ARSENZA.description.contains("/@arsenza/"));
    }

    #[test]
    fn llc_balanced_backs_up_configures_and_reuses_the_scheme() {
        struct MockPower {
            active: Uuid,
            ready: bool,
            commands: Vec<Vec<String>>,
        }

        impl PowerCommand for MockPower {
            fn command(&mut self, command: &[String]) -> Result<String> {
                self.commands.push(command.to_vec());
                match command[0].as_str() {
                    "/list" => {
                        let mut output = format!("GUID: {WINDOWS_BALANCED} (Balanced)");
                        if self.ready {
                            output.push_str(&format!(
                                "\nGUID: {LLC_BALANCED_ID} ({LLC_BALANCED_NAME})"
                            ));
                        }
                        return Ok(output);
                    }
                    "/export" => std::fs::write(&command[1], b"mock backup")?,
                    "/changename" => self.ready = true,
                    "/setactive" => self.active = Uuid::parse_str(&command[1])?,
                    _ => {}
                }
                Ok(String::new())
            }

            fn active_scheme(&mut self) -> Result<Uuid> {
                Ok(self.active)
            }
        }

        let root = std::env::temp_dir().join(format!("exovance-test-{}", Uuid::new_v4()));
        let mut log = Journal::create(&root).unwrap();
        let mut runner = MockPower {
            active: EXOVANCE.id,
            ready: false,
            commands: Vec::new(),
        };
        activate_llc_balanced(&mut runner, &mut log).unwrap();
        let commands = &runner.commands;
        assert_eq!(commands[1][0], "/export");
        assert_eq!(commands[1][2], EXOVANCE.id.to_string());
        assert_eq!(
            commands[2],
            [
                "/duplicatescheme",
                WINDOWS_BALANCED,
                &LLC_BALANCED_ID.to_string()
            ]
        );
        for (command, (subgroup, name, value)) in
            commands[3..8].iter().zip(LLC_BALANCED_AC_SETTINGS)
        {
            assert_eq!(
                command,
                &args(&[
                    "/setacvalueindex",
                    &LLC_BALANCED_ID.to_string(),
                    subgroup,
                    name,
                    value
                ])
            );
        }
        assert_eq!(commands[8][0], "/changename");
        assert_eq!(runner.active, LLC_BALANCED_ID);

        runner.commands.clear();
        activate_llc_balanced(&mut runner, &mut log).unwrap();
        assert_eq!(
            runner
                .commands
                .iter()
                .map(|command| command[0].as_str())
                .collect::<Vec<_>>(),
            ["/list", "/export", "/setactive"]
        );
        drop(log);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn failed_backup_never_reaches_import_or_activation() {
        struct FailBackup {
            writes: usize,
        }
        impl PowerCommand for FailBackup {
            fn command(&mut self, args: &[String]) -> Result<String> {
                match args[0].as_str() {
                    "/list" | "/getactivescheme" => {
                        Ok(format!("GUID: {} (Exovance) *", EXOVANCE.id))
                    }
                    "/export" => bail!("Simulated disk failure"),
                    _ => {
                        self.writes += 1;
                        Ok(String::new())
                    }
                }
            }
        }
        let root = std::env::temp_dir().join(format!("exovance-test-{}", Uuid::new_v4()));
        let mut log = Journal::create(&root).unwrap();
        let mut runner = FailBackup { writes: 0 };
        for profile in [EXOVANCE, ARSENZA] {
            assert!(activate(&mut runner, Path::new("fake.pow"), profile, &mut log).is_err());
        }
        assert!(activate_llc_balanced(&mut runner, &mut log).is_err());
        assert_eq!(runner.writes, 0);
        drop(log);
        std::fs::remove_dir_all(root).unwrap();
    }

    struct StagedPower {
        profile: Profile,
        current: Uuid,
        installed: Option<String>,
        fail_after_switch: bool,
        writes: Vec<String>,
    }
    impl PowerCommand for StagedPower {
        fn active_scheme(&mut self) -> Result<Uuid> {
            Ok(self.current)
        }
        fn command(&mut self, c: &[String]) -> Result<String> {
            if c[0] == "/list" {
                let mut out = format!("GUID: {} (Previous)", EXOVANCE.id);
                if let Some(name) = &self.installed {
                    out.push_str(&format!("\nGUID: {} ({name})", self.profile.id));
                }
                return Ok(out);
            }
            self.writes.push(c[0].clone());
            match c[0].as_str() {
                "/export" => std::fs::write(&c[1], b"fixture")?,
                "/import" => self.installed = Some("imported".into()),
                "/changename" => self.installed = Some(c[2].clone()),
                "/delete" => self.installed = None,
                "/setactive" => {
                    self.current = c[1].parse()?;
                    if self.fail_after_switch && self.current == self.profile.id {
                        bail!("simulated post-switch failure");
                    }
                }
                _ => bail!("unexpected operation"),
            }
            Ok(String::new())
        }
    }

    #[test]
    fn v5_balanced_ultimate_recover_and_preserve_existing_plans() {
        let root = std::env::temp_dir().join(Uuid::new_v4().to_string());
        let mut log = Journal::create(&root).unwrap();
        for profile in [IMPORT_BALANCED, IMPORT_ULTIMATE] {
            let src = source_file(
                Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap(),
                profile.filename,
            )
            .unwrap();
            let mut runner = StagedPower {
                profile,
                current: EXOVANCE.id,
                installed: None,
                fail_after_switch: true,
                writes: vec![],
            };
            assert!(activate(&mut runner, &src, profile, &mut log).is_err());
            assert_eq!(runner.current, EXOVANCE.id);
            assert!(runner.installed.is_none());
            assert_eq!(
                runner.writes,
                [
                    "/export",
                    "/import",
                    "/changename",
                    "/setactive",
                    "/setactive",
                    "/delete"
                ]
            );
            runner.writes.clear();
            runner.installed = Some("Foreign".into());
            assert!(activate(&mut runner, &src, profile, &mut log).is_err());
            assert!(runner.writes.is_empty());
            runner.installed = Some(profile.name.into());
            assert!(activate(&mut runner, &src, profile, &mut log).is_err());
            assert_eq!(runner.writes, ["/export", "/setactive", "/setactive"]);
            runner.fail_after_switch = false;
            activate(&mut runner, &src, profile, &mut log).unwrap();
            assert_eq!(runner.current, profile.id);
            assert!(switch_back(&mut runner, ARSENZA.id, EXOVANCE.id, &mut log).is_err());
            switch_back(&mut runner, profile.id, EXOVANCE.id, &mut log).unwrap();
            assert_eq!(runner.current, EXOVANCE.id);
            assert_eq!(runner.installed.as_deref(), Some(profile.name));
        }
        drop(log);
        std::fs::remove_dir_all(root).unwrap();
    }
}
