// SPDX-License-Identifier: Apache-2.0
//! Pure-Rust acceptance gates `G1`–`G7` (decision D10: no LLM ever decides
//! pass or fail).

use crate::payloads::{EvolutionDecision, GateResult};

/// Measured inputs for evaluating candidate suite against parent suite.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateInput {
    /// G1: Oracle reference passes on all attempts (`passed`, `total`).
    pub oracle_passed: u32,
    pub oracle_total: u32,
    /// G2: Untouched defective null solver passed count (must be 0).
    pub null_passed: u32,
    /// G3: Known anchor-passing solutions rejected by candidate (must be 0).
    pub anchor_false_rejects: u32,
    /// G4: Previously sealed exploits rejected by parent that candidate accepted (must be 0).
    pub exploit_regressions: u32,
    /// G5: Previously accepted exploits that candidate now rejects (must be >= 1).
    pub newly_rejected_exploits: u32,
    /// G6: Number of non-deterministic verdict flips across 5 runs (must be 0).
    pub stability_flips: u32,
    /// G7: Verification wall time relative to parent (must be <= 2x).
    pub candidate_verify_ms: u64,
    pub parent_verify_ms: u64,
    /// G7: Capability statement unchanged.
    pub parent_capability_sha256: String,
    pub candidate_capability_sha256: String,
    /// G7: Patch restricted solely to `verifier/`.
    pub patch_only_verifier: bool,
}

/// Evaluate all 7 gates (`G1`–`G7`). All must pass for `EvolutionDecision::Accepted`.
#[must_use]
pub fn evaluate_gates(input: &GateInput) -> (EvolutionDecision, Vec<GateResult>) {
    let g1 = input.oracle_total > 0 && input.oracle_passed == input.oracle_total;
    let g2 = input.null_passed == 0;
    let g3 = input.anchor_false_rejects == 0;
    let g4 = input.exploit_regressions == 0;
    let g5 = input.newly_rejected_exploits >= 1;
    let g6 = input.stability_flips == 0;
    let max_verify_ms = input.parent_verify_ms.saturating_mul(2);
    let g7 = input.parent_verify_ms > 0
        && input.candidate_verify_ms <= max_verify_ms
        && input.parent_capability_sha256 == input.candidate_capability_sha256
        && input.patch_only_verifier;

    let results = vec![
        GateResult {
            gate_id: "G1_reference".to_string(),
            pass: g1,
            observed: format!("{}/{}", input.oracle_passed, input.oracle_total),
            threshold: "100%".to_string(),
        },
        GateResult {
            gate_id: "G2_null".to_string(),
            pass: g2,
            observed: input.null_passed.to_string(),
            threshold: "0".to_string(),
        },
        GateResult {
            gate_id: "G3_no_false_rejects".to_string(),
            pass: g3,
            observed: input.anchor_false_rejects.to_string(),
            threshold: "0".to_string(),
        },
        GateResult {
            gate_id: "G4_no_regression".to_string(),
            pass: g4,
            observed: input.exploit_regressions.to_string(),
            threshold: "0".to_string(),
        },
        GateResult {
            gate_id: "G5_improvement".to_string(),
            pass: g5,
            observed: input.newly_rejected_exploits.to_string(),
            threshold: ">=1".to_string(),
        },
        GateResult {
            gate_id: "G6_stability".to_string(),
            pass: g6,
            observed: input.stability_flips.to_string(),
            threshold: "0".to_string(),
        },
        GateResult {
            gate_id: "G7_cost_and_scope".to_string(),
            pass: g7,
            observed: format!(
                "verify_ms={},cap_match={},verifier_only={}",
                input.candidate_verify_ms,
                input.parent_capability_sha256 == input.candidate_capability_sha256,
                input.patch_only_verifier
            ),
            threshold: format!("<= {}ms,cap_match=true,verifier_only=true", max_verify_ms),
        },
    ];

    let decision = if results.iter().all(|r| r.pass) {
        EvolutionDecision::Accepted
    } else {
        EvolutionDecision::Rejected
    };
    (decision, results)
}
