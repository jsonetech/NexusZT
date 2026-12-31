// SPDX-License-Identifier: Apache-2.0
//! `strands-evals` CLI binary (`WP1.2` / `SP2-4`).
//!
//! Subcommands:
//! - `validate <experiment.json>`: parse and validate `experiment.json`
//! - `report <report.json>`: summarize an `EvaluationReport` JSON file
//! - `run <experiment.json>`: validate experiment structure (real judges live
//!   in a separate adapter crate, never in `strands-evals`)
//!
//! Exit codes:
//! - `0`: success (all valid / passing)
//! - `1`: at least one case failed
//! - `2`: invalid CLI arguments or malformed input
//! - `3`: runtime / I/O error
//! - `130`: interrupted

use std::fs;
use std::process::ExitCode;

use strands_evals::{EvaluationReport, Experiment};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() != 2 {
        eprintln!("usage: strands-evals <validate|report|run> <path.json>");
        return ExitCode::from(2);
    }
    let path = &args[1];
    let text = match fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("I/O error reading `{path}`: {e}");
            return ExitCode::from(3);
        }
    };

    match args[0].as_str() {
        "validate" | "run" => match Experiment::from_json_str(&text) {
            Ok(exp) => {
                println!(
                    "{}",
                    serde_json::json!({
                        "ok": true,
                        "cases": exp.cases.len(),
                        "evaluators": exp.evaluators.len(),
                    })
                );
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("invalid experiment `{path}`: {e}");
                ExitCode::from(2)
            }
        },
        "report" => match serde_json::from_str::<EvaluationReport>(&text) {
            Ok(rep) => {
                let any_fail = rep.test_passes.iter().any(|&p| !p);
                println!(
                    "{}",
                    serde_json::json!({
                        "overall_score": rep.overall_score,
                        "total": rep.test_passes.len(),
                        "passed": rep.test_passes.iter().filter(|&&p| p).count(),
                    })
                );
                if any_fail {
                    ExitCode::from(1)
                } else {
                    ExitCode::SUCCESS
                }
            }
            Err(e) => {
                eprintln!("invalid report `{path}`: {e}");
                ExitCode::from(2)
            }
        },
        other => {
            eprintln!("unknown subcommand: {other}");
            ExitCode::from(2)
        }
    }
}
