#[cfg(windows)]
use anyhow::Context;
use anyhow::{bail, Result};
use std::{
    path::{Path, PathBuf},
    process::{Command, Output},
};

#[cfg(windows)]
pub fn system_program(name: &str) -> Result<PathBuf> {
    use std::{ffi::OsString, os::windows::ffi::OsStringExt};
    use windows_sys::Win32::System::SystemInformation::GetSystemDirectoryW;

    let mut buffer = vec![0u16; 260];
    loop {
        // The API returns the required capacity including the terminator if the buffer is too small.
        let length =
            unsafe { GetSystemDirectoryW(buffer.as_mut_ptr(), buffer.len() as u32) } as usize;
        if length == 0 {
            return Err(std::io::Error::last_os_error()).context("GetSystemDirectoryW");
        }
        if length < buffer.len() {
            return Ok(PathBuf::from(OsString::from_wide(&buffer[..length])).join(name));
        }
        buffer.resize(length + 1, 0);
    }
}
#[cfg(not(windows))]
pub fn system_program(_name: &str) -> Result<PathBuf> {
    require_windows()?;
    unreachable!()
}

pub const fn windows_x64() -> bool {
    cfg!(all(windows, target_arch = "x86_64"))
}

#[cfg(windows)]
pub fn data_root() -> Result<PathBuf> {
    use std::{ffi::OsString, os::windows::ffi::OsStringExt, ptr};
    use windows_sys::Win32::{
        System::Com::CoTaskMemFree,
        UI::Shell::{FOLDERID_LocalAppData, SHGetKnownFolderPath},
    };

    let mut raw = ptr::null_mut();
    let result =
        unsafe { SHGetKnownFolderPath(&FOLDERID_LocalAppData, 0, ptr::null_mut(), &mut raw) };
    // This Windows API returns a NUL-terminated UTF-16 allocation.
    let path = if result >= 0 && !raw.is_null() {
        let mut length = 0;
        unsafe {
            while *raw.add(length) != 0 {
                length += 1;
            }
            Some(OsString::from_wide(std::slice::from_raw_parts(raw, length)))
        }
    } else {
        None
    };
    unsafe { CoTaskMemFree(raw.cast()) };
    Ok(
        PathBuf::from(path.with_context(|| format!("SHGetKnownFolderPath: {result:#x}"))?)
            .join("Exovance"),
    )
}
#[cfg(not(windows))]
pub fn data_root() -> Result<PathBuf> {
    require_windows()?;
    unreachable!()
}
pub fn powershell() -> Result<PathBuf> {
    system_program("WindowsPowerShell/v1.0/powershell.exe")
}
pub fn require_windows() -> Result<()> {
    if !windows_x64() {
        bail!("Изменение настроек доступно только в Windows x64. Используй --demo для просмотра.");
    }
    Ok(())
}
#[cfg(windows)]
pub fn is_admin() -> bool {
    use windows_sys::Win32::Security::{
        AllocateAndInitializeSid, CheckTokenMembership, FreeSid, SID_IDENTIFIER_AUTHORITY,
    };
    let authority = SID_IDENTIFIER_AUTHORITY {
        Value: [0, 0, 0, 0, 0, 5],
    };
    let mut sid = std::ptr::null_mut();
    let mut member = 0;
    // SID S-1-5-32-544 is BUILTIN\Administrators; a filtered UAC token does not satisfy it.
    unsafe {
        if AllocateAndInitializeSid(&authority, 2, 32, 544, 0, 0, 0, 0, 0, 0, &mut sid) == 0 {
            return false;
        }
        let ok = CheckTokenMembership(std::ptr::null_mut(), sid, &mut member);
        FreeSid(sid);
        ok != 0 && member != 0
    }
}
#[cfg(not(windows))]
pub fn is_admin() -> bool {
    false
}

#[cfg(windows)]
fn quote_win_arg(arg: &std::ffi::OsStr) -> String {
    let s = arg.to_string_lossy();
    if s.is_empty() || s.chars().any(|c| c == ' ' || c == '\t' || c == '"') {
        let mut out = String::from('"');
        let mut backslashes = 0usize;
        for c in s.chars() {
            if c == '\\' {
                backslashes += 1;
            } else if c == '"' {
                for _ in 0..(backslashes * 2 + 1) {
                    out.push('\\');
                }
                out.push('"');
                backslashes = 0;
            } else {
                for _ in 0..backslashes {
                    out.push('\\');
                }
                backslashes = 0;
                out.push(c);
            }
        }
        for _ in 0..(backslashes * 2) {
            out.push('\\');
        }
        out.push('"');
        out
    } else {
        s.into_owned()
    }
}

