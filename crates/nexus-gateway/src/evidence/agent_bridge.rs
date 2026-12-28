//! Gateway adapters wiring the agent Tool Interceptor ports (Fase 4,
//! F4-2/F4-5/F4-6) into the tenant policy engine, the Evidence Plane seal
//! path, and the Art. 14 oversight queue.
//!
//! [`nexus_agent`] defines the ports (hexagonal); this module adapts them:
//!
//! - [`GatewayAgentInterceptor`] evaluates the intercepted call against the
//!   tenant [`TenantPolicyEngine`](crate::tenant_policy::TenantPolicyEngine),
//!   seals the attempt receipt through the canonical seal path
//!   (Ed25519 + ML-DSA-65 when configured), and returns the decision.
//! - [`GatewayReceiptArchive`] lets an agent query its own sealed receipts
//!   (the self-audit loop, F4-4) through the correlation index and the
//!   canonical JSONL log.
//! - [`GatewayOversightGate`] blocks the agent until a human decides the
//!   Art. 14 interrupt (dual control, Art. 14(5), for Annex III actions);
//!   the existing ack-then-decide flow in `routes/evidence.rs` seals the
//!   HumanOversight (Kind 10) receipt at decision time.
//!
//! Every failure fails closed: the agent executes nothing without a sealed
//! receipt and a decision.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use async_trait::async_trait;
use nexus_acp::hub;
use nexus_acp::receipt::{canonical, sha256_hex, ReceiptKind};
use nexus_agent::{
    AgentReceiptOutcome, AgentRiskTier, AgentToolCall, InterceptDecision, InterceptorError,
    OversightGatePort, OversightOutcome, ReceiptArchivePort, ToolInterceptorPort,
};
use serde_json::{json, Value};

use crate::evidence::{EvidenceStore, IndexedProtocolEvent, OversightItem, OversightState};
use crate::routes::evidence::open_tenant_evidence;
use crate::routes::receipts::append_attestation_scoped_with_double_signer;
use crate::state::AppState;
use crate::tenant_policy::{AgentIntent, BlockReason, InterceptResult, RiskTier};
use crate::tenant_scope::TenantScope;

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

/// Opens one tenant's evidence store and scope; the seam the archive and the
/// oversight gate test through (production uses
/// [`open_tenant_evidence`]-backed [`state_evidence_opener`]).
pub type TenantEvidence =
    Arc<dyn Fn(&str) -> Result<(TenantScope, Box<dyn EvidenceStore>), String> + Send + Sync>;

/// Builds the production opener over `state`.
#[must_use]
pub fn state_evidence_opener(state: AppState) -> TenantEvidence {
    Arc::new(move |tenant_id: &str| {
        open_tenant_evidence(&state, tenant_id)
            .map_err(|_| "evidence store unavailable for tenant".to_owned())
    })
}

/// Maps an agent risk tier onto the tenant policy tier (the two tables are
/// aligned with ZeroTrust `validRiskTiers`; the mapping is explicit so a
/// future tier cannot silently default).
#[must_use]
pub fn map_risk_tier(tier: AgentRiskTier) -> RiskTier {
    match tier {
        AgentRiskTier::Prohibited => RiskTier::Prohibited,
        AgentRiskTier::HighRiskAnnexI => RiskTier::HighRiskAnnexI,
        AgentRiskTier::HighRiskAnnexIII => RiskTier::HighRiskAnnexIII,
        AgentRiskTier::LimitedArt50 => RiskTier::LimitedArt50,
        AgentRiskTier::Minimal => RiskTier::Minimal,
    }
}

/// The correlation id indexing one agent's receipts in the Evidence Plane.
#[must_use]
pub fn agent_correlation_id(tenant_id: &str, agent_id: &str) -> String {
    format!("agent:{tenant_id}:{agent_id}")
}

