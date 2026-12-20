use anyhow::{bail, Context, Result};
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
};

macro_rules! resources {
    ($($path:literal),+ $(,)?) => {
        &[$(($path, include_bytes!(concat!("../../", $path)))),+]
    };
}

const FILES: &[(&str, &[u8])] = resources![
    "POWER-PLAN/LLC_Balanced.pow",
    "POWER-PLAN/LLC_Ultimate.pow",
    "Resources/NVIDIA-PROFILE-INSPECTOR/LLC-OPTIMIZED-V5.nip",
    "POWER-PLAN/EXOVANCE.pow",
    "POWER-PLAN/arsenza.pow",
    "DEVICE-TWEAKER-V2/RUN-EXOVANCE-V2.bat",
    "DEVICE-TWEAKER-V2/Exovance-DeviceTweaker-v2.ps1",
    "DEVICE-TWEAKER-V2/Exovance.Core.ps1",
    "DEVICE-TWEAKER-V2/Exovance.ico",
    "DEVICE-TWEAKER-V2/pci.ids",
    "DEVICE-TWEAKER-V2/README.md",
    "DEVICE-TWEAKER-V2/CREDITS.md",
    "Resources/NVIDIA-PROFILE-INSPECTOR/NVPI-R.exe",
    "Resources/NVIDIA-PROFILE-INSPECTOR/NVPI-R.exe.config",
    "Resources/NVIDIA-PROFILE-INSPECTOR/NvidiaV2.nip",
    "Resources/NVIDIA-PROFILE-INSPECTOR/CustomSettingNames.xml",
    "Resources/NVIDIA-PROFILE-INSPECTOR/Reference.xml",
    "Resources/NVIDIA-PROFILE-INSPECTOR/LICENSE-NVPI-R.txt",
    "Resources/NVIDIA-PROFILE-INSPECTOR/README.md",
    "Resources/NVIDIA-PROFILE-INSPECTOR/UPSTREAM-ReadMe.txt",
];

#[derive(Default)]
pub struct Bundle {
    external: Option<PathBuf>,
    staged: Option<PathBuf>,
}

impl Bundle {
    pub fn new(explicit: Option<&Path>) -> Result<Self> {
        let external = explicit
            .map(dunce::canonicalize)
            .transpose()
            .context("Каталог --root не найден")?;
        if external.as_deref().is_some_and(|path| !path.is_dir()) {
            bail!("--root должен указывать на каталог");
        }
        Ok(Self {
            external,
            staged: None,
        })
    }

    pub fn external(&self) -> Option<&Path> {
        self.external.as_deref()
    }

    pub fn contains(&self, relative: &str) -> bool {
        match self.external() {
            Some(root) => root.join(relative).is_file(),
            None => FILES.iter().any(|(path, _)| *path == relative),
        }
    }

    pub fn prepare(&mut self, session: &Path) -> Result<&Path> {
        if let Some(path) = &self.external {
            return Ok(path);
        }
        if self.staged.is_none() {
            let path = session.join("bundle");
            unpack(&path).with_context(|| format!("Распаковка ресурсов: {}", path.display()))?;
            self.staged = Some(path);
        }
        Ok(self.staged.as_deref().unwrap())
    }
}

fn unpack(root: &Path) -> Result<()> {
    // The caller supplies its own new session, never a shared resource cache.
    fs::create_dir(root)?;
    let result: Result<()> = (|| {
        for (relative, bytes) in FILES {
            let path = root.join(relative);
            fs::create_dir_all(path.parent().expect("bundled file has a parent"))?;
            OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(path)?
                .write_all(bytes)?;
        }
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_dir_all(root);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_bundle_is_complete_and_never_replaces_files() {
        let session = std::env::temp_dir().join(format!("Exovance Test {}", uuid::Uuid::new_v4()));
        fs::create_dir(&session).unwrap();
        let mut bundle = Bundle::default();
        for (relative, _) in FILES {
            assert!(bundle.contains(relative));
        }
        let root = bundle.prepare(&session).unwrap().to_path_buf();
        for (relative, bytes) in FILES {
            assert_eq!(fs::read(root.join(relative)).unwrap(), *bytes);
        }
        assert_eq!(bundle.prepare(&session).unwrap(), root);
        assert!(unpack(&root).is_err());
        assert!(!root.join("DEVICE-TWEAKER").exists());
        fs::remove_dir_all(session).unwrap();
    }
}
