use nx_assurance::spi::{Posture, Tier};
use nx_runtime::{probe_runtime_posture, BoundedQueue};

#[test]
fn posture_degrades_honestly_when_declared_exceeds_probed() {
    let declared = Posture {
        enforce: Tier::T3,
        isolation: Tier::T2,
        attest: Tier::T3,
        custody: Tier::T3,
    };
    let report = probe_runtime_posture(declared);
    assert!(report.degraded);
    assert!(report.verified.enforce <= Tier::T1);
    assert_eq!(report.verified.isolation, Tier::T0);
}

#[test]
fn sink_permit_releases_on_drop_without_consume() {
    let q = BoundedQueue::new(1);
    {
        let _permit = q.try_reserve().expect("first slot available");
        assert!(q.try_reserve().is_none(), "queue should be full");
    }
    // Dropped without consume() -> slot must be released
    assert!(q.try_reserve().is_some(), "slot must be released on Drop");
}
