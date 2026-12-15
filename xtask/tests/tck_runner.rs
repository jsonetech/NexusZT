#[path = "../src/lib.rs"]
mod xtask;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde_json::{json, Value};
use xtask::tck::{
    analyze_values, execute_lanes_with, lockfile_version, parse_lanes, CommandOutput, CommandSpec,
    Lane, TckOptions,
};

fn report(requirements: &[(&str, &str)]) -> Value {
    let requirements = requirements
        .iter()
        .map(|(id, status)| json!({"id": id, "status": status, "tests": []}))
        .collect::<Vec<_>>();
    json!({
        "tck_version": "0.5.0",
        "schema_revision": "1",
        "requirements": requirements,
        "verdict": {"conformant": true, "tier_counts": {}}
    })
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask has a workspace parent")
        .to_path_buf()
}

fn temp_out(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("nexus-xtask-tck-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temporary TCK output directory");
    dir
}

fn options(out_dir: &Path) -> TckOptions {
    TckOptions {
        out_dir: out_dir.to_path_buf(),
        ..TckOptions::default()
    }
}

#[test]
fn parses_and_deduplicates_lanes() {
    assert_eq!(
        parse_lanes("A, b, A,C").expect("valid lanes"),
        vec![Lane::A, Lane::B, Lane::C]
    );
    assert!(parse_lanes("A,Z").is_err());
    assert!(parse_lanes(" , ").is_err());
}

#[test]
fn extracts_sdk_versions_from_lockfile() {
    let lockfile = r#"
[[package]]
name = "agent-client-protocol"
version = "0.9.1"

[[package]]
name = "agent-client-protocol-schema"
version = "0.9.1"
"#;
    assert_eq!(
        lockfile_version(lockfile, "agent-client-protocol").as_deref(),
        Some("0.9.1")
    );
    assert_eq!(
        lockfile_version(lockfile, "agent-client-protocol-schema").as_deref(),
        Some("0.9.1")
    );
    assert_eq!(lockfile_version(lockfile, "missing"), None);
}

#[test]
fn analysis_detects_regressions_and_skip_growth() {
    let a = report(&[]);
    let b = report(&[("ACP-X", "PASS"), ("ACP-SKIP", "SKIPPED")]);
    let c = report(&[
        ("ACP-X", "FAIL"),
        ("ACP-SKIP", "SKIPPED"),
        ("ACP-NEW", "SKIPPED"),
    ]);
    let analysis = analyze_values(&a, &b, &c).expect("analysis");
    assert_eq!(analysis.regressions, vec!["ACP-X"]);
    assert_eq!(analysis.b_skipped, 1);
    assert_eq!(analysis.c_skipped, 2);
}

#[test]
fn analysis_rejects_missing_or_mismatched_versions() {
    let a = report(&[]);
    let mut b = report(&[]);
    b["tck_version"] = json!("different");
    let c = report(&[]);
    assert!(analyze_values(&a, &b, &c).is_err());

    let mut missing = report(&[]);
    missing
        .as_object_mut()
        .expect("object")
        .remove("tck_version");
    assert!(analyze_values(&missing, &a, &c).is_err());
}

fn fake_runner(
    captured: &Arc<Mutex<Vec<CommandSpec>>>,
    b_report: Value,
    c_report: Value,
    exit_code: i32,
) -> impl Fn(&CommandSpec) -> anyhow::Result<CommandOutput> + Sync {
    let captured = Arc::clone(captured);
    move |spec| {
        captured.lock().expect("capture lock").push(spec.clone());
        let report_path = PathBuf::from(&spec.args[1]);
        let content = if spec.args[1].ends_with("report-A.json") {
            report(&[])
        } else if spec.args[1].ends_with("report-B.json") {
            b_report.clone()
        } else {
            c_report.clone()
        };
        fs::write(&report_path, serde_json::to_vec(&content)?)?;
        Ok(CommandOutput {
            code: exit_code,
            stdout: format!("fake acp-tck wrote {}", report_path.display()),
            stderr: String::new(),
        })
    }
}

#[test]
fn fake_executor_runs_all_lanes_with_expected_commands() {
    let out = temp_out("success");
    let captured = Arc::new(Mutex::new(Vec::new()));
    let runner = fake_runner(&captured, report(&[]), report(&[]), 0);
    execute_lanes_with(
        &[Lane::A, Lane::B, Lane::C],
        "agent --stdio",
        &options(&out),
        &repo_root(),
        Path::new("target/release/nexus-acp-proxy"),
        &runner,
    )
    .expect("all lanes pass");

    let specs = captured.lock().expect("capture lock");
    assert_eq!(specs.len(), 3);
    assert!(specs.iter().all(|spec| spec.program == "acp-tck"));
    let lane_a = specs
        .iter()
        .find(|spec| spec.args[1].ends_with("report-A.json"))
        .expect("lane A spec");
    assert_eq!(
        &lane_a.args[lane_a.args.len() - 2..],
        &["agent".to_owned(), "--stdio".to_owned()],
        "lane A must tokenize the agent command for acp-tck's shlex.join round-trip",
    );
    let lane_b = specs
        .iter()
        .find(|spec| spec.args[1].ends_with("report-B.json"))
        .expect("lane B spec");
    assert!(lane_b
        .args
        .iter()
        .any(|arg| arg == "agent-client-protocol-conductor"));
    let lane_c = specs
        .iter()
        .find(|spec| spec.args[1].ends_with("report-C.json"))
        .expect("lane C spec");
    assert!(lane_c
        .args
        .iter()
        .any(|arg| arg.contains("nexus-acp-proxy")));
}

#[test]
fn fake_executor_fails_closed_on_regression() {
    let out = temp_out("regression");
    let captured = Arc::new(Mutex::new(Vec::new()));
    let runner = fake_runner(
        &captured,
        report(&[("ACP-X", "PASS")]),
        report(&[("ACP-X", "FAIL")]),
        0,
    );
    let error = execute_lanes_with(
        &[Lane::A, Lane::B, Lane::C],
        "agent",
        &options(&out),
        &repo_root(),
        Path::new("target/release/nexus-acp-proxy"),
        &runner,
    )
    .expect_err("PASS -> FAIL must fail");
    assert!(error.to_string().contains("REGRESSION"));
}

#[test]
fn fake_executor_fails_closed_on_nonzero_lane_exit() {
    let out = temp_out("nonzero");
    let captured = Arc::new(Mutex::new(Vec::new()));
    let runner = fake_runner(&captured, report(&[]), report(&[]), 7);
    let error = execute_lanes_with(
        &[Lane::A, Lane::B, Lane::C],
        "agent",
        &options(&out),
        &repo_root(),
        Path::new("target/release/nexus-acp-proxy"),
        &runner,
    )
    .expect_err("nonzero lane exit must fail");
    assert!(error.to_string().contains("lane failures"));
}
