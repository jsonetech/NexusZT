//! Native PTY execution boundary for `nx-platform` (zero extra dependencies).
//!
//! Keeps `nx-platform` as the single platform crate:
//! - Windows: real ConPTY child execution via `CreatePseudoConsole` +
//!   `InitializeProcThreadAttributeList` + `PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE`
//!   + `CreateProcessW` with bounded output capture and timeout termination.
//! - Linux: allocates a real PTY via `libc::posix_openpt`, `grantpt`, `unlockpt`
//!   (child execution attachment remains fail-closed until explicitly wired).
//! - Other platforms: typed fail-closed [`PtyError::Unsupported`].

use std::time::Duration;

use thiserror::Error;

/// Maximum bytes captured from a single PTY command by default.
pub const DEFAULT_MAX_OUTPUT_BYTES: usize = 64 * 1024;

/// Request passed to [`run_in_pty`].
#[derive(Debug, Clone)]
pub struct PtyRequest {
    pub command: String,
    pub cwd: Option<String>,
    pub timeout: Duration,
    pub max_output_bytes: usize,
}

impl PtyRequest {
    /// Build a request with bounded defaults (30 s timeout, 64 KiB output cap).
    pub fn new(command: impl Into<String>) -> Self {
        Self {
            command: command.into(),
            cwd: None,
            timeout: Duration::from_secs(30),
            max_output_bytes: DEFAULT_MAX_OUTPUT_BYTES,
        }
    }
}

/// Output returned by [`run_in_pty`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PtyOutput {
    pub exit_code: i32,
    pub stdout: Vec<u8>,
    pub truncated: bool,
}

/// Fail-closed errors returned by the native PTY backend.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum PtyError {
    #[error("empty command")]
    EmptyCommand,
    #[error("native PTY backend is unsupported on this target platform (fail closed)")]
    Unsupported,
    #[error("PTY allocation or execution failed: {0}")]
    OsFailure(String),
}

/// Probe whether this platform binary has a real native PTY allocator wired.
#[must_use]
pub fn pty_supported() -> bool {
    cfg!(any(target_os = "linux", target_os = "windows"))
}

