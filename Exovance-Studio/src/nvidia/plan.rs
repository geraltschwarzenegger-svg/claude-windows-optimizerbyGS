//! Only the embedded Base Profile is consumed. The application cannot be
//! redirected to a third party .nip via its working directory or a backup.
use super::{ids::PUBLIC, *};
use anyhow::{bail, ensure, Context, Result};
use serde::Deserialize;
use std::{
    fs,
    io::{Read, Write},
    path::Path,
};

const NIP: &str = include_str!("../../../Resources/NVIDIA-PROFILE-INSPECTOR/LLC-OPTIMIZED-V5.nip");
const PENDING: &str = "nvidia-v5-pending.json";
const POWER: u32 = 0x1057_eb71;
const CACHE: u32 = 0x00ac_8497;
const SYNC: &[u32] = &[
    0x1094_f157,
    0x1094_f1f7,
    0x1194_f158,
    0x10a8_79cf,
    0x10a8_79ac,
    0x10a8_79ce,
];

fn between<'a>(s: &'a str, a: &str, b: &str) -> Option<&'a str> {
    Some(s.split_once(a)?.1.split_once(b)?.0.trim())
}

pub(super) fn profile(
    driver: u32,
    desktop: bool,
    mut read: impl FnMut(u32) -> std::result::Result<(u32, bool), String>,
) -> NvidiaAudit {
    let mut audit = inspect(|id| read(id).map(|p| p.0));
    audit.driver = driver;
    audit.settings.clear();
    for row in NIP.split("<ProfileSetting>").skip(1) {
        let Some(row) = row.split_once("</ProfileSetting>").map(|v| v.0) else {
            continue;
        };
        if between(row, "<ValueType>", "</ValueType>") != Some("Dword") {
            continue;
        }
        let Some(id) =
            between(row, "<SettingID>", "</SettingID>").and_then(|s| s.parse::<u32>().ok())
        else {
            continue;
        };
        let Some(&(_, name)) = PUBLIC.iter().find(|r| r.0 == id) else {
            continue;
        };
        let Some(expected) =
            between(row, "<SettingValue>", "</SettingValue>").and_then(|s| s.parse::<u32>().ok())
        else {
            continue;
        };
        let result = read(id);
        let mut s = Setting {
            id,
            name,
            expected,
            current: result.as_ref().ok().map(|p| p.0),
            predefined: result.as_ref().is_ok_and(|p| p.1),
            restore_default: false,
            error: result.err(),
        };
        // Do not infer the user's laptop, custom-sync, or power preferences
        // from the absence of an unrelated application's registry values.
        if s.error.is_none() && s.current != Some(expected) {
            let protected = match id {
                0x2089_bf6c | 0x208e_55e3 | 0x20ff_7493 => {
                    Some("Значение вне опубликованного диапазона NVIDIA или диапазон неизвестен")
                }
                0x10f9_dc80 | 0x10f9_dc81 | 0x10f9_dc84 => {
                    Some("Выбор графического адаптера оставлен системе")
                }
                POWER if !desktop => Some("Батарея или неизвестный тип питания"),
                POWER | CACHE | 0x0019_8fff if !s.predefined => {
                    Some("Сохранён пользовательский выбор")
                }
                _ if SYNC.contains(&id) => Some("Сохранены настройки G-SYNC"),
                _ => None,
            };
            s.error = protected.map(str::to_string);
        }
        audit.settings.push(s);
    }
    audit.total = audit.settings.len();
    audit.unavailable = audit.settings.iter().filter(|s| s.error.is_some()).count();
    audit.matched = audit
        .settings
        .iter()
        .filter(|s| s.current == Some(s.expected))
        .count();
    audit
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Change {
    id: u32,
    before: u32,
    default: bool,
    after: u32,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Backup {
    driver: u32,
    rows: Vec<Change>,
}
fn diff(a: &NvidiaAudit) -> Vec<Change> {
    a.settings
        .iter()
        .filter(|s| s.error.is_none())
        .filter_map(|s| {
            let old = s.current?;
            (old != s.expected).then_some(Change {
                id: s.id,
                before: old,
                default: s.predefined,
                after: s.expected,
            })
        })
        .collect()
}
fn guard(a: &NvidiaAudit, b: &NvidiaAudit) -> Result<()> {
    ensure!(
        a.driver != 0
            && a.error.is_none()
            && b.error.is_none()
            && a.driver == b.driver
            && a.settings == b.settings,
        "Профиль NVIDIA или драйвер изменился. Обновите план."
    );
    Ok(())
}
impl Backup {
    fn load(dir: &Path) -> Result<Self> {
        let mut bytes = Vec::new();
        fs::File::open(dir.join(PENDING))
            .context("Нет доступной резервной копии V5")?
            .take(65537)
            .read_to_end(&mut bytes)?;
        ensure!(
            bytes.len() <= 65536,
            "Размер копии NVIDIA вне допустимого диапазона"
        );
        Ok(serde_json::from_slice(&bytes)?)
    }
    fn save(&self, dir: &Path) -> Result<()> {
        fs::create_dir_all(dir)?;
        let bytes = serde_json::to_vec_pretty(self)?;
        let mut file = fs::File::create_new(dir.join(PENDING))
            .context("Не удалось создать копию V5. Проверьте права и наличие предыдущего отката")?;
        file.write_all(&bytes)?;
        file.sync_all()?;
        Ok(())
    }
    fn inverse(&self, current: &NvidiaAudit) -> Result<NvidiaAudit> {
        ensure!(
            current.error.is_none() && self.driver != 0 && self.driver == current.driver,
            "Сменился драйвер NVIDIA или профиль недоступен"
        );
        ensure!(
            !self.rows.is_empty() && self.rows.len() <= PUBLIC.len(),
            "Пустая или повреждённая копия V5"
        );
        let mut undo = NvidiaAudit {
            driver: self.driver,
            ..Default::default()
        };
        let mut ids = std::collections::BTreeSet::new();
        for r in &self.rows {
            let mut s = current
                .settings
                .iter()
                .find(|s| s.id == r.id)
                .context("Неизвестный параметр в копии V5")?
                .clone();
            ensure!(
                ids.insert(r.id)
                    && r.before != r.after
                    && s.expected == r.after
                    && PUBLIC.iter().any(|(id, _)| *id == r.id),
                "Некорректная запись V5 0x{:08X}",
                r.id
            );
            if s.current == Some(r.before) && s.predefined == r.default {
                continue;
            }
            ensure!(
                s.current == Some(r.after) && !s.predefined && s.error.is_none(),
                "0x{:08X} изменён извне или недоступен. Откат отменён.",
                r.id
            );
            s.expected = r.before;
            s.restore_default = r.default;
            undo.settings.push(s);
        }
        undo.total = undo.settings.len();
        Ok(undo)
    }
}

pub fn restore_plan(dir: &Path) -> Result<NvidiaAudit> {
    Backup::load(dir)?.inverse(&live()?)
}

fn live() -> Result<NvidiaAudit> {
    let a = scan();
    if let Some(e) = &a.error {
        bail!("{e}")
    }
    Ok(a)
}
fn verify(expected: &NvidiaAudit, now: &NvidiaAudit) -> Result<()> {
    ensure!(
        now.error.is_none() && now.driver == expected.driver,
        "Драйвер NVIDIA недоступен или изменился"
    );
    let mut ok = Vec::new();
    let mut failed = Vec::new();
    for s in &expected.settings {
        if s.error.is_some() || s.current.is_none() || s.current == Some(s.expected) {
            continue;
        }
        let found = now.settings.iter().find(|n| n.id == s.id);
        let verified = found.is_some_and(|new| {
            new.current == Some(s.expected) && new.predefined == s.restore_default
        });
        (if verified { &mut ok } else { &mut failed }).push(format!("0x{:08X}", s.id));
    }
    ensure!(
        failed.is_empty(),
        "Подтверждены [{}]. Не подтверждены [{}]",
        ok.join(", "),
        failed.join(", ")
    );
    Ok(())
}

pub fn apply_v5(expected: &NvidiaAudit, dir: &Path) -> Result<String> {
    execute(expected, dir, false)
}
pub fn restore_v5(expected: &NvidiaAudit, dir: &Path) -> Result<String> {
    execute(expected, dir, true)
}

/// Removes an obsolete `nvidia-v5-pending.json` backup after a driver update
/// so the user is not permanently locked out of re-applying V5.
pub fn clear_stale_backup(dir: &Path) -> Result<()> {
    let path = dir.join(PENDING);
    if path.is_file() {
        fs::remove_file(&path).context("Не удалось удалить устаревшую копию V5")?;
    }
    Ok(())
}

fn execute(expected: &NvidiaAudit, dir: &Path, undo: bool) -> Result<String> {
    let _guard = super::DRS_LOCK
        .try_lock()
        .map_err(|_| anyhow::anyhow!("Профиль NVIDIA занят"))?;
    let current = live()?;
    let backup = if undo {
        Backup::load(dir)?
    } else {
        Backup {
            driver: current.driver,
            rows: diff(&current),
        }
    };
    if undo {
        guard(expected, &backup.inverse(&current)?)?;
    } else {
        guard(expected, &current)?;
        ensure!(!backup.rows.is_empty(), "Нет поддерживаемых изменений V5");
        backup.save(dir)?;
    }
    let count = diff(expected).len();
    let mut saving = false;
    let commit = if count > 0 {
        persist(&current, expected, &mut saving)
    } else {
        Ok(())
    };
    // If even one staged write failed, SaveSettings was never called.
    // In particular, never "roll back" a different process's concurrent edit.
    if !saving {
        if let Err(e) = commit {
            if !undo {
                fs::remove_file(dir.join(PENDING))
                    .context("Запись не выполнялась. Не удалось убрать копию V5")?;
            }
            bail!("{e}. Запись профиля не выполнялась.");
        }
    }
    let now = live().context("Не удалось перечитать профиль. Копия V5 сохранена")?;
    let result = verify(expected, &now);
    if let Err(e) = match (commit, result) {
        (Err(a), Err(b)) => Err(anyhow::anyhow!("{a}. {b}")),
        (Err(a), _) | (_, Err(a)) => Err(a),
        _ => Ok(()),
    } {
        if undo {
            bail!("{e}. Копия V5 сохранена. Проверьте план отката повторно.")
        }
        let rollback = (|| -> Result<usize> {
            let plan = backup.inverse(&now)?;
            let n = plan.settings.len();
            if n > 0 {
                persist(&now, &plan, &mut false)?;
                verify(&plan, &live()?)?;
            }
            fs::remove_file(dir.join(PENDING))?;
            Ok(n)
        })();
        match rollback {
            Ok(n) => bail!("{e}. Восстановлено {n} из {count}, прочие значения не менялись."),
            Err(reason) => bail!("{e}. Откат не подтверждён ({reason}). Копия V5 сохранена."),
        }
    }
    if undo {
        fs::remove_file(dir.join(PENDING))
            .context("Профиль восстановлен, не удалось закрыть копию V5")?;
        return Ok(format!(
            "NVIDIA • восстановлено и проверено {count}. Перезапустите игру."
        ));
    }
    Ok(format!("NVIDIA V5 • изменено и проверено {count}. Пропущено {} из {} публичных параметров. Перезапустите игру.",expected.unavailable,expected.total))
}

#[cfg(all(windows, target_arch = "x86_64"))]
fn persist(current: &NvidiaAudit, plan: &NvidiaAudit, saving: &mut bool) -> Result<()> {
    win::session(|actual, write| {
        guard(current, &actual).map_err(|e| e.to_string())?;
        write(plan, saving)
    })
    .map_err(anyhow::Error::msg)
}
#[cfg(not(all(windows, target_arch = "x86_64")))]
fn persist(_: &NvidiaAudit, _: &NvidiaAudit, _: &mut bool) -> Result<()> {
    bail!("NVAPI requires Windows x64")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn v5_whitelist_and_user_preferences() {
        assert_eq!(NIP.matches("<Profile>").count(), 1);
        assert!(NIP.contains("<ProfileName>Base Profile</ProfileName>"));
        assert_eq!(NIP.matches("<ValueType>Dword</ValueType>").count(), 111);
        let audit = profile(12345, false, |id| {
            if id == 0x0019_8fff {
                Err("missing".into())
            } else {
                Ok((7, false))
            }
        });
        assert_eq!(audit.total, 78);
        assert_eq!(
            audit
                .settings
                .iter()
                .map(|s| s.id)
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            PUBLIC.len()
        );
        let changes = diff(&audit);
        assert!(!changes.is_empty());
        assert!(!changes.iter().any(|r| matches!(
            r.id,
            0x0019_8fff | CACHE | POWER | 0xffff_ffff | 0x0005_f543
        ) || SYNC.contains(&r.id)));
    }
    #[test]
    fn v5_disk_backup_distinguishes_explicit_zero_and_default() {
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        assert!(restore_plan(&dir).is_err());
        let read = |id| match id {
            0x0019_8fff | POWER => Ok((0, true)),
            0x007b_a09e => Ok((0, false)),
            _ => Err("missing".to_owned()),
        };
        let before = profile(12345, true, read);
        let backup = Backup {
            driver: before.driver,
            rows: diff(&before),
        };
        assert_eq!(backup.rows.len(), 3);
        backup.save(&dir).unwrap();
        assert!(backup.save(&dir).is_err());
        let loaded = Backup::load(&dir).unwrap();
        let mut after = before.clone();
        for row in &mut after.settings {
            if row.current.is_some() {
                row.current = Some(row.expected);
                row.predefined = false;
            }
        }
        assert!(guard(&before, &after).is_err());
        verify(&before, &after).unwrap();
        let undo = loaded.inverse(&after).unwrap();
        assert_eq!(undo.total, 3);
        assert_eq!(
            undo.settings.iter().filter(|s| s.restore_default).count(),
            2
        );
        verify(&undo, &before).unwrap();
        after.settings[0].current = Some(9);
        assert!(loaded.inverse(&after).is_err());
        assert!(verify(&before, &after).is_err());
        after.driver = 98765;
        assert!(loaded.inverse(&after).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }
    #[cfg(not(windows))]
    #[test]
    fn v5_no_api_does_not_create_backup() {
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        assert!(apply_v5(&NvidiaAudit::default(), &dir).is_err());
        assert!(restore_v5(&NvidiaAudit::default(), &dir).is_err());
        assert!(!dir.exists());
    }
}
