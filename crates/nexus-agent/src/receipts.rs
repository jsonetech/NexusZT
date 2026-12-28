//! Agent receipt generation (Fase 4, F4-2).
//!
//! Every intercepted tool call produces a receipt **before** the call
//! executes (red line: no tool call skips the audit by being an AI action).
//! This module builds the receipt facts — the domain-separated intent hash
//! and the zero-float canonical payload — from the intercepted
//! [`AgentToolCall`]. Signing and sealing stay with the host: the gateway
//! adapter signs with the tenant key (`DoubleSigner` when configured) and
//! appends through the RFC 9162 log via the Evidence Plane seal path.
//!
//! The payload never carries the raw tool args: it commits to
//! [`intent_hash`] instead, so the hash-only redaction of the JSONL log stays
//! truthful and the args live only in the encrypted sidecar.

use nexus_acp::receipt::{canonical, sha256_hex};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::error::AgentError;
use crate::interceptor::AgentToolCall;

/// Domain separation for the intent hash: `SHA-256(DOMAIN ‖ canonical(call
/// identity))`. The domain ties the hash to this exact schema, so a hash from
/// another context never verifies as an agent intent.
pub const INTENT_DOMAIN: &[u8] = b"nexus-agent/intent/v1\0";

/// Builds the domain-separated intent hash of an intercepted call.
///
/// The hash covers the call identity (tool, args, session, agent, tenant,
/// timestamp) but not the decision: it is stable for retries of the same call
/// and binds the sealed receipt to exactly one intent.
///
/// # Errors
///
/// Returns [`AgentError::Receipt`] when the call identity cannot be
/// canonicalized (this cannot happen for JSON built here; the variant exists
/// so callers have one typed failure surface).
pub fn intent_hash(call: &AgentToolCall) -> Result<String, AgentError> {
    let identity = json!({
        "toolName": call.tool_name,
        "toolUseId": call.tool_use_id,
        "args": call.args,
        "actionType": call.action_type,
        "sessionId": call.session_id,
        "agentId": call.agent_id,
        "tenantId": call.tenant_id,
        "userId": call.user_id,
        "riskTier": call.risk_tier.as_str(),
        "timestampUnix": call.timestamp_unix,
    });
    // `canonical` (not `canonical_strict`) because tool args may legitimately
    // contain floats: this is a hash input, never a signed byte string.
    let mut material = Vec::with_capacity(INTENT_DOMAIN.len() + 256);
    material.extend_from_slice(INTENT_DOMAIN);
    material.extend_from_slice(&canonical(&identity));
    Ok(sha256_hex(&material))
}

/// The outcome an agent receipt records for one intercepted call.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum AgentReceiptOutcome {
    /// The policy authorized the call; the receipt kind is the policy's.
    Authorized {
        /// Evidence-Plane receipt kind code (`8..=13`).
        #[serde(rename = "receiptKind")]
        receipt_kind: u8,
    },
    /// The policy blocked the call; the reason is recorded for the audit.
    Blocked {
        /// Stable machine-readable block reason.
        reason: String,
    },
    /// The call waits for human oversight (Art. 14); Kind 10 seals at
    /// decision time, this receipt records the pending intent.
    PendingOversight {
        /// Id of the durable oversight interrupt.
        #[serde(rename = "humanOversightReceiptId")]
        human_oversight_receipt_id: String,
        /// Unix seconds at which the oversight window expires.
        #[serde(rename = "expiresAtUnix")]
        expires_at_unix: u64,
    },
}

/// The canonical, zero-float payload sealed for one intercepted tool call.
///
/// Field names are camelCase to match the Evidence Plane payloads; raw tool
/// args are never included (see the module docs).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentToolReceipt {
    /// Agent identity issuing the call.
    pub agent_id: String,
    /// Tenant the call belongs to.
    pub tenant_id: String,
    /// Agent session the call belongs to.
    pub session_id: String,
    /// Tool name being invoked.
    pub tool_name: String,
    /// Strands tool-use id.
    pub tool_use_id: String,
    /// Policy action type.
    pub action_type: String,
    /// Domain-separated SHA-256 hex of the call identity.
    pub intent_hash: String,
    /// Classified risk tier label.
    pub risk_tier: String,
    /// The recorded outcome variant.
    #[serde(flatten)]
    pub outcome: AgentReceiptOutcome,
    /// Unix seconds at which the call was intercepted.
    pub timestamp_unix: u64,
    /// The last receipt id sealed in this session (chain link), when present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous_receipt_id: Option<String>,
}

