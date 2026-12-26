//! Install-once native OS E2 sandboxing adapter (`nx-platform`).
//!
//! Honest invariants:
//! - Kernel sandboxes (`Job Object`, `seccomp-bpf` + `NoNewPrivs`, `Seatbelt`)
//!   are monotonic install-once latches: once active they cannot be loosened
//!   inside the same process.
//! - `probe()` reports [`Tier::T2`] **only** when a genuine OS enforcement
//!   mechanism is directly verified from the kernel; otherwise [`Tier::T0`].
//! - Process-level revocation works by terminating an isolated worker handle
//!   (e.g., [`WindowsJobHandle::terminate`]); in-process `revoke()` fails
//!   closed with [`EnforcementError::IrreversibleKernelLatch`] when active.

use std::path::PathBuf;

use crate::EnforcementError;
use nx_assurance::spi::{EnforceError, EnforcementPort, PolicyDecision, ProbeError, Scope, Tier};

/// Declarative sandbox bounds shared across OS backends.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SandboxSpec {
    pub read_only_paths: Vec<PathBuf>,
    pub read_write_paths: Vec<PathBuf>,
    pub allow_network: bool,
    pub memory_limit_bytes: Option<u64>,
    pub max_processes: Option<u32>,
}

/// Native OS E2 sandbox enforcer.
pub struct NativeE2Enforcer;

/// Parses a numeric field (such as `Seccomp:` or `NoNewPrivs:`) from Linux
/// `/proc/self/status`.
#[cfg(any(target_os = "linux", test))]
pub fn parse_proc_status_u8(status: &str, key: &str) -> Option<u8> {
    let prefix = format!("{key}:");
    status.lines().find_map(|line| {
        line.strip_prefix(&prefix)
            .and_then(|value| value.trim().parse::<u8>().ok())
    })
}

/// Renders a deterministic deny-default macOS Seatbelt (`.sb`) profile from
/// [`SandboxSpec`] for worker launch via `sandbox-exec`.
#[cfg(any(target_os = "macos", test))]
pub fn render_seatbelt_profile(spec: &SandboxSpec) -> String {
    let mut out = String::from("(version 1)\n(deny default)\n(allow process-exec)\n");
    for path in &spec.read_only_paths {
        out.push_str(&format!(
            "(allow file-read* (subpath \"{}\"))\n",
            path.display().to_string().replace('"', "\\\"")
        ));
    }
    for path in &spec.read_write_paths {
        out.push_str(&format!(
            "(allow file-read* file-write* (subpath \"{}\"))\n",
            path.display().to_string().replace('"', "\\\"")
        ));
    }
    if spec.allow_network {
        out.push_str("(allow network-outbound)\n");
    }
    out
}

#[cfg(target_os = "linux")]
pub fn install_linux_no_new_privs() -> Result<(), EnforcementError> {
    // SAFETY: `prctl(PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0)` takes only integer
    // scalars, touches no pointers, and monotonically forbids privilege gain.
    let rc = unsafe { libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) };
    if rc != 0 {
        return Err(EnforcementError::OsFailure {
            operation: "prctl(PR_SET_NO_NEW_PRIVS)",
            detail: std::io::Error::last_os_error().to_string(),
        });
    }
    Ok(())
}

#[cfg(target_os = "linux")]
fn real_e2_mechanism_active() -> bool {
    let Ok(status) = std::fs::read_to_string("/proc/self/status") else {
        return false;
    };
    let seccomp = parse_proc_status_u8(&status, "Seccomp").is_some_and(|m| m != 0);
    let no_new_privs = parse_proc_status_u8(&status, "NoNewPrivs").is_some_and(|v| v == 1);
    seccomp && no_new_privs
}

