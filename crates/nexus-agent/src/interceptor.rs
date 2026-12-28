//! Tool Interceptor ports for the agent session loop (Fase 4, F4-2/F4-5/F4-6).
//!
//! Every tool call is intercepted **before** execution: the agent builds an
//! [`AgentToolCall`], classifies its risk, and asks the injected
//! [`ToolInterceptorPort`] (implemented by the gateway on top of the tenant
//! policy engine) to evaluate it. The port seals a signed receipt for the
//! attempt — authorized, blocked, or pending human oversight — and returns the
//! decision. Only [`InterceptDecision::Authorized`] lets the tool run;
//! everything else fails closed.
//!
//! The ports keep `nexus-agent` free of gateway storage and policy internals:
//! the agent defines the contract, the gateway adapts `TenantPolicyEngine`,
//! the Evidence Plane seal path, and the Art. 14 oversight queue to it.

use std::sync::Arc;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Risk tier of an intercepted tool call, aligned with ZeroTrust
/// `validRiskTiers` and the gateway tenant policy tiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Hash)]
#[serde(rename_all = "snake_case")]
pub enum AgentRiskTier {
    /// Prohibited: never executable (Art. 5).
    Prohibited,
    /// High-risk under Annex I.
    HighRiskAnnexI,
    /// High-risk under Annex III: dual control (Art. 14(5)) applies.
    #[serde(rename = "high_risk_annex_iii")]
    HighRiskAnnexIII,
    /// Limited-risk with Art. 50 transparency duties.
    LimitedArt50,
    /// Minimal-risk operation.
    Minimal,
}

impl AgentRiskTier {
    /// Stable snake_case label used in receipt payloads and logs.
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

    /// `true` for the high-risk tiers that mandate human oversight before
    /// execution (red line: no agent action escapes oversight by being AI).
    #[must_use]
    pub const fn requires_human_oversight(self) -> bool {
        matches!(self, Self::HighRiskAnnexI | Self::HighRiskAnnexIII)
    }
}

/// One intercepted tool call, built before the call executes.
///
/// The args travel with the call so the policy engine can classify them, but
/// they are **never** part of the sealed receipt payload: the receipt commits
/// to [`intent_hash`](crate::receipts::intent_hash) instead (hash-only
/// redaction).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentToolCall {
    /// Strands tool-use id tying the receipt to the call.
    pub tool_use_id: String,
    /// Tool name being invoked.
    pub tool_name: String,
    /// Tool arguments (JSON). Never sealed in clear.
    pub args: Value,
    /// Policy action type; defaults to the tool name when the host does not
    /// map tools to actions.
    pub action_type: String,
    /// Agent session the call belongs to.
    pub session_id: String,
    /// Agent identity (doubles as the policy role key).
    pub agent_id: String,
    /// Tenant the call belongs to.
    pub tenant_id: String,
    /// Caller user id, taken from the invocation state, never the prompt.
    pub user_id: String,
    /// Classified risk tier.
    pub risk_tier: AgentRiskTier,
    /// Whether the caller already flagged the call for human oversight.
    pub requires_human_oversight: bool,
    /// Unix seconds at which the call was intercepted.
    pub timestamp_unix: u64,
    /// Domain-separated SHA-256 over the call identity
    /// ([`intent_hash`](crate::receipts::intent_hash)); filled by the agent
    /// loop before the port is consulted.
    pub intent_hash: String,
    /// The last receipt id sealed in this session, chaining the agent's
    /// evidence trail; `None` at the first call.
    pub previous_receipt_id: Option<String>,
}