/// Builds the canonical receipt payload for `call` under `outcome`.
///
/// # Errors
///
/// Returns [`AgentError::Receipt`] when the payload cannot be serialized or
/// is not zero-float canonical (defensive: the payload is built from integers
/// and strings only).
pub fn build_agent_receipt_payload(
    call: &AgentToolCall,
    outcome: AgentReceiptOutcome,
) -> Result<Value, AgentError> {
    let receipt = AgentToolReceipt {
        agent_id: call.agent_id.clone(),
        tenant_id: call.tenant_id.clone(),
        session_id: call.session_id.clone(),
        tool_name: call.tool_name.clone(),
        tool_use_id: call.tool_use_id.clone(),
        action_type: call.action_type.clone(),
        intent_hash: call.intent_hash.clone(),
        risk_tier: call.risk_tier.as_str().to_owned(),
        outcome,
        timestamp_unix: call.timestamp_unix,
        previous_receipt_id: call.previous_receipt_id.clone(),
    };
    let payload = serde_json::to_value(&receipt)
        .map_err(|err| AgentError::Receipt(format!("payload serialization: {err}")))?;
    // Defensive: the seal path canonicalizes strictly; fail here instead of at
    // seal time if a future field ever introduces a float or duplicate key.
    nexus_acp::receipt::canonical_strict(&payload).map_err(|err| {
        AgentError::Receipt(format!("payload is not zero-float canonical: {err}"))
    })?;
    Ok(payload)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn sample_call() -> AgentToolCall {
        AgentToolCall {
            tool_use_id: "call-1".to_owned(),
            tool_name: "read_file".to_owned(),
            args: json!({ "path": "/workspace/a.rs", "temperature": 0.7 }),
            action_type: "read".to_owned(),
            session_id: "session-1".to_owned(),
            agent_id: "deployer".to_owned(),
            tenant_id: "acme".to_owned(),
            user_id: "user-1".to_owned(),
            risk_tier: crate::interceptor::AgentRiskTier::Minimal,
            requires_human_oversight: false,
            timestamp_unix: 1_767_225_600,
            intent_hash: String::new(),
            previous_receipt_id: None,
        }
    }

    #[test]
    fn the_intent_hash_is_deterministic_and_domain_separated() {
        let call = sample_call();
        let first = intent_hash(&call).expect("hash");
        let second = intent_hash(&call).expect("hash");
        assert_eq!(first, second);
        assert_eq!(first.len(), 64);
        assert!(first.chars().all(|c| c.is_ascii_hexdigit()));

        // A different tool name changes the hash.
        let mut other = sample_call();
        other.tool_name = "write_file".to_owned();
        assert_ne!(intent_hash(&other).expect("hash"), first);

        // A different tenant changes the hash (no cross-tenant collision).
        let mut other = sample_call();
        other.tenant_id = "globex".to_owned();
        assert_ne!(intent_hash(&other).expect("hash"), first);
    }

    #[test]
    fn the_payload_is_canonical_and_carries_no_raw_args() {
        let mut call = sample_call();
        call.intent_hash = intent_hash(&call).expect("hash");
        let payload =
            build_agent_receipt_payload(&call, AgentReceiptOutcome::Authorized { receipt_kind: 9 })
                .expect("payload");

        let text = payload.to_string();
        assert!(!text.contains("/workspace/a.rs"), "raw args leaked: {text}");
        assert!(!text.contains("0.7"), "float arg leaked: {text}");
        assert_eq!(payload["agentId"], json!("deployer"));
        assert_eq!(payload["tenantId"], json!("acme"));
        assert_eq!(payload["toolName"], json!("read_file"));
        assert_eq!(payload["intentHash"], json!(call.intent_hash));
        assert_eq!(payload["riskTier"], json!("minimal"));
        assert_eq!(payload["outcome"], json!("authorized"));
        assert_eq!(payload["receiptKind"], json!(9));
        assert!(payload.get("previousReceiptId").is_none());

        // The seal path's strict canonicalization accepts the payload.
        assert!(nexus_acp::receipt::canonical_strict(&payload).is_ok());
    }

    #[test]
    fn blocked_and_pending_outcomes_serialize_their_facts() {
        let mut call = sample_call();
        call.intent_hash = intent_hash(&call).expect("hash");
        call.previous_receipt_id = Some("prev-id".to_owned());

        let blocked = build_agent_receipt_payload(
            &call,
            AgentReceiptOutcome::Blocked {
                reason: "action_not_allowed_for_role".to_owned(),
            },
        )
        .expect("payload");
        assert_eq!(blocked["outcome"], json!("blocked"));
        assert_eq!(blocked["reason"], json!("action_not_allowed_for_role"));
        assert_eq!(blocked["previousReceiptId"], json!("prev-id"));

        let pending = build_agent_receipt_payload(
            &call,
            AgentReceiptOutcome::PendingOversight {
                human_oversight_receipt_id: "int-1".to_owned(),
                expires_at_unix: 1_767_229_200,
            },
        )
        .expect("payload");
        assert_eq!(pending["outcome"], json!("pending_oversight"));
        assert_eq!(pending["humanOversightReceiptId"], json!("int-1"));
        assert_eq!(pending["expiresAtUnix"], json!(1_767_229_200));
    }

    #[test]
    fn high_risk_tiers_require_human_oversight() {
        use crate::interceptor::AgentRiskTier;
        assert!(AgentRiskTier::HighRiskAnnexI.requires_human_oversight());
        assert!(AgentRiskTier::HighRiskAnnexIII.requires_human_oversight());
        assert!(!AgentRiskTier::Minimal.requires_human_oversight());
        assert!(!AgentRiskTier::LimitedArt50.requires_human_oversight());
        assert!(!AgentRiskTier::Prohibited.requires_human_oversight());
    }
}