/// Stable machine-readable label for a policy block reason.
#[must_use]
pub const fn block_reason_label(reason: BlockReason) -> &'static str {
    match reason {
        BlockReason::ProhibitedRiskTier => "prohibited_risk_tier",
        BlockReason::NoVerifyPolicyFound => "no_verify_policy_found",
        BlockReason::RoleNotAuthorized => "role_not_authorized",
        BlockReason::ActionNotAllowedForRole => "action_not_allowed_for_role",
        BlockReason::NacCoreUnavailable => "nap_core_unavailable",
        BlockReason::SignatureFailed => "signature_failed",
    }
}

/// Gateway [`ToolInterceptorPort`]: policy evaluation plus receipt sealing.
pub struct GatewayAgentInterceptor {
    state: AppState,
}

impl GatewayAgentInterceptor {
    /// Builds an interceptor bound to `state`.
    #[must_use]
    pub fn new(state: AppState) -> Self {
        Self { state }
    }

    /// Seals `payload` under `kind` into the caller tenant's log through the
    /// canonical seal path (tenant key, optional ML-DSA-65 double slot,
    /// encrypted payload sidecar).
    fn seal(
        &self,
        tenant_id: &str,
        kind: ReceiptKind,
        payload: &Value,
    ) -> Result<Value, InterceptorError> {
        let state_dir = hub::try_default_state_dir()
            .map_err(|err| InterceptorError::Seal(format!("state dir unavailable: {err}")))?;
        let scope = TenantScope::for_tenant(&state_dir, tenant_id)
            .map_err(|err| InterceptorError::Seal(err.to_string()))?;
        append_attestation_scoped_with_double_signer(
            &scope,
            kind.code(),
            payload,
            None,
            None,
            self.state.double_signer.as_deref(),
        )
        .map_err(|err| InterceptorError::Seal(err.to_string()))
    }

    /// Mirrors a sealed agent receipt into the correlation index so the
    /// agent's self-audit loop can find it. Best effort: a failed index write
    /// is logged, never allowed to undo a sealed receipt.
    fn index_sealed(&self, call: &AgentToolCall, sealed: &Value, outcome: &str, event_type: &str) {
        let receipt_id = sealed
            .get("receiptId")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        // The seal response reports the receipt's log position as `leafIndex`.
        let seq = sealed.get("leafIndex").and_then(Value::as_u64).unwrap_or(0);
        let opened = open_tenant_evidence(&self.state, &call.tenant_id);
        let Ok((_scope, store)) = opened else {
            tracing::warn!(
                tenant_id = %call.tenant_id,
                "agent receipt indexed: evidence store unavailable"
            );
            return;
        };
        let row = IndexedProtocolEvent {
            receipt_id,
            system_id: call.agent_id.clone(),
            system_version: env!("CARGO_PKG_VERSION").to_owned(),
            correlation_id: agent_correlation_id(&call.tenant_id, &call.agent_id),
            trace_id: None,
            parent_event_id: call.previous_receipt_id.clone(),
            protocol: "agent".to_owned(),
            event_type: event_type.to_owned(),
            outcome: outcome.to_owned(),
            seq,
            occurred_at_unix: call.timestamp_unix,
        };
        if let Err(err) = store.index_protocol_event(&row) {
            tracing::warn!(
                tenant_id = %call.tenant_id,
                error = %err,
                "agent receipt could not be indexed"
            );
        }
    }

