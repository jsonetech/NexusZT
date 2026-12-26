//! HTTP endpoints for the NexusZT Evidence Plane (EU AI Act Art. 6(3), 12,
//! 14, 18, Annex IV `2(f)`/`2(g)`, and correlated MCP/A2A/AG-UI stacks).
//!
//! Every mutating endpoint seals a canonical, zero-float v1.2 receipt (codes
//! `8..=13`) into the caller tenant's RFC 9162 log and mirrors queryable
//! metadata into the rebuildable per-tenant `acp-evidence.sqlite3` index.

use std::time::{SystemTime, UNIX_EPOCH};

use axum::extract::{Extension, Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use nexus_acp::hub;
use nexus_acp::receipt::{evidence_plane_default_map, ReceiptKind};
use nx_assurance::review::{
    verify_fifth_mor_criterion, EvidenceView, RecommendationView, ReviewChoice,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::authn::context::AuthContext;
use crate::evidence::{
    evaluate_within_envelope, sqlite_store::evidence_store_path, validate_decision_context,
    validate_system_record, AiSystemRecord, Art6_3Assessment, ChangeEnvelopePayload,
    ChangeEnvelopeRecord, EvidenceError, EvidenceRetentionPolicy, EvidenceStore,
    IndexedProtocolEvent, OperatorRole, OversightItem, OversightState, ProtocolEventPayload,
    RetentionClass, RiskTier, SqliteEvidenceStore, SystemFilter, TestReportPayload,
    TestReportRecord, DEFAULT_INTERRUPT_TTL_SECS, MAX_PENDING_INTERRUPTS_PER_THREAD,
};
use crate::routes::receipts::{
    append_attestation_scoped_with_double_signer, append_error_response,
};
use crate::state::AppState;
use crate::tenant_scope::TenantScope;

/// Maximum events accepted in one `/v1/evidence/events/batch` request.
pub const MAX_EVENT_BATCH_ITEMS: usize = 100;

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn err_resp(status: StatusCode, code: &str, detail: impl Into<String>) -> Response {
    (
        status,
        Json(json!({ "error": code, "detail": detail.into() })),
    )
        .into_response()
}

fn evidence_err(err: EvidenceError) -> Response {
    match err {
        EvidenceError::Invariant(detail) => {
            err_resp(StatusCode::CONFLICT, "invariant_violation", detail)
        }
        EvidenceError::NotFound(detail) => err_resp(StatusCode::NOT_FOUND, "not_found", detail),
        other => err_resp(
            StatusCode::INTERNAL_SERVER_ERROR,
            "evidence_store_error",
            other.to_string(),
        ),
    }
}

pub(crate) fn open_tenant_evidence(
    state: &AppState,
    tenant_id: &str,
) -> Result<(TenantScope, Box<dyn EvidenceStore>), Response> {
    let state_dir = hub::try_default_state_dir().map_err(|e| {
        err_resp(
            StatusCode::SERVICE_UNAVAILABLE,
            "state_dir_unavailable",
            e.to_string(),
        )
    })?;
    let scope = TenantScope::for_tenant(&state_dir, tenant_id)
        .map_err(|e| err_resp(StatusCode::BAD_REQUEST, "invalid_tenant", e.to_string()))?;
    #[cfg(feature = "postgres")]
    if let Some(pool) = &state.pg_pool {
        let store = crate::evidence::PostgresEvidenceStore::new(pool.clone(), tenant_id);
        return Ok((scope, Box::new(store)));
    }
    let _ = state;
    let store =
        SqliteEvidenceStore::open(evidence_store_path(scope.directory())).map_err(evidence_err)?;
    Ok((scope, Box::new(store)))
}

/// Opens the legacy installation-level evidence store (used by `/admin/acp/review/*` aliases).
pub(crate) fn open_legacy_evidence() -> Result<(TenantScope, SqliteEvidenceStore), EvidenceError> {
    let state_dir =
        hub::try_default_state_dir().map_err(|e| EvidenceError::Invariant(e.to_string()))?;
    let scope = TenantScope::legacy(&state_dir);
    let store = SqliteEvidenceStore::open(evidence_store_path(scope.directory()))?;
    Ok((scope, store))
}

pub(crate) fn seal_kind(
    state: &AppState,
    scope: &TenantScope,
    kind: ReceiptKind,
    payload: &Value,
) -> Result<Value, Response> {
    append_attestation_scoped_with_double_signer(
        scope,
        kind.code(),
        payload,
        None,
        None,
        state.double_signer.as_deref(),
    )
    .map_err(|e| append_error_response(e).into_response())
}

// ---------------------------------------------------------------------------
// 1. Inventory & Art. 6(3) Classification
// ---------------------------------------------------------------------------

#[derive(Debug, Default, Deserialize)]
pub struct ListSystemsQuery {
    pub risk_tier: Option<RiskTier>,
    pub role: Option<OperatorRole>,
}

/// `GET /v1/evidence/systems`
pub async fn list_systems(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthContext>,
    Query(query): Query<ListSystemsQuery>,
) -> Response {
    let (_scope, store) = match open_tenant_evidence(&state, &ctx.tenant_id) {
        Ok(pair) => pair,
        Err(resp) => return resp,
    };
    let filter = SystemFilter {
        risk_tier: query.risk_tier,
        role: query.role,
    };
    match store.list_systems(&filter) {
        Ok(systems) => (StatusCode::OK, Json(json!({ "systems": systems }))).into_response(),
        Err(e) => evidence_err(e),
    }
}

/// `POST /v1/evidence/systems`
pub async fn upsert_system(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthContext>,
    Json(mut record): Json<AiSystemRecord>,
) -> Response {
    if let Err(msg) = validate_system_record(&record) {
        return err_resp(StatusCode::BAD_REQUEST, "profiling_excludes_exemption", msg);
    }
    record.updated_at_unix = unix_now();
    if record.risk_tier == RiskTier::Prohibited {
        record.blocked_deploy = true;
    }
    let (scope, store) = match open_tenant_evidence(&state, &ctx.tenant_id) {
        Ok(pair) => pair,
        Err(resp) => return resp,
    };
    let payload = match serde_json::to_value(&record) {
        Ok(v) => v,
        Err(e) => return err_resp(StatusCode::BAD_REQUEST, "invalid_payload", e.to_string()),
    };
    let sealed = match seal_kind(&state, &scope, ReceiptKind::InventoryEntry, &payload) {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    record.receipt_id = sealed
        .get("receiptId")
        .and_then(Value::as_str)
        .map(str::to_owned);
    if let Err(e) = store.upsert_system(&record) {
        return evidence_err(e);
    }
    (
        StatusCode::OK,
        Json(json!({ "system": record, "receipt": sealed })),
    )
        .into_response()
}

/// `GET /v1/evidence/systems/{id}`
pub async fn get_system(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthContext>,
    Path(system_id): Path<String>,
) -> Response {
    let (_scope, store) = match open_tenant_evidence(&state, &ctx.tenant_id) {
        Ok(pair) => pair,
        Err(resp) => return resp,
    };
    let versions = match store.list_system_versions(&system_id) {
        Ok(v) => v,
        Err(e) => return evidence_err(e),
    };
    let Some(latest) = versions.first().cloned() else {
        return err_resp(
            StatusCode::NOT_FOUND,
            "system_not_found",
            format!("unknown system_id '{system_id}'"),
        );
    };
    (
        StatusCode::OK,
        Json(json!({ "system": latest, "versions": versions })),
    )
        .into_response()
}

/// `POST /v1/evidence/systems/{id}/assessment`
pub async fn post_assessment(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthContext>,
    Path(system_id): Path<String>,
    Json(assessment): Json<Art6_3Assessment>,
) -> Response {
    let (scope, store) = match open_tenant_evidence(&state, &ctx.tenant_id) {
        Ok(pair) => pair,
        Err(resp) => return resp,
    };
    let Some(mut record) = (match store.get_system(&system_id) {
        Ok(v) => v,
        Err(e) => return evidence_err(e),
    }) else {
        return err_resp(
            StatusCode::NOT_FOUND,
            "system_not_found",
            format!("unknown system_id '{system_id}'"),
        );
    };
    record.assessment_6_3 = Some(assessment);
    record.updated_at_unix = unix_now();
    if let Err(msg) = validate_system_record(&record) {
        return err_resp(StatusCode::BAD_REQUEST, "profiling_excludes_exemption", msg);
    }
    let payload = match serde_json::to_value(&record) {
        Ok(v) => v,
        Err(e) => return err_resp(StatusCode::BAD_REQUEST, "invalid_payload", e.to_string()),
    };
    let sealed = match seal_kind(&state, &scope, ReceiptKind::InventoryEntry, &payload) {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    record.receipt_id = sealed
        .get("receiptId")
        .and_then(Value::as_str)
        .map(str::to_owned);
    if let Err(e) = store.upsert_system(&record) {
        return evidence_err(e);
    }
    (
        StatusCode::OK,
        Json(json!({ "system": record, "receipt": sealed })),
    )
        .into_response()
}

// ---------------------------------------------------------------------------
// 2. Unified Protocol Events & Correlation Timeline (Art. 12)
// ---------------------------------------------------------------------------

fn ingest_one_event(
    state: &AppState,
    scope: &TenantScope,
    store: &dyn EvidenceStore,
    event: &ProtocolEventPayload,
) -> Result<(IndexedProtocolEvent, Value), Response> {
    if event.correlation_id.trim().is_empty() || event.system_id.trim().is_empty() {
        return Err(err_resp(
            StatusCode::BAD_REQUEST,
            "invalid_event",
            "system_id and correlation_id must be non-empty",
        ));
    }
    if let Some(dc) = &event.decision_context {
        if let Err(msg) = validate_decision_context(dc) {
            return Err(err_resp(
                StatusCode::BAD_REQUEST,
                "invalid_decision_context",
                msg,
            ));
        }
    }
    let payload = serde_json::to_value(event)
        .map_err(|e| err_resp(StatusCode::BAD_REQUEST, "invalid_payload", e.to_string()))?;
    let sealed = seal_kind(state, scope, ReceiptKind::ProtocolEvent, &payload)?;
    let receipt_id = sealed
        .get("receiptId")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let seq = sealed.get("leafIndex").and_then(Value::as_u64).unwrap_or(0);
    let indexed = IndexedProtocolEvent {
        receipt_id,
        system_id: event.system_id.clone(),
        system_version: event.system_version.clone(),
        correlation_id: event.correlation_id.clone(),
        trace_id: event.trace_id.clone(),
        parent_event_id: event.parent_event_id.clone(),
        protocol: event.protocol.as_str().to_owned(),
        event_type: event.event_type.clone(),
        outcome: event.outcome.as_str().to_owned(),
        seq,
        occurred_at_unix: event.occurred_at_unix,
    };
    store.index_protocol_event(&indexed).map_err(evidence_err)?;
    Ok((indexed, sealed))
}

/// `POST /v1/evidence/events`
pub async fn post_event(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthContext>,
    Json(event): Json<ProtocolEventPayload>,
) -> Response {
    tracing::Span::current().record("tenant_id", tracing::field::display(&ctx.tenant_id));
    let (scope, store) = match open_tenant_evidence(&state, &ctx.tenant_id) {
        Ok(pair) => pair,
        Err(resp) => return resp,
    };
    match ingest_one_event(&state, &scope, store.as_ref(), &event) {
        Ok((indexed, receipt)) => {
            tracing::Span::current()
                .record("receipt_id", tracing::field::display(&indexed.receipt_id));
            (
                StatusCode::OK,
                Json(json!({ "event": indexed, "receipt": receipt })),
            )
                .into_response()
        }
        Err(resp) => resp,
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BatchEventsRequest {
    pub events: Vec<ProtocolEventPayload>,
}

/// `POST /v1/evidence/events/batch`
pub async fn post_events_batch(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthContext>,
    Json(req): Json<BatchEventsRequest>,
) -> Response {
    if req.events.is_empty() {
        return err_resp(
            StatusCode::BAD_REQUEST,
            "empty_batch",
            "events must not be empty",
        );
    }
    if req.events.len() > MAX_EVENT_BATCH_ITEMS {
        return err_resp(
            StatusCode::PAYLOAD_TOO_LARGE,
            "batch_too_large",
            format!("at most {MAX_EVENT_BATCH_ITEMS} events per batch"),
        );
    }
    let (scope, store) = match open_tenant_evidence(&state, &ctx.tenant_id) {
        Ok(pair) => pair,
        Err(resp) => return resp,
    };
    let mut results = Vec::with_capacity(req.events.len());
    let mut ok = 0usize;
    let mut failed = 0usize;
    for (idx, event) in req.events.iter().enumerate() {
        match ingest_one_event(&state, &scope, store.as_ref(), event) {
            Ok((indexed, receipt)) => {
                ok += 1;
                results.push(
                    json!({ "index": idx, "status": "ok", "event": indexed, "receipt": receipt }),
                );
            }
            Err(_) => {
                failed += 1;
                results.push(json!({ "index": idx, "status": "error" }));
            }
        }
    }
    (
        StatusCode::OK,
        Json(json!({ "ok": ok, "failed": failed, "results": results })),
    )
        .into_response()
}

/// `GET /v1/evidence/correlations/{correlation_id}`
pub async fn get_correlation(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthContext>,
    Path(correlation_id): Path<String>,
) -> Response {
    let (_scope, store) = match open_tenant_evidence(&state, &ctx.tenant_id) {
        Ok(pair) => pair,
        Err(resp) => return resp,
    };
    let events = match store.query_by_correlation(&correlation_id) {
        Ok(v) => v,
        Err(e) => return evidence_err(e),
    };
    let all_oversight = store.list_oversight(None, unix_now()).unwrap_or_default();
    let oversight: Vec<_> = all_oversight
        .into_iter()
        .filter(|i| i.correlation_id == correlation_id)
        .collect();
    (
        StatusCode::OK,
        Json(json!({
            "correlationId": correlation_id,
            "events": events,
            "oversight": oversight,
        })),
    )
        .into_response()
}

// ---------------------------------------------------------------------------
// 3. Art. 14 Human Oversight & AG-UI Interrupt / Resume
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CreateInterruptRequest {
    pub interrupt_id: String,
    pub thread_id: String,
    pub system_id: String,
    pub correlation_id: String,
    #[serde(default)]
    pub trigger_receipt_id: Option<String>,
    pub tool_kind: String,
    pub target_rel: String,
    pub params_hash_hex: String,
    #[serde(default)]
    pub dissent: Option<String>,
    pub policy_verdict: String,
    pub rule_id: String,
    #[serde(default)]
    pub agent_rationale: Option<String>,
    #[serde(default)]
    pub expires_at_unix: Option<u64>,
}

/// Structurally omits recommendation fields prior to reviewer acknowledgement.
fn public_evidence_view(item: &OversightItem) -> Value {
    json!({
        "interruptId": item.interrupt_id,
        "threadId": item.thread_id,
        "systemId": item.system_id,
        "correlationId": item.correlation_id,
        "triggerReceiptId": item.trigger_receipt_id,
        "requiresDualControl": item.requires_dual_control,
        "state": item.state,
        "toolKind": item.tool_kind,
        "targetRel": item.target_rel,
        "paramsHashHex": item.params_hash_hex,
        "dissent": item.dissent,
        "expiresAtUnix": item.expires_at_unix,
        "createdAtUnix": item.created_at_unix,
        "firstReviewer": item.first_reviewer,
        "secondReviewer": item.second_reviewer,
        "receiptId": item.receipt_id,
    })
}

/// `POST /v1/evidence/oversight/interrupts`
pub async fn create_interrupt(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthContext>,
    Json(req): Json<CreateInterruptRequest>,
) -> Response {
    let (_scope, store) = match open_tenant_evidence(&state, &ctx.tenant_id) {
        Ok(pair) => pair,
        Err(resp) => return resp,
    };
    let now = unix_now();
    let open = match store.count_open_oversight_in_thread(&req.thread_id) {
        Ok(c) => c,
        Err(e) => return evidence_err(e),
    };
    if open >= MAX_PENDING_INTERRUPTS_PER_THREAD {
        return err_resp(
            StatusCode::TOO_MANY_REQUESTS,
            "thread_interrupt_limit",
            format!(
                "thread '{}' already has {MAX_PENDING_INTERRUPTS_PER_THREAD} open interrupts",
                req.thread_id
            ),
        );
    }
    let requires_dual_control = store
        .get_system(&req.system_id)
        .ok()
        .flatten()
        .and_then(|s| s.assessment_6_3)
        .and_then(|a| a.annex_iii_point)
        .is_some_and(|p| p.trim() == "1(a)");
    let item = OversightItem {
        interrupt_id: req.interrupt_id,
        thread_id: req.thread_id,
        system_id: req.system_id,
        correlation_id: req.correlation_id,
        trigger_receipt_id: req.trigger_receipt_id,
        requires_dual_control,
        state: OversightState::Pending,
        tool_kind: req.tool_kind,
        target_rel: req.target_rel,
        params_hash_hex: req.params_hash_hex,
        dissent: req.dissent,
        policy_verdict: req.policy_verdict,
        rule_id: req.rule_id,
        agent_rationale: req.agent_rationale,
        reviewer_note: None,
        first_reviewer: None,
        second_reviewer: None,
        decision_kind: None,
        justification: None,
        expires_at_unix: req
            .expires_at_unix
            .unwrap_or(now + DEFAULT_INTERRUPT_TTL_SECS),
        created_at_unix: now,
        decided_at_unix: None,
        receipt_id: None,
    };
    if let Err(e) = store.enqueue_oversight(&item) {
        return evidence_err(e);
    }
    (
        StatusCode::CREATED,
        Json(json!({ "item": public_evidence_view(&item) })),
    )
        .into_response()
}

/// `GET /v1/evidence/oversight/queue`
pub async fn list_oversight_queue(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthContext>,
) -> Response {
    let (_scope, store) = match open_tenant_evidence(&state, &ctx.tenant_id) {
        Ok(pair) => pair,
        Err(resp) => return resp,
    };
    match store.list_oversight(Some(OversightState::Pending), unix_now()) {
        Ok(items) => {
            let views: Vec<Value> = items.iter().map(public_evidence_view).collect();
            (
                StatusCode::OK,
                Json(json!({ "items": views, "antiAnchoring": true })),
            )
                .into_response()
        }
        Err(e) => evidence_err(e),
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OversightAckRequest {
    pub reviewer_note: String,
}

/// `POST /v1/evidence/oversight/{id}/ack`
pub async fn ack_oversight(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthContext>,
    Path(id): Path<String>,
    Json(req): Json<OversightAckRequest>,
) -> Response {
    let (_scope, store) = match open_tenant_evidence(&state, &ctx.tenant_id) {
        Ok(pair) => pair,
        Err(resp) => return resp,
    };
    let Some(mut item) = (match store.get_oversight(&id) {
        Ok(v) => v,
        Err(e) => return evidence_err(e),
    }) else {
        return err_resp(
            StatusCode::NOT_FOUND,
            "interrupt_not_found",
            format!("unknown interrupt '{id}'"),
        );
    };
    let now = unix_now();
    if item.expires_at_unix <= now {
        item.state = OversightState::Expired;
        let _ = store.update_oversight(&item);
        return err_resp(
            StatusCode::CONFLICT,
            "interrupt_expired",
            "interrupt has expired and can only be cancelled",
        );
    }
    let ev = EvidenceView {
        tool_kind: item.tool_kind.clone(),
        target_rel: item.target_rel.clone(),
        params_hash: [0u8; 32],
        dissent: item.dissent.clone(),
    };
    let rec = RecommendationView {
        policy_verdict: item.policy_verdict.clone(),
        rule_id: item.rule_id.clone(),
        agent_rationale: item.agent_rationale.clone(),
    };
    let (_witness, revealed) = match ev.acknowledge(&req.reviewer_note, rec) {
        Ok(pair) => pair,
        Err(msg) => return err_resp(StatusCode::BAD_REQUEST, "reviewer_note_required", msg),
    };
    item.state = OversightState::Acknowledged;
    item.reviewer_note = Some(req.reviewer_note.trim().to_owned());
    if let Err(e) = store.update_oversight(&item) {
        return evidence_err(e);
    }
    (
        StatusCode::OK,
        Json(json!({
            "acknowledged": true,
            "id": item.interrupt_id,
            "policyVerdict": revealed.policy_verdict,
            "ruleId": revealed.rule_id,
            "agentRationale": revealed.agent_rationale,
        })),
    )
        .into_response()
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OversightDecideRequest {
    pub choice: ReviewChoice,
    #[serde(default)]
    pub cancel_expired: bool,
}

fn choice_meta(choice: &ReviewChoice) -> (&'static str, Option<&str>, bool) {
    match choice {
        ReviewChoice::Approve { reason } => ("approve", reason.as_deref(), true),
        ReviewChoice::Edit { feedback } => ("edit", Some(feedback.as_str()), false),
        ReviewChoice::Reject { reason } => ("reject", Some(reason.as_str()), false),
        ReviewChoice::Escalate { reason, .. } => ("escalate", Some(reason.as_str()), false),
    }
}

/// `POST /v1/evidence/oversight/{id}/decide`
pub async fn decide_oversight(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthContext>,
    Path(id): Path<String>,
    Json(req): Json<OversightDecideRequest>,
) -> Response {
    let (scope, store) = match open_tenant_evidence(&state, &ctx.tenant_id) {
        Ok(pair) => pair,
        Err(resp) => return resp,
    };
    let Some(mut item) = (match store.get_oversight(&id) {
        Ok(v) => v,
        Err(e) => return evidence_err(e),
    }) else {
        return err_resp(
            StatusCode::NOT_FOUND,
            "interrupt_not_found",
            format!("unknown interrupt '{id}'"),
        );
    };
    let now = unix_now();
    if item.expires_at_unix <= now || item.state == OversightState::Expired {
        if !req.cancel_expired {
            item.state = OversightState::Expired;
            let _ = store.update_oversight(&item);
            return err_resp(
                StatusCode::CONFLICT,
                "interrupt_expired",
                "expired interrupts cannot be resolved; pass cancelExpired=true to cancel",
            );
        }
        item.state = OversightState::Cancelled;
        item.decision_kind = Some("cancelled_expired".to_owned());
        item.decided_at_unix = Some(now);
        let payload = json!({
            "interruptId": item.interrupt_id,
            "systemId": item.system_id,
            "correlationId": item.correlation_id,
            "reviewer": ctx.user_id,
            "outcome": "cancelled_expired",
            "decidedAtUnix": now,
        });
        let sealed = match seal_kind(&state, &scope, ReceiptKind::HumanOversight, &payload) {
            Ok(v) => v,
            Err(resp) => return resp,
        };
        item.receipt_id = sealed
            .get("receiptId")
            .and_then(Value::as_str)
            .map(str::to_owned);
        if let Err(e) = store.update_oversight(&item) {
            return evidence_err(e);
        }
        return (
            StatusCode::OK,
            Json(json!({ "item": public_evidence_view(&item), "receipt": sealed })),
        )
            .into_response();
    }

    if item.state != OversightState::Acknowledged {
        return err_resp(
            StatusCode::CONFLICT,
            "ack_required",
            "anti-anchoring policy requires acknowledging EvidenceView before deciding",
        );
    }
    let (decision_kind, justification, allowed) = choice_meta(&req.choice);
    let justification_trimmed = justification.map(str::trim).filter(|s| !s.is_empty());
    if !allowed && justification_trimmed.is_none() {
        return err_resp(
            StatusCode::BAD_REQUEST,
            "justification_required",
            "Art. 14(4)(d) requires a non-empty justification to reject, edit, or escalate",
        );
    }

    let mor_honored = verify_fifth_mor_criterion(&req.choice, allowed);
    if item.requires_dual_control {
        if item.first_reviewer.is_none() {
            item.first_reviewer = Some(ctx.user_id.clone());
            item.decision_kind = Some(decision_kind.to_owned());
            item.justification = justification_trimmed.map(str::to_owned);
            if let Err(e) = store.update_oversight(&item) {
                return evidence_err(e);
            }
            return (
                StatusCode::ACCEPTED,
                Json(json!({
                    "id": item.interrupt_id,
                    "awaitingSecondReviewer": true,
                    "firstReviewer": item.first_reviewer,
                    "morHonored": mor_honored,
                })),
            )
                .into_response();
        }
        if item.first_reviewer.as_deref() == Some(&ctx.user_id) {
            return err_resp(
                StatusCode::CONFLICT,
                "dual_control_same_reviewer",
                "Art. 14(5) requires two distinct reviewers for Annex III 1(a) decisions",
            );
        }
        item.second_reviewer = Some(ctx.user_id.clone());
    } else {
        item.first_reviewer = Some(ctx.user_id.clone());
    }

    item.state = OversightState::Resolved;
    item.decision_kind = Some(decision_kind.to_owned());
    item.justification = justification_trimmed.map(str::to_owned);
    item.decided_at_unix = Some(now);

    let payload = json!({
        "interruptId": item.interrupt_id,
        "threadId": item.thread_id,
        "systemId": item.system_id,
        "correlationId": item.correlation_id,
        "decisionKind": decision_kind,
        "justification": item.justification,
        "reviewerNote": item.reviewer_note,
        "firstReviewer": item.first_reviewer,
        "secondReviewer": item.second_reviewer,
        "morHonored": mor_honored,
        "decidedAtUnix": now,
    });
    let sealed = match seal_kind(&state, &scope, ReceiptKind::HumanOversight, &payload) {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    item.receipt_id = sealed
        .get("receiptId")
        .and_then(Value::as_str)
        .map(str::to_owned);
    if let Err(e) = store.update_oversight(&item) {
        return evidence_err(e);
    }
    (
        StatusCode::OK,
        Json(json!({
            "id": item.interrupt_id,
            "recorded": true,
            "morHonored": mor_honored,
            "item": public_evidence_view(&item),
            "receipt": sealed,
        })),
    )
        .into_response()
}

/// `POST /v1/evidence/oversight/resume/{thread_id}` — returns AG-UI full
/// resume array only when every interrupt in `thread_id` is terminal.
pub async fn resume_thread(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthContext>,
    Path(thread_id): Path<String>,
) -> Response {
    let (_scope, store) = match open_tenant_evidence(&state, &ctx.tenant_id) {
        Ok(pair) => pair,
        Err(resp) => return resp,
    };
    let items = match store.list_oversight_by_thread(&thread_id, unix_now()) {
        Ok(v) => v,
        Err(e) => return evidence_err(e),
    };
    if items.is_empty() {
        return err_resp(
            StatusCode::NOT_FOUND,
            "thread_not_found",
            format!("no interrupts for thread '{thread_id}'"),
        );
    }
    let open: Vec<&str> = items
        .iter()
        .filter(|i| {
            matches!(
                i.state,
                OversightState::Pending | OversightState::Acknowledged
            )
        })
        .map(|i| i.interrupt_id.as_str())
        .collect();
    if !open.is_empty() {
        return (
            StatusCode::CONFLICT,
            Json(json!({
                "error": "incomplete_resume",
                "detail": "AG-UI resume requires every open interrupt to be resolved or cancelled",
                "pendingInterruptIds": open,
            })),
        )
            .into_response();
    }
    let resume: Vec<Value> = items
        .iter()
        .map(|i| {
            let status = if i.state == OversightState::Resolved {
                "resolved"
            } else {
                "cancelled"
            };
            json!({
                "interruptId": i.interrupt_id,
                "status": status,
                "payload": {
                    "decisionKind": i.decision_kind,
                    "justification": i.justification,
                    "receiptId": i.receipt_id,
                }
            })
        })
        .collect();
    (
        StatusCode::OK,
        Json(json!({ "threadId": thread_id, "resume": resume })),
    )
        .into_response()
}

// ---------------------------------------------------------------------------
// 4. Annex IV 2(f) Change Envelopes & 2(g) Test Reports
// ---------------------------------------------------------------------------

#[derive(Debug, Default, Deserialize)]
pub struct SystemIdQuery {
    pub system_id: Option<String>,
}

/// `POST /v1/evidence/changes`
pub async fn post_change_envelope(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthContext>,
    Json(payload): Json<ChangeEnvelopePayload>,
) -> Response {
    let (scope, store) = match open_tenant_evidence(&state, &ctx.tenant_id) {
        Ok(pair) => pair,
        Err(resp) => return resp,
    };
    let val = match serde_json::to_value(&payload) {
        Ok(v) => v,
        Err(e) => return err_resp(StatusCode::BAD_REQUEST, "invalid_payload", e.to_string()),
    };
    let sealed = match seal_kind(&state, &scope, ReceiptKind::ChangeEnvelope, &val) {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    let receipt_id = sealed
        .get("receiptId")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let rec = ChangeEnvelopeRecord {
        receipt_id,
        payload,
        created_at_unix: unix_now(),
    };
    if let Err(e) = store.record_change_envelope(&rec) {
        return evidence_err(e);
    }
    (
        StatusCode::OK,
        Json(json!({ "envelope": rec, "receipt": sealed })),
    )
        .into_response()
}

/// `GET /v1/evidence/changes`
pub async fn list_change_envelopes(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthContext>,
    Query(query): Query<SystemIdQuery>,
) -> Response {
    let (_scope, store) = match open_tenant_evidence(&state, &ctx.tenant_id) {
        Ok(pair) => pair,
        Err(resp) => return resp,
    };
    match store.list_change_envelopes(query.system_id.as_deref()) {
        Ok(envelopes) => (StatusCode::OK, Json(json!({ "envelopes": envelopes }))).into_response(),
        Err(e) => evidence_err(e),
    }
}

/// `POST /v1/evidence/tests`
pub async fn post_test_report(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthContext>,
    Json(mut payload): Json<TestReportPayload>,
) -> Response {
    let (scope, store) = match open_tenant_evidence(&state, &ctx.tenant_id) {
        Ok(pair) => pair,
        Err(resp) => return resp,
    };
    let mut alert: Option<&'static str> = None;
    if let Some(env_id) = &payload.envelope_id {
        if let Ok(Some(env)) = store.get_change_envelope(env_id) {
            let within = evaluate_within_envelope(&env.payload, &payload.metrics_bps);
            payload.within_envelope = Some(within);
            if !within {
                alert = Some("Substantial modification review required (Art. 3(23) / Art. 43(4))");
                tracing::warn!(
                    tenant_id = %ctx.tenant_id,
                    system_id = %payload.system_id,
                    envelope_id = %env_id,
                    "test report breached Annex IV 2(f) change envelope"
                );
            }
        }
    }
    let val = match serde_json::to_value(&payload) {
        Ok(v) => v,
        Err(e) => return err_resp(StatusCode::BAD_REQUEST, "invalid_payload", e.to_string()),
    };
    let sealed = match seal_kind(&state, &scope, ReceiptKind::TestReport, &val) {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    let receipt_id = sealed
        .get("receiptId")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let rec = TestReportRecord {
        receipt_id,
        payload,
    };
    if let Err(e) = store.record_test_report(&rec) {
        return evidence_err(e);
    }
    (
        StatusCode::OK,
        Json(json!({ "report": rec, "alert": alert, "receipt": sealed })),
    )
        .into_response()
}

/// `GET /v1/evidence/tests`
pub async fn list_test_reports(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthContext>,
    Query(query): Query<SystemIdQuery>,
) -> Response {
    let (_scope, store) = match open_tenant_evidence(&state, &ctx.tenant_id) {
        Ok(pair) => pair,
        Err(resp) => return resp,
    };
    match store.list_test_reports(query.system_id.as_deref()) {
        Ok(reports) => (StatusCode::OK, Json(json!({ "reports": reports }))).into_response(),
        Err(e) => evidence_err(e),
    }
}

// ---------------------------------------------------------------------------
// 5. Art. 18 Retention Policy, Evidence Pack Export & Metrics
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PutRetentionRequest {
    pub system_id: String,
    pub retention_class: RetentionClass,
    #[serde(default)]
    pub min_retain_until_unix: Option<u64>,
    #[serde(default)]
    pub worm_bucket_uri: Option<String>,
}

/// `PUT /v1/evidence/retention`
pub async fn put_retention(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthContext>,
    Json(req): Json<PutRetentionRequest>,
) -> Response {
    let (_scope, store) = match open_tenant_evidence(&state, &ctx.tenant_id) {
        Ok(pair) => pair,
        Err(resp) => return resp,
    };
    let now = unix_now();
    let floor = now + req.retention_class.duration_secs();
    let policy = EvidenceRetentionPolicy {
        system_id: req.system_id,
        retention_class: req.retention_class,
        min_retain_until_unix: req.min_retain_until_unix.unwrap_or(floor).max(floor),
        worm_bucket_uri: req.worm_bucket_uri,
        updated_at_unix: now,
    };
    if let Err(e) = store.record_retention_policy(&policy) {
        return evidence_err(e);
    }
    (StatusCode::OK, Json(json!({ "policy": policy }))).into_response()
}

/// `GET /v1/evidence/retention`
pub async fn get_retention(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthContext>,
) -> Response {
    let (_scope, store) = match open_tenant_evidence(&state, &ctx.tenant_id) {
        Ok(pair) => pair,
        Err(resp) => return resp,
    };
    match store.list_retention_policies() {
        Ok(policies) => (StatusCode::OK, Json(json!({ "policies": policies }))).into_response(),
        Err(e) => evidence_err(e),
    }
}

/// `POST /v1/evidence/export/{system_id}` — seals a `RetentionSeal` (`13`)
/// and returns a portable Auditor Evidence Pack manifest referencing the
/// system's inventory, `2(f)`/`2(g)` records, retention lock, and EU AI Act
/// compliance map.
pub async fn export_evidence_pack(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthContext>,
    Path(system_id): Path<String>,
) -> Response {
    let (scope, store) = match open_tenant_evidence(&state, &ctx.tenant_id) {
        Ok(pair) => pair,
        Err(resp) => return resp,
    };
    let Some(system) = (match store.get_system(&system_id) {
        Ok(v) => v,
        Err(e) => return evidence_err(e),
    }) else {
        return err_resp(
            StatusCode::NOT_FOUND,
            "system_not_found",
            format!("unknown system_id '{system_id}'"),
        );
    };
    let now = unix_now();
    let retention = store
        .get_retention_policy(&system_id)
        .ok()
        .flatten()
        .unwrap_or_else(|| EvidenceRetentionPolicy {
            system_id: system_id.clone(),
            retention_class: system.retention_class,
            min_retain_until_unix: now + system.retention_class.duration_secs(),
            worm_bucket_uri: None,
            updated_at_unix: now,
        });
    let envelopes = store
        .list_change_envelopes(Some(&system_id))
        .unwrap_or_default();
    let reports = store
        .list_test_reports(Some(&system_id))
        .unwrap_or_default();
    let receipts = crate::bundle::read_receipts(scope.log_path()).unwrap_or_default();
    let seal_payload = json!({
        "systemId": system_id,
        "retentionClass": retention.retention_class.as_str(),
        "mode": "COMPLIANCE",
        "retainUntilUnix": retention.min_retain_until_unix,
        "treeSize": receipts.len() as u64,
        "envelopeCount": envelopes.len() as u64,
        "testReportCount": reports.len() as u64,
        "exportedAtUnix": now,
    });
    let sealed = match seal_kind(&state, &scope, ReceiptKind::RetentionSeal, &seal_payload) {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    let worm_bucket_uri = retention.worm_bucket_uri.clone();
    let retain_until_unix = retention.min_retain_until_unix;
    let compliance_map = evidence_plane_default_map();
    let retention_seal_receipt_id = sealed
        .get("receiptId")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let manifest: EvidencePackManifest = EvidencePackManifest {
        schema_version: "1.0".to_owned(),
        system,
        retention,
        envelopes,
        test_reports: reports,
        compliance_articles: compliance_map
            .into_iter()
            .map(|m| m.regulation_id)
            .collect(),
        retention_seal_receipt_id: retention_seal_receipt_id.clone(),
        exported_at_unix: now,
    };

    let mut body = json!({ "manifest": manifest, "retentionSeal": sealed });
    if let Some(uri) = worm_bucket_uri
        .as_deref()
        .map(str::trim)
        .filter(|u| !u.is_empty())
    {
        let (bucket, prefix) = match crate::anchor::worm::parse_s3_uri(uri) {
            Ok(pair) => pair,
            Err(detail) => {
                return err_resp(StatusCode::BAD_REQUEST, "invalid_worm_bucket_uri", detail);
            }
        };
        let cfg = match crate::anchor::worm::S3UploadConfig::from_env() {
            Ok(Some(cfg)) => cfg,
            Ok(None) => {
                return (
                    StatusCode::BAD_GATEWAY,
                    Json(json!({
                        "error": "worm_credentials_missing",
                        "detail": "worm_bucket_uri is set but NEXUS_S3_* / AWS_* credentials are not configured",
                        "retentionSealReceiptId": retention_seal_receipt_id,
                    })),
                )
                    .into_response();
            }
            Err(detail) => {
                return (
                    StatusCode::BAD_GATEWAY,
                    Json(json!({
                        "error": "worm_credentials_missing",
                        "detail": detail,
                        "retentionSealReceiptId": retention_seal_receipt_id,
                    })),
                )
                    .into_response();
            }
        };
        let pack_bytes = match serde_json::to_vec(&body) {
            Ok(bytes) => bytes,
            Err(err) => {
                return err_resp(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "export_serialize_failed",
                    err.to_string(),
                );
            }
        };
        let file_name = format!("{now}-{retention_seal_receipt_id}.json");
        let key = if prefix.is_empty() {
            format!("{}/{system_id}/{file_name}", ctx.tenant_id)
        } else {
            format!("{prefix}/{}/{system_id}/{file_name}", ctx.tenant_id)
        };
        let upload = tokio::task::spawn_blocking(move || {
            let transport =
                crate::anchor::worm::ReqwestS3Transport::new(std::time::Duration::from_secs(30))?;
            crate::anchor::worm::put_worm_object(
                &transport,
                &cfg,
                &bucket,
                &key,
                "application/json",
                &pack_bytes,
                Some(retain_until_unix),
            )
        })
        .await;
        match upload {
            Ok(Ok(receipt)) => {
                body["wormUpload"] = json!(receipt);
            }
            Ok(Err(err)) => {
                return (
                    StatusCode::BAD_GATEWAY,
                    Json(json!({
                        "error": "worm_upload_failed",
                        "detail": err.to_string(),
                        "retentionSealReceiptId": retention_seal_receipt_id,
                    })),
                )
                    .into_response();
            }
            Err(err) => {
                return (
                    StatusCode::BAD_GATEWAY,
                    Json(json!({
                        "error": "worm_upload_failed",
                        "detail": err.to_string(),
                        "retentionSealReceiptId": retention_seal_receipt_id,
                    })),
                )
                    .into_response();
            }
        }
    }
    (StatusCode::OK, Json(body)).into_response()
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct EvidencePackManifest {
    schema_version: String,
    system: AiSystemRecord,
    retention: EvidenceRetentionPolicy,
    envelopes: Vec<ChangeEnvelopeRecord>,
    test_reports: Vec<TestReportRecord>,
    compliance_articles: Vec<String>,
    retention_seal_receipt_id: String,
    exported_at_unix: u64,
}

/// `GET /v1/evidence/metrics`
pub async fn get_evidence_metrics(
    State(state): State<AppState>,
    Extension(ctx): Extension<AuthContext>,
) -> Response {
    let (_scope, store) = match open_tenant_evidence(&state, &ctx.tenant_id) {
        Ok(pair) => pair,
        Err(resp) => return resp,
    };
    match store.metrics_snapshot(unix_now()) {
        Ok(metrics) => (StatusCode::OK, Json(json!(metrics))).into_response(),
        Err(e) => evidence_err(e),
    }
}
