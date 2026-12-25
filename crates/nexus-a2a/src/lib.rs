//! Optional A2A v1 adapter for NexusZT Evidence Plane.
//!
//! Serves `/.well-known/agent-card.json` (with `ETag` and `Cache-Control` via
//! `a2a-server-lf`) and provides pure mappers from A2A task lifecycle states
//! into Evidence Plane correlation events and human-oversight triggers.
//!
//! This crate is feature-gated in `nexus-gateway` (`--features a2a`) and is
//! never linked into `nexus-sentinel` or `nexus-acp`.

#![forbid(unsafe_code)]

use std::sync::Arc;

use a2a::{
    AgentCapabilities, AgentCard, AgentInterface, AgentSkill, TaskState,
    TRANSPORT_PROTOCOL_HTTP_JSON, TRANSPORT_PROTOCOL_JSONRPC,
};
use a2a_server::agent_card::{agent_card_router, StaticAgentCard, WELL_KNOWN_AGENT_CARD_PATH};
use axum::Router;
use serde::{Deserialize, Serialize};

/// Canonical public discovery path served by [`agent_card_router_for`].
pub const AGENT_CARD_PATH: &str = WELL_KNOWN_AGENT_CARD_PATH;

/// Normalized A2A task state event ready to be sealed as a `ProtocolEvent`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct A2aTaskEvent {
    pub task_id: String,
    pub correlation_id: String,
    pub event_type: String,
    pub state: String,
    pub is_terminal: bool,
    /// `true` when the task enters `TASK_STATE_INPUT_REQUIRED`, routing into
    /// the durable human-oversight queue.
    pub requires_human_oversight: bool,
}

/// Builds the default NexusZT `AgentCard` advertising verification and
/// correlation-evidence skills over JSON-RPC 2.0 and HTTP+JSON.
#[must_use]
pub fn default_agent_card(endpoint_url: &str, version: &str) -> AgentCard {
    let base = endpoint_url.trim_end_matches('/');
    AgentCard {
        name: "NexusZT Evidence Agent".to_owned(),
        description: "Tamper-evident attestation, Merkle verification, and multi-protocol correlation evidence agent.".to_owned(),
        version: version.to_owned(),
        supported_interfaces: vec![
            AgentInterface {
                url: format!("{base}/a2a/jsonrpc"),
                protocol_binding: TRANSPORT_PROTOCOL_JSONRPC.into(),
                protocol_version: a2a::VERSION.into(),
                tenant: None,
            },
            AgentInterface {
                url: format!("{base}/a2a/rest"),
                protocol_binding: TRANSPORT_PROTOCOL_HTTP_JSON.into(),
                protocol_version: a2a::VERSION.into(),
                tenant: None,
            },
        ],
        capabilities: AgentCapabilities::default(),
        default_input_modes: vec!["application/json".to_owned(), "text/plain".to_owned()],
        default_output_modes: vec!["application/json".to_owned()],
        skills: vec![
            AgentSkill {
                id: "verify_attestation".to_owned(),
                name: "Verify Attestation".to_owned(),
                description: "Verify a signed v1.2 receipt and RFC 9162 inclusion proof.".to_owned(),
                tags: vec!["verification".to_owned(), "merkle".to_owned(), "attestation".to_owned()],
                examples: None,
                input_modes: None,
                output_modes: None,
                security_requirements: None,
            },
            AgentSkill {
                id: "trace_correlation".to_owned(),
                name: "Trace Correlation".to_owned(),
                description: "Inspect correlated MCP, A2A, and AG-UI evidence events.".to_owned(),
                tags: vec!["correlation".to_owned(), "evidence".to_owned(), "audit".to_owned()],
                examples: None,
                input_modes: None,
                output_modes: None,
                security_requirements: None,
            },
        ],
        provider: None,
        documentation_url: None,
        icon_url: None,
        security_schemes: None,
        security_requirements: None,
        signatures: None,
    }
}

/// Builds an Axum router serving the NexusZT `AgentCard` at
/// `/.well-known/agent-card.json`.
pub fn agent_card_router_for(endpoint_url: &str, version: &str) -> Router {
    let producer = Arc::new(StaticAgentCard::new(default_agent_card(
        endpoint_url,
        version,
    )));
    agent_card_router(producer)
}

/// Maps an A2A [`TaskState`] transition into an [`A2aTaskEvent`].
#[must_use]
pub fn map_task_state_to_event(task_id: &str, context_id: &str, state: &TaskState) -> A2aTaskEvent {
    let state_label = match state {
        TaskState::Unspecified => "unspecified",
        TaskState::Submitted => "submitted",
        TaskState::Working => "working",
        TaskState::Completed => "completed",
        TaskState::Failed => "failed",
        TaskState::Canceled => "canceled",
        TaskState::InputRequired => "input_required",
        TaskState::Rejected => "rejected",
        TaskState::AuthRequired => "auth_required",
    };
    A2aTaskEvent {
        task_id: task_id.to_owned(),
        correlation_id: context_id.to_owned(),
        event_type: "a2a.task_state_change".to_owned(),
        state: state_label.to_owned(),
        is_terminal: state.is_terminal(),
        requires_human_oversight: matches!(state, TaskState::InputRequired),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{header, Request, StatusCode};
    use tower::ServiceExt;

    #[test]
    fn maps_input_required_to_human_oversight() {
        let ev = map_task_state_to_event("task-42", "corr-1", &TaskState::InputRequired);
        assert_eq!(ev.event_type, "a2a.task_state_change");
        assert_eq!(ev.state, "input_required");
        assert!(!ev.is_terminal);
        assert!(ev.requires_human_oversight);

        let done = map_task_state_to_event("task-42", "corr-1", &TaskState::Completed);
        assert!(done.is_terminal);
        assert!(!done.requires_human_oversight);
    }

    #[tokio::test]
    async fn serves_well_known_agent_card_with_etag_and_cache_control() {
        let app = agent_card_router_for("https://nexus.example", "0.1.0");
        let resp = app
            .oneshot(
                Request::builder()
                    .uri(AGENT_CARD_PATH)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        assert!(resp.headers().contains_key(header::ETAG));
        assert!(resp.headers().contains_key(header::CACHE_CONTROL));
        let bytes = axum::body::to_bytes(resp.into_body(), 64 * 1024)
            .await
            .unwrap();
        let card: AgentCard = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(card.name, "NexusZT Evidence Agent");
        assert_eq!(card.skills.len(), 2);
        assert_eq!(card.supported_interfaces.len(), 2);
    }
}
