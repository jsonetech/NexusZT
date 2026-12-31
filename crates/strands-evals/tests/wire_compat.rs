// SPDX-License-Identifier: Apache-2.0
// Wire-compatibility tests for the strands-evals skeleton (SS-3 / SS-4).
//
// Registry-valid evaluator names only (OutputEvaluator / Equals / Contains).
// The synthetic UI-fixture names ToolTrajectoryEvaluator and RubricEvaluator
// are NOT part of the Strands evaluator registry and must never appear as
// golden fixtures here.

use serde_json::{json, Value};
use strands_evals::{
    all_could_not_evaluate, is_builtin_evaluator, mean_scorable, Case, Contains, Equals,
    EvalsError, EvaluationOutput, Evaluator, Experiment, BUILTIN_EVALUATOR_TYPES,
};

const SAMPLE_EXPERIMENT: &str = r#"{
  "cases": [
    {
      "name": "capital",
      "session_id": "11111111-1111-1111-1111-111111111111",
      "input": "What is the capital of France?",
      "expected_output": "Paris",
      "expected_assertion": null,
      "expected_trajectory": null,
      "expected_interactions": null,
      "expected_environment_state": null,
      "metadata": null
    }
  ],
  "evaluators": [
    { "evaluator_type": "Equals", "value": "Paris", "case_sensitive": true },
    { "evaluator_type": "Contains", "value": "aris" }
  ]
}"#;

#[test]
fn builtin_registry_has_34_valid_names() {
    assert_eq!(BUILTIN_EVALUATOR_TYPES.len(), 34);
    for name in [
        "OutputEvaluator",
        "Equals",
        "Contains",
        "TypedRubricEvaluator",
        "Cascade",
    ] {
        assert!(is_builtin_evaluator(name), "{name} must be a builtin");
    }
    // Synthetic UI-fixture names are NOT registry-valid.
    assert!(!is_builtin_evaluator("ToolTrajectoryEvaluator"));
    assert!(!is_builtin_evaluator("RubricEvaluator"));
    assert!(!BUILTIN_EVALUATOR_TYPES.contains(&"ToolTrajectoryEvaluator"));
    assert!(!BUILTIN_EVALUATOR_TYPES.contains(&"RubricEvaluator"));
}

#[test]
fn case_serializes_all_fields_including_nulls() {
    let case: Case<Value, Value> = Case::new(json!("What is the capital of France?"));
    let value = serde_json::to_value(&case).unwrap();
    let obj = value.as_object().unwrap();
    // All 9 wire fields present (nulls included), matching pydantic model_dump.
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
        assert!(obj.contains_key(key), "missing wire field {key}");
    }
    assert!(obj["name"].is_null());
    assert!(obj["expected_output"].is_null());
    assert!(obj["metadata"].is_null());
    assert_eq!(obj["input"], json!("What is the capital of France?"));
}

#[test]
fn case_new_generates_uuid_session_id() {
    let a: Case<Value, Value> = Case::new(json!("x"));
    let b: Case<Value, Value> = Case::new(json!("x"));
    assert_ne!(a.session_id, b.session_id);
    assert_eq!(a.session_id.len(), 36); // UUID4 string form (8-4-4-4-12)
}

#[test]
fn case_from_json_value_fills_empty_session_id() {
    let raw = json!({ "input": "hi" });
    let case: Case<Value, Value> = Case::from_json_value(raw).unwrap();
    assert_eq!(case.session_id.len(), 36);
    assert_eq!(case.input, json!("hi"));
}

#[test]
fn experiment_round_trip_preserves_semantics() {
    let exp = Experiment::from_json_str(SAMPLE_EXPERIMENT).unwrap();
    assert_eq!(exp.cases.len(), 1);
    assert_eq!(exp.evaluators.len(), 2);
    let serialized = exp.to_json_string().unwrap();
    let reparsed = Experiment::from_json_str(&serialized).unwrap();
    assert_eq!(reparsed.to_json_value(), exp.to_json_value());
    assert_eq!(
        reparsed.cases[0].input,
        json!("What is the capital of France?")
    );
    assert_eq!(reparsed.evaluators[0]["evaluator_type"], json!("Equals"));
}

