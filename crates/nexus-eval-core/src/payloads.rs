// SPDX-License-Identifier: Apache-2.0
//! Sealed evaluation payloads (`eval.*.v1`) serialized as `DomainAttestation`
//! (receipt kind code 7). Strict `camelCase`, `deny_unknown_fields`, zero floats.

use nexus_acp::receipt::canonical_strict;
use serde::{Deserialize, Serialize};

use crate::EvalCoreError;

pub const SCHEMA_EVAL_SPEC_V1: &str = "eval.spec.v1";
pub const SCHEMA_EVAL_RUN_REGISTER_V1: &str = "eval.run.register.v1";
pub const SCHEMA_EVAL_RUN_COMPLETE_V1: &str = "eval.run.complete.v1";
pub const SCHEMA_EVAL_CANDIDATE_V1: &str = "eval.candidate.v1";
pub const SCHEMA_EVAL_EVOLUTION_V1: &str = "eval.evolution.v1";

/// Receipt kind code for all evaluation payloads (`DomainAttestation`).
pub const EVAL_RECEIPT_KIND_CODE: u8 = 7;

/// Per-item execution outcome.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemOutcome {
    Pass,
    Fail,
    Error,
    Timeout,
    BudgetExceeded,
}

/// One task attempt result used to compute `resultsRoot`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ItemResult {
    pub task_id: String,
    pub attempt: u32,
    pub outcome: ItemOutcome,
    pub verifier_exit: i32,
    pub transcript_sha256: String,
    pub solution_sha256: String,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub wall_ms: u64,
}

/// Run completion status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunStatus {
    Completed,
    Aborted,
    Invalid,
}

/// Evolution decision recorded in `eval.evolution.v1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvolutionDecision {
    Accepted,
    Rejected,
}

/// One gate verdict inside `eval.evolution.v1`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GateResult {
    pub gate_id: String,
    pub pass: bool,
    pub observed: String,
    pub threshold: String,
}

/// `eval.spec.v1` sealed payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EvalSpecV1 {
    pub schema_id: String,
    pub lineage_id: String,
    pub suite_version: u32,
    pub capability_statement_sha256: String,
    pub suite_root: String,
    pub task_count: u32,
    pub gate_config_sha256: String,
    pub anchor_commitment: String,
}

/// `eval.run.register.v1` sealed payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EvalRunRegisterV1 {
    pub schema_id: String,
    pub lineage_id: String,
    pub suite_version: u32,
    pub run_id: String,
    pub suite_root: String,
    pub gate_config_sha256: String,
    pub solver_kind: String,
    pub provider: String,
    pub model_id: String,
    pub sampling_params_sha256: String,
    pub attempts_per_task: u32,
    pub max_input_tokens: u64,
    pub max_output_tokens: u64,
    pub max_cost_micro_usd: u64,
    pub max_wall_ms: u64,
    pub runner_sha256: String,
    pub seed_source: String,
}

/// `eval.run.complete.v1` sealed payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EvalRunCompleteV1 {
    pub schema_id: String,
    pub lineage_id: String,
    pub suite_version: u32,
    pub run_id: String,
    pub register_receipt_id: String,
    pub status: RunStatus,
    pub results_root: String,
    pub item_count: u32,
    pub pass_count: u32,
    pub error_count: u32,
    pub pass_rate_bps: u32,
    pub ci_low_bps: u32,
    pub ci_high_bps: u32,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cost_micro_usd: u64,
    pub assurance_level: String,
}

/// `eval.candidate.v1` sealed payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EvalCandidateV1 {
    pub schema_id: String,
    pub lineage_id: String,
    pub suite_version: u32,
    pub candidate_id: String,
    pub parent_suite_root: String,
    pub candidate_suite_root: String,
    pub hypothesis: String,
    pub patch_sha256: String,
}

/// `eval.evolution.v1` sealed payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EvalEvolutionV1 {
    pub schema_id: String,
    pub lineage_id: String,
    pub suite_version: u32,
    pub candidate_id: String,
    pub decision: EvolutionDecision,
    pub gate_results: Vec<GateResult>,
    pub run_ids: Vec<String>,
    pub human_approval_receipt_id: Option<String>,
}

/// Serialize any evaluation payload through `nexus_acp::receipt::canonical_strict`.
pub fn to_canonical_strict<T: Serialize>(payload: &T) -> Result<Vec<u8>, EvalCoreError> {
    let value = serde_json::to_value(payload)?;
    canonical_strict(&value).map_err(|e| EvalCoreError::Canonical(e.to_string()))
}
