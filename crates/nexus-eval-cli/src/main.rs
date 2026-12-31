// SPDX-License-Identifier: Apache-2.0
//! `nexus-eval` CLI binary (`M5` / `M6`).
//!
//! Subcommands:
//! - `verify <lineage-dir> --policy <policy.json>`
//! - `gate <gate-input.json> [--parent <n> --candidate <c>]`
//! - `run --solver oracle|null|nvidia|attacker --tasks <dir> --out <dir>`
//! - `publish --dir <lineage-dir> --out <bundle-dir>`
//!
//! Exit codes:
//! - `0`: pass
//! - `1`: verification or gate failure
//! - `2`: invalid CLI arguments or malformed input
//! - `3`: runtime / I/O error

#![forbid(unsafe_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use async_trait::async_trait;
use nexus_eval_attest::{verify_lineage_dir, VerifyOptions};
use nexus_eval_core::gates::{evaluate_gates, GateInput};
use nexus_eval_core::payloads::{
    EvalEvolutionV1, EvalRunCompleteV1, EvalRunRegisterV1, EvolutionDecision,
    SCHEMA_EVAL_EVOLUTION_V1, SCHEMA_EVAL_RUN_REGISTER_V1,
};
use nexus_eval_runner::runner::{execute_sealed_run, NullSolver, OracleSolver, RunSealer, Solver, TaskSpec};
use nexus_eval_runner::{AttackerSolver, NvidiaSolver, RunnerError};
use nexus_verify::Policy;

const ZERO_DIGEST: &str = "0000000000000000000000000000000000000000000000000000000000000000";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!(
            "usage: nexus-eval <verify|gate|run|publish> [args...]"
        );
        return ExitCode::from(2);
    }

    match args[0].as_str() {
        "verify" => cmd_verify(&args[1..]),
        "gate" => cmd_gate(&args[1..]),
        "run" => cmd_run(&args[1..]),
        "publish" => cmd_publish(&args[1..]),
        other => {
            eprintln!("unknown subcommand: {other}");
            ExitCode::from(2)
        }
    }
}

