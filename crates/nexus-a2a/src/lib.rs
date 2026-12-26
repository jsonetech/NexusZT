//! Optional A2A v1 adapter for NexusZT Evidence Plane.
//!
//! Serves `/.well-known/agent-card.json` (with `ETag` and `Cache-Control` via
//! `a2a-server-lf`) and provides a tenant-isolated JSON-RPC 2.0 + REST/SSE
//! [`TenantA2aRegistry`] backed by [`NexusA2aExecutor`] and [`TenantTaskStore`].
//!
//! This crate is feature-gated in `nexus-gateway` (`--features a2a`) and is
//! never linked into `nexus-sentinel` or `nexus-acp`.

#![forbid(unsafe_code)]

pub mod executor;
pub mod task_store;

use std::collections::HashMap;
use std::sync::Arc;

use a2a::{
    AgentCapabilities, AgentCard, AgentInterface, AgentSkill, TaskState,
    TRANSPORT_PROTOCOL_HTTP_JSON, TRANSPORT_PROTOCOL_JSONRPC,
};
use a2a_server::agent_card::{agent_card_router, StaticAgentCard, WELL_KNOWN_AGENT_CARD_PATH};
use a2a_server::handler::DefaultRequestHandler;
use a2a_server::jsonrpc::jsonrpc_router;
use a2a_server::rest::rest_router;
use axum::Router;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

pub use executor::{EvidenceBridge, NexusA2aExecutor};
pub use task_store::{TaskBackingStore, TenantTaskStore};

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

/// Per-tenant A2A handler bundle containing isolated JSON-RPC and REST routers.
pub struct TenantA2aRouters {
    pub jsonrpc: Router,
    pub rest: Router,
}

/// Registry guaranteeing each authenticated tenant gets its own isolated
/// `DefaultRequestHandler`, `TenantTaskStore`, and `NexusA2aExecutor`.
pub struct TenantA2aRegistry {
    bridge: Arc<dyn EvidenceBridge>,
    backing: Option<Arc<dyn TaskBackingStore>>,
    tenants: RwLock<HashMap<String, Arc<DefaultRequestHandler>>>,
}

impl TenantA2aRegistry {
    /// Creates a new registry backed by `bridge`.
    #[must_use]
    pub fn new(bridge: Arc<dyn EvidenceBridge>) -> Self {
        Self {
            bridge,
            backing: None,
            tenants: RwLock::new(HashMap::new()),
        }
    }

    /// Attaches an optional persistent [`TaskBackingStore`] (e.g., Postgres).
    #[must_use]
    pub fn with_backing(mut self, backing: Arc<dyn TaskBackingStore>) -> Self {
        self.backing = Some(backing);
        self
    }

    /// Returns the isolated [`DefaultRequestHandler`] for `tenant_id`.
    pub async fn handler_for(&self, tenant_id: &str) -> Result<Arc<DefaultRequestHandler>, String> {
        let trimmed = tenant_id.trim();
        if trimmed.is_empty() {
            return Err("tenant_id must not be empty".to_owned());
        }
        if let Some(existing) = self.tenants.read().await.get(trimmed) {
            return Ok(existing.clone());
        }
        let mut guard = self.tenants.write().await;
        if let Some(existing) = guard.get(trimmed) {
            return Ok(existing.clone());
        }
        let executor = NexusA2aExecutor::new(trimmed, self.bridge.clone());
        let mut store = TenantTaskStore::new(trimmed);
        if let Some(backing) = &self.backing {
            store = store.with_backing(backing.clone());
        }
        let handler = Arc::new(DefaultRequestHandler::new(executor, store));
        guard.insert(trimmed.to_owned(), handler.clone());
        Ok(handler)
    }

    /// Builds fresh Axum routers bound strictly to `tenant_id`'s isolated handler.
    pub async fn routers_for(&self, tenant_id: &str) -> Result<TenantA2aRouters, String> {
        let handler = self.handler_for(tenant_id).await?;
        Ok(TenantA2aRouters {
            jsonrpc: jsonrpc_router(handler.clone()),
            rest: rest_router(handler),
        })
    }
}