/// The decision the [`ToolInterceptorPort`] returned for one call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InterceptDecision {
    /// Authorized: the receipt is sealed; the tool may execute.
    Authorized {
        /// Sealed receipt id (`payload_sha256` of the envelope).
        receipt_id: String,
        /// Evidence-Plane receipt kind code (`8..=13`) sealed under.
        receipt_kind: u8,
        /// Log leaf index, once the seal reports it.
        leaf_index: Option<u64>,
        /// Log tree size after the seal.
        tree_size: Option<u64>,
    },
    /// Blocked: the tool must not execute; the blocked attempt is sealed for
    /// the audit trail.
    Blocked {
        /// Why the call was refused (stable machine-readable reason).
        reason: String,
        /// Sealed receipt id of the blocked attempt (empty when the seal
        /// itself failed; the block still stands).
        receipt_id: String,
    },
    /// Pending human oversight (Art. 14): the tool must not execute until the
    /// [`OversightGatePort`] reports an approval.
    PendingHumanOversight {
        /// Sealed receipt id of the intercepted intent.
        receipt_id: String,
        /// Id of the durable oversight interrupt (Kind 10 seals at decision).
        human_oversight_receipt_id: String,
        /// Unix seconds at which the oversight window expires.
        expires_at_unix: u64,
    },
}

/// Why an interceptor port call could not be completed.
#[derive(Debug, Clone, thiserror::Error)]
pub enum InterceptorError {
    /// The tenant policy evaluation itself failed (missing or malformed
    /// policy). Fails closed: the tool does not run.
    #[error("tenant policy evaluation failed: {0}")]
    Policy(String),
    /// The receipt for the attempt could not be sealed. Fails closed.
    #[error("receipt sealing failed: {0}")]
    Seal(String),
    /// The human-oversight gate could not produce a decision. Fails closed.
    #[error("human oversight failed: {0}")]
    Oversight(String),
    /// The port itself was unreachable or misbehaving. Fails closed.
    #[error("interceptor transport failed: {0}")]
    Transport(String),
}

/// What the agent loop does with an interceptor decision.
///
/// Extracted from the Strands hook so the fail-closed logic is unit-testable
/// without a model: [`ToolCallAction::Cancel`] carries the reason that becomes
/// the cancelled tool result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolCallAction {
    /// The receipt is sealed and the decision permits execution.
    Proceed,
    /// The tool must not execute; carries the cancel reason.
    Cancel(String),
}

/// Resolves an interceptor decision into a [`ToolCallAction`], awaiting the
/// human-oversight gate when the decision is pending.
///
/// Fail-closed rules (red lines):
/// - A pending decision **without** a gate cancels: high-risk agent actions
///   never execute unreviewed.
/// - A gate error, rejection, or expiry cancels.
/// - Only [`OversightOutcome::Approved`] proceeds.
pub async fn resolve_decision(
    decision: &InterceptDecision,
    oversight: Option<&Arc<dyn OversightGatePort>>,
    tenant_id: &str,
    now_unix: u64,
) -> Result<ToolCallAction, InterceptorError> {
    match decision {
        InterceptDecision::Authorized { .. } => Ok(ToolCallAction::Proceed),
        InterceptDecision::Blocked { reason, .. } => Ok(ToolCallAction::Cancel(format!(
            "tool call blocked by tenant policy: {reason}"
        ))),
        InterceptDecision::PendingHumanOversight {
            human_oversight_receipt_id,
            expires_at_unix,
            ..
        } => {
            let Some(gate) = oversight else {
                return Ok(ToolCallAction::Cancel(
                    "human oversight required but no oversight gate is configured".to_owned(),
                ));
            };
            let timeout_secs = expires_at_unix.saturating_sub(now_unix).max(1);
            match gate
                .await_oversight(tenant_id, human_oversight_receipt_id, timeout_secs)
                .await?
            {
                OversightOutcome::Approved { .. } => Ok(ToolCallAction::Proceed),
                OversightOutcome::Rejected {
                    decision: kind,
                    reason,
                } => Ok(ToolCallAction::Cancel(format!(
                    "human oversight rejected the tool call ({kind}): {}",
                    reason.unwrap_or_else(|| "no reason recorded".to_owned())
                ))),
                OversightOutcome::Expired => Ok(ToolCallAction::Cancel(
                    "the human oversight window expired without a decision".to_owned(),
                )),
            }
        }
    }
}

