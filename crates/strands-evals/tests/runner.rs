// SPDX-License-Identifier: Apache-2.0

//! Experiment runner tests (Phase 2, WU3): error isolation, bounded
//! concurrency, throttling retry, report shape, and evaluator resolution.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use serde_json::{json, Value};
use strands_evals::{
    is_retryable, resolve_evaluator, Case, Contains, Equals, EvalsError, EvaluationInputs,
    EvaluationOutput, Evaluator, Experiment, Judge, RetryPolicy, Runner, RunnerOptions, Task,
    TaskOutcome,
};

/// Tiny retry policy so tests never sleep seconds.
fn tiny_retry() -> RetryPolicy {
    RetryPolicy {
        max_attempts: 6,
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

#[async_trait]
impl Task for EchoTask {
    async fn run(&self, case: &Case<Value, Value>) -> Result<TaskOutcome, EvalsError> {
        Ok(TaskOutcome {
            output: case.input.clone(),
            trajectory: Some(json!(["search_tool"])),
        })
    }
}

/// Task that always fails with a non-retryable error, counting attempts.
struct AlwaysFailingTask {
    attempts: AtomicUsize,
}

#[async_trait]
impl Task for AlwaysFailingTask {
    async fn run(&self, _case: &Case<Value, Value>) -> Result<TaskOutcome, EvalsError> {
        self.attempts.fetch_add(1, Ordering::SeqCst);
        Err(EvalsError::Serialization("boom".to_string()))
    }
}

/// Task that fails `fail_times` times with Throttling, then succeeds.
struct FlakyTask {
    fail_times: usize,
    attempts: AtomicUsize,
}

#[async_trait]
impl Task for FlakyTask {
    async fn run(&self, case: &Case<Value, Value>) -> Result<TaskOutcome, EvalsError> {
        let attempt = self.attempts.fetch_add(1, Ordering::SeqCst) + 1;
        if attempt <= self.fail_times {
            return Err(EvalsError::Throttling("rate limited".to_string()));
        }
        Ok(TaskOutcome {
            output: case.input.clone(),
            trajectory: None,
        })
    }
}

/// Task that tracks simultaneous execution to prove the concurrency bound.
struct ConcurrencyTask {
    current: AtomicUsize,
    max_seen: AtomicUsize,
}

#[async_trait]
impl Task for ConcurrencyTask {
    async fn run(&self, case: &Case<Value, Value>) -> Result<TaskOutcome, EvalsError> {
        let now = self.current.fetch_add(1, Ordering::SeqCst) + 1;
        self.max_seen.fetch_max(now, Ordering::SeqCst);
        tokio::time::sleep(Duration::from_millis(20)).await;
        self.current.fetch_sub(1, Ordering::SeqCst);
        Ok(TaskOutcome {
            output: case.input.clone(),
            trajectory: None,
        })
    }
}

/// Evaluator that always fails with a non-retryable error.
struct FailingEvaluator;

#[async_trait]
impl Evaluator for FailingEvaluator {
    fn evaluator_type(&self) -> &'static str {
        "FailingEvaluator"
    }

    async fn evaluate(
        &self,
        _inputs: EvaluationInputs<'_>,
    ) -> Result<EvaluationOutput, EvalsError> {
        Err(EvalsError::Serialization("judge down".to_string()))
    }
}

/// Evaluator that records NOT_APPLICABLE (could-not-evaluate) rows for
/// cases whose input is `"skip"`, and passes everything else.
struct SkipEvaluator;

#[async_trait]
impl Evaluator for SkipEvaluator {
    fn evaluator_type(&self) -> &'static str {
        "SkipEvaluator"
    }

    async fn evaluate(&self, inputs: EvaluationInputs<'_>) -> Result<EvaluationOutput, EvalsError> {
        if inputs.input == &json!("skip") {
            Ok(EvaluationOutput::could_not_evaluate(
                "judge_context_window_exceeded",
            ))
        } else {
            Ok(EvaluationOutput::pass(1.0))
        }
    }
}

/// Mock judge returning a canned structured response.
struct StaticJudge(Value);

#[async_trait]
impl Judge for StaticJudge {
    async fn complete(
        &self,
        _system_prompt: &str,
        _user_prompt: &str,
    ) -> Result<Value, EvalsError> {
        Ok(self.0.clone())
    }
}

#[tokio::test]
async fn task_failure_is_isolated_into_failing_rows_per_evaluator() {
    let experiment = experiment_with_inputs(vec![json!("a"), json!("b")]);
    let task = Arc::new(AlwaysFailingTask {
        attempts: AtomicUsize::new(0),
    });
    let evaluators: Vec<Arc<dyn Evaluator>> = vec![
        Arc::new(Equals::new("x", true)),
        Arc::new(Contains::new("y", true)),
    ];

    let report = Runner
        .run(&experiment, task.clone(), evaluators, &options(4))
        .await
        .expect("run must not fail on task errors");

    // 2 cases x 2 evaluators, one row each; the run completed, no panic.
    assert_eq!(report.cases.len(), 4);
    assert_eq!(report.scores, vec![0.0; 4]);
    assert!(report.test_passes.iter().all(|passed| !passed));
    assert!(report
        .reasons
        .iter()
        .all(|reason| reason.starts_with("An error occurred: ")));
    assert!(report.detailed_results.iter().all(Vec::is_empty));
    // Non-retryable error: exactly one attempt per case, no retries.
    assert_eq!(task.attempts.load(Ordering::SeqCst), 2);
    // Empty detailed-result batches are applicable, so the mean is 0.0.
    assert_eq!(report.overall_score, 0.0);
}

