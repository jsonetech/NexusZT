// SPDX-License-Identifier: Apache-2.0
//! Integration tests verifying `strands-evals` CLI exit codes (`0`, `1`, `2`, `3`).

use std::fs;
use std::process::Command;

use tempfile::TempDir;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_strands-evals")
}

#[test]
fn cli_validate_exit_0_on_valid_experiment() {
    let tmp = TempDir::new().unwrap();
    let p = tmp.path().join("experiment.json");
    fs::write(
        &p,
        r#"{"cases":[],"evaluators":[{"evaluator_type":"Equals","value":"ok"}]}"#,
    )
    .unwrap();
    let out = Command::new(bin())
        .args(["validate", p.to_str().unwrap()])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
}

#[test]
fn cli_report_exit_1_when_any_case_fails() {
    let tmp = TempDir::new().unwrap();
    let p = tmp.path().join("report.json");
    fs::write(
        &p,
        r#"{"overall_score":0.5,"scores":[1.0,0.0],"cases":[{},{}],"test_passes":[true,false]}"#,
    )
    .unwrap();
    let out = Command::new(bin())
        .args(["report", p.to_str().unwrap()])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
}

#[test]
fn cli_exit_2_on_invalid_args_or_json() {
    let out = Command::new(bin()).arg("validate").output().unwrap();
    assert_eq!(out.status.code(), Some(2));

    let tmp = TempDir::new().unwrap();
    let p = tmp.path().join("bad.json");
    fs::write(&p, "{bad").unwrap();
    let out2 = Command::new(bin())
        .args(["validate", p.to_str().unwrap()])
        .output()
        .unwrap();
    assert_eq!(out2.status.code(), Some(2));
}

#[test]
fn cli_exit_3_on_missing_file() {
    let out = Command::new(bin())
        .args(["validate", "nonexistent-file-12345.json"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(3));
}
