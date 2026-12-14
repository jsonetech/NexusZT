#![forbid(unsafe_code)]

use crate::spi::Posture;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProbeReport {
    pub declared: Posture,
    pub verified: Posture,
    pub degraded: bool,
    pub host_is_nested: bool,
}

/// Reconciles declared aspirations with real probed tiers.
/// Never claims a tier higher than what `probe()` verified.
pub fn reconcile_posture(declared: Posture, probed: Posture, host_is_nested: bool) -> ProbeReport {
    let verified = Posture {
        enforce: declared.enforce.min(probed.enforce),
        isolation: declared.isolation.min(probed.isolation),
        attest: declared.attest.min(probed.attest),
        custody: declared.custody.min(probed.custody),
    };
    let degraded = verified != declared || host_is_nested;
    ProbeReport {
        declared,
        verified,
        degraded,
        host_is_nested,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spi::Tier;

    #[test]
    fn never_claims_unverified_tier() {
        let declared = Posture {
            enforce: Tier::T3,
            isolation: Tier::T2,
            attest: Tier::T2,
            custody: Tier::T2,
        };
        let probed = Posture {
            enforce: Tier::T1,
            isolation: Tier::T0,
            attest: Tier::T1,
            custody: Tier::T1,
        };
        let report = reconcile_posture(declared, probed, false);
        assert!(report.degraded);
        assert_eq!(report.verified.enforce, Tier::T1);
        assert_eq!(report.verified.isolation, Tier::T0);
    }
}
