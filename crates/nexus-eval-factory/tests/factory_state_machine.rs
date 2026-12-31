// SPDX-License-Identifier: Apache-2.0
//! Tests for `nexus-eval-factory` (`M7` / `E1`).

use nexus_eval_core::payloads::EvolutionDecision;
use nexus_eval_factory::{FactoryError, FactoryLimits, FactoryRun, FactoryState};
use tempfile::TempDir;

fn limits() -> FactoryLimits {
    FactoryLimits {
        max_tokens: 1000,
        max_cost_micro_usd: 500_000,
        max_wall_ms: 60_000,
        max_iterations: 3,
    }
}

#[test]
fn accepted_candidate_requires_human_approval_and_persists_cleanly() {
    let tmp = TempDir::new().unwrap();
    let state_path = tmp.path().join("factory-state.json");

    let mut run = FactoryRun::new("lin-1", "cand-1", limits());
    assert_eq!(run.advance().unwrap(), FactoryState::Diagnose);
    assert_eq!(run.advance().unwrap(), FactoryState::Propose);
    assert_eq!(run.advance().unwrap(), FactoryState::SealCandidate);

    // Cannot advance to Judge without sealed candidate receipt.
    assert!(matches!(
        run.advance(),
        Err(FactoryError::InvalidTransition { .. })
    ));
    run.set_candidate_receipt("rec-cand-1").unwrap();
    // Idempotent duplicate call succeeds.
    run.set_candidate_receipt("rec-cand-1").unwrap();
    // Conflicting receipt fails closed.
    assert!(run.set_candidate_receipt("rec-other").is_err());

    assert_eq!(run.advance().unwrap(), FactoryState::Judge);
    run.decision = Some(EvolutionDecision::Accepted);
    assert_eq!(run.advance().unwrap(), FactoryState::AwaitHuman);

    // Persist and resume mid-flight.
    run.save(&state_path).unwrap();
    let mut resumed = FactoryRun::load(&state_path).unwrap();
    assert_eq!(resumed.state, FactoryState::AwaitHuman);

    // Accepted candidate cannot complete without human approval receipt.
    assert!(matches!(
        resumed.advance(),
        Err(FactoryError::MissingHumanApproval)
    ));
    resumed.human_approval_receipt_id = Some("rec-human-ok".to_string());
    assert_eq!(resumed.advance().unwrap(), FactoryState::Done);
}

#[test]
fn rejected_candidate_skips_human_approval_and_finishes() {
    let mut run = FactoryRun::new("lin-1", "cand-rej", limits());
    run.advance().unwrap();
    run.advance().unwrap();
    run.advance().unwrap();
    run.set_candidate_receipt("rec-cand-2").unwrap();
    run.advance().unwrap();
    run.decision = Some(EvolutionDecision::Rejected);
    assert_eq!(run.advance().unwrap(), FactoryState::Done);
}

#[test]
fn budget_limit_halts_factory_cleanly() {
    let mut run = FactoryRun::new("lin-1", "cand-cap", limits());
    run.record_spend(600, 0, 0).unwrap();
    let err = run.record_spend(500, 0, 0).unwrap_err();
    assert!(matches!(err, FactoryError::LimitExhausted(_)));
    assert_eq!(run.state, FactoryState::Halted);
    assert!(run.advance().is_err());
}
