// SPDX-License-Identifier: Apache-2.0
//! Offline V1–V8 lineage verifier for NexusZT Eval (`WP2.4`).
//!
//! Strictly fail-closed: trust anchors (`issuers`, `tsa_roots`, `witnesses`,
//! `logs`) come solely from the verifier-supplied [`nexus_verify::Policy`],
//! never from inside the lineage bundle.

#![forbid(unsafe_code)]

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

use nexus_acp::merkle::{leaf_hash_bytes, merkle_root};
use nexus_acp::receipt::{canonical_strict, sha256_hex};
use nexus_acp::salted_commitment::SaltedCommitment;
use nexus_verify::{verify_bundle_with_policy, Bundle, Policy};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use nexus_eval_core::digest::{is_hex64, results_root};
use nexus_eval_core::payloads::{
    EvalCandidateV1, EvalEvolutionV1, EvalRunCompleteV1, EvalRunRegisterV1, EvalSpecV1,
    EvolutionDecision, ItemOutcome, ItemResult, SCHEMA_EVAL_CANDIDATE_V1,
    SCHEMA_EVAL_EVOLUTION_V1, SCHEMA_EVAL_RUN_COMPLETE_V1, SCHEMA_EVAL_RUN_REGISTER_V1,
    SCHEMA_EVAL_SPEC_V1,
};
use nexus_eval_core::stats::{pass_rate_bps, wilson_ci_bps};

/// Explicit disclosure emitted with every verification report.
pub const LINEAGE_LIMIT_DISCLOSURE: &str =
    "This verdict verifies what occurred in this published lineage only; it does not prove that no unpublished lineages exist.";

/// Errors reading or parsing a lineage directory.
#[derive(Debug, Error)]
pub enum AttestError {
    #[error("I/O error on `{path}`: {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("invalid JSON in `{path}`: {source}")]
    Json {
        path: String,
        #[source]
        source: serde_json::Error,
    },
    #[error("invalid lineage format: {0}")]
    Format(String),
}

/// Independence classification for witness operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WitnessIndependence {
    /// Two or more distinct operators listed in verifier policy.
    Independent,
    /// Only one operator listed in verifier policy (self-operated).
    SelfOperated,
    /// No witnesses configured in verifier policy.
    None,
}

/// One verification check result (`V1`–`V8`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckResult {
    pub check_id: String,
    pub pass: bool,
    pub detail: String,
}

/// Full verification report emitted by [`verify_lineage_dir`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LineageReport {
    pub ok: bool,
    pub witness_independence: WitnessIndependence,
    pub abandoned_runs: Vec<String>,
    pub checks: Vec<CheckResult>,
    pub disclosure: String,
}

/// Optional anchor reveal for check `V8`.
#[derive(Debug, Clone)]
pub struct AnchorReveal {
    /// Raw canonical bytes of the revealed anchor manifest.
    pub value_bytes: Vec<u8>,
    /// Hex-encoded salt used when creating the `SaltedCommitment`.
    pub salt_hex: String,
}

/// One parsed line in `log.jsonl`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogEntry {
    pub receipt_id: String,
    pub issuer_kid: String,
    pub payload: serde_json::Value,
}

/// Optional inputs alongside the lineage directory.
#[derive(Debug, Clone, Default)]
pub struct VerifyOptions {
    /// Expected checkpoint root hex (when comparing against an external note).
    pub expected_root_hex: Option<String>,
    /// Optional anchor reveal for `V8`.
    pub anchor_reveal: Option<AnchorReveal>,
    /// Optional map from `run_id` -> `Vec<ItemResult>` file name in `artifacts/`.
    pub run_items_artifacts: HashMap<String, String>,
    /// Optional map from `candidate_id` -> expected `EvolutionDecision` computed from G1–G7.
    pub expected_decisions: HashMap<String, EvolutionDecision>,
}

