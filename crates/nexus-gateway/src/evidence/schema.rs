//! Strict, zero-float serde schemas for the NexusZT Evidence Plane.
//!
//! All confidence scores, deltas, and metric values use integer basis points
//! (`0..=10_000`) so `nexus_acp::canonical_strict` never rejects payloads.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Default TTL for Art. 14 / AG-UI interrupts (7 days, mitigating CVE-2026-120237).
pub const DEFAULT_INTERRUPT_TTL_SECS: u64 = 7 * 24 * 3600;

/// Maximum open interrupts permitted per thread (mitigating CVE-2026-120237).
pub const MAX_PENDING_INTERRUPTS_PER_THREAD: usize = 100;

/// Minimum retention duration in seconds for each retention class.
pub const RETENTION_SIX_MONTHS_SECS: u64 = 183 * 24 * 3600;
pub const RETENTION_SIX_YEARS_SECS: u64 = 2192 * 24 * 3600;
pub const RETENTION_TEN_YEARS_SECS: u64 = 3653 * 24 * 3600;

/// EU AI Act risk classification tier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RiskTier {
    Prohibited,
    HighRiskAnnexI,
    #[serde(rename = "high_risk_annex_iii")]
    HighRiskAnnexIII,
    LimitedArt50,
    Minimal,
}

impl RiskTier {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Prohibited => "prohibited",
            Self::HighRiskAnnexI => "high_risk_annex_i",
            Self::HighRiskAnnexIII => "high_risk_annex_iii",
            Self::LimitedArt50 => "limited_art50",
            Self::Minimal => "minimal",
        }
    }
}

/// Organization role in the AI supply chain (Art. 3 / Art. 25).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OperatorRole {
    Provider,
    Deployer,
    ComponentVendor,
    RebranderArt25,
}

impl OperatorRole {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Provider => "provider",
            Self::Deployer => "deployer",
            Self::ComponentVendor => "component_vendor",
            Self::RebranderArt25 => "rebrander_art25",
        }
    }
}

/// Art. 6(3) exemption conditions (inapplicable when profiling is performed).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExemptionCondition {
    None,
    NarrowProceduralTask6_3a,
    ImproveHumanActivity6_3b,
    DetectDecisionPatterns6_3c,
    PreparatoryTask6_3d,
}

/// Protocol category for stack components and correlated events.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProtocolKind {
    Mcp,
    A2a,
    AgUi,
    System,
    DisclosureArt50,
    Internal,
    Model,
}

impl ProtocolKind {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Mcp => "mcp",
            Self::A2a => "a2a",
            Self::AgUi => "ag_ui",
            Self::System => "system",
            Self::DisclosureArt50 => "disclosure_art50",
            Self::Internal => "internal",
            Self::Model => "model",
        }
    }
}

/// Retention class governing forward-only WORM locks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RetentionClass {
    /// 6 months (183 days) — Art. 19 / Art. 26(6) floor.
    SixMonths,
    /// 6 years (2192 days) — HIPAA / FINRA / SEC 17a-4 alignment.
    SixYears,
    /// 10 years (3653 days) — Art. 18 Annex IV, QMS, DoC, 2(f), 2(g).
    TenYears,
}

impl RetentionClass {
    #[must_use]
    pub const fn duration_secs(self) -> u64 {
        match self {
            Self::SixMonths => RETENTION_SIX_MONTHS_SECS,
            Self::SixYears => RETENTION_SIX_YEARS_SECS,
            Self::TenYears => RETENTION_TEN_YEARS_SECS,
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SixMonths => "six_months",
            Self::SixYears => "six_years",
            Self::TenYears => "ten_years",
        }
    }

    #[must_use]
    pub const fn rank(self) -> u8 {
        match self {
            Self::SixMonths => 1,
            Self::SixYears => 2,
            Self::TenYears => 3,
        }
    }
}

/// One component of a multi-agent stack evaluated as a single configuration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StackComponent {
    pub component_id: String,
    pub protocol: ProtocolKind,
    pub vendor: String,
    pub version: String,
    pub endpoint_digest: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent_card_jws_sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contract_ref: Option<String>,
}

/// Non-PII summary of a data flow touched by an AI system.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DataFlowRef {
    pub flow_id: String,
    pub category: String,
    pub direction: String,
    pub contains_personal_data: bool,
}

