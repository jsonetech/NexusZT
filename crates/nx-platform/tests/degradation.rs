use nx_assurance::posture::{reconcile_posture, ProbeReport};
use nx_assurance::spi::{EnforcementPort, Posture, Tier};
use nx_platform::ProtocolEnforcer;

/// Mirrors `declared_base_posture()` from `nx-runtime` (E1 / I0 / A1 / K1)
/// without adding a dev-dependency on that crate; its behavior is unchanged.
fn declared_baseline() -> Posture {
    Posture {
        enforce: Tier::T1,
        isolation: Tier::T0,
        attest: Tier::T1,
        custody: Tier::T1,
    }
}

#[test]
fn declared_above_probe_degrades_and_never_overclaims() {
    let declared = declared_baseline();
    let probed_enforce = ProtocolEnforcer.probe().unwrap_or(Tier::T0);
    let probed = Posture {
        enforce: probed_enforce,
        isolation: Tier::T0,
        attest: Tier::T1,
        custody: Tier::T1,
    };
    let report: ProbeReport = reconcile_posture(declared, probed, false);

    // No policy engine is wired in this test process, so the probe must be T0.
    assert_eq!(probed_enforce, Tier::T0);
    assert_eq!(declared.enforce, Tier::T1);
    assert!(report.degraded);

    // Verified tiers are the field-wise minimum and never exceed the probe.
    assert_eq!(
        report.verified.enforce,
        declared.enforce.min(probed.enforce)
    );
    assert_eq!(
        report.verified.isolation,
        declared.isolation.min(probed.isolation)
    );
    assert_eq!(report.verified.attest, declared.attest.min(probed.attest));
    assert_eq!(
        report.verified.custody,
        declared.custody.min(probed.custody)
    );
    assert!(report.verified.enforce <= probed.enforce);
    assert!(report.verified.isolation <= probed.isolation);
    assert!(report.verified.attest <= probed.attest);
    assert!(report.verified.custody <= probed.custody);
    assert_eq!(report.verified.enforce, Tier::T0);
}
