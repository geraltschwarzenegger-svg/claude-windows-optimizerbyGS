//! Read-only Windows diagnostics. Call from the snapshot worker, never the UI.
//! An enabled storage reserve does not imply that servicing is currently busy.
use serde::Serialize;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Health {
    pub reserved_storage: Option<bool>,
    pub reserve_error: Option<String>,
    pub media_services: Vec<Service>,
    pub media_sessions: Option<usize>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Service {
    pub name: String,
    pub start: Option<u32>,
    pub running: Option<bool>,
}

#[cfg(not(windows))]
pub fn scan() -> Health {
    Health::default()
}

#[cfg(windows)]
pub fn scan() -> Health {
    win::scan()
}

#[cfg(any(windows, test))]
fn parse_reserve(output: &str) -> Option<bool> {
    let mut result = None;
    for line in output.lines() {
        let value = match line
            .trim()
            .trim_end_matches('.')
            .to_ascii_lowercase()
            .as_str()
        {
            "reserved storage is enabled"
            | "reserved storage state : enabled"
            | "reserved storage state: enabled" => true,
            "reserved storage is disabled"
            | "reserved storage state : disabled"
            | "reserved storage state: disabled" => false,
            _ => continue,
        };
        if result.is_some_and(|prior| prior != value) {
            return None;
        }
        result = Some(value);
    }
    result
}

#[cfg(windows)]
mod win {
    use super::*;
    use crate::{
        host,
        registry::{Hive, RegStore, RegValue, WindowsRegistry},
    };
    use std::{
        sync::{mpsc, Mutex},
        thread,
        time::{Duration, Instant},
    };
    use windows::{
        core::{HSTRING, PCWSTR},
        Media::Control::GlobalSystemMediaTransportControlsSessionManager as Sessions,
        Win32::System::{
            Services::*,
            WinRT::{RoInitialize, RoUninitialize, RO_INIT_MULTITHREADED},
        },
    };

    type Reserve = Result<bool, String>;
    static CACHE: Mutex<Option<(Instant, Reserve)>> = Mutex::new(None);

    fn reserve() -> Reserve {
        if !host::is_admin() {
            return Err("DISM: administrator required".into());
        }
        let mut entry = CACHE.lock().map_err(|_| "DISM: unavailable")?;
        if let Some((time, state)) = entry.as_ref() {
            if time.elapsed() < Duration::from_secs(60) {
                return state.clone();
            }
        }
        // Fixed arguments and absolute system path. No /Set-ReservedStorageState.
        let result = read_reserve();
        *entry = Some((Instant::now(), result.clone()));
        result
    }

    fn read_reserve() -> Reserve {
        use std::{
            os::windows::process::CommandExt,
            process::{Command, Stdio},
        };
        let path = host::system_program("dism.exe").map_err(|_| "DISM: missing")?;
        let mut child = Command::new(path)
            .args(["/English", "/Online", "/Get-ReservedStorageState"])
            .creation_flags(0x0800_0000)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| "DISM: launch failed")?;
        let deadline = Instant::now() + Duration::from_secs(6);
        loop {
            match child.try_wait() {
                Ok(Some(status)) if status.success() => break,
                Ok(Some(status)) => return Err(format!("DISM: {status}")),
                Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(40)),
                _ => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err("DISM: timeout or unavailable".into());
                }
            }
        }
        let out = child
            .wait_with_output()
            .map_err(|_| "DISM: unreadable output")?;
        parse_reserve(&host::output_text(&out)).ok_or_else(|| "DISM: unknown response".into())
    }

    // Only obtain the collection size. No song title, source app, artwork or controls.
    fn media_count() -> Option<usize> {
        // SAFETY: this dedicated thread owns and balances its WinRT apartment.
        unsafe { RoInitialize(RO_INIT_MULTITHREADED) }.ok()?;
        let count = (|| {
            let request = Sessions::RequestAsync().ok()?;
            let deadline = Instant::now() + Duration::from_millis(1200);
            while request.Status().ok()?.0 == 0 {
                if Instant::now() >= deadline {
                    let _ = request.Cancel();
                    return None;
                }
                thread::sleep(Duration::from_millis(15));
            }
            Some(request.GetResults().ok()?.GetSessions().ok()?.Size().ok()? as usize)
        })();
        // SAFETY: all apartment-bound objects have dropped before uninitialization.
        unsafe { RoUninitialize() };
        count
    }

    struct Handle(SC_HANDLE);
    impl Drop for Handle {
        fn drop(&mut self) {
            // SAFETY: owner of a valid SCM handle from a successful open.
            let _ = unsafe { CloseServiceHandle(self.0) };
        }
    }

    fn running(manager: &Handle, name: &str) -> Option<bool> {
        // SAFETY: manager is live and name is a NUL-terminated Windows string.
        let handle = Handle(
            unsafe { OpenServiceW(manager.0, &HSTRING::from(name), SERVICE_QUERY_STATUS) }.ok()?,
        );
        let mut status = SERVICE_STATUS::default();
        // SAFETY: output is writable, service handle lives across the call.
        unsafe { QueryServiceStatus(handle.0, &mut status) }.ok()?;
        match status.dwCurrentState {
            SERVICE_RUNNING => Some(true),
            SERVICE_STOPPED => Some(false),
            _ => None,
        }
    }

    fn services() -> Vec<Service> {
        // SAFETY: null machine and database select the local active service database.
        let manager = unsafe { OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), SC_MANAGER_CONNECT) }
            .ok()
            .map(Handle);
        let registry = WindowsRegistry::new();
        ["Audiosrv", "AudioEndpointBuilder", "MMCSS", "BthAvctpSvc"]
            .into_iter()
            .map(|name| {
                let key = format!(r"SYSTEM\CurrentControlSet\Services\{name}");
                let start = match registry.read_value(Hive::Hklm, &key, "Start") {
                    Ok(Some(RegValue::Dword(value @ 0..=4))) => Some(value),
                    _ => None,
                };
                Service {
                    name: name.into(),
                    start,
                    running: manager.as_ref().and_then(|m| running(m, name)),
                }
            })
            .collect()
    }

    pub(super) fn scan() -> Health {
        let (tx, rx) = mpsc::sync_channel(1);
        let _ = thread::Builder::new()
            .name("studio-media".into())
            .spawn(move || {
                let _ = tx.send(media_count());
            });
        let until = Instant::now() + Duration::from_millis(1500);
        let reserve = reserve();
        let media_services = services();
        Health {
            reserved_storage: reserve.as_ref().ok().copied(),
            reserve_error: reserve.err(),
            media_services,
            media_sessions: rx
                .recv_timeout(until.saturating_duration_since(Instant::now()))
                .ok()
                .flatten(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dism_reserve_is_independent_of_servicing_activity() {
        assert_eq!(parse_reserve("Image Version: 10.0\r\nReserved storage is enabled.\r\nThe operation completed successfully."),Some(true));
        assert_eq!(
            parse_reserve(" Reserved Storage State : Disabled "),
            Some(false)
        );
        assert_eq!(parse_reserve("Reserved storage is disabled."), Some(false));
    }

    #[test]
    fn unknown_and_conflicting_reserve_output_do_not_imply_disabled() {
        for value in [
            "",
            "Reserved storage is currently in use.",
            "Error: reserved storage is disabled.",
            "Reserved storage is disabled.\nReserved storage is enabled.",
        ] {
            assert_eq!(parse_reserve(value), None);
        }
    }
}
