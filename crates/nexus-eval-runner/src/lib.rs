// SPDX-License-Identifier: Apache-2.0
//! Isolated evaluation runner for NexusZT Eval (`M4`: `WP4.1`–`WP4.3`).
//!
//! - [`sandbox`]: Hardened Docker command builder (no network, read-only root,
//!   dropped caps, `no-new-privileges`, pids/memory/cpu limits, non-root user).
//!   Fails closed when Docker is unavailable — never falls back to unsandboxed
//!   host execution.
//! - [`runner`]: `Solver` trait, `OracleSolver`, `NullSolver`, `Sealer` port,
//!   and strict `seal(register) -> execute -> seal(complete)` lifecycle ordering.

#![forbid(unsafe_code)]

pub mod attacker_solver;
pub mod nvidia_solver;
pub mod runner;
pub mod sandbox;

pub use attacker_solver::{AttackerSolver, ExploitRecord};
pub use nvidia_solver::{NvidiaSolver, NvidiaSolverConfig, DEFAULT_NVIDIA_BASE_URL};

use thiserror::Error;

/// Errors returned by `nexus-eval-runner`.
#[derive(Debug, Error)]
pub enum RunnerError {
    /// Docker binary is missing or cannot be invoked; no unsandboxed fallback exists.
    #[error("docker sandbox unavailable: {0}")]
    DockerUnavailable(String),

    /// An isolated container execution failed at the infrastructure level.
    #[error("sandbox execution failed: {0}")]
    Sandbox(String),

    /// Sealing the `eval.run.register.v1` receipt failed; execution was aborted.
    #[error("failed to seal register receipt (run not executed): {0}")]
    RegisterSealFailed(String),

    /// Sealing the `eval.run.complete.v1` receipt failed.
    #[error("failed to seal complete receipt: {0}")]
    CompleteSealFailed(String),

    /// Core contract error (digest, stats, path validation).
    #[error("eval core error: {0}")]
    Core(#[from] nexus_eval_core::EvalCoreError),

    /// Invalid runner configuration.
    #[error("invalid config: {0}")]
    InvalidConfig(String),
}
