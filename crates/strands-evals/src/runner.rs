// SPDX-License-Identifier: Apache-2.0

//! The experiment runner: bounded concurrency, error isolation, and
//! throttling retry with exponential backoff, mirroring the Strands Evals
//! Python runner (`strands_evals.experiment.Experiment.run_evaluations_async`,
//! parity contract: strands-agents/evals v1.14.0).
//!
//! Semantics implemented here:
//!
//! - One spawned task per case, bounded by a [`tokio::sync::Semaphore`]
//!   (`RunnerOptions::max_concurrency`, default 10 like Python's
//!   `max_workers=10`). Results are collected by index, so report rows stay
//!   in case order.
//! - Error isolation: a task failure (after retries) produces one failing
//!   row per evaluator with reason `An error occurred: {e}`; an evaluator
//!   failure produces a failing row with reason `Evaluator error: {e}`.
//!   Neither ever aborts the run (Python `_worker` / `_run_evaluator`
//!   parity).
//! - Retry: only [`EvalsError::Throttling`] errors are retried (Python
//!   `is_throttling_error` parity), up to [`RetryPolicy::max_attempts`]
//!   (default 6) with exponential backoff from [`RetryPolicy::initial_delay`]
//!   (default 4s), capped at [`RetryPolicy::max_delay`] (default 240s).
//!   Delays are configurable so tests can use sub-millisecond values.
//! - Report assembly: rows are flattened case-major (every evaluator's row
//!   for a case, then the next case), each row carrying the case dump plus
//!   `actual_output`, `actual_trajectory`, `evaluator`, and
//!   `evaluator_type` keys, and the overall score comes from
//!   [`crate::report::calculate_overall_score`].
//!
//! Simplifications vs. upstream (documented, deliberate): no result cache
//! (Python `EvaluationDataStore`), no CloudWatch/OTel telemetry, no
//! diagnosis, and the judge-overflow `COULD_NOT_EVALUATE` mapping is the
//! caller's choice because this crate's [`Judge`] seam has no typed
//! context-window exception — an evaluator may still return
//! [`EvaluationOutput::could_not_evaluate`] directly.

use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use serde_json::{Map, Value};
use tokio::sync::Semaphore;

use crate::case::Case;
use crate::error::EvalsError;
use crate::evaluator::{Contains, Equals, EvaluationInputs, Evaluator};
use crate::evaluators::{HelpfulnessEvaluator, OutputEvaluator};
use crate::experiment::Experiment;
use crate::judge::Judge;
use crate::report::{calculate_overall_score, EvaluationOutput, EvaluationReport};

/// The result of running one case's task: the agent output plus the
/// optional trajectory (Python `{"output": ..., "trajectory": ...}` dict
/// parity; a bare output maps to `trajectory: None`).
#[derive(Debug, Clone)]
pub struct TaskOutcome {
    /// The agent's actual output.
    pub output: Value,
    /// The agent's actual trajectory, if the task produced one.
    pub trajectory: Option<Value>,
}

/// The task under evaluation: runs the agent for one case.
///
/// Implementations own the transport (strands agent, HTTP, a test double).
/// Returning [`EvalsError::Throttling`] makes the runner retry with
/// exponential backoff; any other error fails the case immediately (after
/// the first attempt) and is isolated into failing rows.
#[async_trait]
pub trait Task: Send + Sync {
    /// Run the task for one case.
    ///
    /// # Errors
    ///
    /// Returns [`EvalsError`] when the task fails. Throttling errors are
    /// retried by the runner; other errors are recorded as case failures.
    async fn run(&self, case: &Case<Value, Value>) -> Result<TaskOutcome, EvalsError>;
}

/// Whether an error is retryable by the runner. Only
/// [`EvalsError::Throttling`] is (Python `is_throttling_error` parity:
/// type-only matching, so a message substring can never turn a real error
/// into a retried one).
#[must_use]
pub fn is_retryable(err: &EvalsError) -> bool {
    matches!(err, EvalsError::Throttling(_))
}