/// The outcome of a human-oversight interrupt (Art. 14).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OversightOutcome {
    /// Approved by one reviewer, or by two distinct reviewers when dual
    /// control (Art. 14(5)) was required.
    Approved {
        /// Reviewer identities recorded on the decision receipt.
        reviewers: Vec<String>,
    },
    /// Rejected, edited, or escalated: the tool must not execute.
    Rejected {
        /// Stable decision kind (`reject`, `edit`, `escalate`, ...).
        decision: String,
        /// Justification recorded by the reviewer, when present.
        reason: Option<String>,
    },
    /// The oversight window expired without a decision.
    Expired,
}

/// Port consulted before every tool call: policy evaluation plus receipt
/// sealing. Implemented by the gateway over `TenantPolicyEngine` and the
/// Evidence Plane seal path.
#[async_trait]
pub trait ToolInterceptorPort: Send + Sync + 'static {
    /// Evaluates `call` against the tenant policy, seals the attempt receipt,
    /// and returns the decision. Must fail closed: an error means the tool
    /// does not run.
    async fn intercept(&self, call: &AgentToolCall) -> Result<InterceptDecision, InterceptorError>;
}

/// Port that classifies the risk tier of a tool call. Implemented by the host
/// when tool names map to regulated actions; the default loop classification
/// is [`AgentRiskTier::Minimal`], which the tenant policy can still block.
pub trait ToolRiskClassifier: Send + Sync + 'static {
    /// Returns the risk tier for `call`.
    fn classify(&self, call: &AgentToolCall) -> AgentRiskTier;
}

/// Port the self-audit loop (F4-4) queries to fetch the agent's own sealed
/// receipt envelopes, newest first. Implemented by the gateway over the
/// tenant receipt log and the Evidence Plane correlation index.
#[async_trait]
pub trait ReceiptArchivePort: Send + Sync + 'static {
    /// Returns up to `limit` sealed `SignedReceipt` envelopes (JSON) for
    /// `agent_id` in `tenant_id`, newest first.
    async fn recent_receipts(
        &self,
        tenant_id: &str,
        agent_id: &str,
        limit: usize,
    ) -> Result<Vec<Value>, InterceptorError>;
}

