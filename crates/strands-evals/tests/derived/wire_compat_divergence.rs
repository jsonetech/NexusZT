// SPDX-License-Identifier: Apache-2.0
//! Derived evaluation for strands-evals wire compatibility: detect
//! divergences between the Rust implementation and the Python ground truth
//! (strands-agents/evals v1.14.0). Reports semantic differences.
//! Adversarial counterpart to `wire_compat.rs` (Anexo C, Fase 5).

use std::sync::Arc;

use serde_json::{json, Value};
use strands_evals::{
    all_could_not_evaluate, is_builtin_evaluator, mean_scorable, Case, Contains, Equals,
    EvaluationInputs, EvaluationOutput, Evaluator, Judge, OutputEvaluator, BUILTIN_EVALUATOR_TYPES,
};

#[test]
fn builtin_registry_has_exactly_34_names_no_synthetic_fixtures() {
    // The Python registry has exactly 34 built-in evaluator names.
    assert_eq!(BUILTIN_EVALUATOR_TYPES.len(), 34);
    // Synthetic UI-fixture names must never appear in the Rust registry.
    for synthetic in [
        "ToolTrajectoryEvaluator",
        "RubricEvaluator",
        "FakeEvaluator",
    ] {
        assert!(
            !is_builtin_evaluator(synthetic),
            "{synthetic} must not be a builtin"
        );
        assert!(
            !BUILTIN_EVALUATOR_TYPES.contains(&synthetic),
            "{synthetic} must not be in the registry list"
        );
    }
}

#[test]
fn wire_case_round_trip_preserves_null_fields() {
    // Every Case serializes all 9 wire fields including nulls, matching
    // pydantic model_dump. A divergence here breaks Python interop.
    let case: Case<Value, Value> = Case::new(json!("What is 2+2?"));
    let value = serde_json::to_value(&case).expect("case serializes");
    let obj = value.as_object().expect("case is an object");
    for key in [
        "name",
        "session_id",
        "input",
        "expected_output",
        "expected_assertion",
        "expected_trajectory",
        "expected_interactions",
        "expected_environment_state",
        "metadata",
    ] {
        assert!(
            obj.contains_key(key),
            "wire field {key} must be present even when null"
        );
    }
}

#[test]
fn mean_scorable_excludes_could_not_evaluate() {
    // mean_scorable must ignore could_not_evaluate rows (Python parity).
    let outputs = vec![
        EvaluationOutput::pass(1.0),
        EvaluationOutput::fail(0.0, "context_window_exceeded".to_string()),
        EvaluationOutput::could_not_evaluate("context_window_exceeded".to_string()),
    ];
    let mean = mean_scorable(&outputs).unwrap_or(0.0);
    assert!(
        (mean - 0.5).abs() < f64::EPSILON,
        "mean of scorable outputs [1.0, 0.0] must be 0.5, got {mean:?}"
    );
}

#[test]
fn all_could_not_evaluate_returns_true_only_when_all_fail() {
    let all_fail = vec![
        EvaluationOutput::could_not_evaluate("a".to_string()),
        EvaluationOutput::could_not_evaluate("b".to_string()),
    ];
    let mixed = vec![
        EvaluationOutput::pass(1.0),
        EvaluationOutput::could_not_evaluate("a".to_string()),
    ];
    assert!(all_could_not_evaluate(&all_fail));
    assert!(!all_could_not_evaluate(&mixed));
}

#[test]
fn evaluator_type_names_match_python_registry() {
    // Names that exist in Python strands-agents/evals must exist in Rust.
    for expected in [
        "Equals",
        "Contains",
        "OutputEvaluator",
        "TypedRubricEvaluator",
        "Cascade",
    ] {
        assert!(
            is_builtin_evaluator(expected),
            "{expected} must be a builtin evaluator for wire parity"
        );
    }
}

#[tokio::test]
async fn equals_evaluator_case_sensitive_divergence() {
    // Equals with case_sensitive=true must treat "Paris" != "paris".
    let evaluator = Equals::new("Paris", true);
    let input_pass = json!("Paris");
    let expected_pass = json!("Paris");
    let actual_pass = json!("Paris");
    let inputs_pass = EvaluationInputs {
        input: &input_pass,
        expected_output: Some(&expected_pass),
        actual_output: &actual_pass,
        actual_trajectory: None,
    };
    let input_fail = json!("paris");
    let expected_fail = json!("Paris");
    let actual_fail = json!("paris");
    let inputs_fail = EvaluationInputs {
        input: &input_fail,
        expected_output: Some(&expected_fail),
        actual_output: &actual_fail,
        actual_trajectory: None,
    };
    let pass = evaluator
        .evaluate(inputs_pass)
        .await
        .expect("evaluate passes");
    let fail = evaluator
        .evaluate(inputs_fail)
        .await
        .expect("evaluate passes");
    assert!(pass.score > 0.0, "exact match must score > 0");
    assert!(fail.score == 0.0, "case mismatch must score 0");
}

#[tokio::test]
async fn contains_evaluator_substring_matches() {
    let evaluator = Contains::new("aris", true);
    let input = json!("What is the capital of France? Paris.");
    let expected = json!("Paris");
    let actual = json!("What is the capital of France? Paris.");
    let inputs = EvaluationInputs {
        input: &input,
        expected_output: Some(&expected),
        actual_output: &actual,
        actual_trajectory: None,
    };
    let output = evaluator.evaluate(inputs).await.expect("evaluate passes");
    assert!(output.score > 0.0, "substring match must score > 0");
}

#[test]
fn out_of_range_judge_construction_does_not_panic() {
    // OutOfRangeJudge must construct without panicking so the ABI gate can
    // later reject its score.
    struct OutOfRangeJudge;
    #[async_trait::async_trait]
    impl strands_evals::Judge for OutOfRangeJudge {
        fn model_id(&self) -> Option<&str> {
            None
        }
        async fn complete(
            &self,
            _system_prompt: &str,
            _user_prompt: &str,
        ) -> Result<Value, strands_evals::EvalsError> {
            Ok(json!({"score": 1.5, "reason": "out of range", "verdict": "pass"}))
        }
    }
    let judge = OutOfRangeJudge;
    assert_eq!(judge.model_id(), None);
    let _evaluator = OutputEvaluator::new("out_of_range", Arc::new(judge));
}