/// Retry policy for throttling errors, matching the Python runner's
/// tenacity configuration (`_MAX_RETRY_ATTEMPTS = 6`,
/// `_INITIAL_RETRY_DELAY = 4`, `_MAX_RETRY_DELAY = 240`,
/// `wait_exponential(multiplier=4, max=240)`).
#[derive(Debug, Clone)]
pub struct RetryPolicy {
    /// Total attempts per operation, including the first (default 6).
    pub max_attempts: usize,
    /// Delay before the first retry; doubles on every subsequent retry
    /// (default 4 seconds).
    pub initial_delay: Duration,
    /// Upper bound for any single retry delay (default 240 seconds).
    pub max_delay: Duration,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_attempts: 6,
            initial_delay: Duration::from_secs(4),
            max_delay: Duration::from_secs(240),
        }
    }
}

impl RetryPolicy {
    /// The sleep before retry number `retry_number` (1-based: the first
    /// retry sleeps [`RetryPolicy::initial_delay`], each later retry
    /// doubles, capped at [`RetryPolicy::max_delay`]).
    #[must_use]
    pub fn delay_for(&self, retry_number: usize) -> Duration {
        let mut delay = self.initial_delay;
        for _ in 1..retry_number {
            delay = delay.saturating_mul(2);
            if delay >= self.max_delay {
                break;
            }
        }
        delay.min(self.max_delay)
    }
}

/// Runner configuration.
#[derive(Debug, Clone)]
pub struct RunnerOptions {
    /// Maximum number of cases executed concurrently (default 10, Python
    /// `max_workers` parity). Values below 1 are treated as 1.
    pub max_concurrency: usize,
    /// Retry policy for throttling task and evaluator errors.
    pub retry: RetryPolicy,
}

impl Default for RunnerOptions {
    fn default() -> Self {
        Self {
            max_concurrency: 10,
            retry: RetryPolicy::default(),
        }
    }
}

/// Runs an [`Experiment`]'s cases through a [`Task`] and a list of
/// [`Evaluator`]s, assembling one flattened [`EvaluationReport`].
#[derive(Debug, Default, Clone, Copy)]
pub struct Runner;

/// One evaluator's outcome for one case, pre-flattening.
struct EvaluatorRow {
    evaluator_name: String,
    evaluator_type: String,
    score: f64,
    test_pass: bool,
    /// Row reason; empty string when the verdict carries no reason
    /// (Python `aggregate_reason or ""` parity).
    reason: String,
    /// The evaluator's output for `detailed_results`; `None` on the error
    /// paths, which record an empty batch (Python parity).
    detail: Option<EvaluationOutput>,
}

/// One case's outcomes, pre-flattening.
struct CaseRows {
    /// The serialized case dump (Python `case.model_dump()` /
    /// `EvaluationData` parity).
    case_value: Value,
    /// `actual_output` key for the report rows (`Null` on task failure).
    actual_output: Value,
    /// `actual_trajectory` key for the report rows (`Null` when absent).
    actual_trajectory: Value,
    rows: Vec<EvaluatorRow>,
}