#[tokio::test]
async fn evaluator_error_is_isolated_into_failing_row() {
    let experiment = experiment_with_inputs(vec![json!("hello")]);
    let evaluators: Vec<Arc<dyn Evaluator>> = vec![
        Arc::new(Equals::new("hello", true)),
        Arc::new(FailingEvaluator),
    ];

    let report = Runner
        .run(&experiment, Arc::new(EchoTask), evaluators, &options(4))
        .await
        .expect("run must not fail on evaluator errors");

    assert_eq!(report.cases.len(), 2);
    // The working evaluator passed; the failing one recorded its error.
    assert_eq!(report.scores, vec![1.0, 0.0]);
    assert_eq!(report.test_passes, vec![true, false]);
    assert_eq!(report.reasons[0], "");
    assert_eq!(
        report.reasons[1],
        "Evaluator error: serialization failed: judge down"
    );
    // The failing row has an empty detailed batch; the passing one carries it.
    assert_eq!(report.detailed_results[0].len(), 1);
    assert!(report.detailed_results[1].is_empty());
    assert_eq!(report.overall_score, 0.5);
}

#[tokio::test]
async fn concurrency_is_bounded_by_max_concurrency() {
    let inputs: Vec<Value> = (0..20).map(Value::from).collect();
    let experiment = experiment_with_inputs(inputs);
    let task = Arc::new(ConcurrencyTask {
        current: AtomicUsize::new(0),
        max_seen: AtomicUsize::new(0),
    });
    let evaluators: Vec<Arc<dyn Evaluator>> = vec![Arc::new(Equals::new(json!(0), true))];

    let report = Runner
        .run(&experiment, task.clone(), evaluators, &options(3))
        .await
        .expect("run must complete");

    // All 20 cases completed (one row each).
    assert_eq!(report.cases.len(), 20);
    assert_eq!(report.scores.len(), 20);
    let max_seen = task.max_seen.load(Ordering::SeqCst);
    // The semaphore bound holds: never more than 3 simultaneous executions.
    assert!(max_seen <= 3, "max concurrent executions was {max_seen}");
    // And the bound was actually exercised (sanity, not a strict equality).
    assert!(max_seen >= 2, "expected overlap, saw max {max_seen}");
    // No task was left running.
    assert_eq!(task.current.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn throttling_errors_are_retried_until_success() {
    let experiment = experiment_with_inputs(vec![json!("ok")]);
    let task = Arc::new(FlakyTask {
        fail_times: 2,
        attempts: AtomicUsize::new(0),
    });
    let evaluators: Vec<Arc<dyn Evaluator>> = vec![Arc::new(Equals::new("ok", true))];

    let report = Runner
        .run(&experiment, task.clone(), evaluators, &options(4))
        .await
        .expect("run must complete");

    // Two throttling failures, then success: three attempts total.
    assert_eq!(task.attempts.load(Ordering::SeqCst), 3);
    assert_eq!(report.scores, vec![1.0]);
    assert_eq!(report.test_passes, vec![true]);
    assert_eq!(report.overall_score, 1.0);
}

#[tokio::test]
async fn retry_exhaustion_records_a_failure_row() {
    let experiment = experiment_with_inputs(vec![json!("ok")]);
    // More throttling failures than the policy allows.
    let task = Arc::new(FlakyTask {
        fail_times: 10,
        attempts: AtomicUsize::new(0),
    });
    let evaluators: Vec<Arc<dyn Evaluator>> = vec![Arc::new(Equals::new("ok", true))];

    let report = Runner
        .run(&experiment, task.clone(), evaluators, &options(4))
        .await
        .expect("run must complete");

    // Exactly max_attempts (6) attempts, then the failure row.
    assert_eq!(task.attempts.load(Ordering::SeqCst), 6);
    assert_eq!(report.cases.len(), 1);
    assert_eq!(report.scores, vec![0.0]);
    assert_eq!(
        report.reasons[0],
        "An error occurred: throttling error: rate limited"
    );
}

#[tokio::test]
async fn non_retryable_task_error_fails_on_first_attempt() {
    let experiment = experiment_with_inputs(vec![json!("ok")]);
    let task = Arc::new(AlwaysFailingTask {
        attempts: AtomicUsize::new(0),
    });
    let evaluators: Vec<Arc<dyn Evaluator>> = vec![Arc::new(Equals::new("ok", true))];

    Runner
        .run(&experiment, task.clone(), evaluators, &options(4))
        .await
        .expect("run must complete");

    // No retry loop for non-throttling errors.
    assert_eq!(task.attempts.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn successful_run_report_shape() {
    let experiment = experiment_with_inputs(vec![json!("hi")]);
    let evaluators: Vec<Arc<dyn Evaluator>> = vec![Arc::new(Equals::new("hi", true))];

    let report = Runner
        .run(&experiment, Arc::new(EchoTask), evaluators, &options(4))
        .await
        .expect("run must complete");

    assert_eq!(report.cases.len(), 1);
    let row = &report.cases[0];
    // The case dump plus the appended keys.
    assert_eq!(row["input"], json!("hi"));
    assert_eq!(row["actual_output"], json!("hi"));
    assert_eq!(row["actual_trajectory"], json!(["search_tool"]));
    assert_eq!(row["evaluator"], json!("Equals"));
    assert_eq!(row["evaluator_type"], json!("Equals"));
    assert_eq!(report.scores, vec![1.0]);
    assert_eq!(report.test_passes, vec![true]);
    assert_eq!(report.detailed_results[0][0].score, 1.0);
    assert!(report.detailed_results[0][0].test_pass);
    assert_eq!(report.overall_score, 1.0);
}

#[tokio::test]
async fn not_applicable_rows_are_excluded_from_the_mean() {
    let experiment = experiment_with_inputs(vec![json!("skip"), json!("judge")]);
    let evaluators: Vec<Arc<dyn Evaluator>> = vec![Arc::new(SkipEvaluator)];

    let report = Runner
        .run(&experiment, Arc::new(EchoTask), evaluators, &options(4))
        .await
        .expect("run must complete");

    assert_eq!(report.cases.len(), 2);
    // Row scores keep the 0.0 placeholder, but the could-not-evaluate row
    // is not applicable, so the overall mean only counts the judged row.
    assert_eq!(report.scores, vec![0.0, 1.0]);
    assert!(report.detailed_results[0][0].is_not_applicable());
    assert!(report.detailed_results[0][0].is_could_not_evaluate());
    assert!(!report.detailed_results[1][0].is_not_applicable());
    assert_eq!(report.overall_score, 1.0);
}

#[test]
fn resolve_evaluator_resolves_deterministic_types() {
    let equals = resolve_evaluator(&json!({"evaluator_type": "Equals", "value": "x"}), None)
        .expect("Equals must resolve");
    assert_eq!(equals.evaluator_type(), "Equals");
    assert_eq!(equals.name(), None);

    let contains = resolve_evaluator(
        &json!({"evaluator_type": "Contains", "value": "x", "case_sensitive": false}),
        None,
    )
    .expect("Contains must resolve");
    assert_eq!(contains.evaluator_type(), "Contains");
}

#[tokio::test]
async fn resolve_evaluator_resolves_judge_types_with_a_judge() {
    let output = resolve_evaluator(
        &json!({"evaluator_type": "OutputEvaluator", "rubric": "be nice"}),
        Some(Arc::new(StaticJudge(
            json!({"score": 1.0, "test_pass": true}),
        ))),
    )
    .expect("OutputEvaluator must resolve with a judge");
    assert_eq!(output.evaluator_type(), "OutputEvaluator");

    let helpfulness = resolve_evaluator(
        &json!({"evaluator_type": "HelpfulnessEvaluator", "name": "help"}),
        Some(Arc::new(StaticJudge(json!({
            "reasoning": "great",
            "score": "Above and beyond"
        })))),
    )
    .expect("HelpfulnessEvaluator must resolve with a judge");
    assert_eq!(helpfulness.evaluator_type(), "HelpfulnessEvaluator");
    assert_eq!(helpfulness.name(), Some("help"));
}

#[test]
fn resolve_evaluator_judge_types_require_a_judge() {
    let err = resolve_evaluator(
        &json!({"evaluator_type": "OutputEvaluator", "rubric": "r"}),
        None,
    )
    .err()
    .expect("must fail without a judge");
    assert!(
        matches!(err, EvalsError::InvalidDocument(_)),
        "expected InvalidDocument, got {err:?}"
    );

    assert!(resolve_evaluator(&json!({"evaluator_type": "HelpfulnessEvaluator"}), None).is_err());
}

#[test]
fn resolve_evaluator_unknown_type_errors() {
    let err = resolve_evaluator(&json!({"evaluator_type": "DoesNotExist"}), None)
        .err()
        .expect("must fail on unknown type");
    assert!(
        matches!(&err, EvalsError::UnknownEvaluatorType(name) if name == "DoesNotExist"),
        "expected UnknownEvaluatorType, got {err:?}"
    );
}

#[test]
fn resolve_evaluator_missing_kwargs_error() {
    assert!(resolve_evaluator(&json!({"evaluator_type": "Equals"}), None).is_err());
    assert!(resolve_evaluator(&json!({"evaluator_type": "OutputEvaluator"}), None).is_err());
    assert!(resolve_evaluator(&json!({"value": "x"}), None).is_err());
    assert!(resolve_evaluator(&json!("not an object"), None).is_err());
}

#[test]
fn is_retryable_matches_only_throttling() {
    assert!(is_retryable(&EvalsError::Throttling(
        "slow down".to_string()
    )));
    assert!(!is_retryable(&EvalsError::Serialization(
        "boom".to_string()
    )));
}
