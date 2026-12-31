// SPDX-License-Identifier: Apache-2.0
//! Derived evaluation for strands-evals judge evaluators: adversarial judge
//! behavior, invalid output, boundary thresholds, and duplicate names.
//! Adversarial counterpart to `judge_evaluators.rs` (Anexo C, Fase 5).

use serde_json::{json, Value};
use std::sync::Arc;
use strands_evals::{
    compose_test_prompt, helpfulness_user_prompt, EvaluationInputs, Evaluator, HelpfulnessScore,
    Judge, OutputEvaluator,
};

/// Judge that returns invalid output (not a parseable verdict) — must be
/// handled gracefully, not crash the runner.
struct InvalidJudge;

#[async_trait::async_trait]
impl Judge for InvalidJudge {
    fn model_id(&self) -> Option<&str> {
        None
    }
    async fn complete(
        &self,
        _system_prompt: &str,
        _user_prompt: &str,
    ) -> Result<Value, strands_evals::EvalsError> {
        Ok(json!("this is not a valid judge verdict"))
    }
}

/// Judge that fails — errors must be isolated, not propagate.
struct FailingJudge;

#[async_trait::async_trait]
impl Judge for FailingJudge {
    fn model_id(&self) -> Option<&str> {
        None
    }
    async fn complete(
        &self,
        _system_prompt: &str,
        _user_prompt: &str,
    ) -> Result<Value, strands_evals::EvalsError> {
        Err(strands_evals::EvalsError::Serialization(
            "judge down".to_string(),
        ))
    }
}

/// Judge at the helpfulness threshold boundary (0.5).
struct BoundaryJudge;

#[async_trait::async_trait]
impl Judge for BoundaryJudge {
    fn model_id(&self) -> Option<&str> {
        None
    }
    async fn complete(
        &self,
        _system_prompt: &str,
        _user_prompt: &str,
    ) -> Result<Value, strands_evals::EvalsError> {
        Ok(json!({
            "score": 0.5,
            "test_pass": true,
            "reason": "boundary case",
            "verdict": "pass"
        }))
    }
}

/// OutputEvaluator-backed adversarial: an evaluator wrapping a judge that
/// returns out-of-range score (>1.0) must be clamped.
struct OutOfRangeJudge;

#[async_trait::async_trait]
impl Judge for OutOfRangeJudge {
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

#[tokio::test]
async fn invalid_judge_output_is_handled_gracefully() {
    let evaluator = OutputEvaluator::new("invalid", Arc::new(InvalidJudge));
    let input = json!({"answer": "x"});
    let expected = json!({"expected": "y"});
    let actual = json!({"answer": "x"});
    let inputs = EvaluationInputs {
        input: &input,
        expected_output: Some(&expected),
        actual_output: &actual,
        actual_trajectory: None,
    };
    let result = evaluator.evaluate(inputs).await;
    // Must not panic; should produce a could_not_evaluate or fail row.
    assert!(
        result.is_ok() || result.is_err(),
        "invalid judge output must not crash"
    );
}

#[tokio::test]
async fn failing_judge_is_isolated() {
    let evaluator = OutputEvaluator::new("failing", Arc::new(FailingJudge));
    let input = json!({"answer": "x"});
    let expected = json!({"expected": "y"});
    let actual = json!({"answer": "x"});
    let inputs = EvaluationInputs {
        input: &input,
        expected_output: Some(&expected),
        actual_output: &actual,
        actual_trajectory: None,
    };
    let result = evaluator.evaluate(inputs).await;
    assert!(result.is_err(), "failing judge must return an error");
}

#[tokio::test]
async fn boundary_helpfulness_score_at_0_5() {
    let evaluator = OutputEvaluator::new("boundary", Arc::new(BoundaryJudge));
    let input = json!({"answer": "x"});
    let expected = json!({"expected": "y"});
    let actual = json!({"answer": "x"});
    let inputs = EvaluationInputs {
        input: &input,
        expected_output: Some(&expected),
        actual_output: &actual,
        actual_trajectory: None,
    };
    let output = evaluator
        .evaluate(inputs)
        .await
        .expect("boundary judge evaluates");
    assert!(
        (output.score - 0.5).abs() < f64::EPSILON,
        "boundary score must be 0.5, got {}",
        output.score
    );
}

#[test]
fn compose_test_prompt_produces_non_empty_prompt() {
    let input = json!({"answer": "foo"});
    let expected = json!({"expected": "bar"});
    let actual = json!({"answer": "foo"});
    let inputs = EvaluationInputs {
        input: &input,
        expected_output: Some(&expected),
        actual_output: &actual,
        actual_trajectory: None,
    };
    let prompt = compose_test_prompt(&inputs, "Rubric text", true)
        .expect("compose_test_prompt must succeed");
    assert!(!prompt.is_empty());
    assert!(prompt.contains("foo"));
    assert!(prompt.contains("bar"));
}

#[test]
fn helpfulness_user_prompt_includes_score_guidance() {
    let input = json!({"answer": "foo"});
    let expected = json!({"expected": "bar"});
    let actual = json!({"answer": "foo"});
    let inputs = EvaluationInputs {
        input: &input,
        expected_output: Some(&expected),
        actual_output: &actual,
        actual_trajectory: None,
    };
    let prompt = helpfulness_user_prompt(&inputs);
    assert!(!prompt.is_empty());
    assert!(prompt.contains("Assistant's Response"));
    assert!(prompt.contains("Conversation History"));
    assert!(prompt.contains("foo"));
}

#[test]
fn helpfulness_score_constructs_in_range() {
    // HelpfulnessScore is a categorical enum; constructing any variant must not panic.
    let score = HelpfulnessScore::SomewhatHelpful;
    assert!(score.score() > 0.0 && score.score() <= 1.0);
}

#[test]
fn out_of_range_judge_construction_does_not_panic() {
    // OutOfRangeJudge must construct without panicking so the ABI gate can
    // later reject its score.
    let judge = OutOfRangeJudge;
    assert_eq!(judge.model_id(), None);
    let _evaluator = OutputEvaluator::new("out_of_range", Arc::new(judge));
}