/// Documented Art. 6(3) classification assessment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Art6_3Assessment {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub annex_iii_point: Option<String>,
    pub performs_profiling: bool,
    pub exemption: ExemptionCondition,
    pub material_influence_note: String,
    #[serde(default)]
    pub design_controls: Vec<String>,
    #[serde(default)]
    pub reeval_triggers: Vec<String>,
    pub assessed_by: String,
    pub assessed_at_unix: u64,
}

/// Versioned AI system / multi-agent stack inventory record (`InventoryEntry`, kind `8`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AiSystemRecord {
    pub system_id: String,
    pub version: String,
    pub name: String,
    pub intended_purpose: String,
    pub role: OperatorRole,
    pub risk_tier: RiskTier,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "assessment6_3"
    )]
    pub assessment_6_3: Option<Art6_3Assessment>,
    #[serde(default)]
    pub components: Vec<StackComponent>,
    #[serde(default)]
    pub data_flows: Vec<DataFlowRef>,
    #[serde(default)]
    pub affected_persons: Vec<String>,
    pub retention_class: RetentionClass,
    #[serde(default)]
    pub blocked_deploy: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub receipt_id: Option<String>,
    #[serde(default)]
    pub updated_at_unix: u64,
}

/// Outcome of a correlated protocol event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EventOutcome {
    Ok,
    Error,
    Timeout,
    Blocked,
}

impl EventOutcome {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Error => "error",
            Self::Timeout => "timeout",
            Self::Blocked => "blocked",
        }
    }
}

/// Bounded non-PII decision context captured alongside a protocol event.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DecisionContext {
    pub available_tool_count: u32,
    pub available_tools_sha256: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selected_tool: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt_sha256: Option<String>,
    #[serde(default)]
    pub constraint_ids: Vec<String>,
    /// Integer basis points `0..=10_000` (zero floats).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confidence_bps: Option<u32>,
}

/// Normalized MCP / A2A / AG-UI / System / Art. 50 event payload (`ProtocolEvent`, kind `9`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ProtocolEventPayload {
    pub system_id: String,
    pub system_version: String,
    pub correlation_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trace_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_event_id: Option<String>,
    pub protocol: ProtocolKind,
    pub event_type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actor_agent_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actor_user_ref: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub policy_version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub policy_decision: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_commitment: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_commitment: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decision_context: Option<DecisionContext>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latency_ms: Option<u64>,
    pub outcome: EventOutcome,
    pub monotonic_ns: u64,
    pub occurred_at_unix: u64,
}

/// Indexed view of a sealed `ProtocolEvent` stored in `acp-evidence.sqlite3`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexedProtocolEvent {
    pub receipt_id: String,
    pub system_id: String,
    pub system_version: String,
    pub correlation_id: String,
    pub trace_id: Option<String>,
    pub parent_event_id: Option<String>,
    pub protocol: String,
    pub event_type: String,
    pub outcome: String,
    pub seq: u64,
    pub occurred_at_unix: u64,
}

/// Lifecycle state of an Art. 14 / AG-UI oversight interrupt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OversightState {
    Pending,
    Acknowledged,
    Resolved,
    Cancelled,
    Expired,
}

impl OversightState {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Acknowledged => "acknowledged",
            Self::Resolved => "resolved",
            Self::Cancelled => "cancelled",
            Self::Expired => "expired",
        }
    }

    #[must_use]
    pub fn from_str_value(s: &str) -> Option<Self> {
        match s {
            "pending" => Some(Self::Pending),
            "acknowledged" => Some(Self::Acknowledged),
            "resolved" => Some(Self::Resolved),
            "cancelled" => Some(Self::Cancelled),
            "expired" => Some(Self::Expired),
            _ => None,
        }
    }
}

/// Persisted Art. 14 human oversight item with anti-anchoring separation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OversightItem {
    pub interrupt_id: String,
    pub thread_id: String,
    pub system_id: String,
    pub correlation_id: String,
    pub trigger_receipt_id: Option<String>,
    pub requires_dual_control: bool,
    pub state: OversightState,
    pub tool_kind: String,
    pub target_rel: String,
    pub params_hash_hex: String,
    pub dissent: Option<String>,
    pub policy_verdict: String,
    pub rule_id: String,
    pub agent_rationale: Option<String>,
    pub reviewer_note: Option<String>,
    pub first_reviewer: Option<String>,
    pub second_reviewer: Option<String>,
    pub decision_kind: Option<String>,
    pub justification: Option<String>,
    pub expires_at_unix: u64,
    pub created_at_unix: u64,
    pub decided_at_unix: Option<u64>,
    pub receipt_id: Option<String>,
}