impl Runner {
    /// Run every case of `experiment` through `task`, then evaluate each
    /// case's outcome with every evaluator, and assemble the flattened
    /// report.
    ///
    /// Cases run concurrently, bounded by `options.max_concurrency`; report
    /// rows are in case order (case-major, evaluator-minor), matching the
    /// Python flatten. Task and evaluator failures are isolated into
    /// failing rows and never abort the run.
    ///
    /// # Errors
    ///
    /// Returns [`EvalsError`] only when a spawned case task could not be
    /// joined (for example a panicking [`Task`] implementation); ordinary
    /// task and evaluator failures are recorded as rows, not returned.
    pub async fn run(
        &self,
        experiment: &Experiment,
        task: Arc<dyn Task>,
        evaluators: Vec<Arc<dyn Evaluator>>,
        options: &RunnerOptions,
    ) -> Result<EvaluationReport, EvalsError> {
        let semaphore = Arc::new(Semaphore::new(options.max_concurrency.max(1)));
        let mut handles = Vec::with_capacity(experiment.cases.len());
        for case in &experiment.cases {
            let task = task.clone();
            let evaluators = evaluators.clone();
            let semaphore = semaphore.clone();
            let options = options.clone();
            let case = case.clone();
            handles.push(tokio::spawn(async move {
                let _permit = semaphore
                    .acquire()
                    .await
                    .expect("runner semaphore must stay open");
                run_case(&task, &case, &evaluators, &options).await
            }));
        }

        // Awaiting handles in spawn order collects results by index, so
        // report order matches case order.
        let mut case_rows = Vec::with_capacity(handles.len());
        for handle in handles {
            case_rows.push(
                handle
                    .await
                    .map_err(|e| EvalsError::InvalidDocument(format!("case task failed: {e}")))?,
            );
        }

        let mut report = EvaluationReport {
            overall_score: 0.0,
            scores: Vec::new(),
            cases: Vec::new(),
            test_passes: Vec::new(),
            reasons: Vec::new(),
            detailed_results: Vec::new(),
            diagnoses: Vec::new(),
            recommendations: Vec::new(),
            case_summaries: Vec::new(),
        };
        for rows in case_rows {
            for row in rows.rows {
                let mut case_object = rows.case_value.as_object().cloned().unwrap_or_default();
                case_object.insert("actual_output".to_string(), rows.actual_output.clone());
                case_object.insert(
                    "actual_trajectory".to_string(),
                    rows.actual_trajectory.clone(),
                );
                case_object.insert("evaluator".to_string(), Value::String(row.evaluator_name));
                case_object.insert(
                    "evaluator_type".to_string(),
                    Value::String(row.evaluator_type),
                );
                report.cases.push(Value::Object(case_object));
                report.scores.push(row.score);
                report.test_passes.push(row.test_pass);
                report.reasons.push(row.reason);
                report
                    .detailed_results
                    .push(row.detail.into_iter().collect());
                report.diagnoses.push(None);
                report.recommendations.push(None);
                report.case_summaries.push(None);
            }
        }
        report.overall_score = calculate_overall_score(&report.scores, &report.detailed_results);
        Ok(report)
    }
}

/// Run one case's task (with retry) and every evaluator (with retry),
/// isolating failures into rows. Never returns [`Err`]: task and evaluator
/// failures become failing rows.
async fn run_case(
    task: &Arc<dyn Task>,
    case: &Case<Value, Value>,
    evaluators: &[Arc<dyn Evaluator>],
    options: &RunnerOptions,
) -> CaseRows {
    let case_value = serde_json::to_value(case).unwrap_or(Value::Null);
    let failure_rows = |reason: String| {
        evaluators
            .iter()
            .map(|evaluator| EvaluatorRow {
                evaluator_name: evaluator_name(evaluator.as_ref()),
                evaluator_type: evaluator.evaluator_type().to_string(),
                score: 0.0,
                test_pass: false,
                reason: reason.clone(),
                detail: None,
            })
            .collect()
    };

    let outcome = match with_retry(&options.retry, || task.run(case)).await {
        Ok(outcome) => outcome,
        Err(err) => {
            return CaseRows {
                case_value,
                actual_output: Value::Null,
                actual_trajectory: Value::Null,
                rows: failure_rows(format!("An error occurred: {err}")),
            };
        }
    };

    let actual_output = outcome.output;
    let actual_trajectory = outcome.trajectory.clone().unwrap_or(Value::Null);
    let mut rows = Vec::with_capacity(evaluators.len());
    for evaluator in evaluators {
        let inputs = EvaluationInputs {
            input: &case.input,
            expected_output: case.expected_output.as_ref(),
            actual_output: &actual_output,
            actual_trajectory: outcome.trajectory.as_ref(),
        };
        let verdict = with_retry(&options.retry, || evaluator.evaluate(inputs.clone())).await;
        rows.push(match verdict {
            Ok(output) => EvaluatorRow {
                evaluator_name: evaluator_name(evaluator.as_ref()),
                evaluator_type: evaluator.evaluator_type().to_string(),
                score: output.score,
                test_pass: output.test_pass,
                reason: output.reason.clone().unwrap_or_default(),
                detail: Some(output),
            },
            Err(err) => EvaluatorRow {
                evaluator_name: evaluator_name(evaluator.as_ref()),
                evaluator_type: evaluator.evaluator_type().to_string(),
                score: 0.0,
                test_pass: false,
                reason: format!("Evaluator error: {err}"),
                detail: None,
            },
        });
    }

    CaseRows {
        case_value,
        actual_output,
        actual_trajectory,
        rows,
    }
}

