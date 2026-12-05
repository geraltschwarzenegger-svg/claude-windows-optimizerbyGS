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

pub fn activate(
    runner: &mut impl PowerCommand,
    source: &Path,
    profile: Profile,
    log: &mut Journal,
) -> Result<()> {
    let id = profile.id;
    let schemes = list(runner)?;
    let before = active(runner)?;
    let backup = backup_active_scheme(runner, before, log)?;
    for command in activation_plan(schemes.iter().any(|s| s.id == id), source, profile) {
        log.event(
            "info",
            "power_command_requested",
            "Выполняется powercfg",
            json!({"arguments": command}),
        )?;
        let text = runner.command(&command)?;
        log.output(&text)?;
    }
    let after = active(runner)?;
    if after != id {
        bail!("Запрос выполнен, но Windows сообщила другую активную схему: {after}");
    }
    check_hiberboot_and_log(log)?;
    log.event(
        "info",
        "power_active_verified",
        &format!("Windows подтвердила активную схему {}", profile.name),
        json!({"before": before, "after": after, "backup": backup.display().to_string()}),
    )?;
    Ok(())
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
        assert_eq!(runner.writes, 0);
        drop(log);
        std::fs::remove_dir_all(root).unwrap();
    }
}
