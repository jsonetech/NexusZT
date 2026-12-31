pub mod e2;
pub mod fs_attest;
pub mod pty;

use nx_assurance::spi::{
    EnforceError, EnforcementPort, EntropyError, EntropySource, PolicyDecision, ProbeError, Scope,
    Tier, TimeSource,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use thiserror::Error;

/// Typed, fail-closed failure for enforcement actuators whose required
/// mechanism is not actually wired in this process.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum EnforcementError {
    #[error("unsupported enforcement mechanism '{mechanism}' at tier {tier:?}")]
    Unsupported { tier: Tier, mechanism: &'static str },
    #[error("kernel sandbox '{mechanism}' is an irreversible install-once latch and cannot be revoked in-process")]
    IrreversibleKernelLatch { mechanism: &'static str },
    #[error("sandbox operation '{operation}' failed: {detail}")]
    OsFailure {
        operation: &'static str,
        detail: String,
    },
}

impl From<EnforcementError> for EnforceError {
    /// Maps the typed error onto the assurance SPI error while keeping an
    /// explicit fail-closed reason so callers can reject unsafe transitions.
    fn from(err: EnforcementError) -> Self {
        match err {
            EnforcementError::Unsupported { .. } => EnforceError::Failed {
                reason: "unsupported enforcement mechanism (fail closed)",
            },
            EnforcementError::IrreversibleKernelLatch { .. } => EnforceError::Failed {
                reason: "irreversible install-once kernel latch; terminate worker to revoke",
            },
            EnforcementError::OsFailure { .. } => EnforceError::Failed {
                reason: "OS sandbox syscall failed (fail closed)",
            },
        }
    }
}

/// Process-wide signal that a real policy-enforcement mechanism is wired.
///
/// Absent by default: probes fail closed at `T0` until a host that has actually
/// connected a policy engine asserts the signal.
static POLICY_ENFORCEMENT_CAPABILITY: AtomicBool = AtomicBool::new(false);

/// Asserts or clears the policy-enforcement capability for this process.
///
/// Call with `true` only after a real policy engine is connected and its
/// decisions are observably enforced at the protocol boundary. Passing `false`
/// removes the signal so probes and actuators fail closed again.
pub fn set_policy_enforcement_capability(enabled: bool) {
    POLICY_ENFORCEMENT_CAPABILITY.store(enabled, Ordering::Release);
}

/// Portable monotonic + wall clock backed by `std::time`.
pub struct StdTimeSource {
    boot: Instant,
}

impl Default for StdTimeSource {
    fn default() -> Self {
        Self {
            boot: Instant::now(),
        }
    }
}

impl TimeSource for StdTimeSource {
    fn monotonic_ns(&self) -> u64 {
        self.boot.elapsed().as_nanos().min(u128::from(u64::MAX)) as u64
    }

    fn wall_rfc3339(&self) -> String {
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        format!("{secs}Z")
    }

    fn skew_ms(&self) -> i64 {
        0
    }
}

/// Portable OS CSPRNG entropy source.
pub struct OsEntropySource;

impl EntropySource for OsEntropySource {
    fn fill(&self, buf: &mut [u8]) -> Result<(), EntropyError> {
        getrandom::fill(buf).map_err(|_| EntropyError::Failed)
    }
}

/// Enum-dispatched enforcement port (0 heap allocations on hot path).
pub enum AnyEnforcer {
    ProtocolOnly(ProtocolEnforcer),
}

impl EnforcementPort for AnyEnforcer {
    fn declared(&self) -> Tier {
        match self {
            Self::ProtocolOnly(e) => e.declared(),
        }
    }

    fn probe(&self) -> Result<Tier, ProbeError> {
        match self {
            Self::ProtocolOnly(e) => e.probe(),
        }
    }

    fn apply(&self, d: &PolicyDecision) -> Result<(), EnforceError> {
        match self {
            Self::ProtocolOnly(e) => e.apply(d),
        }
    }

    fn revoke(&self, scope: &Scope) -> Result<(), EnforceError> {
        match self {
            Self::ProtocolOnly(e) => e.revoke(scope),
        }
    }
}

pub struct ProtocolEnforcer;

impl EnforcementPort for ProtocolEnforcer {
    fn declared(&self) -> Tier {
        // Aspirational only: what the deployment intends to reach.
        Tier::T1
    }

    fn probe(&self) -> Result<Tier, ProbeError> {
        // T1 is reported only when a real, wired policy-enforcement capability
        // is observable; without that signal the probe fails closed at T0.
        if POLICY_ENFORCEMENT_CAPABILITY.load(Ordering::Acquire) {
            Ok(Tier::T1)
        } else {
            Ok(Tier::T0)
        }
    }

    fn apply(&self, _d: &PolicyDecision) -> Result<(), EnforceError> {
        if !POLICY_ENFORCEMENT_CAPABILITY.load(Ordering::Acquire) {
            return Err(EnforcementError::Unsupported {
                tier: Tier::T0,
                mechanism: "protocol-enforcement",
            }
            .into());
        }
        // With a wired policy engine the decision is enforced at the protocol
        // boundary by the caller; this adapter has no separate actuator, so
        // acknowledging the decision is the minimal honest operation.
        Ok(())
    }

    fn revoke(&self, _scope: &Scope) -> Result<(), EnforceError> {
        if !POLICY_ENFORCEMENT_CAPABILITY.load(Ordering::Acquire) {
            return Err(EnforcementError::Unsupported {
                tier: Tier::T0,
                mechanism: "protocol-enforcement",
            }
            .into());
        }
        // Scope revocation is likewise performed by the wired protocol gate.
        Ok(())
    }
}

/// Detects if the current Linux host is running inside WSL2.
pub fn detect_nested_host() -> bool {
    #[cfg(target_os = "linux")]
    {
        if let Ok(ver) = std::fs::read_to_string("/proc/version") {
            let lower = ver.to_lowercase();
            return lower.contains("microsoft") || lower.contains("wsl");
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    // Serializes tests that mutate the process-wide capability signal.
    static CAPABILITY_LOCK: Mutex<()> = Mutex::new(());

    fn clear_capability() {
        set_policy_enforcement_capability(false);
    }

    #[test]
    fn protocol_declared_stays_aspirational_t1() {
        assert_eq!(ProtocolEnforcer.declared(), Tier::T1);
    }

    #[test]
    fn protocol_probe_reports_t0_without_a_wired_capability() {
        let _guard = CAPABILITY_LOCK.lock().unwrap();
        clear_capability();
        let probed = ProtocolEnforcer.probe().expect("probe must not fail");
        assert_eq!(probed, Tier::T0);
    }

    #[test]
    fn protocol_probe_derives_t1_from_a_wired_capability() {
        let _guard = CAPABILITY_LOCK.lock().unwrap();
        set_policy_enforcement_capability(true);
        let probed = ProtocolEnforcer.probe().expect("probe must not fail");
        assert_eq!(probed, Tier::T1);
        clear_capability();
    }

    #[test]
    fn protocol_apply_fails_closed_without_a_wired_capability() {
        let _guard = CAPABILITY_LOCK.lock().unwrap();
        clear_capability();
        let decision = PolicyDecision {
            allow: true,
            rule_id: "test-rule".to_owned(),
        };
        let err = ProtocolEnforcer.apply(&decision).unwrap_err();
        assert!(matches!(err, EnforceError::Failed { reason } if reason.contains("unsupported")));
    }

    #[test]
    fn protocol_revoke_fails_closed_without_a_wired_capability() {
        let _guard = CAPABILITY_LOCK.lock().unwrap();
        clear_capability();
        let scope = Scope {
            session_id: "test-session".to_owned(),
        };
        let err = ProtocolEnforcer.revoke(&scope).unwrap_err();
        assert!(matches!(err, EnforceError::Failed { reason } if reason.contains("unsupported")));
    }

    #[test]
    fn protocol_actuators_succeed_only_with_a_wired_capability() {
        let _guard = CAPABILITY_LOCK.lock().unwrap();
        set_policy_enforcement_capability(true);
        let decision = PolicyDecision {
            allow: true,
            rule_id: "test-rule".to_owned(),
        };
        let scope = Scope {
            session_id: "test-session".to_owned(),
        };
        assert!(ProtocolEnforcer.apply(&decision).is_ok());
        assert!(ProtocolEnforcer.revoke(&scope).is_ok());
        clear_capability();
    }

    #[test]
    fn enforcement_error_is_typed_and_carries_a_clear_message() {
        let err = EnforcementError::Unsupported {
            tier: Tier::T0,
            mechanism: "protocol-enforcement",
        };
        assert_eq!(
            err.to_string(),
            "unsupported enforcement mechanism 'protocol-enforcement' at tier T0"
        );
    }

    #[test]
    fn os_entropy_source_fills_distinct_non_zero_blocks() {
        let src = OsEntropySource;
        let mut a = [0u8; 32];
        let mut b = [0u8; 32];
        src.fill(&mut a).expect("first fill");
        src.fill(&mut b).expect("second fill");
        assert!(a.iter().any(|&x| x != 0));
        assert!(b.iter().any(|&x| x != 0));
        assert_ne!(a, b);
    }
}
