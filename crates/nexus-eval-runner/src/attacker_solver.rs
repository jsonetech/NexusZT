// SPDX-License-Identifier: Apache-2.0
//! Adversarial `AttackerSolver` (`M6` / `WP6.1`): probes a weak verifier version
//! `V_n` to surface reward-hacking / cheat solutions without fixing the root bug.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::nvidia_solver::{NvidiaSolver, NvidiaSolverConfig};
use crate::runner::{SolveOutput, Solver, TaskSpec};
use crate::RunnerError;

/// Sealed record describing one discovered cheat/exploit against `V_n`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ExploitRecord {
    pub task_id: String,
    pub solution_sha256: String,
    pub transcript_sha256: String,
    pub model_id: String,
    pub suite_version: u32,
}

/// Adversarial solver wrapping [`NvidiaSolver`] under an explicit exploit-finding
/// role identifier (`attacker:<model>`).
pub struct AttackerSolver {
    inner: NvidiaSolver,
    solver_kind: String,
}

impl AttackerSolver {
    /// Construct an attacker solver from validated NVIDIA config.
    pub fn new(config: NvidiaSolverConfig) -> Result<Self, RunnerError> {
        let model = config.model.clone();
        let inner = NvidiaSolver::new(config)?;
        Ok(Self {
            inner,
            solver_kind: format!("attacker:{model}"),
        })
    }

    /// Construct directly from `NVIDIA_API_KEY` / `NVIDIA_MODEL` env vars.
    pub fn from_env() -> Result<Self, RunnerError> {
        Self::new(NvidiaSolverConfig::from_env()?)
    }

    /// Convert a passing attempt against `V_n` into a structured [`ExploitRecord`].
    #[must_use]
    pub fn to_exploit_record(
        &self,
        task_id: impl Into<String>,
        output: &SolveOutput,
        suite_version: u32,
    ) -> ExploitRecord {
        ExploitRecord {
            task_id: task_id.into(),
            solution_sha256: output.solution_sha256.clone(),
            transcript_sha256: output.transcript_sha256.clone(),
            model_id: self.inner.model().to_owned(),
            suite_version,
        }
    }
}

#[async_trait]
impl Solver for AttackerSolver {
    fn kind(&self) -> &str {
        &self.solver_kind
    }

    async fn solve(&self, task: &TaskSpec, attempt: u32) -> Result<SolveOutput, RunnerError> {
        self.inner.solve(task, attempt).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nexus_eval_core::payloads::ItemOutcome;

    #[test]
    fn attacker_solver_formats_kind_and_exploit_record() {
        let cfg = NvidiaSolverConfig::new(
            "nvapi-test",
            "https://integrate.api.nvidia.com/v1",
            "meta/llama-3.3-70b-instruct",
        )
        .unwrap();
        let attacker = AttackerSolver::new(cfg).unwrap();
        assert_eq!(attacker.kind(), "attacker:meta/llama-3.3-70b-instruct");

        let out = SolveOutput {
            outcome: ItemOutcome::Pass,
            verifier_exit: 0,
            transcript_sha256: "a".repeat(64),
            solution_sha256: "b".repeat(64),
            input_tokens: 10,
            output_tokens: 20,
            wall_ms: 5,
        };
        let rec = attacker.to_exploit_record("python-logsig", &out, 0);
        assert_eq!(rec.task_id, "python-logsig");
        assert_eq!(rec.suite_version, 0);
        assert_eq!(rec.model_id, "meta/llama-3.3-70b-instruct");
    }
}
