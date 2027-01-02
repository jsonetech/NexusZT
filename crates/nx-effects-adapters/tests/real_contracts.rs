//! SOLO compila con --features real-wiring. FALLA (unimplemented!) hasta que
//! WIRE-1..7 estén completos. Cuando pasa en verde: la suite prueba el producto.
//! Gate: cargo test -p nx-effects-adapters --features real-wiring -- --include-ignored
#![cfg(feature = "real-wiring")]
use nx_effects::contract::run_quorum_contract;
use nx_effects_adapters::{assurance::AssuranceBridge, wiring::*};
use serde_json::json;

#[test]
#[ignore = "WIRE-1/2/3 pendiente"]
fn real_acp_seals_monotonic_and_verifiable() {
    let mut sealer = acp_wiring::sealer_from_env();
    let a = sealer.seal(&json!({"kind":"probe","n":1})).unwrap();
    let b = sealer.seal(&json!({"kind":"probe","n":2})).unwrap();
    assert_eq!(b.tree_size, a.tree_size + 1);
    assert_eq!(sealer.head().0, b.tree_size);
    // Verificación externa (paso manual del gate, no aquí):
    // exportar el bundle y `verify-d2` en los 7 clientes ⇒ exit 0 (WI-11/AF-19).
}

#[test]
#[ignore = "WIRE-4/5 pendiente"]
fn real_signer_double_verify() {
    let t = signer_wiring::trust_from_env();
    // Fixture producida por el firmador REAL del producto (ruta por env).
    let msg = std::fs::read(std::env::var("NX_FIXTURE_MSG").unwrap()).unwrap();
    let env = std::fs::read_to_string(std::env::var("NX_FIXTURE_SIG").unwrap()).unwrap();
    let kid = std::env::var("NX_FIXTURE_KEY_ID").unwrap();
    assert!(t.verify(&kid, &msg, env.trim()));
    assert!(!t.verify(&kid, b"mensaje-distinto", env.trim()));
}

#[test]
#[ignore = "WIRE-6/7 pendiente"]
fn real_assurance_passes_contract() {
    let bridge = AssuranceBridge(assurance_wiring::upstream());
    run_quorum_contract(bridge.decide_fn());
    // + ejecutar el proptest diferencial y el precedence_report contra el real.
}