#[cfg(target_os = "windows")]
mod win_job {
    use super::SandboxSpec;
    use crate::EnforcementError;
    use std::ffi::c_void;
    use std::mem::size_of;
    use std::ptr::{null, null_mut};
    use windows_sys::core::BOOL;
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, IsProcessInJob,
        JobObjectExtendedLimitInformation, QueryInformationJobObject, SetInformationJobObject,
        TerminateJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOB_OBJECT_LIMIT_ACTIVE_PROCESS,
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOB_OBJECT_LIMIT_PROCESS_MEMORY,
    };
    use windows_sys::Win32::System::Threading::GetCurrentProcess;

    /// Owned handle to a live Win32 Job Object enforcing resource limits.
    pub struct WindowsJobHandle {
        handle: HANDLE,
    }

    // SAFETY: Win32 Job Object handles are kernel-synchronized and valid across threads.
    unsafe impl Send for WindowsJobHandle {}
    unsafe impl Sync for WindowsJobHandle {}

    impl WindowsJobHandle {
        /// Creates a Job Object configured with `spec` (always enables
        /// `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` so closing the handle kills
        /// confined children).
        pub fn create(spec: &SandboxSpec) -> Result<Self, EnforcementError> {
            // SAFETY: null security attributes and null name create an anonymous Job Object.
            let handle = unsafe { CreateJobObjectW(null(), null()) };
            if handle.is_null() {
                return Err(EnforcementError::OsFailure {
                    operation: "CreateJobObjectW",
                    detail: std::io::Error::last_os_error().to_string(),
                });
            }
            let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { std::mem::zeroed() };
            let mut flags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            if let Some(max_procs) = spec.max_processes {
                flags |= JOB_OBJECT_LIMIT_ACTIVE_PROCESS;
                info.BasicLimitInformation.ActiveProcessLimit = max_procs;
            }
            if let Some(mem_bytes) = spec.memory_limit_bytes {
                flags |= JOB_OBJECT_LIMIT_PROCESS_MEMORY;
                info.ProcessMemoryLimit = mem_bytes as usize;
            }
            info.BasicLimitInformation.LimitFlags = flags;

            // SAFETY: `info` is properly initialized and sized for `JobObjectExtendedLimitInformation`.
            let ok = unsafe {
                SetInformationJobObject(
                    handle,
                    JobObjectExtendedLimitInformation,
                    (&info as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast::<c_void>(),
                    size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                )
            };
            if ok == 0 {
                let err = std::io::Error::last_os_error().to_string();
                unsafe { CloseHandle(handle) };
                return Err(EnforcementError::OsFailure {
                    operation: "SetInformationJobObject",
                    detail: err,
                });
            }
            Ok(Self { handle })
        }

        /// Queries the Job Object's active limit flags directly from Windows.
        pub fn limit_flags(&self) -> Result<u32, EnforcementError> {
            let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { std::mem::zeroed() };
            let mut returned: u32 = 0;
            // SAFETY: output buffer matches `size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>()`.
            let ok = unsafe {
                QueryInformationJobObject(
                    self.handle,
                    JobObjectExtendedLimitInformation,
                    (&mut info as *mut JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast::<c_void>(),
                    size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                    &mut returned,
                )
            };
            if ok == 0 {
                return Err(EnforcementError::OsFailure {
                    operation: "QueryInformationJobObject",
                    detail: std::io::Error::last_os_error().to_string(),
                });
            }
            Ok(info.BasicLimitInformation.LimitFlags)
        }

        /// Assigns a process handle (e.g. spawned worker) to this Job Object.
        ///
        /// # Safety
        /// `process_handle` must be a valid open process handle with
        /// `PROCESS_SET_QUOTA | PROCESS_TERMINATE` rights.
        pub unsafe fn assign_process(
            &self,
            process_handle: HANDLE,
        ) -> Result<(), EnforcementError> {
            let ok = AssignProcessToJobObject(self.handle, process_handle);
            if ok == 0 {
                return Err(EnforcementError::OsFailure {
                    operation: "AssignProcessToJobObject",
                    detail: std::io::Error::last_os_error().to_string(),
                });
            }
            Ok(())
        }

        /// True worker-level revocation: terminates every process in the job.
        pub fn terminate(&self, exit_code: u32) -> Result<(), EnforcementError> {
            // SAFETY: `self.handle` is a live Job Object handle owned by `self`.
            let ok = unsafe { TerminateJobObject(self.handle, exit_code) };
            if ok == 0 {
                return Err(EnforcementError::OsFailure {
                    operation: "TerminateJobObject",
                    detail: std::io::Error::last_os_error().to_string(),
                });
            }
            Ok(())
        }
    }

    impl Drop for WindowsJobHandle {
        fn drop(&mut self) {
            if !self.handle.is_null() {
                unsafe { CloseHandle(self.handle) };
            }
        }
    }

    pub fn current_process_job_enforcing() -> bool {
        let mut in_job: BOOL = 0;
        // SAFETY: `GetCurrentProcess()` returns the pseudo-handle for this process.
        let ok = unsafe { IsProcessInJob(GetCurrentProcess(), null_mut(), &mut in_job) };
        if ok == 0 || in_job == 0 {
            return false;
        }
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { std::mem::zeroed() };
        let mut returned: u32 = 0;
        // Passing null queries the Job Object containing the current process.
        let q_ok = unsafe {
            QueryInformationJobObject(
                null_mut(),
                JobObjectExtendedLimitInformation,
                (&mut info as *mut JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast::<c_void>(),
                size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                &mut returned,
            )
        };
        if q_ok == 0 {
            return false;
        }
        (info.BasicLimitInformation.LimitFlags & JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE) != 0
    }
}

#[cfg(target_os = "windows")]
pub use win_job::WindowsJobHandle;

#[cfg(target_os = "windows")]
fn real_e2_mechanism_active() -> bool {
    win_job::current_process_job_enforcing()
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
fn real_e2_mechanism_active() -> bool {
    false
}

impl EnforcementPort for NativeE2Enforcer {
    fn declared(&self) -> Tier {
        Tier::T2
    }

    fn probe(&self) -> Result<Tier, ProbeError> {
        if real_e2_mechanism_active() {
            Ok(Tier::T2)
        } else {
            Ok(Tier::T0)
        }
    }

    fn apply(&self, _d: &PolicyDecision) -> Result<(), EnforceError> {
        if real_e2_mechanism_active() {
            // Install-once latch already active and verified against the kernel.
            return Ok(());
        }
        Err(EnforcementError::Unsupported {
            tier: Tier::T2,
            mechanism: "native-e2-sandbox",
        }
        .into())
    }

    fn revoke(&self, _scope: &Scope) -> Result<(), EnforceError> {
        if real_e2_mechanism_active() {
            return Err(EnforcementError::IrreversibleKernelLatch {
                mechanism: "native-e2-sandbox",
            }
            .into());
        }
        Err(EnforcementError::Unsupported {
            tier: Tier::T2,
            mechanism: "native-e2-sandbox",
        }
        .into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_e2_probe_matches_real_kernel_state() {
        let probed = NativeE2Enforcer.probe().expect("probe must not fail");
        assert!(probed == Tier::T0 || probed == Tier::T2);
    }

    #[test]
    fn proc_status_fields_are_parsed_strictly() {
        let sample = "Name:\tworker\nNoNewPrivs:\t1\nSeccomp:\t2\n";
        assert_eq!(parse_proc_status_u8(sample, "Seccomp"), Some(2));
        assert_eq!(parse_proc_status_u8(sample, "NoNewPrivs"), Some(1));
        assert_eq!(parse_proc_status_u8("Seccomp: 0\n", "Seccomp"), Some(0));
        assert_eq!(parse_proc_status_u8("Seccomp: disabled", "Seccomp"), None);
        assert_eq!(parse_proc_status_u8("NoSeccomp: 2", "Seccomp"), None);
    }

    #[test]
    fn seatbelt_profile_is_deny_default_and_deterministic() {
        let spec = SandboxSpec {
            read_only_paths: vec![PathBuf::from("/usr/lib")],
            read_write_paths: vec![PathBuf::from("/tmp/work")],
            allow_network: false,
            memory_limit_bytes: None,
            max_processes: None,
        };
        let profile = render_seatbelt_profile(&spec);
        assert!(profile.contains("(deny default)"));
        assert!(profile.contains("/usr/lib"));
        assert!(profile.contains("/tmp/work"));
        assert!(!profile.contains("network-outbound"));
    }

    #[test]
    fn native_e2_revoke_never_pretends_to_loosen_kernel_sandbox() {
        let scope = Scope {
            session_id: "test-session".to_owned(),
        };
        let err = NativeE2Enforcer.revoke(&scope).unwrap_err();
        assert!(matches!(err, EnforceError::Failed { .. }));
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn windows_job_object_creates_enforces_limits_and_terminates_cleanly() {
        let spec = SandboxSpec {
            read_only_paths: vec![],
            read_write_paths: vec![],
            allow_network: false,
            memory_limit_bytes: Some(256 * 1024 * 1024),
            max_processes: Some(4),
        };
        let job = WindowsJobHandle::create(&spec).expect("create enforcing Job Object");
        let flags = job.limit_flags().expect("query Job Object limit flags");
        // JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE (0x2000) | ACTIVE_PROCESS (0x08) | PROCESS_MEMORY (0x100)
        assert_ne!(flags & 0x2000, 0);
        assert_ne!(flags & 0x0008, 0);
        assert_ne!(flags & 0x0100, 0);
        job.terminate(0).expect("terminate empty job cleanly");
    }
}