/// Execute `req` inside a native PTY when supported; otherwise fail closed with
/// [`PtyError::Unsupported`] (never silently falls back to an unmediated shell).
pub fn run_in_pty(req: &PtyRequest) -> Result<PtyOutput, PtyError> {
    if req.command.trim().is_empty() {
        return Err(PtyError::EmptyCommand);
    }
    #[cfg(target_os = "linux")]
    {
        linux::run_in_pty_linux(req)
    }
    #[cfg(target_os = "windows")]
    {
        windows::run_in_pty_windows(req)
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    {
        Err(PtyError::Unsupported)
    }
}

#[cfg(target_os = "windows")]
mod windows {
    use std::ffi::c_void;
    use std::io::Read;
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::io::{FromRawHandle, RawHandle};
    use std::path::Path;

    use super::{PtyError, PtyOutput, PtyRequest};
    use windows_sys::Win32::Foundation::{
        CloseHandle, HANDLE, INVALID_HANDLE_VALUE, S_OK, WAIT_OBJECT_0, WAIT_TIMEOUT,
    };
    use windows_sys::Win32::System::Console::{
        ClosePseudoConsole, CreatePseudoConsole, COORD, HPCON,
    };
    use windows_sys::Win32::System::Pipes::CreatePipe;
    use windows_sys::Win32::System::Threading::{
        CreateProcessW, DeleteProcThreadAttributeList, GetExitCodeProcess,
        InitializeProcThreadAttributeList, TerminateProcess, UpdateProcThreadAttribute,
        WaitForSingleObject, EXTENDED_STARTUPINFO_PRESENT, LPPROC_THREAD_ATTRIBUTE_LIST,
        PROCESS_INFORMATION, PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE, STARTF_USESTDHANDLES,
        STARTUPINFOEXW,
    };

    fn to_wide_null(value: &str) -> Vec<u16> {
        std::ffi::OsStr::new(value)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }

    struct HandleGuard(HANDLE);
    impl Drop for HandleGuard {
        fn drop(&mut self) {
            if !self.0.is_null() && self.0 != INVALID_HANDLE_VALUE {
                unsafe {
                    CloseHandle(self.0);
                }
            }
        }
    }

    struct ConPtyGuard(HPCON);
    impl Drop for ConPtyGuard {
        fn drop(&mut self) {
            if self.0 != 0 {
                unsafe {
                    ClosePseudoConsole(self.0);
                }
            }
        }
    }

    pub(super) fn run_in_pty_windows(req: &PtyRequest) -> Result<PtyOutput, PtyError> {
        let mut input_read: HANDLE = INVALID_HANDLE_VALUE;
        let mut input_write: HANDLE = INVALID_HANDLE_VALUE;
        let mut output_read: HANDLE = INVALID_HANDLE_VALUE;
        let mut output_write: HANDLE = INVALID_HANDLE_VALUE;
        let mut hpc: HPCON = 0;

        let max_bytes = req.max_output_bytes;
        let timeout_ms = req
            .timeout
            .as_millis()
            .min(u128::from(u32::MAX - 1)) as u32;

        if let Some(ref cwd) = req.cwd {
            if !Path::new(cwd).is_dir() {
                return Err(PtyError::OsFailure(format!("cwd does not exist: {cwd}")));
            }
        }

        let mut cmd_line = to_wide_null(&format!("cmd.exe /C {}", req.command));
        let cwd_wide = req.cwd.as_deref().map(to_wide_null);

        unsafe {
            if CreatePipe(&mut input_read, &mut input_write, std::ptr::null(), 0) == 0 {
                return Err(PtyError::OsFailure("CreatePipe (input) failed".into()));
            }
            let ir_guard = HandleGuard(input_read);
            let iw_guard = HandleGuard(input_write);

            if CreatePipe(&mut output_read, &mut output_write, std::ptr::null(), 0) == 0 {
                return Err(PtyError::OsFailure("CreatePipe (output) failed".into()));
            }
            let or_guard = HandleGuard(output_read);
            let ow_guard = HandleGuard(output_write);

            let size = COORD { X: 120, Y: 30 };
            let hr = CreatePseudoConsole(size, input_read, output_write, 0, &mut hpc);
            if hr != S_OK {
                return Err(PtyError::OsFailure(format!(
                    "CreatePseudoConsole failed with HRESULT 0x{hr:08x}"
                )));
            }
            let pty_guard = ConPtyGuard(hpc);

            // Two-call pattern to query and initialize the proc-thread attribute list.
            let mut attr_size: usize = 0;
            InitializeProcThreadAttributeList(std::ptr::null_mut(), 1, 0, &mut attr_size);
            if attr_size == 0 {
                return Err(PtyError::OsFailure(
                    "InitializeProcThreadAttributeList returned zero size".into(),
                ));
            }
            let mut attr_buf = vec![0u8; attr_size];
            let attr_list = attr_buf.as_mut_ptr() as LPPROC_THREAD_ATTRIBUTE_LIST;
            if InitializeProcThreadAttributeList(attr_list, 1, 0, &mut attr_size) == 0 {
                return Err(PtyError::OsFailure(
                    "InitializeProcThreadAttributeList failed".into(),
                ));
            }

            let update_ok = UpdateProcThreadAttribute(
                attr_list,
                0,
                PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE as usize,
                hpc as *const c_void,
                std::mem::size_of::<HPCON>(),
                std::ptr::null_mut(),
                std::ptr::null(),
            );
            if update_ok == 0 {
                DeleteProcThreadAttributeList(attr_list);
                return Err(PtyError::OsFailure(
                    "UpdateProcThreadAttribute(PSEUDOCONSOLE) failed".into(),
                ));
            }

            let mut si: STARTUPINFOEXW = std::mem::zeroed();
            si.StartupInfo.cb = std::mem::size_of::<STARTUPINFOEXW>() as u32;
            // Prevent the child from inheriting the parent's redirected stdout/stderr
            // so all output flows through the attached ConPTY.
            si.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
            si.lpAttributeList = attr_list;

            let mut pi: PROCESS_INFORMATION = std::mem::zeroed();
            let cwd_ptr = cwd_wide
                .as_ref()
                .map_or(std::ptr::null(), |w| w.as_ptr());

            let created = CreateProcessW(
                std::ptr::null(),
                cmd_line.as_mut_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                0,
                EXTENDED_STARTUPINFO_PRESENT,
                std::ptr::null(),
                cwd_ptr,
                &si.StartupInfo,
                &mut pi,
            );
            DeleteProcThreadAttributeList(attr_list);
            if created == 0 {
                return Err(PtyError::OsFailure("CreateProcessW failed".into()));
            }
            let proc_guard = HandleGuard(pi.hProcess);
            let _thread_guard = HandleGuard(pi.hThread);

            // Close child-facing ends now that the process inherited ConPTY.
            // Keep `iw_guard` alive until after the child exits; closing it
            // early triggers STATUS_CONTROL_C_EXIT (0xC000013A) in conhost.
            drop(ir_guard);
            drop(ow_guard);

            // Transfer ownership of output_read to the reader thread via File::from_raw_handle.
            std::mem::forget(or_guard);
            let raw_out = output_read as usize;
            let reader = std::thread::spawn(move || -> (Vec<u8>, bool) {
                let mut file = std::fs::File::from_raw_handle(raw_out as RawHandle);
                let mut collected = Vec::new();
                let mut truncated = false;
                let mut buf = [0u8; 4096];
                loop {
                    let read_bytes = match file.read(&mut buf) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => n,
                    };
                    let slice = &buf[..read_bytes];
                    if collected.len() < max_bytes {
                        let remain = max_bytes - collected.len();
                        let take = remain.min(slice.len());
                        collected.extend_from_slice(&slice[..take]);
                        if slice.len() > take {
                            truncated = true;
                        }
                    } else {
                        truncated = true;
                    }
                }
                (collected, truncated)
            });

            let wait_res = WaitForSingleObject(proc_guard.0, timeout_ms);
            if wait_res == WAIT_TIMEOUT {
                TerminateProcess(proc_guard.0, 1);
                drop(iw_guard);
                drop(pty_guard);
                let _ = reader.join();
                return Err(PtyError::OsFailure("PTY command timed out".into()));
            }
            if wait_res != WAIT_OBJECT_0 {
                TerminateProcess(proc_guard.0, 1);
                drop(iw_guard);
                drop(pty_guard);
                let _ = reader.join();
                return Err(PtyError::OsFailure(format!(
                    "WaitForSingleObject failed with status {wait_res}"
                )));
            }

            let mut exit_code: u32 = 0;
            if GetExitCodeProcess(proc_guard.0, &mut exit_code) == 0 {
                drop(iw_guard);
                drop(pty_guard);
                let _ = reader.join();
                return Err(PtyError::OsFailure("GetExitCodeProcess failed".into()));
            }

            // Close stdin writer and pseudo-console so the output pipe reaches EOF.
            drop(iw_guard);
            drop(pty_guard);
            let (stdout, truncated) = reader.join().unwrap_or_else(|_| (Vec::new(), false));

            Ok(PtyOutput {
                exit_code: exit_code as i32,
                stdout,
                truncated,
            })
        }
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use super::{PtyError, PtyOutput, PtyRequest};

    pub(super) fn run_in_pty_linux(_req: &PtyRequest) -> Result<PtyOutput, PtyError> {
        // Allocate a master PTY descriptor using existing `libc = "0.2"`.
        let master = unsafe { libc::posix_openpt(libc::O_RDWR | libc::O_NOCTTY) };
        if master < 0 {
            return Err(PtyError::OsFailure("posix_openpt failed".into()));
        }
        let granted = unsafe { libc::grantpt(master) };
        let unlocked = unsafe { libc::unlockpt(master) };
        unsafe { libc::close(master) };
        if granted != 0 || unlocked != 0 {
            return Err(PtyError::OsFailure("grantpt/unlockpt failed".into()));
        }
        Err(PtyError::Unsupported)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_command_is_rejected() {
        let err = run_in_pty(&PtyRequest::new("   ")).unwrap_err();
        assert_eq!(err, PtyError::EmptyCommand);
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn windows_conpty_executes_command_and_captures_output() {
        let out = run_in_pty(&PtyRequest::new("echo conpty-ok")).expect("ConPTY should execute");
        assert_eq!(out.exit_code, 0);
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(
            text.contains("conpty-ok"),
            "expected conpty-ok in output, got: {text:?}"
        );
    }

    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    #[test]
    fn unsupported_platform_fails_closed() {
        let res = run_in_pty(&PtyRequest::new("echo ok"));
        assert!(matches!(res, Err(PtyError::Unsupported)));
    }
}
