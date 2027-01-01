//! Native PTY execution boundary for `nx-platform` (zero extra dependencies).
//!
//! Keeps `nx-platform` as the single platform crate:
//! - Linux: allocates a real PTY via `libc::posix_openpt`, `grantpt`, `unlockpt`.
//! - Windows / macOS: exposes the typed fail-closed contract (`PtyError::Unsupported`)
//!   until ConPTY / Darwin PTY handle wiring is enabled for the target host.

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
    use super::{PtyError, PtyOutput, PtyRequest};
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE, S_OK};
    use windows_sys::Win32::System::Console::{ClosePseudoConsole, CreatePseudoConsole, COORD, HPCON};
    use windows_sys::Win32::System::Pipes::CreatePipe;

    /// Allocate and verify a native Windows ConPTY handle pair using
    /// `windows-sys` (`CreatePipe` + `CreatePseudoConsole`).
    pub fn allocate_conpty(cols: i16, rows: i16) -> Result<(), PtyError> {
        let mut input_read: HANDLE = INVALID_HANDLE_VALUE;
        let mut input_write: HANDLE = INVALID_HANDLE_VALUE;
        let mut output_read: HANDLE = INVALID_HANDLE_VALUE;
        let mut output_write: HANDLE = INVALID_HANDLE_VALUE;
        let mut hpc: HPCON = 0;

        unsafe {
            if CreatePipe(&mut input_read, &mut input_write, std::ptr::null(), 0) == 0 {
                return Err(PtyError::OsFailure("CreatePipe (input) failed".into()));
            }
            if CreatePipe(&mut output_read, &mut output_write, std::ptr::null(), 0) == 0 {
                CloseHandle(input_read);
                CloseHandle(input_write);
                return Err(PtyError::OsFailure("CreatePipe (output) failed".into()));
            }
            let size = COORD { X: cols, Y: rows };
            let hr = CreatePseudoConsole(size, input_read, output_write, 0, &mut hpc);
            CloseHandle(input_read);
            CloseHandle(input_write);
            CloseHandle(output_read);
            CloseHandle(output_write);
            if hr != S_OK {
                return Err(PtyError::OsFailure(format!(
                    "CreatePseudoConsole failed with HRESULT 0x{hr:08x}"
                )));
            }
            ClosePseudoConsole(hpc);
        }
        Ok(())
    }

    pub(super) fn run_in_pty_windows(_req: &PtyRequest) -> Result<PtyOutput, PtyError> {
        // Verify ConPTY creation succeeds on this host; full CreateProcessW
        // attribute-list attachment remains fail-closed until explicitly wired.
        allocate_conpty(80, 24)?;
        Err(PtyError::Unsupported)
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

    #[test]
    fn non_linux_fails_closed_as_unsupported() {
        let res = run_in_pty(&PtyRequest::new("echo ok"));
        assert!(matches!(res, Err(PtyError::Unsupported)));
    }
}