#[test]
fn experiment_ignores_unknown_top_level_keys() {
    let raw = json!({
        "cases": [ { "input": "x" } ],
        "evaluators": [ { "evaluator_type": "Equals", "value": "x" } ],
        "version": "9.9",
        "created_at": "2026-01-01"
    });
    let exp = Experiment::from_json_value(raw).unwrap();
    assert_eq!(exp.cases.len(), 1);
}

#[test]
fn experiment_missing_cases_key_is_missing_key_error() {
    let raw = json!({ "evaluators": [] });
    let err = Experiment::from_json_value(raw).unwrap_err();
    assert!(
        matches!(err, EvalsError::MissingKey(_)),
        "expected MissingKey, got {err:?}"
    );
}

#[test]
fn experiment_to_json_string_is_two_space_indent_no_trailing_newline() {
    let exp = Experiment::from_json_str(SAMPLE_EXPERIMENT).unwrap();
    let s = exp.to_json_string().unwrap();
    assert!(!s.ends_with('\n'), "must not have trailing newline");
    assert!(s.contains("\n  "), "must use 2-space indent");
    // First top-level key is cases, second is evaluators.
    assert!(s.find("\"cases\"").unwrap() < s.find("\"evaluators\"").unwrap());
}

#[test]
fn not_applicable_rows_excluded_from_mean() {
    let outputs = vec![
        EvaluationOutput::pass(1.0),
        EvaluationOutput::not_applicable(),
        EvaluationOutput::pass(0.5),
    ];
    assert_eq!(mean_scorable(&outputs), Some(0.75));
    assert!(!all_could_not_evaluate(&outputs));
}

#[test]
fn could_not_evaluate_detection() {
    let out = EvaluationOutput::could_not_evaluate("judge_context_window_exceeded");
    assert!(out.is_not_applicable());
    assert!(out.is_could_not_evaluate());
    assert!(!out.counts_toward_mean());
    let single = [out];
    assert!(all_could_not_evaluate(&single));
    assert_eq!(mean_scorable(&single), None);
}

#[test]
fn equals_to_wire_never_emits_case_sensitive() {
    let eq = Equals::new(json!("Paris"), true);
    let wire = eq.to_wire();
    assert_eq!(wire["evaluator_type"], json!("Equals"));
    assert_eq!(wire["value"], json!("Paris"));
    assert!(wire.get("case_sensitive").is_none());

    // Upstream Strands Evals 1.14.0 rejects `case_sensitive` with TypeError (C2).
    let eq_cs = Equals::new(json!("Paris"), false);
    let wire_cs = eq_cs.to_wire();
    assert!(wire_cs.get("case_sensitive").is_none());
}

#[test]
fn evaluation_output_always_serializes_nullable_fields() {
    let out = EvaluationOutput::pass(1.0);
    let json = serde_json::to_value(&out).expect("serialize");
    let obj = json.as_object().expect("object");
    assert!(obj.contains_key("reason"));
    assert!(obj.contains_key("label"));
    assert!(obj.contains_key("metadata"));
    assert_eq!(obj["reason"], json!(null));
    assert_eq!(obj["label"], json!(null));
    assert_eq!(obj["metadata"], json!(null));
}

#[test]
fn experiment_to_json_string_emits_cases_before_evaluators() {
    let exp = Experiment::new(vec![], vec![json!({"evaluator_type": "Equals", "value": "x"})]);
    let s = exp.to_json_string().expect("serialize");
    let cases_pos = s.find("\"cases\"").expect("cases key");
    let evals_pos = s.find("\"evaluators\"").expect("evaluators key");
    assert!(cases_pos < evals_pos, "cases must precede evaluators");
}

#[test]
fn contains_to_wire_shape() {
    let c = Contains::new(json!("aris"), true);
    let wire = c.to_wire();
    assert_eq!(wire["evaluator_type"], json!("Contains"));
    assert_eq!(wire["value"], json!("aris"));
    assert!(wire.get("case_sensitive").is_none());
}
