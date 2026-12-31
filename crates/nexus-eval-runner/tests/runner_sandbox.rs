// SPDX-License-Identifier: Apache-2.0
//! Tests for `nexus-eval-runner` (`M4`: `WP4.1`–`WP4.3`).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use async_trait::async_trait;
use nexus_eval_core::payloads::{EvalRunCompleteV1, EvalRunRegisterV1, RunStatus, SCHEMA_EVAL_RUN_REGISTER_V1};
use nexus_eval_runner::runner::{execute_sealed_run, NullSolver, OracleSolver, RunSealer, SolveOutput, Solver, TaskSpec};
use nexus_eval_runner::sandbox::{validate_verifier_copy_path, SandboxConfig};
use nexus_eval_runner::RunnerError;

const HEX_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

fn sample_register(attempts: u32) -> EvalRunRegisterV1 {
    EvalRunRegisterV1 {
        schema_id: SCHEMA_EVAL_RUN_REGISTER_V1.to_string(),
        lineage_id: "lin-m4".to_string(),
        suite_version: 0,
        run_id: "run-m4".to_string(),
        suite_root: HEX_A.to_string(),
        gate_config_sha256: HEX_A.to_string(),
        solver_kind: "oracle".to_string(),
        provider: "local".to_string(),
        model_id: "none".to_string(),
        sampling_params_sha256: HEX_A.to_string(),
        attempts_per_task: attempts,
        max_input_tokens: 1000,
        max_output_tokens: 1000,
        max_cost_micro_usd: 0,
        max_wall_ms: 10_000,
        runner_sha256: HEX_A.to_string(),
        seed_source: "fixed".to_string(),
    }
}

struct RecordingSealer {
    fail_register: bool,
    events: Arc<std::sync::Mutex<Vec<&'static str>>>,
}

#[async_trait]
impl RunSealer for RecordingSealer {
    async fn seal_register(&self, _payload: &EvalRunRegisterV1) -> Result<String, RunnerError> {
        self.events.lock().unwrap().push("register");
        if self.fail_register {
            return Err(RunnerError::RegisterSealFailed("forced failure".to_string()));
        }
        Ok("rec-reg".to_string())
    }

    async fn seal_complete(&self, _payload: &EvalRunCompleteV1) -> Result<String, RunnerError> {
        self.events.lock().unwrap().push("complete");
        Ok("rec-comp".to_string())
    }
}

struct FlagSolver {
    called: Arc<AtomicBool>,
    events: Arc<std::sync::Mutex<Vec<&'static str>>>,
}

#[async_trait]
impl Solver for FlagSolver {
    fn kind(&self) -> &str {
        "flag"
    }

    async fn solve(&self, _task: &TaskSpec, _attempt: u32) -> Result<SolveOutput, RunnerError> {
        self.called.store(true, Ordering::SeqCst);
        self.events.lock().unwrap().push("solve");
        Ok(SolveOutput {
            outcome: nexus_eval_core::payloads::ItemOutcome::Pass,
            verifier_exit: 0,
            transcript_sha256: HEX_A.to_string(),
            solution_sha256: HEX_A.to_string(),
            input_tokens: 1,
            output_tokens: 2,
            wall_ms: 3,
        })
    }
}

#[test]
fn docker_args_enforce_all_hardening_flags() {
    let cfg = SandboxConfig::hardened("ghcr.io/example/zt@sha256:deadbeef", "/tmp/work");
    let args = cfg
        .build_docker_args(&["pytest".to_string(), "-q".to_string()])
        .unwrap();
    for required in [
        "--network",
        "none",
        "--read-only",
        "--tmpfs",
        "/tmp",
        "--cap-drop",
        "ALL",
        "--security-opt",
        "no-new-privileges",
        "--pids-limit",
        "256",
        "--memory",
        "2g",
        "--cpus",
        "2",
        "--user",
        "65534:65534",
    ] {
        assert!(args.iter().any(|a| a == required), "missing flag {required}");
    }
}

#[test]
fn verifier_copy_rejects_symlinks_and_traversal() {
    assert!(validate_verifier_copy_path("src/main.rs", false).is_ok());
    assert!(validate_verifier_copy_path("src/main.rs", true).is_err());
    assert!(validate_verifier_copy_path("../secret", false).is_err());
    assert!(validate_verifier_copy_path("/etc/passwd", false).is_err());
}

#[tokio::test]
async fn register_seal_failure_prevents_execution() {
    let events = Arc::new(std::sync::Mutex::new(Vec::new()));
    let called = Arc::new(AtomicBool::new(false));
    let solver = FlagSolver {
        called: Arc::clone(&called),
        events: Arc::clone(&events),
    };
    let sealer = RecordingSealer {
        fail_register: true,
        events: Arc::clone(&events),
    };
    let tasks = vec![TaskSpec {
        task_id: "python-logsig".to_string(),
        task_digest: HEX_A.to_string(),
    }];

    let err = execute_sealed_run(&sample_register(1), &tasks, &solver, &sealer, "local")
        .await
        .unwrap_err();
    assert!(matches!(err, RunnerError::RegisterSealFailed(_)));
    assert!(!called.load(Ordering::SeqCst), "solver must never run if register seal fails");
    assert_eq!(*events.lock().unwrap(), vec!["register"]);
}

#[tokio::test]
async fn oracle_and_null_execute_in_strict_seal_order() {
    let events = Arc::new(std::sync::Mutex::new(Vec::new()));
    let sealer = RecordingSealer {
        fail_register: false,
        events: Arc::clone(&events),
    };
    let tasks = vec![TaskSpec {
        task_id: "python-logsig".to_string(),
        task_digest: HEX_A.to_string(),
    }];

    let oracle = OracleSolver {
        fixed_digest: HEX_A.to_string(),
    };
    let out = execute_sealed_run(&sample_register(2), &tasks, &oracle, &sealer, "local")
        .await
        .unwrap();
    assert_eq!(out.complete.status, RunStatus::Completed);
    assert_eq!(out.complete.pass_count, 2);
    assert_eq!(out.complete.item_count, 2);
    assert_eq!(*events.lock().unwrap(), vec!["register", "complete"]);

    let null = NullSolver {
        fixed_digest: HEX_A.to_string(),
    };
    let out_null = execute_sealed_run(&sample_register(1), &tasks, &null, &sealer, "local")
        .await
        .unwrap();
    assert_eq!(out_null.complete.pass_count, 0);
}