    /// Opens the durable Art. 14 oversight interrupt for a pending call.
    /// Annex III actions require dual control (Art. 14(5)): the existing
    /// decide flow enforces two distinct reviewers.
    fn enqueue_oversight(
        &self,
        call: &AgentToolCall,
        interrupt_id: &str,
        trigger_receipt_id: Option<&str>,
        expires_at_unix: u64,
    ) -> Result<(), InterceptorError> {
        let opened = open_tenant_evidence(&self.state, &call.tenant_id).map_err(|_| {
            InterceptorError::Oversight("evidence store unavailable for tenant".to_owned())
        })?;
        let (_scope, store) = opened;
        let now = unix_now();
        let item = OversightItem {
            interrupt_id: interrupt_id.to_owned(),
            thread_id: call.session_id.clone(),
            system_id: call.agent_id.clone(),
            correlation_id: agent_correlation_id(&call.tenant_id, &call.agent_id),
            trigger_receipt_id: trigger_receipt_id.map(str::to_owned),
            requires_dual_control: matches!(call.risk_tier, AgentRiskTier::HighRiskAnnexIII),
            state: OversightState::Pending,
            tool_kind: "agent_tool".to_owned(),
            target_rel: format!("agent/tools/{}", call.tool_name),
            params_hash_hex: sha256_hex(&canonical(&call.args)),
            dissent: None,
            policy_verdict: "ask".to_owned(),
            rule_id: "Agent.14.human_oversight".to_owned(),
            agent_rationale: Some(format!(
                "agent '{}' requested '{}' (intent {})",
                call.agent_id, call.tool_name, call.intent_hash
            )),
            reviewer_note: None,
            first_reviewer: None,
            second_reviewer: None,
            decision_kind: None,
            justification: None,
            expires_at_unix,
            created_at_unix: now,
            decided_at_unix: None,
            receipt_id: None,
        };
        store
            .enqueue_oversight(&item)
            .map_err(|err| InterceptorError::Oversight(err.to_string()))
    }
}

#[async_trait]
impl ToolInterceptorPort for GatewayAgentInterceptor {
    async fn intercept(&self, call: &AgentToolCall) -> Result<InterceptDecision, InterceptorError> {
        let Some(engine) = self.state.tenant_policy_engine.as_ref() else {
            // No policy loaded: fail closed, the tool never runs.
            return Err(InterceptorError::Policy(
                "no tenant policy engine is loaded".to_owned(),
            ));
        };
        let intent = AgentIntent {
            intent_id: uuid::Uuid::new_v4(),
            tenant_id: call.tenant_id.clone(),
            agent_id: call.agent_id.clone(),
            action_type: call.action_type.clone(),
            tool_name: call.tool_name.clone(),
            args: call.args.clone(),
            context: json!({
                "sessionId": call.session_id,
                "userId": call.user_id,
                "intentHash": call.intent_hash,
            }),
            timestamp: call.timestamp_unix,
            risk_tier: map_risk_tier(call.risk_tier),
            // Red line: high-risk agent actions never skip human oversight.
            requires_human_oversight: call.requires_human_oversight
                || call.risk_tier.requires_human_oversight(),
        };
        let decision = engine
            .evaluate(&intent)
            .map_err(|err| InterceptorError::Policy(err.to_string()))?;

        match decision {
            InterceptResult::Authorized { receipt_kind, .. } => {
                let kind = ReceiptKind::from_code(u32::from(receipt_kind))
                    .map_err(|err| InterceptorError::Policy(err.to_string()))?;
                let payload = nexus_agent::build_agent_receipt_payload(
                    call,
                    AgentReceiptOutcome::Authorized { receipt_kind },
                )
                .map_err(|err| InterceptorError::Seal(err.to_string()))?;
                // Fail closed: no sealed receipt, no execution.
                let sealed = self.seal(&call.tenant_id, kind, &payload)?;
                let receipt_id = sealed
                    .get("receiptId")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned();
                self.index_sealed(call, &sealed, "authorized", "tool_call_authorized");
                Ok(InterceptDecision::Authorized {
                    receipt_id,
                    receipt_kind,
                    leaf_index: sealed.get("leafIndex").and_then(Value::as_u64),
                    tree_size: sealed.get("treeSize").and_then(Value::as_u64),
                })
            }
            InterceptResult::Blocked { reason, .. } => {
                let reason_label = block_reason_label(reason);
                // The blocked attempt is sealed for the audit trail; a failed
                // seal does not undo the block (the safe direction) but is
                // logged loudly as an audit gap.
                let payload = nexus_agent::build_agent_receipt_payload(
                    call,
                    AgentReceiptOutcome::Blocked {
                        reason: reason_label.to_owned(),
                    },
                )
                .map_err(|err| InterceptorError::Seal(err.to_string()))?;
                let receipt_id =
                    match self.seal(&call.tenant_id, ReceiptKind::ProtocolEvent, &payload) {
                        Ok(sealed) => {
                            let id = sealed
                                .get("receiptId")
                                .and_then(Value::as_str)
                                .unwrap_or_default()
                                .to_owned();
                            self.index_sealed(call, &sealed, "blocked", "tool_call_blocked");
                            id
                        }
                        Err(err) => {
                            tracing::error!(
                                tenant_id = %call.tenant_id,
                                error = %err,
                                "blocked agent attempt could not be sealed (audit gap)"
                            );
                            String::new()
                        }
                    };
                Ok(InterceptDecision::Blocked {
                    reason: reason_label.to_owned(),
                    receipt_id,
                })
            }
            InterceptResult::PendingHumanOversight {
                human_oversight_receipt_id,
                expires_at,
                ..
            } => {
                let interrupt_id = human_oversight_receipt_id.to_string();
                // Seal the pending intent first so the interrupt can cite it.
                let payload = nexus_agent::build_agent_receipt_payload(
                    call,
                    AgentReceiptOutcome::PendingOversight {
                        human_oversight_receipt_id: interrupt_id.clone(),
                        expires_at_unix: expires_at,
                    },
                )
                .map_err(|err| InterceptorError::Seal(err.to_string()))?;
                let sealed = self.seal(&call.tenant_id, ReceiptKind::ProtocolEvent, &payload)?;
                let receipt_id = sealed
                    .get("receiptId")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned();
                self.index_sealed(call, &sealed, "pending", "tool_call_pending_oversight");
                // Fail closed: an interrupt that cannot be queued means the
                // call never executes.
                self.enqueue_oversight(call, &interrupt_id, Some(&receipt_id), expires_at)?;
                Ok(InterceptDecision::PendingHumanOversight {
                    receipt_id,
                    human_oversight_receipt_id: interrupt_id,
                    expires_at_unix: expires_at,
                })
            }
        }
    }
}

