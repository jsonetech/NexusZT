// SPDX-License-Identifier: Apache-2.0
//! Contract tests for `nexus-eval-core` (`WP2.1` + `WP2.2`).

use nexus_eval_core::digest::{
    reject_symlink, results_root, suite_root, task_digest, validate_task_path, SuiteTaskEntry,
    TaskFileEntry,
};
use nexus_eval_core::gates::{evaluate_gates, GateInput};
use nexus_eval_core::payloads::{
    to_canonical_strict, EvalSpecV1, EvolutionDecision, ItemOutcome, ItemResult,
    SCHEMA_EVAL_SPEC_V1,
};
use nexus_eval_core::stats::{mcnemar_one_sided_p, pass_rate_bps, wilson_ci_bps};
use proptest::prelude::*;

const HEX_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const HEX_B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

#[test]
fn wilson_ci_matches_roadmap_mandatory_vectors() {
    let cases = [
        (0, 28, 0, 0, 1207),
        (14, 28, 5000, 3263, 6737),
        (28, 28, 10000, 8793, 10000),
        (7, 10, 7000, 3967, 8923),
    ];
    for (pass, total, want_rate, want_low, want_high) in cases {
        assert_eq!(pass_rate_bps(pass, total).unwrap(), want_rate);
        assert_eq!(wilson_ci_bps(pass, total).unwrap(), (want_low, want_high));
    }
}

#[test]
fn mcnemar_exact_one_sided_vectors() {
    let p50 = mcnemar_one_sided_p(5, 0).unwrap();
    let p40 = mcnemar_one_sided_p(4, 0).unwrap();
    assert!((p50 - 0.03125).abs() < 1e-12, "got {p50}");
    assert!((p40 - 0.0625).abs() < 1e-12, "got {p40}");
    assert!(p50 < 0.05);
    assert!(p40 > 0.05);
}

#[test]
fn task_path_and_symlink_rejections() {
    for bad in [
        "",
        "/etc/passwd",
        "../escape",
        "a/../b",
        "a\\b",
        "C:/win",
        "a\0b",
        "a//b",
        "./x",
    ] {
        assert!(validate_task_path(bad).is_err(), "expected err for {bad:?}");
    }
    assert!(validate_task_path("verifier/main.py").is_ok());
    assert!(reject_symlink("verifier/link", true).is_err());
    assert!(reject_symlink("verifier/file", false).is_ok());
}

#[test]
fn task_digest_suite_root_and_results_root_are_order_independent() {
    let f1 = TaskFileEntry {
        path: "a.py".to_string(),
        executable: false,
        sha256: HEX_A.to_string(),
    };
    let f2 = TaskFileEntry {
        path: "b.sh".to_string(),
        executable: true,
        sha256: HEX_B.to_string(),
    };
    assert_eq!(
        task_digest(&[f1.clone(), f2.clone()]).unwrap(),
        task_digest(&[f2, f1]).unwrap()
    );

    let t1 = SuiteTaskEntry {
        task_id: "go-logsig".to_string(),
        task_digest: HEX_A.to_string(),
    };
    let t2 = SuiteTaskEntry {
        task_id: "python-logsig".to_string(),
        task_digest: HEX_B.to_string(),
    };
    assert_eq!(
        suite_root(&[t1.clone(), t2.clone()]).unwrap(),
        suite_root(&[t2, t1]).unwrap()
    );

    let i1 = ItemResult {
        task_id: "python-logsig".to_string(),
        attempt: 0,
        outcome: ItemOutcome::Pass,
        verifier_exit: 0,
        transcript_sha256: HEX_A.to_string(),
        solution_sha256: HEX_B.to_string(),
        input_tokens: 100,
        output_tokens: 50,
        wall_ms: 250,
    };
    let i2 = ItemResult {
        attempt: 1,
        outcome: ItemOutcome::Fail,
        verifier_exit: 17,
        ..i1.clone()
    };
    assert_eq!(
        results_root(&[i1.clone(), i2.clone()]).unwrap(),
        results_root(&[i2, i1]).unwrap()
    );
}

#[test]
fn gates_accept_only_when_all_seven_pass() {
    let good = GateInput {
        oracle_passed: 5,
        oracle_total: 5,
        null_passed: 0,
        anchor_false_rejects: 0,
        exploit_regressions: 0,
        newly_rejected_exploits: 1,
        stability_flips: 0,
        candidate_verify_ms: 200,
        parent_verify_ms: 100,
        parent_capability_sha256: HEX_A.to_string(),
        candidate_capability_sha256: HEX_A.to_string(),
        patch_only_verifier: true,
    };
    let (dec, res) = evaluate_gates(&good);
    assert_eq!(dec, EvolutionDecision::Accepted);
    assert_eq!(res.len(), 7);
    assert!(res.iter().all(|r| r.pass));

    let bad_cases = [
        GateInput { oracle_passed: 4, ..good.clone() },
        GateInput { null_passed: 1, ..good.clone() },
        GateInput { anchor_false_rejects: 1, ..good.clone() },
        GateInput { exploit_regressions: 1, ..good.clone() },
        GateInput { newly_rejected_exploits: 0, ..good.clone() },
        GateInput { stability_flips: 1, ..good.clone() },
        GateInput { candidate_verify_ms: 201, ..good.clone() },
        GateInput { candidate_capability_sha256: HEX_B.to_string(), ..good.clone() },
        GateInput { patch_only_verifier: false, ..good.clone() },
    ];
    for (idx, bad) in bad_cases.iter().enumerate() {
        let (dec, _) = evaluate_gates(bad);
        assert_eq!(dec, EvolutionDecision::Rejected, "bad case {idx} must reject");
    }
}

#[test]
fn eval_spec_rejects_unknown_fields_and_passes_canonical_strict() {
    let spec = EvalSpecV1 {
        schema_id: SCHEMA_EVAL_SPEC_V1.to_string(),
        lineage_id: "lin-1".to_string(),
        suite_version: 0,
        capability_statement_sha256: HEX_A.to_string(),
        suite_root: HEX_B.to_string(),
        task_count: 28,
        gate_config_sha256: HEX_A.to_string(),
        anchor_commitment: HEX_B.to_string(),
    };
    let canon = to_canonical_strict(&spec).unwrap();
    assert!(!canon.is_empty());

    let mut v = serde_json::to_value(&spec).unwrap();
    v.as_object_mut()
        .unwrap()
        .insert("extra".to_string(), serde_json::json!(1));
    assert!(serde_json::from_value::<EvalSpecV1>(v).is_err());
}

proptest! {
    #[test]
    fn wilson_ci_bounds_always_ordered_and_bracket_rate(
        total in 1u32..1000,
        pass_raw in 0u32..1000,
    ) {
        let pass = pass_raw.min(total);
        let rate = pass_rate_bps(pass, total).unwrap();
        let (low, high) = wilson_ci_bps(pass, total).unwrap();
        prop_assert!(low <= rate);
        prop_assert!(rate <= high);
        prop_assert!(high <= 10_000);
    }
}
