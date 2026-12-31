// SPDX-License-Identifier: Apache-2.0
//! Positive and negative tamper tests for `nexus-eval-attest` (`V1`–`V8`).

use std::fs;
use std::path::Path;

use nexus_acp::merkle::{leaf_hash_bytes, merkle_root};
use nexus_acp::receipt::{canonical_strict, sha256_hex};
use nexus_acp::salted_commitment::SaltedCommitment;
use nexus_eval_attest::{verify_lineage_dir, AnchorReveal, LogEntry, VerifyOptions, WitnessIndependence};
use nexus_eval_core::digest::results_root;
use nexus_eval_core::payloads::{
    EvalEvolutionV1, EvalRunCompleteV1, EvalRunRegisterV1, EvalSpecV1, EvolutionDecision,
    GateResult, ItemOutcome, ItemResult, RunStatus, SCHEMA_EVAL_EVOLUTION_V1,
    SCHEMA_EVAL_RUN_COMPLETE_V1, SCHEMA_EVAL_RUN_REGISTER_V1, SCHEMA_EVAL_SPEC_V1,
};
use nexus_eval_core::stats::{pass_rate_bps, wilson_ci_bps};
use nexus_verify::{Policy, PolicyIssuer, PolicyRequirements};
use serde_json::to_value;
use tempfile::TempDir;

const HEX_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

fn test_policy() -> Policy {
    Policy {
        policy_version: 1,
        issuers: vec![PolicyIssuer {
            kid: "issuer-1".to_string(),
            public_key: HEX_A.to_string(),
        }],
        tsa_roots: vec![],
        witnesses: vec![],
        logs: vec![],
        require: PolicyRequirements::default(),
    }
}

fn compute_root(entries: &[LogEntry]) -> String {
    let leaves: Vec<[u8; 32]> = entries
        .iter()
        .map(|e| leaf_hash_bytes(&canonical_strict(&to_value(e).unwrap()).unwrap()))
        .collect();
    nexus_acp::encode_hex(&merkle_root(&leaves))
}

fn write_log(dir: &Path, entries: &[LogEntry]) {
    let mut text = String::new();
    for e in entries {
        text.push_str(&serde_json::to_string(e).unwrap());
        text.push('\n');
    }
    fs::write(dir.join("log.jsonl"), text).unwrap();
}

fn build_valid_lineage() -> (TempDir, Vec<LogEntry>, VerifyOptions, String) {
    let tmp = TempDir::new().unwrap();
    let artifacts = tmp.path().join("artifacts");
    fs::create_dir_all(&artifacts).unwrap();

    let anchor_bytes = b"secret-anchor-manifest-v0".to_vec();
    let salt = [0x42u8; 32];
    let commit = SaltedCommitment::new(salt, &anchor_bytes);

    let items = vec![ItemResult {
        task_id: "python-logsig".to_string(),
        attempt: 0,
        outcome: ItemOutcome::Pass,
        verifier_exit: 0,
        transcript_sha256: HEX_A.to_string(),
        solution_sha256: HEX_A.to_string(),
        input_tokens: 10,
        output_tokens: 5,
        wall_ms: 100,
    }];
    let items_json = serde_json::to_vec(&items).unwrap();
    let items_hash = sha256_hex(&items_json);
    fs::write(artifacts.join(&items_hash), &items_json).unwrap();
    let rroot = results_root(&items).unwrap();
    let rate = pass_rate_bps(1, 1).unwrap();
    let (low, high) = wilson_ci_bps(1, 1).unwrap();

    let entries = vec![
        LogEntry {
            receipt_id: "r-spec".to_string(),
            issuer_kid: "issuer-1".to_string(),
            payload: to_value(EvalSpecV1 {
                schema_id: SCHEMA_EVAL_SPEC_V1.to_string(),
                lineage_id: "lin-1".to_string(),
                suite_version: 0,
                capability_statement_sha256: HEX_A.to_string(),
                suite_root: HEX_A.to_string(),
                task_count: 1,
                gate_config_sha256: HEX_A.to_string(),
                anchor_commitment: nexus_acp::encode_hex(&commit.commitment),
            })
            .unwrap(),
        },
        LogEntry {
            receipt_id: "r-reg-1".to_string(),
            issuer_kid: "issuer-1".to_string(),
            payload: to_value(EvalRunRegisterV1 {
                schema_id: SCHEMA_EVAL_RUN_REGISTER_V1.to_string(),
                lineage_id: "lin-1".to_string(),
                suite_version: 0,
                run_id: "run-1".to_string(),
                suite_root: HEX_A.to_string(),
                gate_config_sha256: HEX_A.to_string(),
                solver_kind: "oracle".to_string(),
                provider: "local".to_string(),
                model_id: "none".to_string(),
                sampling_params_sha256: HEX_A.to_string(),
                attempts_per_task: 1,
                max_input_tokens: 1000,
                max_output_tokens: 1000,
                max_cost_micro_usd: 0,
                max_wall_ms: 10_000,
                runner_sha256: HEX_A.to_string(),
                seed_source: "fixed".to_string(),
            })
            .unwrap(),
        },
        LogEntry {
            receipt_id: "r-comp-1".to_string(),
            issuer_kid: "issuer-1".to_string(),
            payload: to_value(EvalRunCompleteV1 {
                schema_id: SCHEMA_EVAL_RUN_COMPLETE_V1.to_string(),
                lineage_id: "lin-1".to_string(),
                suite_version: 0,
                run_id: "run-1".to_string(),
                register_receipt_id: "r-reg-1".to_string(),
                status: RunStatus::Completed,
                results_root: rroot,
                item_count: 1,
                pass_count: 1,
                error_count: 0,
                pass_rate_bps: rate,
                ci_low_bps: low,
                ci_high_bps: high,
                input_tokens: 10,
                output_tokens: 5,
                cost_micro_usd: 0,
                assurance_level: "local".to_string(),
            })
            .unwrap(),
        },
        LogEntry {
            receipt_id: "r-ev-1".to_string(),
            issuer_kid: "issuer-1".to_string(),
            payload: to_value(EvalEvolutionV1 {
                schema_id: SCHEMA_EVAL_EVOLUTION_V1.to_string(),
                lineage_id: "lin-1".to_string(),
                suite_version: 1,
                candidate_id: "cand-1".to_string(),
                decision: EvolutionDecision::Rejected,
                gate_results: vec![GateResult {
                    gate_id: "G5_improvement".to_string(),
                    pass: false,
                    observed: "0".to_string(),
                    threshold: ">=1".to_string(),
                }],
                run_ids: vec!["run-1".to_string()],
                human_approval_receipt_id: None,
            })
            .unwrap(),
        },
    ];
    write_log(tmp.path(), &entries);
    let root = compute_root(&entries);
    let mut opts = VerifyOptions {
        expected_root_hex: Some(root),
        anchor_reveal: Some(AnchorReveal {
            value_bytes: anchor_bytes,
            salt_hex: nexus_acp::encode_hex(&salt),
        }),
        ..VerifyOptions::default()
    };
    opts.run_items_artifacts.insert("run-1".to_string(), items_hash.clone());
    (tmp, entries, opts, items_hash)
}

