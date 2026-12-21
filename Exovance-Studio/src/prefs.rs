//! Persistent Studio UI preferences (theme and language).
//! Never writes in --demo or --demo-review modes.
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File},
    io::Write,
    path::Path,
};

const FILE_NAME: &str = "ui-prefs.json";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiPrefs {
    pub theme: usize,
    pub ru: bool,
}

impl Default for UiPrefs {
    fn default() -> Self {
        Self { theme: 0, ru: true }
    }
}

pub fn load(data_root: &Path) -> UiPrefs {
    let Ok(bytes) = fs::read(data_root.join(FILE_NAME)) else {
        return UiPrefs::default();
    };
    let Ok(mut prefs) = serde_json::from_slice::<UiPrefs>(&bytes) else {
        return UiPrefs::default();
    };
    if prefs.theme > 2 {
        prefs.theme = 0;
    }
    prefs
}

pub fn save(data_root: &Path, prefs: UiPrefs) -> anyhow::Result<()> {
    let clamped = UiPrefs {
        theme: prefs.theme.min(2),
        ru: prefs.ru,
    };
    fs::create_dir_all(data_root)?;
    let encoded = serde_json::to_vec_pretty(&clamped)?;
    let temp = data_root.join(format!("ui-prefs-{}.tmp", uuid::Uuid::new_v4()));
    let mut file = File::create_new(&temp)?;
    let res = (|| -> anyhow::Result<()> {
        file.write_all(&encoded)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temp, data_root.join(FILE_NAME))?;
        Ok(())
    })();
    if res.is_err() {
        let _ = fs::remove_file(&temp);
    }
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrips_ui_prefs_and_clamps_invalid_theme() {
        let dir = std::env::temp_dir().join(format!("exovance-prefs-{}", uuid::Uuid::new_v4()));
        assert_eq!(load(&dir), UiPrefs::default());
        assert!(!dir.exists());

        save(
            &dir,
            UiPrefs {
                theme: 2,
                ru: false,
            },
        )
        .unwrap();
        assert_eq!(
            load(&dir),
            UiPrefs {
                theme: 2,
                ru: false
            }
        );

        fs::write(dir.join(FILE_NAME), br#"{"theme":99,"ru":true}"#).unwrap();
        assert_eq!(load(&dir), UiPrefs { theme: 0, ru: true });

        fs::write(dir.join(FILE_NAME), b"corrupt").unwrap();
        assert_eq!(load(&dir), UiPrefs::default());

        fs::remove_dir_all(&dir).unwrap();
    }
}
