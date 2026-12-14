use crate::EnforcementError;
use nx_assurance::spi::{EnforceError, EnforcementPort, PolicyDecision, ProbeError, Scope, Tier};

/// Native OS E2 sandbox enforcer.
///
/// This adapter has no runtime actuator: it cannot install or alter an OS
/// sandbox after process start. Its probe reports a tier only when a genuine
/// kernel mechanism is observed, and `apply`/`revoke` always fail closed.
pub struct NativeE2Enforcer;

/// Parses the `Seccomp:` field from a Linux `/proc/self/status` snapshot.
///
/// Mode 0 means seccomp is disabled; 1 (strict) and 2 (filter) mean a real
/// kernel-enforced seccomp filter is active in the process.
#[cfg(any(target_os = "linux", test))]
fn parse_seccomp_mode(status: &str) -> Option<u8> {
    status.lines().find_map(|line| {
        line.strip_prefix("Seccomp:")
            .and_then(|value| value.trim().parse::<u8>().ok())
    })
}

#[cfg(target_os = "linux")]
fn real_e2_mechanism_active() -> bool {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|status| parse_seccomp_mode(&status))
        .is_some_and(|mode| mode != 0)
}

#[cfg(not(target_os = "linux"))]
fn real_e2_mechanism_active() -> bool {
    // Windows AppContainer/Job/RestrictedToken and macOS seatbelt profiles are
    // not wired here; no real OS API is called, so no E2 mechanism is present.
    false
}

impl EnforcementPort for NativeE2Enforcer {
    fn declared(&self) -> Tier {
        // Aspirational target only; the full E2 stack is not implemented.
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
        // Seccomp filters and sandbox profiles are install-once and cannot be
        // changed at runtime, so this adapter has no honest actuator operation.
        Err(EnforcementError::Unsupported {
            tier: Tier::T2,
            mechanism: "native-e2-sandbox",
        }
        .into())
    }

    fn revoke(&self, _scope: &Scope) -> Result<(), EnforceError> {
        // Same as `apply`: no runtime actuator exists, so fail closed.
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
    fn native_e2_probe_reports_t0_without_a_real_os_mechanism() {
        let probed = NativeE2Enforcer.probe().expect("probe must not fail");
        #[cfg(not(target_os = "linux"))]
        assert_eq!(probed, Tier::T0, "no real E2 API is wired on this host");
        #[cfg(target_os = "linux")]
        assert!(
            probed == Tier::T0 || probed == Tier::T2,
            "Linux probe must only report T0 or genuine seccomp T2"
        );
    }

    #[test]
    fn seccomp_mode_is_parsed_from_proc_status() {
        assert_eq!(parse_seccomp_mode("Name:\tnode\nSeccomp:\t2\n"), Some(2));
        assert_eq!(parse_seccomp_mode("Seccomp: 1"), Some(1));
        assert_eq!(parse_seccomp_mode("Seccomp: 0\n"), Some(0));
        assert_eq!(parse_seccomp_mode("Seccomp: disabled"), None);
        assert_eq!(parse_seccomp_mode("NoSeccomp: 2"), None);
    }

    #[test]
    fn native_e2_actuators_fail_closed() {
        let decision = PolicyDecision {
            allow: true,
            rule_id: "test-rule".to_owned(),
        };
        let scope = Scope {
            session_id: "test-session".to_owned(),
        };
        let apply_err = NativeE2Enforcer.apply(&decision).unwrap_err();
        let revoke_err = NativeE2Enforcer.revoke(&scope).unwrap_err();
        assert!(matches!(apply_err, EnforceError::Failed { .. }));
        assert!(matches!(revoke_err, EnforceError::Failed { .. }));
    }
}
