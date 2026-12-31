use nx_assurance::spi::{Posture, Tier};
use nx_runtime::{declared_base_posture, posture_receipt_input, probe_runtime_posture, AGENT_VERSION};

#[test]
fn adversarial_inflated_posture_is_reconciled_down_never_forwarded() {
    let inflated = Posture {
        enforce: Tier::T3,
        isolation: Tier::T3,
        attest: Tier::T3,
        custody: Tier::T3,
    };
    let report = probe_runtime_posture(inflated);
    assert!(
        report.degraded,
        "claiming T3 above the probed capability must mark report degraded"
    );
    assert!(
        report.verified.isolation <= Tier::T0,
        "isolation must never exceed probed T0"
    );
    let input = posture_receipt_input(&report, "sess-adv-1", "test", None, AGENT_VERSION);
    assert_eq!(input.e_tier, report.verified.enforce as u8);
    assert_eq!(input.i_tier, report.verified.isolation as u8);
    assert_eq!(input.a_tier, report.verified.attest as u8);
    assert_eq!(input.k_tier, report.verified.custody as u8);
    assert!(input.degraded);
    assert!(!input.agent_version.is_empty());
}

#[test]
fn declared_base_posture_never_exceeds_verified_report_tiers() {
    let declared = declared_base_posture();
    let report = probe_runtime_posture(declared);
    assert!(report.verified.enforce <= declared.enforce);
    assert!(report.verified.isolation <= declared.isolation);
    assert!(report.verified.attest <= declared.attest);
    assert!(report.verified.custody <= declared.custody);
}
