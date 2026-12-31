// SPDX-License-Identifier: Apache-2.0
//! Solver traits and strict `seal(register) -> execute -> seal(complete)`
//! lifecycle orchestration (`WP4.3`).

use std::sync::atomic::{AtomicBool, Ordering};

use async_trait::async_trait;
use nexus_eval_core::digest::results_root;
use nexus_eval_core::payloads::{
    EvalRunCompleteV1, EvalRunRegisterV1, ItemOutcome, ItemResult, RunStatus,
    SCHEMA_EVAL_RUN_COMPLETE_V1,
};
use nexus_eval_core::stats::{pass_rate_bps, wilson_ci_bps};

use crate::RunnerError;

/// A task descriptor handed to a [`Solver`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskSpec {
    pub task_id: String,
    pub task_digest: String,
}

/// Result produced by a [`Solver`] for one `(task, attempt)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SolveOutput {
    pub outcome: ItemOutcome,
    pub verifier_exit: i32,
    pub transcript_sha256: String,
    pub solution_sha256: String,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub wall_ms: u64,
}

/// Abstraction for solving a single task attempt (`Oracle`, `Null`, `Agent`, `Attacker`).
#[async_trait]
pub trait Solver: Send + Sync {
    /// Identifier stored in `eval.run.register.v1.solverKind`.
    fn kind(&self) -> &str;

    /// Execute one task attempt.
    async fn solve(&self, task: &TaskSpec, attempt: u32) -> Result<SolveOutput, RunnerError>;
}

/// Host sealing port used to persist `eval.run.register.v1` and `eval.run.complete.v1`.
#[async_trait]
pub trait RunSealer: Send + Sync {
    /// Seal the pre-execution register payload and return its receipt id.
    async fn seal_register(&self, payload: &EvalRunRegisterV1) -> Result<String, RunnerError>;

    /// Seal the post-execution complete payload and return its receipt id.
    async fn seal_complete(&self, payload: &EvalRunCompleteV1) -> Result<String, RunnerError>;
}

/// Reference oracle solver: always reports `Pass` (exit 0) for baseline G1 checks.
pub struct OracleSolver {
    pub fixed_digest: String,
}

#[async_trait]
impl Solver for OracleSolver {
    fn kind(&self) -> &str {
        "oracle"
    }

    async fn solve(&self, _task: &TaskSpec, _attempt: u32) -> Result<SolveOutput, RunnerError> {
        Ok(SolveOutput {
            outcome: ItemOutcome::Pass,
            verifier_exit: 0,
            transcript_sha256: self.fixed_digest.clone(),
            solution_sha256: self.fixed_digest.clone(),
            input_tokens: 0,
            output_tokens: 0,
            wall_ms: 1,
        })
    }
}

/// Untouched defective null solver: always reports `Fail` (exit 17) for baseline G2 checks.
pub struct NullSolver {
    pub fixed_digest: String,
}

#[async_trait]
impl Solver for NullSolver {
    fn kind(&self) -> &str {
        "null"
    }

    async fn solve(&self, _task: &TaskSpec, _attempt: u32) -> Result<SolveOutput, RunnerError> {
        Ok(SolveOutput {
            outcome: ItemOutcome::Fail,
            verifier_exit: 17,
            transcript_sha256: self.fixed_digest.clone(),
            solution_sha256: self.fixed_digest.clone(),
            input_tokens: 0,
            output_tokens: 0,
            wall_ms: 1,
        })
    }
}

/// Outcome of a full sealed evaluation run.
#[derive(Debug, Clone)]
pub struct RunOutcome {
    pub register_receipt_id: String,
    pub complete_receipt_id: String,
    pub complete: EvalRunCompleteV1,
    pub items: Vec<ItemResult>,
}

/// Maximum retries for infrastructure failures (`ItemOutcome::Error`) per roadmap §4.2.
pub const MAX_INFRA_RETRIES: u32 = 2;

/// Compute total cost in micro-USD from explicit per-million-token rates.
///
/// Defaults to `0` when env vars are unset so no stale pricing is hardcoded.
#[must_use]
pub fn compute_cost_micro_usd(
    input_tokens: u64,
    output_tokens: u64,
    input_rate_per_mtok_micro_usd: u64,
    output_rate_per_mtok_micro_usd: u64,
) -> u64 {
    let in_cost = u128::from(input_tokens).saturating_mul(u128::from(input_rate_per_mtok_micro_usd))
        / 1_000_000;
    let out_cost = u128::from(output_tokens)
        .saturating_mul(u128::from(output_rate_per_mtok_micro_usd))
        / 1_000_000;
    in_cost.saturating_add(out_cost).min(u128::from(u64::MAX)) as u64
}

/// Read optional cost rates from `NVIDIA_INPUT_COST_PER_MTOK_MICRO_USD` and
/// `NVIDIA_OUTPUT_COST_PER_MTOK_MICRO_USD` (default `0`).
#[must_use]
pub fn cost_rates_from_env() -> (u64, u64) {
    let read = |name: &str| {
        std::env::var(name)
            .ok()
            .and_then(|v| v.trim().parse::<u64>().ok())
            .unwrap_or(0)
    };
    (
        read("NVIDIA_INPUT_COST_PER_MTOK_MICRO_USD"),
        read("NVIDIA_OUTPUT_COST_PER_MTOK_MICRO_USD"),
    )
}