/// Classify witness independence from the verifier's own policy.
#[must_use]
pub fn classify_witness_independence(policy: &Policy) -> WitnessIndependence {
    let ops: HashSet<&str> = policy
        .witnesses
        .iter()
        .map(|w| w.operator.as_str())
        .collect();
    match ops.len() {
        0 => WitnessIndependence::None,
        1 => WitnessIndependence::SelfOperated,
        _ => WitnessIndependence::Independent,
    }
}

/// Verify a lineage directory strictly against the verifier-supplied `policy` (`V1`–`V8`).
pub fn verify_lineage_dir(
    dir: &Path,
    policy: &Policy,
    opts: &VerifyOptions,
) -> Result<LineageReport, AttestError> {
    let log_path = dir.join("log.jsonl");
    let raw_log = fs::read_to_string(&log_path).map_err(|source| AttestError::Io {
        path: log_path.display().to_string(),
        source,
    })?;

    let mut entries = Vec::new();
    for (idx, line) in raw_log.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let entry: LogEntry = serde_json::from_str(trimmed).map_err(|source| AttestError::Json {
            path: format!("{}:{}", log_path.display(), idx + 1),
            source,
        })?;
        entries.push(entry);
    }

    let mut checks = Vec::with_capacity(8);

    // V1: Every receipt issuer_kid must belong to verifier policy.issuers.
    let trusted_kids: HashSet<&str> = policy.issuers.iter().map(|i| i.kid.as_str()).collect();
    let foreign_kids: Vec<String> = entries
        .iter()
        .filter(|e| !trusted_kids.contains(e.issuer_kid.as_str()))
        .map(|e| format!("{}:{}", e.receipt_id, e.issuer_kid))
        .collect();
    checks.push(CheckResult {
        check_id: "V1_issuer_policy".to_string(),
        pass: !entries.is_empty() && foreign_kids.is_empty(),
        detail: if entries.is_empty() {
            "empty log.jsonl".to_string()
        } else if foreign_kids.is_empty() {
            format!("all {} receipt(s) match verifier policy issuers", entries.len())
        } else {
            format!("untrusted issuer(s): {}", foreign_kids.join(", "))
        },
    });

    // V2: Recompute full log Merkle root from entries in exact order.
    let mut leaves = Vec::with_capacity(entries.len());
    let mut canon_err = None;
    for entry in &entries {
        match serde_json::to_value(entry).and_then(|v| {
            canonical_strict(&v).map_err(|e| serde_json::Error::io(std::io::Error::other(e.to_string())))
        }) {
            Ok(bytes) => leaves.push(leaf_hash_bytes(&bytes)),
            Err(e) => {
                canon_err = Some(e.to_string());
                break;
            }
        }
    }
    let computed_root = nexus_acp::encode_hex(&merkle_root(&leaves));
    let v2_pass = canon_err.is_none()
        && match opts.expected_root_hex.as_deref() {
            Some(want) => computed_root == want,
            None => true,
        };
    checks.push(CheckResult {
        check_id: "V2_merkle_root".to_string(),
        pass: v2_pass,
        detail: match (&canon_err, &opts.expected_root_hex) {
            (Some(err), _) => format!("canonical error: {err}"),
            (None, Some(want)) if computed_root != *want => {
                format!("root mismatch: computed={computed_root} expected={want}")
            }
            (None, Some(_)) => format!("root matches checkpoint ({computed_root})"),
            (None, None) => format!("computed root {computed_root}"),
        },
    });

    // V3: Verify any bundle files under bundles/ with verifier policy.
    let bundles_dir = dir.join("bundles");
    let mut v3_errors = Vec::new();
    let mut bundles_checked = 0usize;
    if bundles_dir.is_dir() {
        let rd = fs::read_dir(&bundles_dir).map_err(|source| AttestError::Io {
            path: bundles_dir.display().to_string(),
            source,
        })?;
        for item in rd {
            let item = item.map_err(|source| AttestError::Io {
                path: bundles_dir.display().to_string(),
                source,
            })?;
            let path = item.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let text = fs::read_to_string(&path).map_err(|source| AttestError::Io {
                path: path.display().to_string(),
                source,
            })?;
            let bundle = match Bundle::from_json(&text) {
                Ok(b) => b,
                Err(e) => {
                    v3_errors.push(format!("{}: {e}", path.display()));
                    continue;
                }
            };
            let verdict = verify_bundle_with_policy(&bundle, policy);
            bundles_checked += 1;
            if !verdict.valid {
                v3_errors.push(format!(
                    "{}: invalid bundle verdict",
                    path.file_name().and_then(|n| n.to_str()).unwrap_or("?")
                ));
            }
        }
    }
    checks.push(CheckResult {
        check_id: "V3_bundles_and_tsa".to_string(),
        pass: v3_errors.is_empty(),
        detail: if v3_errors.is_empty() {
            format!("verified {bundles_checked} bundle(s) against policy")
        } else {
            v3_errors.join("; ")
        },
    });

    // V4: Verify all sha256 artifacts present under artifacts/ match their filename.
    let artifacts_dir = dir.join("artifacts");
    let mut v4_errors = Vec::new();
    let mut v4_tampered_files = HashSet::new();
    let mut artifact_hashes = HashSet::new();
    if artifacts_dir.is_dir() {
        let rd = fs::read_dir(&artifacts_dir).map_err(|source| AttestError::Io {
            path: artifacts_dir.display().to_string(),
            source,
        })?;
        for item in rd {
            let item = item.map_err(|source| AttestError::Io {
                path: artifacts_dir.display().to_string(),
                source,
            })?;
            let path = item.path();
            if !path.is_file() {
                continue;
            }
            let name = match path.file_name().and_then(|n| n.to_str()) {
                Some(n) => n,
                None => continue,
            };
            let bytes = fs::read(&path).map_err(|source| AttestError::Io {
                path: path.display().to_string(),
                source,
            })?;
            let actual = sha256_hex(&bytes);
            if is_hex64(name) && actual != name {
                v4_errors.push(format!("artifact {name} tampered (actual {actual})"));
                v4_tampered_files.insert(name.to_string());
            } else {
                artifact_hashes.insert(actual);
            }
        }
    }
    checks.push(CheckResult {
        check_id: "V4_artifacts_integrity".to_string(),
        pass: v4_errors.is_empty(),
        detail: if v4_errors.is_empty() {
            format!("verified {} artifact(s)", artifact_hashes.len())
        } else {
            v4_errors.join("; ")
        },
    });

    // Parse typed payloads for V5, V6, V7, V8.
    let mut registers: HashMap<String, String> = HashMap::new(); // receipt_id -> run_id
    let mut registered_runs: HashSet<String> = HashSet::new();
    let mut completed_runs: HashSet<String> = HashSet::new();
    let mut v5_errors = Vec::new();
    let mut v6_errors = Vec::new();
    let mut v7_errors = Vec::new();
    let mut anchor_commitments: Vec<String> = Vec::new();

    for entry in &entries {
        let schema_id = entry
            .payload
            .get("schemaId")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("");
        match schema_id {
            SCHEMA_EVAL_SPEC_V1 => match serde_json::from_value::<EvalSpecV1>(entry.payload.clone())
            {
                Ok(spec) => anchor_commitments.push(spec.anchor_commitment),
                Err(e) => v5_errors.push(format!("bad {SCHEMA_EVAL_SPEC_V1}: {e}")),
            },
            SCHEMA_EVAL_RUN_REGISTER_V1 => {
                match serde_json::from_value::<EvalRunRegisterV1>(entry.payload.clone()) {
                    Ok(reg) => {
                        registers.insert(entry.receipt_id.clone(), reg.run_id.clone());
                        registered_runs.insert(reg.run_id);
                    }
                    Err(e) => v6_errors.push(format!("bad {SCHEMA_EVAL_RUN_REGISTER_V1}: {e}")),
                }
            }
            SCHEMA_EVAL_RUN_COMPLETE_V1 => {
                match serde_json::from_value::<EvalRunCompleteV1>(entry.payload.clone()) {
                    Ok(comp) => {
                        // V6: must reference a preceding register receipt for the same run.
                        match registers.get(&comp.register_receipt_id) {
                            Some(reg_run) if reg_run == &comp.run_id => {
                                completed_runs.insert(comp.run_id.clone());
                            }
                            Some(other_run) => v6_errors.push(format!(
                                "run {} references register receipt for run {}",
                                comp.run_id, other_run
                            )),
                            None => v6_errors.push(format!(
                                "run {} missing prior register receipt {}",
                                comp.run_id, comp.register_receipt_id
                            )),
                        }

                        // V5: recompute pass_rate_bps & Wilson CI (and items if provided).
                        if comp.item_count > 0 {
                            match (
                                pass_rate_bps(comp.pass_count, comp.item_count),
                                wilson_ci_bps(comp.pass_count, comp.item_count),
                            ) {
                                (Ok(rate), Ok((low, high))) => {
                                    if comp.pass_rate_bps != rate
                                        || comp.ci_low_bps != low
                                        || comp.ci_high_bps != high
                                    {
                                        v5_errors.push(format!(
                                            "run {} stats mismatch: claimed=({}, {}, {}) computed=({}, {}, {})",
                                            comp.run_id,
                                            comp.pass_rate_bps,
                                            comp.ci_low_bps,
                                            comp.ci_high_bps,
                                            rate,
                                            low,
                                            high
                                        ));
                                    }
                                }
                                _ => v5_errors
                                    .push(format!("run {} invalid counts", comp.run_id)),
                            }
                        }

                        if let Some(items_file) = opts.run_items_artifacts.get(&comp.run_id) {
                            if v4_tampered_files.contains(items_file) {
                                v5_errors.push(format!(
                                    "run {} items artifact {items_file} failed V4 integrity check",
                                    comp.run_id
                                ));
                                continue;
                            }
                            let ipath = artifacts_dir.join(items_file);
                            let raw = fs::read_to_string(&ipath).map_err(|source| {
                                AttestError::Io {
                                    path: ipath.display().to_string(),
                                    source,
                                }
                            })?;
                            let items: Vec<ItemResult> =
                                serde_json::from_str(&raw).map_err(|source| AttestError::Json {
                                    path: ipath.display().to_string(),
                                    source,
                                })?;
                            let got_root = results_root(&items)
                                .map_err(|e| AttestError::Format(e.to_string()))?;
                            let got_pass = items
                                .iter()
                                .filter(|i| i.outcome == ItemOutcome::Pass)
                                .count() as u32;
                            let got_err = items
                                .iter()
                                .filter(|i| i.outcome == ItemOutcome::Error)
                                .count() as u32;
                            if got_root != comp.results_root
                                || items.len() as u32 != comp.item_count
                                || got_pass != comp.pass_count
                                || got_err != comp.error_count
                            {
                                v5_errors.push(format!(
                                    "run {} items mismatch against sealed complete",
                                    comp.run_id
                                ));
                            }
                        }
                    }
                    Err(e) => v5_errors.push(format!("bad {SCHEMA_EVAL_RUN_COMPLETE_V1}: {e}")),
                }
            }
            SCHEMA_EVAL_CANDIDATE_V1 => {
                if let Err(e) = serde_json::from_value::<EvalCandidateV1>(entry.payload.clone()) {
                    v7_errors.push(format!("bad {SCHEMA_EVAL_CANDIDATE_V1}: {e}"));
                }
            }
            SCHEMA_EVAL_EVOLUTION_V1 => {
                match serde_json::from_value::<EvalEvolutionV1>(entry.payload.clone()) {
                    Ok(ev) => {
                        let all_pass = ev.gate_results.iter().all(|g| g.pass);
                        let derived = if all_pass {
                            EvolutionDecision::Accepted
                        } else {
                            EvolutionDecision::Rejected
                        };
                        if ev.decision != derived {
                            v7_errors.push(format!(
                                "candidate {} decision {:?} contradicts gate_results {:?}",
                                ev.candidate_id, ev.decision, derived
                            ));
                        }
                        if ev.decision == EvolutionDecision::Accepted
                            && ev.human_approval_receipt_id.is_none()
                        {
                            v7_errors.push(format!(
                                "candidate {} accepted without humanApprovalReceiptId",
                                ev.candidate_id
                            ));
                        }
                        if let Some(expected) = opts.expected_decisions.get(&ev.candidate_id) {
                            if ev.decision != *expected {
                                v7_errors.push(format!(
                                    "candidate {} decision {:?} != recomputed {:?}",
                                    ev.candidate_id, ev.decision, expected
                                ));
                            }
                        }
                    }
                    Err(e) => v7_errors.push(format!("bad {SCHEMA_EVAL_EVOLUTION_V1}: {e}")),
                }
            }
            _ => {}
        }
    }

    checks.push(CheckResult {
        check_id: "V5_metrics_and_results_root".to_string(),
        pass: v5_errors.is_empty(),
        detail: if v5_errors.is_empty() {
            "all run metrics and CI bounds match".to_string()
        } else {
            v5_errors.join("; ")
        },
    });

    let mut abandoned_runs: Vec<String> = registered_runs
        .difference(&completed_runs)
        .cloned()
        .collect();
    abandoned_runs.sort();
    checks.push(CheckResult {
        check_id: "V6_register_complete_pairing".to_string(),
        pass: v6_errors.is_empty(),
        detail: if v6_errors.is_empty() {
            format!(
                "all completed runs paired; {} abandoned register(s)",
                abandoned_runs.len()
            )
        } else {
            v6_errors.join("; ")
        },
    });

    checks.push(CheckResult {
        check_id: "V7_gates_and_evolution".to_string(),
        pass: v7_errors.is_empty(),
        detail: if v7_errors.is_empty() {
            "all evolution decisions match gate verdicts".to_string()
        } else {
            v7_errors.join("; ")
        },
    });

    // V8: If anchor reveal is supplied, verify SaltedCommitment matches spec commitment.
    let (v8_pass, v8_detail) = match &opts.anchor_reveal {
        None => (true, "anchor not yet revealed (skipped)".to_string()),
        Some(reveal) => {
            if anchor_commitments.is_empty() {
                (false, "anchor revealed but no eval.spec.v1 commitment found".to_string())
            } else {
                let expected = &anchor_commitments[0];
                let ok = nexus_acp::decode_hex(&reveal.salt_hex)
                    .ok()
                    .and_then(|salt_vec| <[u8; 32]>::try_from(salt_vec.as_slice()).ok())
                    .map(|salt| {
                        let c = SaltedCommitment::new(salt, &reveal.value_bytes);
                        nexus_acp::encode_hex(&c.commitment) == *expected
                    })
                    .unwrap_or(false);
                if ok {
                    (true, "anchor reveal matches SaltedCommitment".to_string())
                } else {
                    (false, "anchor reveal does NOT match SaltedCommitment".to_string())
                }
            }
        }
    };
    checks.push(CheckResult {
        check_id: "V8_anchor_commitment".to_string(),
        pass: v8_pass,
        detail: v8_detail,
    });

    let ok = checks.iter().all(|c| c.pass);
    Ok(LineageReport {
        ok,
        witness_independence: classify_witness_independence(policy),
        abandoned_runs,
        checks,
        disclosure: LINEAGE_LIMIT_DISCLOSURE.to_string(),
    })
}