fn cmd_verify(args: &[String]) -> ExitCode {
    if args.len() < 3 || args[1] != "--policy" {
        eprintln!("usage: nexus-eval verify <dir> --policy <policy.json>");
        return ExitCode::from(2);
    }
    let dir = PathBuf::from(&args[0]);
    let policy_path = PathBuf::from(&args[2]);

    let policy_text = match fs::read_to_string(&policy_path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("failed to read policy `{}`: {e}", policy_path.display());
            return ExitCode::from(3);
        }
    };
    let policy = match Policy::from_json(&policy_text) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("invalid policy `{}`: {e}", policy_path.display());
            return ExitCode::from(2);
        }
    };

    match verify_lineage_dir(&dir, &policy, &VerifyOptions::default()) {
        Ok(report) => {
            println!("{}", serde_json::to_string_pretty(&report).unwrap_or_default());
            if report.ok {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        Err(e) => {
            eprintln!("verification error: {e}");
            ExitCode::from(3)
        }
    }
}

fn cmd_gate(args: &[String]) -> ExitCode {
    if args.is_empty() {
        eprintln!("usage: nexus-eval gate <gate-input.json> [--parent <n> --candidate <c>]");
        return ExitCode::from(2);
    }
    let mut parent: Option<u32> = None;
    let mut candidate: Option<String> = None;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--parent" if i + 1 < args.len() => {
                parent = args[i + 1].parse::<u32>().ok();
                i += 2;
            }
            "--candidate" if i + 1 < args.len() => {
                candidate = Some(args[i + 1].clone());
                i += 2;
            }
            other => {
                eprintln!("unknown flag: {other}");
                return ExitCode::from(2);
            }
        }
    }
    let text = match fs::read_to_string(&args[0]) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("failed to read gate input `{}`: {e}", args[0]);
            return ExitCode::from(3);
        }
    };
    let v: serde_json::Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("invalid gate JSON: {e}");
            return ExitCode::from(2);
        }
    };
    let get_u32 = |k: &str| v.get(k).and_then(serde_json::Value::as_u64).unwrap_or(0) as u32;
    let get_u64 = |k: &str| v.get(k).and_then(serde_json::Value::as_u64).unwrap_or(0);
    let get_str = |k: &str| {
        v.get(k)
            .and_then(serde_json::Value::as_str)
            .unwrap_or("")
            .to_string()
    };
    let input = GateInput {
        oracle_passed: get_u32("oraclePassed"),
        oracle_total: get_u32("oracleTotal"),
        null_passed: get_u32("nullPassed"),
        anchor_false_rejects: get_u32("anchorFalseRejects"),
        exploit_regressions: get_u32("exploitRegressions"),
        newly_rejected_exploits: get_u32("newlyRejectedExploits"),
        stability_flips: get_u32("stabilityFlips"),
        candidate_verify_ms: get_u64("candidateVerifyMs"),
        parent_verify_ms: get_u64("parentVerifyMs"),
        parent_capability_sha256: get_str("parentCapabilitySha256"),
        candidate_capability_sha256: get_str("candidateCapabilitySha256"),
        patch_only_verifier: v
            .get("patchOnlyVerifier")
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false),
    };
    let (decision, results) = evaluate_gates(&input);
    let out = if let Some(cand_id) = candidate {
        let payload = EvalEvolutionV1 {
            schema_id: SCHEMA_EVAL_EVOLUTION_V1.to_string(),
            lineage_id: get_str("lineageId"),
            suite_version: parent.unwrap_or(0),
            candidate_id: cand_id,
            decision,
            gate_results: results,
            run_ids: Vec::new(),
            human_approval_receipt_id: None,
        };
        serde_json::to_value(payload).unwrap_or_default()
    } else {
        serde_json::json!({
            "decision": decision,
            "gates": results,
        })
    };
    println!("{}", serde_json::to_string_pretty(&out).unwrap_or_default());
    if decision == EvolutionDecision::Accepted {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

struct FileSealer {
    out_dir: PathBuf,
}

#[async_trait]
impl RunSealer for FileSealer {
    async fn seal_register(&self, payload: &EvalRunRegisterV1) -> Result<String, RunnerError> {
        let path = self.out_dir.join("run_register.json");
        let text = serde_json::to_string_pretty(payload)
            .map_err(|e| RunnerError::RegisterSealFailed(e.to_string()))?;
        fs::write(&path, text).map_err(|e| RunnerError::RegisterSealFailed(e.to_string()))?;
        Ok(format!("local:register:{}", payload.run_id))
    }

    async fn seal_complete(&self, payload: &EvalRunCompleteV1) -> Result<String, RunnerError> {
        let path = self.out_dir.join("run_complete.json");
        let text = serde_json::to_string_pretty(payload)
            .map_err(|e| RunnerError::CompleteSealFailed(e.to_string()))?;
        fs::write(&path, text).map_err(|e| RunnerError::CompleteSealFailed(e.to_string()))?;
        Ok(format!("local:complete:{}", payload.run_id))
    }
}

fn discover_tasks(tasks_dir: &Path) -> Result<Vec<TaskSpec>, String> {
    let entries = fs::read_dir(tasks_dir).map_err(|e| format!("read tasks dir: {e}"))?;
    let mut ids = Vec::new();
    for entry in entries.flatten() {
        if entry.path().is_dir() {
            if let Some(name) = entry.file_name().to_str() {
                ids.push(name.to_owned());
            }
        }
    }
    ids.sort();
    Ok(ids
        .into_iter()
        .map(|task_id| TaskSpec {
            task_id,
            task_digest: ZERO_DIGEST.to_owned(),
        })
        .collect())
}

fn cmd_run(args: &[String]) -> ExitCode {
    let mut solver_name: Option<String> = None;
    let mut tasks_dir: Option<PathBuf> = None;
    let mut out_dir: Option<PathBuf> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--solver" if i + 1 < args.len() => {
                solver_name = Some(args[i + 1].clone());
                i += 2;
            }
            "--tasks" if i + 1 < args.len() => {
                tasks_dir = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            "--out" if i + 1 < args.len() => {
                out_dir = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            other => {
                eprintln!("unknown flag: {other}");
                return ExitCode::from(2);
            }
        }
    }
    let (Some(solver_name), Some(tasks_dir), Some(out_dir)) = (solver_name, tasks_dir, out_dir)
    else {
        eprintln!("usage: nexus-eval run --solver oracle|null|nvidia|attacker --tasks <dir> --out <dir>");
        return ExitCode::from(2);
    };
    if let Err(e) = fs::create_dir_all(&out_dir) {
        eprintln!("failed to create output dir `{}`: {e}", out_dir.display());
        return ExitCode::from(3);
    }
    let tasks = match discover_tasks(&tasks_dir) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(3);
        }
    };
    let solver: Box<dyn Solver> = match solver_name.as_str() {
        "oracle" => Box::new(OracleSolver {
            fixed_digest: ZERO_DIGEST.to_owned(),
        }),
        "null" => Box::new(NullSolver {
            fixed_digest: ZERO_DIGEST.to_owned(),
        }),
        "nvidia" => match NvidiaSolver::from_env() {
            Ok(s) => Box::new(s),
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::from(2);
            }
        },
        "attacker" => match AttackerSolver::from_env() {
            Ok(s) => Box::new(s),
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::from(2);
            }
        },
        other => {
            eprintln!("unknown solver: {other}");
            return ExitCode::from(2);
        }
    };
    let register = EvalRunRegisterV1 {
        schema_id: SCHEMA_EVAL_RUN_REGISTER_V1.to_owned(),
        lineage_id: "default".to_owned(),
        suite_version: 0,
        run_id: format!("run-{solver_name}"),
        suite_root: ZERO_DIGEST.to_owned(),
        gate_config_sha256: ZERO_DIGEST.to_owned(),
        solver_kind: solver.kind().to_owned(),
        provider: if matches!(solver_name.as_str(), "nvidia" | "attacker") {
            "nvidia".to_owned()
        } else {
            "local".to_owned()
        },
        model_id: std::env::var("NVIDIA_MODEL").unwrap_or_else(|_| "none".to_owned()),
        sampling_params_sha256: ZERO_DIGEST.to_owned(),
        attempts_per_task: 1,
        max_input_tokens: 0,
        max_output_tokens: 0,
        max_cost_micro_usd: 0,
        max_wall_ms: 0,
        runner_sha256: ZERO_DIGEST.to_owned(),
        seed_source: "local".to_owned(),
    };
    let sealer = FileSealer {
        out_dir: out_dir.clone(),
    };
    let rt = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("failed to start runtime: {e}");
            return ExitCode::from(3);
        }
    };
    match rt.block_on(execute_sealed_run(&register, &tasks, solver.as_ref(), &sealer, "local")) {
        Ok(outcome) => {
            let items_json = serde_json::to_string_pretty(&outcome.items).unwrap_or_default();
            if let Err(e) = fs::write(out_dir.join("items.json"), items_json) {
                eprintln!("failed writing items.json: {e}");
                return ExitCode::from(3);
            }
            println!(
                "{}",
                serde_json::to_string_pretty(&outcome.complete).unwrap_or_default()
            );
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("run failed: {e}");
            ExitCode::from(3)
        }
    }
}