/// Run `operation` with throttling retry: up to
/// [`RetryPolicy::max_attempts`] total attempts, sleeping
/// [`RetryPolicy::delay_for`] between attempts, retrying only
/// [`is_retryable`] errors. Non-retryable errors fail on the first attempt.
async fn with_retry<F, Fut, T>(policy: &RetryPolicy, mut operation: F) -> Result<T, EvalsError>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<T, EvalsError>>,
{
    let mut attempt = 0;
    loop {
        attempt += 1;
        match operation().await {
            Ok(value) => return Ok(value),
            Err(err) => {
                if attempt >= policy.max_attempts || !is_retryable(&err) {
                    return Err(err);
                }
                tokio::time::sleep(policy.delay_for(attempt)).await;
            }
        }
    }
}

/// The evaluator instance name used as the report `evaluator` tag: the
/// instance name when set, else the evaluator type name (Python
/// `get_name()` parity).
fn evaluator_name(evaluator: &dyn Evaluator) -> String {
    evaluator
        .name()
        .unwrap_or(evaluator.evaluator_type())
        .to_string()
}

/// Resolve one wire evaluator spec (`{ "evaluator_type": ..., ...kwargs }`)
/// into an [`Arc<dyn Evaluator>`].
///
/// Resolvable types: the deterministic [`Equals`] and [`Contains`]
/// evaluators, and the judge-based [`OutputEvaluator`] and
/// [`HelpfulnessEvaluator`], which require a [`Judge`] backend — passing
/// `None` for those is an [`EvalsError::InvalidDocument`]. Any other
/// `evaluator_type` (unknown or not yet implemented in this crate) is an
/// [`EvalsError::UnknownEvaluatorType`].
///
/// # Errors
///
/// Returns [`EvalsError::InvalidDocument`] when the spec is not a JSON
/// object or lacks a string `evaluator_type` or a required kwarg,
/// [`EvalsError::MissingKey`] when a required kwarg is absent, and
/// [`EvalsError::UnknownEvaluatorType`] for unresolvable types.
pub fn resolve_evaluator(
    spec: &Value,
    judge: Option<Arc<dyn Judge>>,
) -> Result<Arc<dyn Evaluator>, EvalsError> {
    let object = spec.as_object().ok_or_else(|| {
        EvalsError::InvalidDocument("evaluator spec must be a JSON object".to_string())
    })?;
    let evaluator_type = object
        .get("evaluator_type")
        .and_then(Value::as_str)
        .ok_or_else(|| EvalsError::MissingKey("evaluator_type".to_string()))?;

    match evaluator_type {
        "Equals" | "Contains" => {
            let value = required(object, "value")?.clone();
            let case_sensitive = object
                .get("case_sensitive")
                .and_then(Value::as_bool)
                .unwrap_or(true);
            let resolved: Arc<dyn Evaluator> = if evaluator_type == "Equals" {
                Arc::new(Equals::new(value, case_sensitive))
            } else {
                Arc::new(Contains::new(value, case_sensitive))
            };
            Ok(resolved)
        }
        "OutputEvaluator" => {
            let judge = require_judge(evaluator_type, judge)?;
            let rubric = string_kwarg(object, "rubric")?;
            let mut evaluator = OutputEvaluator::new(rubric, judge);
            if let Some(system_prompt) = object.get("system_prompt").and_then(Value::as_str) {
                evaluator = evaluator.with_system_prompt(system_prompt.to_string());
            }
            if let Some(include_inputs) = object.get("include_inputs").and_then(Value::as_bool) {
                evaluator = evaluator.with_include_inputs(include_inputs);
            }
            if let Some(name) = object.get("name").and_then(Value::as_str) {
                evaluator = evaluator.with_name(name.to_string());
            }
            Ok(Arc::new(evaluator))
        }
        "HelpfulnessEvaluator" => {
            let judge = require_judge(evaluator_type, judge)?;
            let mut evaluator = HelpfulnessEvaluator::new(judge);
            if let Some(version) = object.get("version").and_then(Value::as_str) {
                evaluator = evaluator.with_version(version.to_string());
            }
            if let Some(system_prompt) = object.get("system_prompt").and_then(Value::as_str) {
                evaluator = evaluator.with_system_prompt(system_prompt.to_string());
            }
            if let Some(include_inputs) = object.get("include_inputs").and_then(Value::as_bool) {
                evaluator = evaluator.with_include_inputs(include_inputs);
            }
            if let Some(name) = object.get("name").and_then(Value::as_str) {
                evaluator = evaluator.with_name(name.to_string());
            }
            Ok(Arc::new(evaluator))
        }
        other => Err(EvalsError::UnknownEvaluatorType(other.to_string())),
    }
}

