//! Feature-gated A2A v1 HTTP handlers bridging `nexus-a2a` into the Evidence Plane.
//!
//! Every request is authenticated through `session_auth` + `policy::guard` and
//! dispatched to the caller tenant's isolated [`nexus_a2a::TenantA2aRegistry`]
//! entry (`TenantTaskStore` + `NexusA2aExecutor`). Any REST path whose explicit
//! `{tenant}` prefix disagrees with `AuthContext.tenant_id` is rejected with
//! HTTP `403 tenant_mismatch`.

use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use async_trait::async_trait;
use axum::body::Body;
use axum::extract::{Extension, State};
use axum::http::{Request, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use nexus_a2a::{A2aTaskEvent, EvidenceBridge, TenantA2aRegistry};
use nexus_acp::receipt::{verify_receipt_strict, ReceiptKind, SignedReceipt};
use serde_json::{json, Value};
use tower::ServiceExt;

use crate::authn::context::AuthContext;
use crate::evidence::{
    sqlite_store::evidence_store_path, EvidenceStore, IndexedProtocolEvent, OversightItem,
    OversightState, SqliteEvidenceStore, DEFAULT_INTERRUPT_TTL_SECS,
};
use crate::routes::evidence::{open_tenant_evidence, seal_kind};
use crate::state::AppState;

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

/// Gateway implementation of [`nexus_a2a::EvidenceBridge`].
pub struct GatewayEvidenceBridge {
    state: AppState,
}

impl GatewayEvidenceBridge {
    /// Builds a bridge bound to `state`.
    #[must_use]
    pub fn new(state: AppState) -> Self {
        Self { state }
    }
}

#[async_trait]
impl EvidenceBridge for GatewayEvidenceBridge {
    async fn verify_receipt(
        &self,
        _tenant_id: &str,
        receipt_json: &Value,
    ) -> Result<Value, String> {
        let signed: SignedReceipt = serde_json::from_value(receipt_json.clone())
            .map_err(|err| format!("malformed SignedReceipt: {err}"))?;
        match verify_receipt_strict(&signed, None) {
            Ok(()) => Ok(json!({
                "valid": true,
                "kid": signed.kid,
                "payloadSha256": signed.payload_sha256,
            })),
            Err(err) => Ok(json!({
                "valid": false,
                "error": err.to_string(),
                "kid": signed.kid,
                "payloadSha256": signed.payload_sha256,
            })),
        }
    }

    async fn trace_correlation(
        &self,
        tenant_id: &str,
        correlation_id: &str,
    ) -> Result<Value, String> {
        let (_scope, store) = open_tenant_evidence(tenant_id)
            .map_err(|_| "evidence store unavailable for tenant".to_owned())?;
        let events = store
            .query_by_correlation(correlation_id)
            .map_err(|err| err.to_string())?;
        Ok(json!({
            "correlationId": correlation_id,
            "events": events,
        }))
    }

    async fn record_protocol_event(
        &self,
        tenant_id: &str,
        event: &A2aTaskEvent,
        detail: Option<&Value>,
    ) -> Result<String, String> {
        let (scope, store) = open_tenant_evidence(tenant_id)
            .map_err(|_| "evidence store unavailable for tenant".to_owned())?;
        let now = unix_now();
        let payload = json!({
            "protocol": "a2a",
            "eventType": event.event_type,
            "taskId": event.task_id,
            "correlationId": event.correlation_id,
            "state": event.state,
            "isTerminal": event.is_terminal,
            "requiresHumanOversight": event.requires_human_oversight,
            "detail": detail,
            "occurredAtUnix": now,
        });
        let sealed = seal_kind(&self.state, &scope, ReceiptKind::ProtocolEvent, &payload)
            .map_err(|_| "failed to seal A2A protocol event".to_owned())?;
        let receipt_id = sealed
            .get("receiptId")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let seq = sealed.get("seq").and_then(Value::as_u64).unwrap_or(0);
        let outcome = if event.state == "failed" || event.state == "rejected" {
            "error"
        } else {
            "ok"
        };
        let _ = store.index_protocol_event(&IndexedProtocolEvent {
            receipt_id: receipt_id.clone(),
            system_id: "a2a-gateway".to_owned(),
            system_version: env!("CARGO_PKG_VERSION").to_owned(),
            correlation_id: event.correlation_id.clone(),
            trace_id: None,
            parent_event_id: None,
            protocol: "a2a".to_owned(),
            event_type: event.event_type.clone(),
            outcome: outcome.to_owned(),
            seq,
            occurred_at_unix: now,
        });
        Ok(receipt_id)
    }

    async fn open_oversight_interrupt(
        &self,
        tenant_id: &str,
        event: &A2aTaskEvent,
        reason: &str,
    ) -> Result<String, String> {
        let state_dir = nexus_acp::hub::try_default_state_dir().map_err(|e| e.to_string())?;
        let scope = crate::tenant_scope::TenantScope::for_tenant(&state_dir, tenant_id)
            .map_err(|e| e.to_string())?;
        let store = SqliteEvidenceStore::open(evidence_store_path(scope.directory()))
            .map_err(|e| e.to_string())?;
        let now = unix_now();
        let interrupt_id = format!("a2a-{}", event.task_id);
        let item = OversightItem {
            interrupt_id: interrupt_id.clone(),
            thread_id: event.correlation_id.clone(),
            system_id: "a2a-gateway".to_owned(),
            correlation_id: event.correlation_id.clone(),
            trigger_receipt_id: None,
            requires_dual_control: false,
            state: OversightState::Pending,
            tool_kind: "a2a_task".to_owned(),
            target_rel: format!("a2a/tasks/{}", event.task_id),
            params_hash_hex: "00".repeat(32),
            dissent: None,
            policy_verdict: "ask".to_owned(),
            rule_id: "A2A.input_required".to_owned(),
            agent_rationale: Some(reason.to_owned()),
            reviewer_note: None,
            first_reviewer: None,
            second_reviewer: None,
            decision_kind: None,
            justification: None,
            expires_at_unix: now + DEFAULT_INTERRUPT_TTL_SECS,
            created_at_unix: now,
            decided_at_unix: None,
            receipt_id: None,
        };
        store
            .enqueue_oversight(&item)
            .map_err(|err| err.to_string())?;
        Ok(interrupt_id)
    }
}

/// Checks whether a stripped A2A REST path begins with a tenant prefix that
/// disagrees with `auth_tenant`. Standard root paths (`/tasks`, `/message:send`,
/// `/message/send`, `/message:stream`, `/message/stream`, `/extendedAgentCard`,
/// `/agent-card`) are tenant-neutral and always allowed.
pub fn validate_rest_tenant_prefix(rest_path: &str, auth_tenant: &str) -> Result<(), &'static str> {
    let trimmed = rest_path.trim_start_matches('/');
    let Some(first) = trimmed.split('/').next().filter(|s| !s.is_empty()) else {
        return Ok(());
    };
    const STANDARD_ROOTS: &[&str] = &[
        "tasks",
        "message:send",
        "message",
        "message:stream",
        "extendedAgentCard",
        "agent-card",
    ];
    if STANDARD_ROOTS.contains(&first) || first == auth_tenant {
        return Ok(());
    }
    Err("path tenant does not match authenticated session tenant")
}

