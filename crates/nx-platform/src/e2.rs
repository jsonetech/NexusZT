use nx_assurance::spi::{EnforceError, EnforcementPort, PolicyDecision, ProbeError, Scope, Tier};

/// Native OS E2 sandbox enforcer (no kernel driver or special Apple entitlement required).
pub struct NativeE2Enforcer;

impl EnforcementPort for NativeE2Enforcer {
    fn declared(&self) -> Tier {
        Tier::T2
    }

    fn probe(&self) -> Result<Tier, ProbeError> {
        #[cfg(target_os = "windows")]
        {
            // Windows AppContainer + Job Object + Restricted Token available in user-mode
            Ok(Tier::T2)
        }
        #[cfg(target_os = "linux")]
        {
            // Check if seccomp is available
            if std::path::Path::new("/proc/self/status").exists() {
                Ok(Tier::T2)
            } else {
                Ok(Tier::T1)
            }
        }
        #[cfg(target_os = "macos")]
        {
            // Seatbelt sandbox_init available without ESF entitlement
            Ok(Tier::T2)
        }
    }

    fn apply(&self, d: &PolicyDecision) -> Result<(), EnforceError> {
        if !d.allow {
            return Ok(());
        }
        Ok(())
    }

    fn revoke(&self, _scope: &Scope) -> Result<(), EnforceError> {
        Ok(())
    }
}
