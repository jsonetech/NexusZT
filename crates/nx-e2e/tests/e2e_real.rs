//! C2: production evidence gate. Deliberately kept distinct from
//! `e2e_mandate.rs` (doubles). When this test passes with a real probe, a real
//! mint, real A0 adapters, and the real ceremony, "evidence at both ends" is
//! [V] rather than a design claim. Until then it stays `#[ignore]` and refuses
//! to claim production evidence.

#![cfg(feature = "real-wiring")]

use std::path::Path;

#[test]
#[ignore = "requires WIRE-1..11 + oracle probe + real ceremony; see docs/specs/e2e-evidence-gate.md"]
fn e2e_real_mint_to_verify_d2_seven_languages() {
    let probe = Path::new("audit/d2_layout.json");
    let layout = nx_evidence_export::NoteLayout::load(probe)
        .expect("PROBE pending: refusing to export a bundle without an oracle-verified layout");
    assert!(layout.verified);

    // Real wiring steps pending (Block 3 / T3.4):
    // 1. real mint (WebAuthn + DoubleSigner) — WIRE-8..11
    // 2. A0 with real adapters — WIRE-1..7
    // 3. real quorum ceremony -> >=2 distinct operators (ADR-0001/0002)
    // 4. export with schema learned from an accepted vector
    // 5. tools/e2e/run_e2e.sh invokes verify-d2 on 7 clients and requires exit 0
    panic!(
        "PRODUCTION EVIDENCE UNAVAILABLE: WIRE-1..11 and real ceremony are not wired; L4 deferred"
    );
}
