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

#[cfg(kani)]
mod kani_proofs {
    use super::*;
    use crate::spi::Tier;

    fn any_tier() -> Tier {
        let tier: u8 = kani::any();
        kani::assume(tier <= Tier::T3 as u8);
        match tier {
            0 => Tier::T0,
            1 => Tier::T1,
            2 => Tier::T2,
            3 => Tier::T3,
            _ => unreachable!(),
        }
    }

    fn any_posture() -> Posture {
        Posture {
            enforce: any_tier(),
            isolation: any_tier(),
            attest: any_tier(),
            custody: any_tier(),
        }
    }

    #[kani::proof]
    fn reconciliation_is_bounded_and_degrades_exactly() {
        let declared = any_posture();
        let probed = any_posture();
        let host_is_nested = kani::any();
        let report = reconcile_posture(declared, probed, host_is_nested);

        kani::assert(
            report.verified.enforce <= declared.enforce,
            "verified enforcement must not exceed the declaration",
        );
        kani::assert(
            report.verified.isolation <= declared.isolation,
            "verified isolation must not exceed the declaration",
        );
        kani::assert(
            report.verified.attest <= declared.attest,
            "verified attestation must not exceed the declaration",
        );
        kani::assert(
            report.verified.custody <= declared.custody,
            "verified custody must not exceed the declaration",
        );
        kani::assert(
            report.degraded == (report.verified != declared || host_is_nested),
            "degradation must exactly reflect tier loss or a nested host",
        );
    }
}

#[cfg(test)]
mod property_tests {
    use super::*;
    use crate::{
        anomaly::{CusumDetector, EwmaDetector},
        spi::Tier,
    };
    use proptest::prelude::*;

    fn tier() -> impl Strategy<Value = Tier> {
        (0..=3u8).prop_map(|tier| match tier {
            0 => Tier::T0,
            1 => Tier::T1,
            2 => Tier::T2,
            3 => Tier::T3,
            _ => unreachable!(),
        })
    }

    fn posture() -> impl Strategy<Value = Posture> {
        (tier(), tier(), tier(), tier()).prop_map(|(enforce, isolation, attest, custody)| Posture {
            enforce,
            isolation,
            attest,
            custody,
        })
    }

    proptest! {
        #[test]
        fn reconciliation_is_bounded_and_degrades_exactly(
            declared in posture(),
            probed in posture(),
            host_is_nested in any::<bool>(),
        ) {
            let report = reconcile_posture(declared, probed, host_is_nested);

            prop_assert!(report.verified.enforce <= declared.enforce);
            prop_assert!(report.verified.isolation <= declared.isolation);
            prop_assert!(report.verified.attest <= declared.attest);
            prop_assert!(report.verified.custody <= declared.custody);
            prop_assert_eq!(
                report.degraded,
                report.verified != declared || host_is_nested
            );
        }

        #[test]
        fn cusum_score_never_goes_negative(
            target_mean in -1000.0f64..1000.0,
            slack in -1000.0f64..1000.0,
            threshold in 0.0f64..10000.0,
            samples in prop::collection::vec(-1000.0f64..1000.0, 1..64),
        ) {
            let mut detector = CusumDetector::new(target_mean, slack, threshold);
            for sample in samples {
                detector.update(sample);
                prop_assert!(detector.score().is_finite());
                prop_assert!(detector.score() >= 0.0);
            }
        }

        #[test]
        fn ewma_stays_within_the_convex_hull_of_inputs(
            alpha in -2.0f64..3.0,
            samples in prop::collection::vec(-1000.0f64..1000.0, 1..64),
        ) {
            let mut detector = EwmaDetector::new(alpha);
            let mut minimum = samples[0];
            let mut maximum = samples[0];

            for sample in samples {
                let output = detector.update(sample);
                minimum = minimum.min(sample);
                maximum = maximum.max(sample);
                prop_assert!(output.is_finite());
                prop_assert!(output >= minimum && output <= maximum);
            }
        }

        #[test]
        fn ewma_honors_alpha_clamping(
            alpha in -2.0f64..3.0,
            samples in prop::collection::vec(-1000.0f64..1000.0, 1..64),
        ) {
            let mut detector = EwmaDetector::new(alpha);
            let mut clamped = EwmaDetector::new(alpha.clamp(0.0, 1.0));

            for sample in samples {
                prop_assert_eq!(detector.update(sample), clamped.update(sample));
            }
        }
    }
}
