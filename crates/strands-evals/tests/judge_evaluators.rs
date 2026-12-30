// SPDX-License-Identifier: Apache-2.0

//! Judge-evaluator tests: mock-judge transport, wire form, and the
//! versioned helpfulness metric pattern.

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use serde_json::{json, Value};
use strands_evals::{
    compose_test_prompt, helpfulness_user_prompt, EvaluationInputs, Evaluator,
    HelpfulnessEvaluator, HelpfulnessScore, Judge, OutputEvaluator, HELPFULNESS_V0_SYSTEM_PROMPT,
    JUDGE_OUTPUT_TEMPLATE,
};

/// Mock judge that returns a canned structured response and records prompts.
struct MockJudge {
    response: Value,
    model_id: Option<String>,
    calls: Mutex<Vec<(String, String)>>,
}

impl MockJudge {
    fn new(response: Value) -> Arc<Self> {
        Arc::new(Self {
            response,
            model_id: None,
            calls: Mutex::new(Vec::new()),
        })
    }

    fn with_model_id(response: Value, model_id: &str) -> Arc<Self> {
        Arc::new(Self {
            response,
            model_id: Some(model_id.to_string()),
            calls: Mutex::new(Vec::new()),
        })
    }

    fn calls(&self) -> Vec<(String, String)> {
        self.calls.lock().unwrap().clone()
    }
}

#[async_trait]
impl Judge for MockJudge {
    fn model_id(&self) -> Option<&str> {
        self.model_id.as_deref()
    }

    async fn complete(
        &self,
        system_prompt: &str,
        user_prompt: &str,
    ) -> Result<Value, strands_evals::EvalsError> {
        self.calls
            .lock()
            .unwrap()
            .push((system_prompt.to_string(), user_prompt.to_string()));
        Ok(self.response.clone())
    }
}

/// Mock judge whose transport always fails.
struct FailingJudge;

#[async_trait]
impl Judge for FailingJudge {
    async fn complete(
        &self,
        _system_prompt: &str,
        _user_prompt: &str,
    ) -> Result<Value, strands_evals::EvalsError> {
        Err(strands_evals::EvalsError::Serialization(
            "judge transport unavailable".to_string(),
        ))
    }
}

fn inputs<'a>(
    input: &'a Value,
    expected: Option<&'a Value>,
    actual: &'a Value,
) -> EvaluationInputs<'a> {
    EvaluationInputs {
        input,
        expected_output: expected,
        actual_output: actual,
        actual_trajectory: None,
    }
}

fn pass_response() -> Value {
    json!({"reason": "meets the rubric", "test_pass": true, "score": 1.0})
}

#[tokio::test]
async fn output_evaluator_pass_path() {
    let judge = MockJudge::new(pass_response());
    let evaluator = OutputEvaluator::new("professional greeting", judge.clone());
    let input = json!("Hi");
    let actual = json!("Hello world!");
    let out = evaluator
        .evaluate(inputs(&input, None, &actual))
        .await
        .unwrap();
    assert_eq!(out.score, 1.0);
    assert!(out.test_pass);
    assert_eq!(out.reason.as_deref(), Some("meets the rubric"));
    assert!(out.label.is_none());
    let calls = judge.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].0, JUDGE_OUTPUT_TEMPLATE);
    assert!(calls[0].1.contains("<Output>Hello world!</Output>"));
    assert!(calls[0]
        .1
        .contains("<Rubric>professional greeting</Rubric>"));
}

#[tokio::test]
async fn output_evaluator_lenient_pass_key() {
    let judge = MockJudge::new(json!({"reason": "wrong", "pass": false, "score": 0.0}));
    let evaluator = OutputEvaluator::new("math", judge);
    let input = json!("2+2?");
    let actual = json!("5");
    let out = evaluator
        .evaluate(inputs(&input, None, &actual))
        .await
        .unwrap();
    assert!(!out.test_pass);
    assert_eq!(out.score, 0.0);
}

#[tokio::test]
async fn output_evaluator_malformed_judge_response_is_err() {
    let judge = MockJudge::new(json!({"reason": "no score or verdict"}));
    let evaluator = OutputEvaluator::new("rubric", judge);
    let input = json!("x");
    let actual = json!("y");
    assert!(evaluator
        .evaluate(inputs(&input, None, &actual))
        .await
        .is_err());
}

#[tokio::test]
async fn output_evaluator_judge_transport_error_propagates() {
    let evaluator = OutputEvaluator::new("rubric", Arc::new(FailingJudge));
    let input = json!("x");
    let actual = json!("y");
    assert!(evaluator
        .evaluate(inputs(&input, None, &actual))
        .await
        .is_err());
}

#[tokio::test]
async fn output_evaluator_to_wire_minimal_omits_defaults() {
    let evaluator = OutputEvaluator::new("rubric text", MockJudge::new(pass_response()));
    let wire = evaluator.to_wire();
    assert_eq!(
        wire,
        json!({"evaluator_type": "OutputEvaluator", "rubric": "rubric text"})
    );
}

#[tokio::test]
async fn output_evaluator_to_wire_includes_non_defaults() {
    let judge = MockJudge::with_model_id(pass_response(), "global.anthropic.claude-sonnet-4-6");
    let evaluator = OutputEvaluator::new("rubric text", judge)
        .with_system_prompt("custom system")
        .with_include_inputs(false)
        .with_name("greeting-judge");
    let wire = evaluator.to_wire();
    assert_eq!(wire["evaluator_type"], json!("OutputEvaluator"));
    assert_eq!(wire["rubric"], json!("rubric text"));
    assert_eq!(
        wire["model_id"],
        json!("global.anthropic.claude-sonnet-4-6")
    );
    assert_eq!(wire["system_prompt"], json!("custom system"));
    assert_eq!(wire["include_inputs"], json!(false));
    assert_eq!(wire["name"], json!("greeting-judge"));
}