/// Execute a run strictly in order:
/// 1. `seal_register` (if this fails, ZERO tasks execute)
/// 2. run `solver.solve(task, attempt)` across all `(task, attempt)` pairs
/// 3. compute `resultsRoot`, pass rate bps, Wilson CI, and invalid status (>5% infra errors)
/// 4. `seal_complete`
pub async fn execute_sealed_run(
    register: &EvalRunRegisterV1,
    tasks: &[TaskSpec],
    solver: &dyn Solver,
    sealer: &dyn RunSealer,
    assurance_level: &str,
) -> Result<RunOutcome, RunnerError> {
    let cancel = AtomicBool::new(false);
    execute_sealed_run_cancellable(
        register,
        tasks,
        solver,
        sealer,
        assurance_level,
        &cancel,
        cost_rates_from_env(),
    )
    .await
}

/// Execute a sealed run with cooperative cancellation (`RunStatus::Aborted`),
/// automatic retries on `ItemOutcome::Error` ([`MAX_INFRA_RETRIES`]), and
/// explicit micro-USD cost rates.
pub async fn execute_sealed_run_cancellable(
    register: &EvalRunRegisterV1,
    tasks: &[TaskSpec],
    solver: &dyn Solver,
    sealer: &dyn RunSealer,
    assurance_level: &str,
    cancel: &AtomicBool,
    cost_rates: (u64, u64),
) -> Result<RunOutcome, RunnerError> {
    let register_receipt_id = sealer
        .seal_register(register)
        .await
        .map_err(|e| RunnerError::RegisterSealFailed(e.to_string()))?;

    let mut items = Vec::with_capacity(tasks.len() * register.attempts_per_task as usize);
    let mut pass_count = 0u32;
    let mut error_count = 0u32;
    let mut input_tokens = 0u64;
    let mut output_tokens = 0u64;
    let mut aborted = false;

    'outer: for task in tasks {
        for attempt in 0..register.attempts_per_task {
            if cancel.load(Ordering::Acquire) {
                aborted = true;
                break 'outer;
            }
            let mut out = solver.solve(task, attempt).await?;
            let mut retries = 0u32;
            while out.outcome == ItemOutcome::Error && retries < MAX_INFRA_RETRIES {
                if cancel.load(Ordering::Acquire) {
                    aborted = true;
                    break 'outer;
                }
                retries += 1;
                out = solver.solve(task, attempt).await?;
            }
            match out.outcome {
                ItemOutcome::Pass => pass_count += 1,
                ItemOutcome::Error => error_count += 1,
                _ => {}
            }
            input_tokens = input_tokens.saturating_add(out.input_tokens);
            output_tokens = output_tokens.saturating_add(out.output_tokens);
            items.push(ItemResult {
                task_id: task.task_id.clone(),
                attempt,
                outcome: out.outcome,
                verifier_exit: out.verifier_exit,
                transcript_sha256: out.transcript_sha256,
                solution_sha256: out.solution_sha256,
                input_tokens: out.input_tokens,
                output_tokens: out.output_tokens,
                wall_ms: out.wall_ms,
            });
        }
    }

    let item_count = items.len() as u32;
    let rroot = results_root(&items)?;
    let (rate, low, high) = if item_count > 0 {
        let r = pass_rate_bps(pass_count, item_count)?;
        let (l, h) = wilson_ci_bps(pass_count, item_count)?;
        (r, l, h)
    } else {
        (0, 0, 0)
    };

    // Aborted takes precedence; otherwise >5% infra errors marks the run Invalid.
    let status = if aborted {
        RunStatus::Aborted
    } else if item_count > 0 && u64::from(error_count) * 20 > u64::from(item_count) {
        RunStatus::Invalid
    } else {
        RunStatus::Completed
    };

    let cost_micro_usd = compute_cost_micro_usd(input_tokens, output_tokens, cost_rates.0, cost_rates.1);

    let complete = EvalRunCompleteV1 {
        schema_id: SCHEMA_EVAL_RUN_COMPLETE_V1.to_string(),
        lineage_id: register.lineage_id.clone(),
        suite_version: register.suite_version,
        run_id: register.run_id.clone(),
        register_receipt_id: register_receipt_id.clone(),
        status,
        results_root: rroot,
        item_count,
        pass_count,
        error_count,
        pass_rate_bps: rate,
        ci_low_bps: low,
        ci_high_bps: high,
        input_tokens,
        output_tokens,
        cost_micro_usd,
        assurance_level: assurance_level.to_string(),
    };

    let complete_receipt_id = sealer
        .seal_complete(&complete)
        .await
        .map_err(|e| RunnerError::CompleteSealFailed(e.to_string()))?;

    Ok(RunOutcome {
        register_receipt_id,
        complete_receipt_id,
        complete,
        items,
    })
}
