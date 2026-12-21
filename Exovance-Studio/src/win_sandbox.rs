//! Native Windows integration test. Only use a fresh, volatile HKCU leaf and
//! a private, newly created temporary directory. Never read or edit user settings.
use crate::registry::{
    apply_with_backup, read_backup_snapshot, restore_backup_file, Hive::Hkcu, RegEntrySpec,
    RegStore, RegValue::Dword, WindowsRegistry,
};
use anyhow::{ensure, Context, Result};
use std::{fs, path::PathBuf, ptr};
use windows_sys::Win32::{
    Foundation::ERROR_SUCCESS,
    System::Registry::{
        RegCloseKey, RegCreateKeyExW, RegDeleteKeyExW, HKEY_CURRENT_USER, KEY_SET_VALUE,
        KEY_WOW64_64KEY, REG_CREATED_NEW_KEY, REG_OPTION_VOLATILE,
    },
};

struct TestKey(Vec<u16>);

impl TestKey {
    fn create(subkey: &str) -> Result<Self> {
        let path: Vec<u16> = subkey.encode_utf16().chain([0]).collect();
        let mut handle = ptr::null_mut();
        let mut disposition = 0;
        // SAFETY: path is UTF-16 with trailing NUL. Both outputs are valid for
        // the call. Only a handle returned on success is closed.
        let status = unsafe {
            RegCreateKeyExW(
                HKEY_CURRENT_USER,
                path.as_ptr(),
                0,
                ptr::null(),
                REG_OPTION_VOLATILE,
                KEY_SET_VALUE | KEY_WOW64_64KEY,
                ptr::null(),
                &mut handle,
                &mut disposition,
            )
        };
        ensure!(status == ERROR_SUCCESS, "RegCreateKeyExW: {status}");
        unsafe { RegCloseKey(handle) };
        ensure!(
            disposition == REG_CREATED_NEW_KEY,
            "test key already exists"
        );
        Ok(Self(path))
    }
}

impl Drop for TestKey {
    fn drop(&mut self) {
        // SAFETY: same NUL-terminated path and view. Do not recurse into subkeys.
        unsafe { RegDeleteKeyExW(HKEY_CURRENT_USER, self.0.as_ptr(), KEY_WOW64_64KEY, 0) };
    }
}

struct Backups(PathBuf);
impl Drop for Backups {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn isolated_hkcu_backup_readback_and_restore_absent_vs_zero() -> Result<()> {
    let name = format!("ExovanceStudioTest-{}", uuid::Uuid::new_v4());
    let path = std::env::temp_dir().join(&name);
    fs::create_dir(&path)?;
    let backups = Backups(path.clone());
    let subkey = format!(r"Software\{name}");
    let key = TestKey::create(&subkey)?;
    let mut store = WindowsRegistry::new();

    store.write_value(Hkcu, &subkey, "Zero", &Dword(0), false)?;
    assert_eq!(store.read_value(Hkcu, &subkey, "Zero")?, Some(Dword(0)));
    assert_eq!(store.read_value(Hkcu, &subkey, "Absent")?, None);
    let ops = [
        RegEntrySpec::dword(Hkcu, &subkey, "Zero", 17, false),
        RegEntrySpec::dword(Hkcu, &subkey, "Absent", 0, false),
    ];
    let apply = apply_with_backup(&mut store, "test", &ops, Some(&path))?;
    assert_eq!(
        (apply.created, apply.updated, apply.verified, apply.failed),
        (1, 1, 2, 0)
    );
    assert_eq!(store.read_value(Hkcu, &subkey, "Zero")?, Some(Dword(17)));
    assert_eq!(store.read_value(Hkcu, &subkey, "Absent")?, Some(Dword(0)));

    let file = apply.backup_path.context("missing registry backup")?;
    assert_eq!(file.parent(), Some(path.as_path()));
    let snapshot = read_backup_snapshot(&file)?;
    assert_eq!(snapshot.entries.len(), 2);
    for entry in &snapshot.entries {
        assert_eq!(entry.hive, Hkcu);
        assert_eq!(entry.subkey, subkey);
    }
    assert_eq!(snapshot.entries[0].previous, Some(Dword(0)));
    assert_eq!(snapshot.entries[1].previous, None);
    let undo = restore_backup_file(&mut store, &file)?;
    assert_eq!((undo.restored, undo.deleted, undo.failed), (1, 1, 0));
    assert_eq!(store.read_value(Hkcu, &subkey, "Zero")?, Some(Dword(0)));
    assert_eq!(store.read_value(Hkcu, &subkey, "Absent")?, None);
    let again = restore_backup_file(&mut store, &file)?;
    assert_eq!((again.skipped, again.failed), (2, 0));

    drop(key);
    drop(backups);
    assert!(!store.key_exists(Hkcu, &subkey)?);
    assert!(!path.try_exists()?);
    Ok(())
}