/// Annex IV `2(f)` pre-determined change envelope payload (`ChangeEnvelope`, kind `12`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ChangeEnvelopePayload {
    pub system_id: String,
    pub system_version: String,
    pub envelope_id: String,
    pub change_type: String,
    pub trigger_rule: String,
    pub baseline_metric_bps: u32,
    pub allowed_metric_delta_bps: u32,
    pub rollback_threshold_bps: u32,
    #[serde(default)]
    pub allowed_mutations: Vec<String>,
    pub effective_from_unix: u64,
    pub approved_by: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supersedes_receipt_id: Option<String>,
}

/// Stored Annex IV `2(f)` envelope record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangeEnvelopeRecord {
    pub receipt_id: String,
    pub payload: ChangeEnvelopePayload,
    pub created_at_unix: u64,
}

/// Annex IV `2(g)` validation test report payload (`TestReport`, kind `11`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TestReportPayload {
    pub system_id: String,
    pub system_version: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub envelope_id: Option<String>,
    pub suite_id: String,
    pub dataset_sha256: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dataset_datasheet_sha256: Option<String>,
    pub metrics_bps: BTreeMap<String, u32>,
    pub bias_check_passed: bool,
    pub robustness_check_passed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub within_envelope: Option<bool>,
    pub responsible_person: String,
    pub executed_at_unix: u64,
    pub artifact_sha256: String,
}

/// Stored Annex IV `2(g)` test report record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TestReportRecord {
    pub receipt_id: String,
    pub payload: TestReportPayload,
}

/// Forward-only retention policy for a system (Art. 18 / Art. 19 / HIPAA / FINRA).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceRetentionPolicy {
    pub system_id: String,
    pub retention_class: RetentionClass,
    pub min_retain_until_unix: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub worm_bucket_uri: Option<String>,
    pub updated_at_unix: u64,
}

/// Operational snapshot for Art. 14 / Art. 72 dashboards and alerts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceMetrics {
    pub systems_total: u64,
    pub systems_missing_assessment: u64,
    pub systems_blocked_prohibited: u64,
    pub protocol_events_total: u64,
    pub pending_interrupts: u64,
    pub acknowledged_interrupts: u64,
    pub expired_interrupts: u64,
    pub resolved_interrupts: u64,
    pub overridden_interrupts: u64,
    /// Override rate in integer basis points (`0..=10_000`).
    pub override_rate_bps: u32,
    pub out_of_envelope_tests: u64,
}

/// Validates Art. 6(3) invariants: profiling unconditionally excludes exemption.
pub fn validate_system_record(record: &AiSystemRecord) -> Result<(), &'static str> {
    if record.system_id.trim().is_empty() || record.version.trim().is_empty() {
        return Err("system_id and version must be non-empty");
    }
    if let Some(a) = &record.assessment_6_3 {
        if a.performs_profiling && a.exemption != ExemptionCondition::None {
            return Err("Art. 6(3) exemption is invalid when performs_profiling is true");
        }
    }
    Ok(())
}

/// Validates basis-point bounds (`0..=10_000`) on a `DecisionContext`.
pub fn validate_decision_context(ctx: &DecisionContext) -> Result<(), &'static str> {
    if let Some(bps) = ctx.confidence_bps {
        if bps > 10_000 {
            return Err("confidence_bps must be in 0..=10000");
        }
    }
    Ok(())
}

/// Checks whether a test report's metrics stay inside its `2(f)` change envelope.
#[must_use]
pub fn evaluate_within_envelope(
    envelope: &ChangeEnvelopePayload,
    metrics_bps: &BTreeMap<String, u32>,
) -> bool {
    let Some((_k, &val)) = metrics_bps
        .get_key_value("primary")
        .or_else(|| metrics_bps.get_key_value("f1"))
        .or_else(|| metrics_bps.iter().next())
    else {
        return true;
    };
    let delta = val.abs_diff(envelope.baseline_metric_bps);
    delta <= envelope.allowed_metric_delta_bps
}