/// Port that blocks the agent until a human decides an oversight interrupt.
/// Implemented by the gateway over the durable Art. 14 oversight queue.
#[async_trait]
pub trait OversightGatePort: Send + Sync + 'static {
    /// Awaits the decision for `human_oversight_receipt_id`, polling until
    /// the interrupt resolves, is cancelled, expires, or `timeout_secs` elapse
    /// (a timeout reports [`OversightOutcome::Expired`], never an approval).
    async fn await_oversight(
        &self,
        tenant_id: &str,
        human_oversight_receipt_id: &str,
        timeout_secs: u64,
    ) -> Result<OversightOutcome, InterceptorError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FixedGate(Result<OversightOutcome, InterceptorError>);

    #[async_trait]
    impl OversightGatePort for FixedGate {
        async fn await_oversight(
            &self,
            _tenant_id: &str,
            _human_oversight_receipt_id: &str,
            _timeout_secs: u64,
        ) -> Result<OversightOutcome, InterceptorError> {
            self.0.clone()
        }
    }

    fn pending() -> InterceptDecision {
        InterceptDecision::PendingHumanOversight {
            receipt_id: "rcpt-intent".to_owned(),
            human_oversight_receipt_id: "int-1".to_owned(),
            expires_at_unix: 2_000,
        }
    }

    #[tokio::test]
    async fn an_authorized_decision_proceeds() {
        let decision = InterceptDecision::Authorized {
            receipt_id: "rcpt-1".to_owned(),
            receipt_kind: 9,
            leaf_index: Some(3),
            tree_size: Some(4),
        };
        let action = resolve_decision(&decision, None, "acme", 1_000)
            .await
            .expect("no gate needed");
        assert_eq!(action, ToolCallAction::Proceed);
    }

    #[tokio::test]
    async fn a_blocked_decision_carries_the_reason() {
        let decision = InterceptDecision::Blocked {
            reason: "action_not_allowed_for_role".to_owned(),
            receipt_id: "rcpt-2".to_owned(),
        };
        let action = resolve_decision(&decision, None, "acme", 1_000)
            .await
            .expect("no gate needed");
        match action {
            ToolCallAction::Cancel(reason) => {
                assert!(reason.contains("action_not_allowed_for_role"), "{reason}");
            }
            other => panic!("expected Cancel, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn a_pending_decision_without_a_gate_fails_closed() {
        // Red line: high-risk agent actions never execute unreviewed.
        let action = resolve_decision(&pending(), None, "acme", 1_000)
            .await
            .expect("no gate error");
        match action {
            ToolCallAction::Cancel(reason) => {
                assert!(reason.contains("no oversight gate"), "{reason}");
            }
            other => panic!("expected Cancel, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn an_approved_interrupt_proceeds() {
        let gate: Arc<dyn OversightGatePort> =
            Arc::new(FixedGate(Ok(OversightOutcome::Approved {
                reviewers: vec!["rev-1".to_owned(), "rev-2".to_owned()],
            })));
        let action = resolve_decision(&pending(), Some(&gate), "acme", 1_000)
            .await
            .expect("gate resolves");
        assert_eq!(action, ToolCallAction::Proceed);
    }

    #[tokio::test]
    async fn a_rejected_interrupt_cancels_with_the_decision() {
        let gate: Arc<dyn OversightGatePort> =
            Arc::new(FixedGate(Ok(OversightOutcome::Rejected {
                decision: "reject".to_owned(),
                reason: Some("out of scope".to_owned()),
            })));
        let action = resolve_decision(&pending(), Some(&gate), "acme", 1_000)
            .await
            .expect("gate resolves");
        match action {
            ToolCallAction::Cancel(reason) => {
                assert!(reason.contains("reject"), "{reason}");
                assert!(reason.contains("out of scope"), "{reason}");
            }
            other => panic!("expected Cancel, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn an_expired_window_cancels() {
        let gate: Arc<dyn OversightGatePort> = Arc::new(FixedGate(Ok(OversightOutcome::Expired)));
        let action = resolve_decision(&pending(), Some(&gate), "acme", 1_000)
            .await
            .expect("gate resolves");
        match action {
            ToolCallAction::Cancel(reason) => {
                assert!(reason.contains("expired"), "{reason}");
            }
            other => panic!("expected Cancel, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn a_gate_error_propagates_so_the_hook_fails_closed() {
        let gate: Arc<dyn OversightGatePort> = Arc::new(FixedGate(Err(
            InterceptorError::Oversight("queue unreadable".to_owned()),
        )));
        let error = resolve_decision(&pending(), Some(&gate), "acme", 1_000)
            .await
            .expect_err("gate error propagates");
        assert!(matches!(error, InterceptorError::Oversight(_)));
    }

    #[test]
    fn risk_tier_serde_uses_canonical_valid_risk_tiers() {
        let tiers = [
            (AgentRiskTier::Prohibited, "prohibited"),
            (AgentRiskTier::HighRiskAnnexI, "high_risk_annex_i"),
            (AgentRiskTier::HighRiskAnnexIII, "high_risk_annex_iii"),
            (AgentRiskTier::LimitedArt50, "limited_art50"),
            (AgentRiskTier::Minimal, "minimal"),
        ];
        for (tier, label) in tiers {
            assert_eq!(tier.as_str(), label);
            let encoded = serde_json::to_string(&tier).expect("serialize");
            assert_eq!(encoded, format!("\"{label}\""));
            let decoded: AgentRiskTier = serde_json::from_str(&encoded).expect("deserialize");
            assert_eq!(decoded, tier);
        }
        assert!(serde_json::from_str::<AgentRiskTier>("\"high_risk_annex_i_i_i\"").is_err());
    }

    #[test]
    fn the_oversight_timeout_never_collapses_to_zero() {
        // An already-expired window still asks for at least one second; the
        // gateway gate reports Expired from the store's own expiry state.
        let decision = pending();
        let InterceptDecision::PendingHumanOversight {
            expires_at_unix, ..
        } = decision
        else {
            panic!("pending");
        };
        assert!(expires_at_unix.saturating_sub(expires_at_unix + 10).max(1) == 1);
    }
}
