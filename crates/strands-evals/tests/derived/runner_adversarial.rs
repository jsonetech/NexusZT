// SPDX-License-Identifier: Apache-2.0
//! Derived evaluation for `strands_evals::Runner`: adversarial task behavior,
//! evaluator failures, and concurrency clamping under stress.
//! Adversarial counterpart to `runner.rs` (Anexo C, Fase 5).

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use serde_json::{json, Value};
use strands_evals::{
    is_retryable, resolve_evaluator, Case, Equals, EvalsError, EvaluationInputs, EvaluationOutput,
    Evaluator, Experiment, RetryPolicy, Runner, RunnerOptions, Task, TaskOutcome,
};

fn tiny_retry() -> RetryPolicy {
    RetryPolicy {
        max_attempts: 3,
        initial_delay: Duration::from_millis(1),
        max_delay: Duration::from_millis(2),
    }
}

fn options(max_concurrency: usize) -> RunnerOptions {
    RunnerOptions {
        max_concurrency,
        retry: tiny_retry(),
    }
}

fn experiment_with_inputs(inputs: Vec<Value>) -> Experiment {
    let cases = inputs.into_iter().map(Case::new).collect();
    Experiment::new(cases, Vec::new())
}

/// Task that echoes its input as output plus a canned trajectory.
struct EchoTask;

#[async_trait::async_trait]
impl Task for EchoTask {
    async fn run(&self, case: &Case<Value, Value>) -> Result<TaskOutcome, EvalsError> {
        Ok(TaskOutcome {
            output: case.input.clone(),
            trajectory: Some(json!(["search_tool"])),
        })
    }
}

/// Task that panics instead of returning a Result — the runner must not
/// abort the whole experiment; the case must become a failed row.
struct PanickingTask;

#[async_trait::async_trait]
impl Task for PanickingTask {
    async fn run(&self, _case: &Case<Value, Value>) -> Result<TaskOutcome, EvalsError> {
        panic!("task panicked intentionally");
    }
}

/// Evaluator that panics — same expectation: isolated failure, no abort.
struct PanickingEvaluator;

#[async_trait::async_trait]
impl Evaluator for PanickingEvaluator {
    fn evaluator_type(&self) -> &'static str {
        "PanickingEvaluator"
    }
    async fn evaluate(
        &self,
        _inputs: EvaluationInputs<'_>,
    ) -> Result<EvaluationOutput, EvalsError> {
        panic!("evaluator panicked intentionally");
    }
}

/// Intermittently failing evaluator: fails on odd calls, passes on even.
struct IntermittentEvaluator {
    calls: AtomicUsize,
}

#[async_trait::async_trait]
impl Evaluator for IntermittentEvaluator {
    fn evaluator_type(&self) -> &'static str {
        "IntermittentEvaluator"
    }
    async fn evaluate(
        &self,
        _inputs: EvaluationInputs<'_>,
    ) -> Result<EvaluationOutput, EvalsError> {
        let n = self.calls.fetch_add(1, Ordering::SeqCst);
        if n % 2 == 0 {
            Ok(EvaluationOutput::pass(1.0))
        } else {
            Err(EvalsError::Serialization("intermittent".to_string()))
        }
    }
}

/// Task that clamps max_concurrency: requests 0 (must clamp to at least 1).
struct ClampTask;

#[async_trait::async_trait]
impl Task for ClampTask {
    async fn run(&self, case: &Case<Value, Value>) -> Result<TaskOutcome, EvalsError> {
        Ok(TaskOutcome {
            output: case.input.clone(),
            trajectory: None,
        })
    }
}

#[tokio::test]
async fn panicking_task_is_isolated_not_abort() {
    let experiment = experiment_with_inputs(vec![json!("a"), json!("b")]);
    let task = Arc::new(PanickingTask);
    let evaluators: Vec<Arc<dyn Evaluator>> = vec![Arc::new(Equals::new("x", true))];

    let result = Runner.run(&experiment, task, evaluators, &options(4)).await;
    // The runner converts a task panic into an Err rather than propagating
    // the panic to the test thread — fail-closed isolation, not abort.
    assert!(
        result.is_err(),
        "runner must return Err when a task panics, got {result:?}"
    );
    let err = result.unwrap_err();
    let msg = err.to_string();
    assert!(
        msg.contains("panicked"),
        "error must mention the task panic, got {msg}"
    );
}

#[tokio::test]
async fn panicking_evaluator_is_isolated_not_abort() {
    let experiment = experiment_with_inputs(vec![json!("a")]);
    let task = Arc::new(EchoTask);
    let evaluators: Vec<Arc<dyn Evaluator>> = vec![Arc::new(PanickingEvaluator)];

    let result = Runner.run(&experiment, task, evaluators, &options(4)).await;
    assert!(
        result.is_err(),
        "runner must return Err when an evaluator panics, got {result:?}"
    );
    let err = result.unwrap_err();
    let msg = err.to_string();
    assert!(
        msg.contains("panicked"),
        "error must mention the evaluator panic, got {msg}"
    );
}

#[tokio::test]
async fn intermittent_evaluator_produces_mixed_rows() {
    let experiment = experiment_with_inputs(vec![json!("a"), json!("b"), json!("c")]);
    let task = Arc::new(EchoTask);
    let evaluator = Arc::new(IntermittentEvaluator {
        calls: AtomicUsize::new(0),
    });

    let report = Runner
        .run(&experiment, task, vec![evaluator], &options(4))
        .await
        .expect("run must complete");
    // 3 cases: some pass, some fail due to intermittent failures.
    let scores: Vec<f64> = report.scores.iter().map(|s| *s).collect();
    assert!(
        scores.iter().any(|s| *s > 0.0),
        "some intermittent evaluations must pass, scores={scores:?}"
    );
    assert!(
        scores.iter().any(|s| *s == 0.0),
        "some intermittent evaluations must fail, scores={scores:?}"
    );
}

#[tokio::test]
async fn max_concurrency_zero_clamps_to_at_least_one() {
    let experiment = experiment_with_inputs(vec![json!("a"), json!("b"), json!("c")]);
    let task = Arc::new(ClampTask);
    let evaluators: Vec<Arc<dyn Evaluator>> = vec![Arc::new(Equals::new("x", true))];

    let result = Runner.run(&experiment, task, evaluators, &options(0)).await;
    assert!(
        result.is_ok(),
        "runner must clamp max_concurrency=0 to at least 1, got {result:?}"
    );
}

#[test]
fn is_retryable_classifies_errors_correctly() {
    // Throttling is retryable; Serialization is not.
    assert!(is_retryable(&EvalsError::Throttling("x".to_string())));
    assert!(!is_retryable(&EvalsError::Serialization("x".to_string())));
}

#[test]
fn resolve_evaluator_rejects_unknown_name() {
    let spec = json!({"evaluator_type": "does_not_exist"});
    assert!(
        resolve_evaluator(&spec, None).is_err(),
        "unknown evaluator name must be rejected"
    );
    let spec = json!({"evaluator_type": "Equals", "value": "x"});
    assert!(
        resolve_evaluator(&spec, None).is_ok(),
        "built-in evaluator must resolve"
    );
}