#[test]
fn valid_lineage_passes_v1_through_v8() {
    let (tmp, _entries, opts, _items_hash) = build_valid_lineage();
    let report = verify_lineage_dir(tmp.path(), &test_policy(), &opts).unwrap();
    assert!(report.ok, "checks: {:?}", report.checks);
    assert_eq!(report.witness_independence, WitnessIndependence::None);
    assert!(report.disclosure.contains("this published lineage only"));
}

#[test]
fn v1_rejects_foreign_issuer() {
    let (tmp, mut entries, opts, _) = build_valid_lineage();
    entries[0].issuer_kid = "evil-issuer".to_string();
    write_log(tmp.path(), &entries);
    let report = verify_lineage_dir(tmp.path(), &test_policy(), &opts).unwrap();
    assert!(!report.ok);
    assert!(!report.checks.iter().find(|c| c.check_id == "V1_issuer_policy").unwrap().pass);
}

#[test]
fn v2_rejects_dropped_or_reordered_receipt() {
    let (tmp, mut entries, opts, _) = build_valid_lineage();
    entries.swap(0, 1);
    write_log(tmp.path(), &entries);
    let report = verify_lineage_dir(tmp.path(), &test_policy(), &opts).unwrap();
    assert!(!report.checks.iter().find(|c| c.check_id == "V2_merkle_root").unwrap().pass);

    entries.pop();
    write_log(tmp.path(), &entries);
    let report2 = verify_lineage_dir(tmp.path(), &test_policy(), &opts).unwrap();
    assert!(!report2.checks.iter().find(|c| c.check_id == "V2_merkle_root").unwrap().pass);
}

#[test]
fn v4_rejects_tampered_artifact() {
    let (tmp, _entries, opts, items_hash) = build_valid_lineage();
    fs::write(tmp.path().join("artifacts").join(&items_hash), b"corrupted").unwrap();
    let report = verify_lineage_dir(tmp.path(), &test_policy(), &opts).unwrap();
    assert!(!report.checks.iter().find(|c| c.check_id == "V4_artifacts_integrity").unwrap().pass);
}

#[test]
fn v5_rejects_tampered_metric() {
    let (tmp, mut entries, mut opts, _) = build_valid_lineage();
    entries[2].payload["passRateBps"] = serde_json::json!(9999);
    write_log(tmp.path(), &entries);
    opts.expected_root_hex = Some(compute_root(&entries));
    let report = verify_lineage_dir(tmp.path(), &test_policy(), &opts).unwrap();
    assert!(!report.checks.iter().find(|c| c.check_id == "V5_metrics_and_results_root").unwrap().pass);
}

#[test]
fn v6_rejects_complete_without_prior_register() {
    let (tmp, mut entries, mut opts, _) = build_valid_lineage();
    entries.remove(1); // remove r-reg-1
    write_log(tmp.path(), &entries);
    opts.expected_root_hex = Some(compute_root(&entries));
    let report = verify_lineage_dir(tmp.path(), &test_policy(), &opts).unwrap();
    assert!(!report.checks.iter().find(|c| c.check_id == "V6_register_complete_pairing").unwrap().pass);
}

#[test]
fn v7_rejects_decision_contradicting_gates() {
    let (tmp, mut entries, mut opts, _) = build_valid_lineage();
    entries[3].payload["decision"] = serde_json::json!("accepted");
    write_log(tmp.path(), &entries);
    opts.expected_root_hex = Some(compute_root(&entries));
    let report = verify_lineage_dir(tmp.path(), &test_policy(), &opts).unwrap();
    assert!(!report.checks.iter().find(|c| c.check_id == "V7_gates_and_evolution").unwrap().pass);
}

#[test]
fn v8_rejects_wrong_anchor_salt() {
    let (tmp, _entries, mut opts, _) = build_valid_lineage();
    opts.anchor_reveal.as_mut().unwrap().salt_hex = nexus_acp::encode_hex(&[0x99u8; 32]);
    let report = verify_lineage_dir(tmp.path(), &test_policy(), &opts).unwrap();
    assert!(!report.checks.iter().find(|c| c.check_id == "V8_anchor_commitment").unwrap().pass);
}
