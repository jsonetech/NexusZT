// SPDX-License-Identifier: Apache-2.0

//! Async `evaluate()` tests (Phase 2, WU1): exercise the `Evaluator`
//! trait under the tokio runtime the way the experiment runner will,
//! including shared-`Arc` concurrent use across spawned tasks.

use serde_json::{json, Value};
use strands_evals::{Contains, Equals, EvaluationInputs, EvaluationOutput, Evaluator};

/// Evaluate `actual` with `ev`, using an empty case input and an optional
/// expected output. All borrowed values are owned by this frame so the
/// borrows live for the whole `await`.
async fn eval_with(ev: &dyn Evaluator, actual: Value, expected: Option<Value>) -> EvaluationOutput {
    let empty = json!({});
    let inputs = EvaluationInputs {
        input: &empty,
        expected_output: expected.as_ref(),
        actual_output: &actual,
        actual_trajectory: None,
    };
    ev.evaluate(inputs).await.expect("evaluation failed")
}

#[tokio::test]
async fn equals_passes_on_exact_match() {
    let out = eval_with(
        &Equals::new("hello", true),
        json!("hello"),
        Some(json!("hello")),
    )
    .await;
    assert!(out.test_pass);
    assert!((out.score - 1.0).abs() < f64::EPSILON);
    assert!(out.reason.is_none());
}

#[tokio::test]
async fn equals_fails_on_mismatch_with_reason() {
    let out = eval_with(
        &Equals::new("hello", true),
        json!("world"),
        Some(json!("hello")),
    )
    .await;
    assert!(!out.test_pass);
    assert_eq!(out.score, 0.0);
    assert_eq!(
        out.reason.as_deref(),
        Some("actual output does not equal expected value")
    );
}

#[tokio::test]
async fn equals_case_insensitive_match() {
    let out = eval_with(
        &Equals::new("Hello World", false),
        json!("hello world"),
        None,
    )
    .await;
    assert!(out.test_pass);
}

#[tokio::test]
async fn equals_case_sensitive_rejects_case_diff() {
    let out = eval_with(&Equals::new("Hello", true), json!("hello"), None).await;
    assert!(!out.test_pass);
}

#[tokio::test]
async fn equals_compares_non_string_values_structurally() {
    let ev = Equals::new(json!(42), true);
    let out = eval_with(&ev, json!(42), None).await;
    assert!(out.test_pass);
    // A string never equals a number, even with the same digits.
    let out = eval_with(&ev, json!("42"), None).await;
    assert!(!out.test_pass);
}

#[tokio::test]
async fn contains_string_substring() {
    let out = eval_with(&Contains::new("world", true), json!("hello world"), None).await;
    assert!(out.test_pass);
}

#[tokio::test]
async fn contains_case_insensitive_substring() {
    let out = eval_with(&Contains::new("WORLD", false), json!("hello world"), None).await;
    assert!(out.test_pass);
    // Case-sensitive mode rejects the same pair.
    let out = eval_with(&Contains::new("WORLD", true), json!("hello world"), None).await;
    assert!(!out.test_pass);
}

#[tokio::test]
async fn contains_fails_when_absent() {
    let out = eval_with(&Contains::new("xyz", true), json!("hello world"), None).await;
    assert!(!out.test_pass);
    assert_eq!(out.score, 0.0);
    assert_eq!(
        out.reason.as_deref(),
        Some("actual output does not contain expected value")
    );
}

#[tokio::test]
async fn contains_array_membership() {
    let ev = Contains::new(json!("b"), true);
    let out = eval_with(&ev, json!(["a", "b", "c"]), None).await;
    assert!(out.test_pass);
    let out = eval_with(&ev, json!(["a", "c"]), None).await;
    assert!(!out.test_pass);
}

#[tokio::test]
async fn evaluator_runs_concurrently_under_shared_arc() {
    // The runner holds evaluators as `Arc<dyn Evaluator>` and evaluates
    // cases with bounded concurrency; prove the trait object is usable
    // from multiple spawned tasks at once.
    let ev: std::sync::Arc<dyn Evaluator> = std::sync::Arc::new(Equals::new("x", true));
    let mut handles = Vec::new();
    for _ in 0..4 {
        let ev = ev.clone();
        handles.push(tokio::spawn(async move {
            let actual = json!("x");
            let empty = json!({});
            let inputs = EvaluationInputs {
                input: &empty,
                expected_output: None,
                actual_output: &actual,
                actual_trajectory: None,
            };
            ev.evaluate(inputs)
                .await
                .expect("evaluation failed")
                .test_pass
        }));
    }
    for handle in handles {
        assert!(handle.await.expect("task panicked"));
    }
}