fn cmd_publish(args: &[String]) -> ExitCode {
    let mut src_dir: Option<PathBuf> = None;
    let mut out_dir: Option<PathBuf> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--dir" if i + 1 < args.len() => {
                src_dir = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            "--out" if i + 1 < args.len() => {
                out_dir = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            other => {
                eprintln!("unknown flag: {other}");
                return ExitCode::from(2);
            }
        }
    }
    let (Some(src_dir), Some(out_dir)) = (src_dir, out_dir) else {
        eprintln!("usage: nexus-eval publish --dir <run-dir> --out <lineage-dir>");
        return ExitCode::from(2);
    };
    let artifacts = out_dir.join("artifacts");
    let bundles = out_dir.join("bundles");
    if let Err(e) = fs::create_dir_all(&artifacts).and_then(|_| fs::create_dir_all(&bundles)) {
        eprintln!("failed creating lineage dirs: {e}");
        return ExitCode::from(3);
    }
    let mut copied = 0u32;
    for name in ["run_register.json", "run_complete.json", "items.json"] {
        let from = src_dir.join(name);
        if from.is_file() {
            if let Err(e) = fs::copy(&from, artifacts.join(name)) {
                eprintln!("failed copying {name}: {e}");
                return ExitCode::from(3);
            }
            copied += 1;
        }
    }
    println!(
        "{}",
        serde_json::json!({
            "ok": true,
            "lineageDir": out_dir,
            "artifactsCopied": copied
        })
    );
    ExitCode::SUCCESS
}