/// Builds a shared [`TenantA2aRegistry`] backed by `state`.
#[must_use]
pub fn registry_for(state: AppState) -> Arc<TenantA2aRegistry> {
    Arc::new(TenantA2aRegistry::new(Arc::new(
        GatewayEvidenceBridge::new(state),
    )))
}

/// `POST /a2a/jsonrpc` — dispatches to the caller tenant's isolated JSON-RPC router.
pub async fn jsonrpc_handler(
    State(registry): State<Arc<TenantA2aRegistry>>,
    Extension(ctx): Extension<AuthContext>,
    mut req: Request<Body>,
) -> Response {
    let routers = match registry.routers_for(&ctx.tenant_id).await {
        Ok(r) => r,
        Err(err) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": "invalid_tenant", "detail": err })),
            )
                .into_response()
        }
    };
    *req.uri_mut() = "/".parse().expect("root uri");
    routers
        .jsonrpc
        .oneshot(req)
        .await
        .map(IntoResponse::into_response)
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

/// `ANY /a2a/rest/{*path}` — verifies path-prefix tenant match and dispatches
/// to the caller tenant's isolated REST router.
pub async fn rest_handler(
    State(registry): State<Arc<TenantA2aRegistry>>,
    Extension(ctx): Extension<AuthContext>,
    mut req: Request<Body>,
) -> Response {
    let full = req.uri().path();
    let stripped = full.strip_prefix("/a2a/rest").unwrap_or(full);
    if let Err(reason) = validate_rest_tenant_prefix(stripped, &ctx.tenant_id) {
        return (
            StatusCode::FORBIDDEN,
            Json(json!({ "error": "tenant_mismatch", "detail": reason })),
        )
            .into_response();
    }
    let target = match req.uri().query() {
        Some(q) => format!("{stripped}?{q}"),
        None => stripped.to_owned(),
    };
    let parsed_uri = match target.parse() {
        Ok(u) => u,
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": "invalid_a2a_path" })),
            )
                .into_response()
        }
    };
    *req.uri_mut() = parsed_uri;
    let routers = match registry.routers_for(&ctx.tenant_id).await {
        Ok(r) => r,
        Err(err) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": "invalid_tenant", "detail": err })),
            )
                .into_response()
        }
    };
    routers
        .rest
        .oneshot(req)
        .await
        .map(IntoResponse::into_response)
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}