/// Builds the default NexusZT `AgentCard` advertising verification,
/// correlation-evidence, and event-ingestion skills over JSON-RPC 2.0 and HTTP+JSON.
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
            AgentSkill {
                id: "submit_evidence_event".to_owned(),
                name: "Submit Evidence Event".to_owned(),
                description: "Seal a protocol event or trigger human-oversight review.".to_owned(),
                tags: vec!["evidence".to_owned(), "oversight".to_owned(), "protocol".to_owned()],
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
    use async_trait::async_trait;
    use axum::body::Body;
    use axum::http::{header, Request, StatusCode};
    use serde_json::{json, Value};
    use tokio::sync::Mutex;
    use tower::ServiceExt;

    #[derive(Default)]
    struct FakeBridge {
        events: Mutex<Vec<(String, A2aTaskEvent)>>,
        interrupts: Mutex<Vec<(String, String)>>,
    }

    #[async_trait]
    impl EvidenceBridge for FakeBridge {
        async fn verify_receipt(
            &self,
            _tenant_id: &str,
            _receipt_json: &Value,
        ) -> Result<Value, String> {
            Ok(json!({ "valid": true }))
        }

        async fn trace_correlation(
            &self,
            tenant_id: &str,
            correlation_id: &str,
        ) -> Result<Value, String> {
            Ok(json!({ "tenantId": tenant_id, "correlationId": correlation_id, "events": [] }))
        }

        async fn record_protocol_event(
            &self,
            tenant_id: &str,
            event: &A2aTaskEvent,
            _detail: Option<&Value>,
        ) -> Result<String, String> {
            self.events
                .lock()
                .await
                .push((tenant_id.to_owned(), event.clone()));
            Ok("rcpt-test-1".to_owned())
        }

        async fn open_oversight_interrupt(
            &self,
            tenant_id: &str,
            event: &A2aTaskEvent,
            _reason: &str,
        ) -> Result<String, String> {
            let id = format!("int-{}", event.task_id);
            self.interrupts
                .lock()
                .await
                .push((tenant_id.to_owned(), id.clone()));
            Ok(id)
        }
    }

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
        assert_eq!(card.skills.len(), 3);
        assert_eq!(card.supported_interfaces.len(), 2);
    }

    #[tokio::test]
    async fn jsonrpc_executes_skill_routes_oversight_and_isolates_tenants() {
        let bridge = Arc::new(FakeBridge::default());
        let registry = TenantA2aRegistry::new(bridge.clone());
        let tenant_a = registry.routers_for("tenant-a").await.unwrap();
        let tenant_b = registry.routers_for("tenant-b").await.unwrap();

        let rpc_body = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "SendMessage",
            "params": {
                "message": {
                    "messageId": "m1",
                    "contextId": "corr-a2a-1",
                    "role": "ROLE_USER",
                    "parts": [{
                        "data": {
                            "skill": "submit_evidence_event",
                            "requiresReview": true,
                            "reason": "high-value action"
                        }
                    }]
                }
            }
        });
        let resp = tenant_a
            .jsonrpc
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/")
                    .header("content-type", "application/json")
                    .header(a2a::SVC_PARAM_VERSION, a2a::VERSION)
                    .body(Body::from(rpc_body.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(resp.into_body(), 64 * 1024)
            .await
            .unwrap();
        let out: Value = serde_json::from_slice(&bytes).unwrap();
        assert!(out.get("error").is_none(), "unexpected rpc error: {out}");
        let task_id = out["result"]["task"]["id"].as_str().unwrap().to_owned();
        assert_eq!(
            out["result"]["task"]["status"]["state"],
            "TASK_STATE_INPUT_REQUIRED"
        );
        assert_eq!(bridge.interrupts.lock().await.len(), 1);
        assert_eq!(bridge.interrupts.lock().await[0].0, "tenant-a");

        // Cross-tenant isolation: tenant-b MUST NOT see tenant-a's task.
        let get_resp = tenant_b
            .rest
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri(format!("/tasks/{task_id}"))
                    .header(a2a::SVC_PARAM_VERSION, a2a::VERSION)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(get_resp.status(), StatusCode::NOT_FOUND);
    }
}