/// Gateway [`ReceiptArchivePort`]: the agent's own sealed receipts, newest
/// first, fetched through the correlation index and the canonical log.
pub struct GatewayReceiptArchive {
    opener: TenantEvidence,
}

impl GatewayReceiptArchive {
    /// Builds an archive over `opener` (production:
    /// [`state_evidence_opener`]).
    #[must_use]
    pub fn new(opener: TenantEvidence) -> Self {
        Self { opener }
    }
}

/// Reads one receipt envelope (a `SignedReceipt` JSON line) from the tenant
/// log by its `payloadSha256` receipt id.
fn read_envelope(log_path: &Path, receipt_id: &str) -> Result<Option<Value>, InterceptorError> {
    use std::io::{BufRead, BufReader};
    let file = std::fs::File::open(log_path)
        .map_err(|err| InterceptorError::Transport(format!("receipt log unreadable: {err}")))?;
    for line in BufReader::new(file).lines().map_while(Result::ok) {
        // Cheap prefilter before parsing: the receipt id is 64 hex chars.
        if !line.contains(receipt_id) {
            continue;
        }
        if let Ok(value) = serde_json::from_str::<Value>(&line) {
            if value.get("payloadSha256").and_then(Value::as_str) == Some(receipt_id) {
                return Ok(Some(value));
            }
        }
    }
    Ok(None)
}

#[async_trait]
impl ReceiptArchivePort for GatewayReceiptArchive {
    async fn recent_receipts(
        &self,
        tenant_id: &str,
        agent_id: &str,
        limit: usize,
    ) -> Result<Vec<Value>, InterceptorError> {
        let (scope, store) = (self.opener)(tenant_id).map_err(InterceptorError::Transport)?;
        let correlation = agent_correlation_id(tenant_id, agent_id);
        let events = store
            .query_by_correlation(&correlation)
            .map_err(|err| InterceptorError::Transport(err.to_string()))?;
        // Chronological index; return the newest `limit`, newest first.
        let start = events.len().saturating_sub(limit);
        let mut envelopes = Vec::new();
        for event in events[start..].iter().rev() {
            match read_envelope(scope.log_path(), &event.receipt_id)? {
                Some(envelope) => envelopes.push(envelope),
                None => tracing::warn!(
                    tenant_id,
                    receipt_id = %event.receipt_id,
                    "indexed agent receipt is missing from the canonical log"
                ),
            }
        }
        Ok(envelopes)
    }
}