#[tokio::test]
async fn output_evaluator_include_inputs_toggle_reaches_prompt() {
    let judge = MockJudge::new(pass_response());
    let evaluator = OutputEvaluator::new("rubric", judge.clone()).with_include_inputs(false);
    let input = json!("secret input");
    let actual = json!("answer");
    evaluator
        .evaluate(inputs(&input, None, &actual))
        .await
        .unwrap();
    let calls = judge.calls();
    assert!(!calls[0].1.contains("secret input"));
    assert!(!calls[0].1.contains("<Input>"));
}

#[test]
fn compose_test_prompt_exact_shape() {
    let input = json!("question");
    let expected = json!("expected");
    let actual = json!("answer");
    let prompt =
        compose_test_prompt(&inputs(&input, Some(&expected), &actual), "rubric", true).unwrap();
    assert_eq!(
        prompt,
        "Evaluate this singular test case. THE FINAL SCORE MUST BE A DECIMAL BETWEEN 0.0 AND 1.0 (NOT 0 to 10 OR 0 to 100). \n<Input>question</Input>\n<Output>answer</Output>\n<ExpectedOutput>expected</ExpectedOutput>\n<Rubric>rubric</Rubric>"
    );
}

#[test]
fn helpfulness_user_prompt_shape() {
    let input = json!("question");
    let actual = json!("answer");
    let trajectory = json!([{"role": "user"}]);
    let mut owned = inputs(&input, None, &actual);
    owned.actual_trajectory = Some(&trajectory);
    let prompt = helpfulness_user_prompt(&owned);
    assert!(prompt.starts_with("# Conversation History:\n"));
    assert!(prompt.contains("# Assistant's Response:\nanswer"));
    let without = helpfulness_user_prompt(&inputs(&input, None, &actual));
    assert!(without.contains("(no trajectory provided)"));
}

#[test]
fn helpfulness_score_mapping_round_trip() {
    let expected = [
        ("Not helpful at all", 0.0),
        ("Very unhelpful", 0.167),
        ("Somewhat unhelpful", 0.333),
        ("Neutral/Mixed", 0.5),
        ("Somewhat helpful", 0.667),
        ("Very helpful", 0.833),
        ("Above and beyond", 1.0),
    ];
    assert_eq!(HelpfulnessScore::ALL.len(), expected.len());
    for (label, score) in expected {
        let variant =
            HelpfulnessScore::from_label(label).unwrap_or_else(|| panic!("missing label {label}"));
        assert_eq!(variant.label(), label);
        assert!((variant.score() - score).abs() < f64::EPSILON);
    }
    assert!(HelpfulnessScore::from_label("Unknown").is_none());
}

#[tokio::test]
async fn helpfulness_pass_threshold_and_label() {
    // Neutral/Mixed (0.5) passes; Somewhat unhelpful (0.333) fails.
    for (label, passes) in [
        ("Neutral/Mixed", true),
        ("Somewhat helpful", true),
        ("Somewhat unhelpful", false),
        ("Above and beyond", true),
    ] {
        let judge = MockJudge::new(json!({"reasoning": "because", "score": label}));
        let evaluator = HelpfulnessEvaluator::new(judge.clone());
        let input = json!("q");
        let actual = json!("a");
        let out = evaluator
            .evaluate(inputs(&input, None, &actual))
            .await
            .unwrap();
        let variant = HelpfulnessScore::from_label(label).unwrap();
        assert_eq!(out.score, variant.score());
        assert_eq!(out.test_pass, passes);
        assert_eq!(out.reason.as_deref(), Some("because"));
        assert_eq!(out.label.as_deref(), Some(label));
        let calls = judge.calls();
        assert_eq!(calls[0].0, HELPFULNESS_V0_SYSTEM_PROMPT);
    }
}

#[tokio::test]
async fn helpfulness_unknown_version_is_err() {
    let evaluator = HelpfulnessEvaluator::new(MockJudge::new(
        json!({"reasoning": "x", "score": "Neutral/Mixed"}),
    ))
    .with_version("v9");
    let input = json!("q");
    let actual = json!("a");
    assert!(evaluator
        .evaluate(inputs(&input, None, &actual))
        .await
        .is_err());
}

#[tokio::test]
async fn helpfulness_malformed_rating_is_err() {
    let evaluator = HelpfulnessEvaluator::new(MockJudge::new(json!({"score": "Not a category"})));
    let input = json!("q");
    let actual = json!("a");
    assert!(evaluator
        .evaluate(inputs(&input, None, &actual))
        .await
        .is_err());

    let evaluator = HelpfulnessEvaluator::new(MockJudge::new(json!({"reasoning": "no score"})));
    assert!(evaluator
        .evaluate(inputs(&input, None, &actual))
        .await
        .is_err());
}

#[test]
fn helpfulness_to_wire_version_rules() {
    let default = HelpfulnessEvaluator::new(MockJudge::new(json!({})));
    let wire = default.to_wire();
    assert_eq!(wire, json!({"evaluator_type": "HelpfulnessEvaluator"}));
    assert!(wire.get("version").is_none());

    let versioned = HelpfulnessEvaluator::new(MockJudge::new(json!({}))).with_version("v1");
    let wire = versioned.to_wire();
    assert_eq!(wire["version"], json!("v1"));
}
