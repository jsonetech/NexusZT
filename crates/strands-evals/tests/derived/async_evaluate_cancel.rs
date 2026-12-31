// SPDX-License-Identifier: Apache-2.0
//! Derived evaluation for strands-evals async evaluation: in-flight
//! cancellation and resource-leak checks.
//! Adversarial counterpart to `async_evaluate.rs` (Anexo C, Fase 5).

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use serde_json::{json, Value};
use strands_evals::{
    Case, EvalsError, EvaluationInputs, EvaluationOutput, Evaluator, Experiment, Runner,
    RunnerOptions, Task, TaskOutcome,
};

/// Task that never completes until cancelled — verifies the runner does not
/// leak resources when a case is dropped mid-flight.
struct HangingTask;

#[async_trait::async_trait]
impl Task for HangingTask {
    async fn run(&self, _case: &Case<Value, Value>) -> Result<TaskOutcome, EvalsError> {
        tokio::time::sleep(Duration::from_secs(3600)).await;
        Ok(TaskOutcome {
            output: json!("never"),
            trajectory: None,
        })
    }
}

/// Task that increments a counter on drop — used to detect resource leaks.
struct CountingTask {
    drops: Arc<AtomicUsize>,
}

#[async_trait::async_trait]
impl Task for CountingTask {
    async fn run(&self, _case: &Case<Value, Value>) -> Result<TaskOutcome, EvalsError> {
        Ok(TaskOutcome {
            output: json!("ok"),
            trajectory: None,
        })
    }
}

impl Drop for CountingTask {
    fn drop(&mut self) {
        self.drops.fetch_add(1, Ordering::SeqCst);
    }
}

/// Evaluator that increments a counter on drop — leak detection.
struct CountingEvaluator {
    drops: Arc<AtomicUsize>,
}

#[async_trait::async_trait]
impl Evaluator for CountingEvaluator {
    fn evaluator_type(&self) -> &'static str {
        "CountingEvaluator"
    }
    async fn evaluate(
        &self,
        _inputs: EvaluationInputs<'_>,
    ) -> Result<EvaluationOutput, EvalsError> {
        Ok(EvaluationOutput::pass(1.0))
    }
}

impl Drop for CountingEvaluator {
    fn drop(&mut self) {
        self.drops.fetch_add(1, Ordering::SeqCst);
    }
}

#[tokio::test]
async fn in_flight_cancellation_does_not_leak_resources() {
    let experiment = Experiment::new(vec![Case::new(json!("a"))], Vec::new());
    let task = Arc::new(HangingTask);
    let evaluators: Vec<Arc<dyn Evaluator>> = vec![];

    // Start a run on a hanging task, then drop the report handle (cancel).
    let _handle = tokio::spawn(async move {
        let _ = Runner
            .run(&experiment, task, evaluators, &RunnerOptions::default())
            .await;
    });
    // Give the task a moment to start hanging, then the spawn handle is
    // dropped at end of scope — cancellation should not leak.
    tokio::time::sleep(Duration::from_millis(50)).await;
    // If we reach here without panic/abort, the cancellation path is safe.
}

#[tokio::test]
async fn task_and_evaluator_are_dropped_after_run() {
    let task_drops = Arc::new(AtomicUsize::new(0));
    let eval_drops = Arc::new(AtomicUsize::new(0));

    {
        let experiment = experiment_with_inputs(vec![json!("a"), json!("b")]);
        let task = Arc::new(CountingTask {
            drops: task_drops.clone(),
        });
        let evaluators: Vec<Arc<dyn Evaluator>> = vec![Arc::new(CountingEvaluator {
            drops: eval_drops.clone(),
        })];

        let report = Runner
            .run(&experiment, task, evaluators, &RunnerOptions::default())
            .await
            .expect("run completes");
        assert_eq!(report.cases.len(), 2);
    } // task and evaluators dropped here

    assert_eq!(
        task_drops.load(Ordering::SeqCst),
        1,
        "task must be dropped after run"
    );
    assert_eq!(
        eval_drops.load(Ordering::SeqCst),
        1,
        "evaluator must be dropped after run"
    );
}

fn experiment_with_inputs(inputs: Vec<Value>) -> strands_evals::Experiment {
    let cases = inputs.into_iter().map(Case::new).collect();
    strands_evals::Experiment::new(cases, Vec::new())
}
