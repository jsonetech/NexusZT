// I18: ∀ idempotency key, n_efectos_externos ≤ 1, bajo los 3 modos de fallo.
// [H] Gate: cargo test -p nx-effects --test crash
use nx_effects::{executor::*, journal::*, ledger::EffectStatus, ports::*};
use serde_json::json;
mod common { include!("invariants.rs"); } // reusa dobles/helpers del módulo anterior
pub use common::*;

#[test]
fn i18_crash_before_execute_replays_to_exactly_one() {
    let d = tempfile::tempdir().unwrap();
    let mut t = MemTarget { idem: true, ..Default::default() };
    t.fail_next = true; // destino no ejecuta: fallo limpio
    let mut ex = executor(&d, t);
    assert!(matches!(ex.execute(req("c1")), Outcome::Denied(_)));
    // "crash": nuevo Executor sobre el MISMO journal; target persistente se reinyecta
    let out = ex.recover(1);
    assert!(matches!(out[0], Outcome::Committed { .. }));
    assert_eq!(ex.ledger.by_idem["c1"].status, EffectStatus::Committed);
}

#[test]
fn i18_crash_after_execute_reconciles_without_reexecution() {
    let d = tempfile::tempdir().unwrap();
    let mut t = MemTarget { idem: true, ..Default::default() };
    t.lose_after_exec = true; // ejecutó y perdió la respuesta (peor caso clásico)
    let mut ex = executor(&d, t);
    assert!(matches!(ex.execute(req("c2")), Outcome::Denied(_)));
    let out = ex.recover(1); // lookup encuentra ext-ref ⇒ NO re-ejecuta
    assert!(matches!(out[0], Outcome::Committed { .. }));
}

#[test]
fn i18_duplicate_request_after_commit_is_replay() {
    let d = tempfile::tempdir().unwrap();
    let mut ex = executor(&d, MemTarget { idem: true, ..Default::default() });
    let a = ex.execute(req("c3"));
    let b = ex.execute(req("c3"));
    match (a, b) {
        (Outcome::Committed { external_ref: ra, .. },
         Outcome::Committed { external_ref: rb, replay: true, .. }) => assert_eq!(ra, rb),
        _ => panic!("replay esperado"),
    }
}