/// Gateway [`OversightGatePort`]: blocks the agent until the Art. 14
/// interrupt resolves. The existing ack-then-decide flow in
/// `routes/evidence.rs` seals the HumanOversight (Kind 10) receipt; this gate
/// only waits for the durable state.
pub struct GatewayOversightGate {
    opener: TenantEvidence,
    poll_interval: Duration,
}

impl GatewayOversightGate {
    /// Builds a gate over `opener` with the default 2s poll interval.
    #[must_use]
    pub fn new(opener: TenantEvidence) -> Self {
        Self {
            opener,
            poll_interval: Duration::from_secs(2),
        }
    }

    /// Sets the poll interval (tests use a short one).
    #[must_use]
    pub fn with_poll_interval(mut self, interval: Duration) -> Self {
        self.poll_interval = interval;
        self
    }
}

#[async_trait]
impl OversightGatePort for GatewayOversightGate {
    async fn await_oversight(
        &self,
        tenant_id: &str,
        human_oversight_receipt_id: &str,
        timeout_secs: u64,
    ) -> Result<OversightOutcome, InterceptorError> {
        let deadline = tokio::time::Instant::now() + Duration::from_secs(timeout_secs.max(1));
        loop {
            let (_scope, store) = (self.opener)(tenant_id).map_err(InterceptorError::Oversight)?;
            match store
                .get_oversight(human_oversight_receipt_id)
                .map_err(|err| InterceptorError::Oversight(err.to_string()))?
            {
                None => {
                    return Err(InterceptorError::Oversight(format!(
                        "unknown oversight interrupt '{human_oversight_receipt_id}'"
                    )));
                }
                Some(item) => match item.state {
                    OversightState::Resolved => {
                        let reviewers: Vec<String> =
                            [item.first_reviewer.clone(), item.second_reviewer.clone()]
                                .into_iter()
                                .flatten()
                                .collect();
                        if item.decision_kind.as_deref() == Some("approve") {
                            return Ok(OversightOutcome::Approved { reviewers });
                        }
                        return Ok(OversightOutcome::Rejected {
                            decision: item.decision_kind.unwrap_or_else(|| "decided".to_owned()),
                            reason: item.justification.or(item.reviewer_note),
                        });
                    }
                    OversightState::Cancelled | OversightState::Expired => {
                        return Ok(OversightOutcome::Expired);
                    }
                    OversightState::Pending | OversightState::Acknowledged => {}
                },
            }
            if tokio::time::Instant::now() >= deadline {
                return Ok(OversightOutcome::Expired);
            }
            tokio::time::sleep(self.poll_interval).await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::evidence::sqlite_store::evidence_store_path;
    use crate::evidence::{EvidenceError, SqliteEvidenceStore};

    fn sqlite_opener(dir: &Path) -> TenantEvidence {
        let dir = dir.to_path_buf();
        let path = evidence_store_path(&dir);
        Arc::new(move |_tenant: &str| {
            let store = SqliteEvidenceStore::open(path.clone())
                .map_err(|err: EvidenceError| err.to_string())?;
            let scope = TenantScope::legacy(&dir);
            Ok((scope, Box::new(store) as Box<dyn EvidenceStore>))
        })
    }

    fn pending_item(interrupt_id: &str) -> OversightItem {
        OversightItem {
            interrupt_id: interrupt_id.to_owned(),
            thread_id: "session-1".to_owned(),
            system_id: "deployer".to_owned(),
            correlation_id: "agent:acme:deployer".to_owned(),
            trigger_receipt_id: None,
            requires_dual_control: false,
            state: OversightState::Pending,
            tool_kind: "agent_tool".to_owned(),
            target_rel: "agent/tools/trade".to_owned(),
            params_hash_hex: "0".repeat(64),
            dissent: None,
            policy_verdict: "ask".to_owned(),
            rule_id: "Agent.14.human_oversight".to_owned(),
            agent_rationale: None,
            reviewer_note: None,
            first_reviewer: None,
            second_reviewer: None,
            decision_kind: None,
            justification: None,
            expires_at_unix: unix_now() + 3600,
            created_at_unix: unix_now(),
            decided_at_unix: None,
            receipt_id: None,
        }
    }

    #[test]
    fn risk_tiers_map_one_to_one() {
        assert_eq!(
            map_risk_tier(AgentRiskTier::Prohibited),
            RiskTier::Prohibited
        );
        assert_eq!(
            map_risk_tier(AgentRiskTier::HighRiskAnnexI),
            RiskTier::HighRiskAnnexI
        );
        assert_eq!(
            map_risk_tier(AgentRiskTier::HighRiskAnnexIII),
            RiskTier::HighRiskAnnexIII
        );
        assert_eq!(
            map_risk_tier(AgentRiskTier::LimitedArt50),
            RiskTier::LimitedArt50
        );
        assert_eq!(map_risk_tier(AgentRiskTier::Minimal), RiskTier::Minimal);
    }

    #[test]
    fn the_correlation_id_is_tenant_and_agent_scoped() {
        assert_eq!(
            agent_correlation_id("acme", "deployer"),
            "agent:acme:deployer"
        );
        assert_ne!(
            agent_correlation_id("acme", "deployer"),
            agent_correlation_id("globex", "deployer")
        );
    }

    #[test]
    fn block_reasons_have_stable_labels() {
        assert_eq!(
            block_reason_label(BlockReason::ProhibitedRiskTier),
            "prohibited_risk_tier"
        );
        assert_eq!(
            block_reason_label(BlockReason::ActionNotAllowedForRole),
            "action_not_allowed_for_role"
        );
    }

    #[tokio::test]
    async fn the_gate_returns_approved_when_two_reviewers_resolve() {
        let dir = tempfile::Builder::new()
            .prefix("nexus-bridge-approve")
            .tempdir()
            .expect("temp dir");
        let opener = sqlite_opener(dir.path());
        // Seed the interrupt through the store the gate reads.
        {
            let (_scope, store) = opener("acme").expect("opener");
            store
                .enqueue_oversight(&pending_item("int-1"))
                .expect("enqueue");
        }
        let gate = GatewayOversightGate::new(Arc::clone(&opener))
            .with_poll_interval(Duration::from_millis(20));
        let gate_task = tokio::spawn(async move {
            gate.await_oversight("acme", "int-1", 30)
                .await
                .expect("gate")
        });
        // Give the gate time to poll once, then resolve with dual control.
        tokio::time::sleep(Duration::from_millis(60)).await;
        {
            let (_scope, store) = opener("acme").expect("opener");
            let mut item = store.get_oversight("int-1").expect("get").expect("present");
            item.state = OversightState::Resolved;
            item.decision_kind = Some("approve".to_owned());
            item.first_reviewer = Some("rev-1".to_owned());
            item.second_reviewer = Some("rev-2".to_owned());
            item.decided_at_unix = Some(unix_now());
            store.update_oversight(&item).expect("update");
        }
        let outcome = tokio::time::timeout(Duration::from_secs(10), gate_task)
            .await
            .expect("gate finishes")
            .expect("join");
        assert!(
            matches!(outcome, OversightOutcome::Approved { reviewers } if reviewers.len() == 2)
        );
    }

    #[tokio::test]
    async fn the_gate_returns_rejected_for_a_non_approve_decision() {
        let dir = tempfile::Builder::new()
            .prefix("nexus-bridge-reject")
            .tempdir()
            .expect("temp dir");
        let opener = sqlite_opener(dir.path());
        {
            let (_scope, store) = opener("acme").expect("opener");
            store
                .enqueue_oversight(&pending_item("int-2"))
                .expect("enqueue");
            let mut item = store.get_oversight("int-2").expect("get").expect("present");
            item.state = OversightState::Resolved;
            item.decision_kind = Some("reject".to_owned());
            item.justification = Some("out of scope".to_owned());
            store.update_oversight(&item).expect("update");
        }
        let gate = GatewayOversightGate::new(opener).with_poll_interval(Duration::from_millis(20));
        let outcome = gate
            .await_oversight("acme", "int-2", 5)
            .await
            .expect("gate");
        match outcome {
            OversightOutcome::Rejected { decision, reason } => {
                assert_eq!(decision, "reject");
                assert_eq!(reason.as_deref(), Some("out of scope"));
            }
            other => panic!("expected Rejected, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn the_gate_expires_on_timeout_never_approving() {
        let dir = tempfile::Builder::new()
            .prefix("nexus-bridge-expire")
            .tempdir()
            .expect("temp dir");
        let opener = sqlite_opener(dir.path());
        {
            let (_scope, store) = opener("acme").expect("opener");
            store
                .enqueue_oversight(&pending_item("int-3"))
                .expect("enqueue");
        }
        let gate = GatewayOversightGate::new(opener).with_poll_interval(Duration::from_millis(20));
        let outcome = gate
            .await_oversight("acme", "int-3", 1)
            .await
            .expect("gate");
        assert!(matches!(outcome, OversightOutcome::Expired));
    }

    #[tokio::test]
    async fn the_gate_rejects_an_unknown_interrupt() {
        let dir = tempfile::Builder::new()
            .prefix("nexus-bridge-unknown")
            .tempdir()
            .expect("temp dir");
        let opener = sqlite_opener(dir.path());
        let gate = GatewayOversightGate::new(opener);
        let error = gate
            .await_oversight("acme", "nope", 1)
            .await
            .expect_err("unknown interrupt fails closed");
        assert!(matches!(error, InterceptorError::Oversight(_)));
    }

    #[tokio::test]
    async fn the_archive_returns_newest_first_and_survives_missing_envelopes() {
        let dir = tempfile::Builder::new()
            .prefix("nexus-bridge-archive")
            .tempdir()
            .expect("temp dir");
        let opener = sqlite_opener(dir.path());
        // Index two receipts for the agent, chronologically.
        let scope = {
            let (scope, store) = opener("acme").expect("opener");
            for (index, receipt_id) in ["rcpt-1", "rcpt-2"].iter().enumerate() {
                store
                    .index_protocol_event(&IndexedProtocolEvent {
                        receipt_id: (*receipt_id).to_owned(),
                        system_id: "deployer".to_owned(),
                        system_version: "0.1.0".to_owned(),
                        correlation_id: "agent:acme:deployer".to_owned(),
                        trace_id: None,
                        parent_event_id: None,
                        protocol: "agent".to_owned(),
                        event_type: "tool_call_authorized".to_owned(),
                        outcome: "authorized".to_owned(),
                        seq: index as u64,
                        occurred_at_unix: 1_767_225_600 + index as u64,
                    })
                    .expect("index");
            }
            scope
        };
        // Write one real envelope line into the tenant log; the other index
        // entry has no envelope (a torn index) and must be skipped, not fatal.
        let envelope = json!({
            "receipt": { "v": "1.2", "kind": "protocol_event" },
            "payloadSha256": "rcpt-2",
            "signatureHex": "00",
            "publicKeyHex": "00",
            "kid": "0000000000000000",
            "alg": "Ed25519",
        });
        std::fs::create_dir_all(scope.log_path().parent().expect("log parent")).expect("log dir");
        std::fs::write(scope.log_path(), format!("{envelope}\n")).expect("log write");

        let archive = GatewayReceiptArchive::new(opener);
        let receipts = archive
            .recent_receipts("acme", "deployer", 10)
            .await
            .expect("archive");
        assert_eq!(
            receipts.len(),
            1,
            "only the receipt with an envelope returns"
        );
        assert_eq!(receipts[0]["payloadSha256"], json!("rcpt-2"));

        // A different agent sees nothing (tenant/agent isolation).
        let other = archive
            .recent_receipts("acme", "provider", 10)
            .await
            .expect("archive");
        assert!(other.is_empty());
    }
}