#[cfg(windows)]
pub fn relaunch_as_admin() -> Result<bool> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};

    let exe = std::env::current_exe().context("current_exe")?;
    let mut params = std::env::args_os()
        .skip(1)
        .map(|a| quote_win_arg(&a))
        .collect::<Vec<_>>();
    params.push("--elevated-attempt".to_string());
    let params_str = params.join(" ");

    let to_wide =
        |s: &std::ffi::OsStr| -> Vec<u16> { s.encode_wide().chain(std::iter::once(0)).collect() };
    let op = to_wide(std::ffi::OsStr::new("runas"));
    let file = to_wide(exe.as_os_str());
    let args = to_wide(std::ffi::OsStr::new(&params_str));

    let ret = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            op.as_ptr(),
            file.as_ptr(),
            args.as_ptr(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    Ok(ret as isize > 32)
}

#[cfg(not(windows))]
pub fn relaunch_as_admin() -> Result<bool> {
    Ok(false)
}

#[cfg(all(test, windows))]
mod tests {
    use super::quote_win_arg;
    use std::ffi::OsStr;

    #[test]
    fn quotes_paths_with_spaces_and_quotes() {
        assert_eq!(quote_win_arg(OsStr::new("plain")), "plain");
        assert_eq!(
            quote_win_arg(OsStr::new(r"C:\My Folder\Exovance.exe")),
            r#""C:\My Folder\Exovance.exe""#
        );
        assert_eq!(quote_win_arg(OsStr::new(r#"a "b" c\"#)), r#""a \"b\" c\\""#);
    }
}
#[cfg(windows)]
fn decode(bytes: &[u8]) -> String {
    use windows_sys::Win32::Globalization::{MultiByteToWideChar, CP_OEMCP};
    if let Ok(text) = std::str::from_utf8(bytes) {
        return text.to_string();
    }
    unsafe {
        let length = MultiByteToWideChar(
            CP_OEMCP,
            0,
            bytes.as_ptr(),
            bytes.len() as i32,
            std::ptr::null_mut(),
            0,
        );
        if length <= 0 {
            return String::from_utf8_lossy(bytes).into_owned();
        }
        let mut out = vec![0u16; length as usize];
        MultiByteToWideChar(
            CP_OEMCP,
            0,
            bytes.as_ptr(),
            bytes.len() as i32,
            out.as_mut_ptr(),
            length,
        );
        String::from_utf16_lossy(&out)
    }
}
#[cfg(not(windows))]
fn decode(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}
pub fn output_text(output: &Output) -> String {
    format!("{}{}", decode(&output.stdout), decode(&output.stderr))
}
pub fn run(program: &str, args: &[String]) -> Result<String> {
    require_windows()?;
    let mut cmd = Command::new(system_program(program)?);
    cmd.args(args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // CREATE_NO_WINDOW avoids flashing black console windows when invoked from GUI.
        cmd.creation_flags(0x0800_0000);
    }
    let output = cmd.output()?;
    let text = output_text(&output);
    if !output.status.success() {
        bail!("{program}: код {:?}: {text}", output.status.code());
    }
    Ok(text)
}

#[cfg(windows)]
pub fn open_folder(path: &Path) -> Result<()> {
    Command::new("explorer.exe")
        .arg(path)
        .spawn()
        .context("Не удалось открыть проводник")?;
    Ok(())
}

#[cfg(not(windows))]
#[allow(dead_code)]
pub fn open_folder(_path: &Path) -> Result<()> {
    require_windows()
}
pub fn resolve_resource(root: &Path, relative: &str, bundled: Option<&str>) -> Result<PathBuf> {
    let preferred = root.join(relative);
    if preferred.is_file() {
        return Ok(preferred);
    }
    if let Some(fallback) = bundled {
        let path = root.join(fallback);
        if path.is_file() {
            return Ok(path);
        }
    }
    bail!(
        "Нет файла {}. Укажи каталог комплекта через --root.",
        preferred.display()
    )
}
