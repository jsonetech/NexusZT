// SPDX-License-Identifier: Apache-2.0
//! `nexus-eval` CLI binary (`M5` / `M6`).
//!
//! Subcommands:
//! - `verify <lineage-dir> --policy <policy.json>`
//! - `gate <gate-input.json>`
//!
//! Exit codes:
//! - `0`: pass
//! - `1`: verification or gate failure
//! - `2`: invalid CLI arguments or malformed input
//! - `3`: runtime / I/O error

#![forbid(unsafe_code)]

use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use nexus_eval_attest::{verify_lineage_dir, VerifyOptions};
use nexus_eval_core::gates::{evaluate_gates, GateInput};
use nexus_eval_core::payloads::EvolutionDecision;
use nexus_verify::Policy;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: nexus-eval verify <dir> --policy <policy.json>");
        return ExitCode::from(2);
    }

    match args[0].as_str() {
        "verify" => cmd_verify(&args[1..]),
        "gate" => cmd_gate(&args[1..]),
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
    if args.len() != 1 {
        eprintln!("usage: nexus-eval gate <gate-input.json>");
        return ExitCode::from(2);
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
    let out = serde_json::json!({
        "decision": decision,
        "gates": results,
    });
    println!("{}", serde_json::to_string_pretty(&out).unwrap_or_default());
    if decision == EvolutionDecision::Accepted {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}
