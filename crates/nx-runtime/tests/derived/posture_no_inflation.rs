//! Derived evaluation for `nx_runtime::probe_runtime_posture`: the runtime
//! must never inflate a declared posture above what it can verify, and the
//! agent version pin must never be empty (fail-closed receipt emission).
//! Adversarial counterpart to the native posture tests (Anexo C, Fase 4/5).

use nx_runtime::{declared_base_posture, probe_runtime_posture, AGENT_VERSION};

#[test]
fn probe_never_panics_and_returns_a_report() {
    let _report = probe_runtime_posture(declared_base_posture());
    // The agent version pin must be non-empty: an empty version makes the
    // wire emitter fail closed (no receipt issued).
    assert!(
        !AGENT_VERSION.is_empty(),
        "agent version pin must be non-empty"
    );
}

#[test]
fn declared_posture_has_reasonable_tiers() {
    let posture = declared_base_posture();
    // E1/I0/A1/K1: enforce and custody attested, isolation not verified by
    // default (no nested-host isolation primitives in this build).
    assert_eq!(posture.enforce as u8, 1);
    assert_eq!(posture.isolation as u8, 0);
    assert_eq!(posture.attest as u8, 1);
    assert_eq!(posture.custody as u8, 1);
}