/// Fetch a required kwarg or fail with [`EvalsError::MissingKey`].
fn required<'a>(object: &'a Map<String, Value>, key: &str) -> Result<&'a Value, EvalsError> {
    object
        .get(key)
        .ok_or_else(|| EvalsError::MissingKey(key.to_string()))
}

/// Fetch a required string kwarg or fail with [`EvalsError::MissingKey`] /
/// [`EvalsError::InvalidDocument`].
fn string_kwarg(object: &Map<String, Value>, key: &str) -> Result<String, EvalsError> {
    required(object, key)?
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| EvalsError::InvalidDocument(format!("'{key}' must be a string")))
}

/// Require a [`Judge`] backend for a judge-based evaluator.
fn require_judge(
    evaluator_type: &str,
    judge: Option<Arc<dyn Judge>>,
) -> Result<Arc<dyn Judge>, EvalsError> {
    judge.ok_or_else(|| {
        EvalsError::InvalidDocument(format!(
            "evaluator '{evaluator_type}' requires a judge backend; none was provided"
        ))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retry_policy_defaults_match_python_parity() {
        let policy = RetryPolicy::default();
        assert_eq!(policy.max_attempts, 6);
        assert_eq!(policy.initial_delay, Duration::from_secs(4));
        assert_eq!(policy.max_delay, Duration::from_secs(240));
    }

    #[test]
    fn runner_options_defaults() {
        let options = RunnerOptions::default();
        assert_eq!(options.max_concurrency, 10);
        assert_eq!(options.retry.max_attempts, 6);
    }

    #[test]
    fn delay_doubles_and_caps_at_max_delay() {
        let policy = RetryPolicy::default();
        assert_eq!(policy.delay_for(1), Duration::from_secs(4));
        assert_eq!(policy.delay_for(2), Duration::from_secs(8));
        assert_eq!(policy.delay_for(3), Duration::from_secs(16));
        // 4 * 2^5 = 128 is still below the cap; anything beyond caps.
        assert_eq!(policy.delay_for(6), Duration::from_secs(128));
        assert_eq!(policy.delay_for(10), Duration::from_secs(240));
    }

    #[test]
    fn only_throttling_errors_are_retryable() {
        assert!(is_retryable(&EvalsError::Throttling(
            "rate limited".to_string()
        )));
        assert!(!is_retryable(&EvalsError::Serialization(
            "boom".to_string()
        )));
        assert!(!is_retryable(&EvalsError::InvalidDocument(
            "bad".to_string()
        )));
        assert!(!is_retryable(&EvalsError::UnknownEvaluatorType(
            "Nope".to_string()
        )));
    }
}
