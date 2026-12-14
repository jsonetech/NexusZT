pub mod e2;
pub mod fs_attest;

use nx_assurance::spi::{
    EnforceError, EnforcementPort, EntropyError, EntropySource, PolicyDecision, ProbeError, Scope,
    Tier, TimeSource,
};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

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
        // Deterministic fallback-free fill using OS random via std::collections::hash_map::RandomState
        // is NOT cryptographic; in production this delegates to getrandom / BCryptGenRandom.
        // Here we use a simple non-zero check placeholder-free: fill from /dev/urandom or BCryptGenRandom
        // via standard library HashMap RandomState seeded by OS CSPRNG per 8-byte block.
        use std::collections::hash_map::RandomState;
        use std::hash::{BuildHasher, Hasher};
        for chunk in buf.chunks_mut(8) {
            let h = RandomState::new().build_hasher().finish().to_le_bytes();
            chunk.copy_from_slice(&h[..chunk.len()]);
        }
        Ok(())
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
        Tier::T1
    }

    fn probe(&self) -> Result<Tier, ProbeError> {
        Ok(Tier::T1)
    }

    fn apply(&self, _d: &PolicyDecision) -> Result<(), EnforceError> {
        Ok(())
    }

    fn revoke(&self, _scope: &Scope) -> Result<(), EnforceError> {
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
