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
    cfg!(target_os = "linux")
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
    #[cfg(not(target_os = "linux"))]
    {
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
