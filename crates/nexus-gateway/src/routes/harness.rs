// SPDX-License-Identifier: Apache-2.0
//! HTTP & SSE endpoints backed by the pure-Rust `nexus-harness-core` engine:
//! - `GET  /api/harness/manifest`        — ordered plugin tree & authorized slots
//! - `GET  /api/harness/layout`          — tenant-scoped `DockEngine` layout snapshot
//! - `POST /api/harness/layout/op`       — apply invertible `LayoutOp` / undo / redo
//! - `GET  /api/harness/sessions`        — active harness session IDs
//! - `GET  /api/harness/sessions/{id}/conversation` — Chat & Trajectory projection
//! - `GET  /api/harness/events`          — SSE delta stream

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use axum::extract::{Extension, Path};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use nexus_harness_core::{
    ConversationAssembler, DockState, LayoutOp, PluginId, PluginManifest, PluginRegistry,
    Sequencer, SessionEventKind, SessionLog, SlotCore, SlotKind, SlotSpec, TabId,
    plan_open_content, EffectScope,
};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::authn::context::AuthContext;

fn default_manifest() -> serde_json::Value {
    let mut plugins = PluginRegistry::new();
    let core_specs = [
        ("core.kernel", 0, vec!["slots", "dock", "events"], vec!["root", "ops.dock", "ops.widgets"], vec![]),
        ("core.conversation", 10, vec!["chat", "trajectory"], vec!["conversation.view"], vec!["ops.widgets"]),
        ("sec.ai-guard", 20, vec!["fingerprints", "vulns"], vec![], vec!["ops.widgets"]),
        ("sec.scope-scan", 20, vec!["scope", "adapters"], vec![], vec!["ops.widgets"]),
        ("sec.artex", 20, vec!["tasks", "goals", "findings", "traffic", "assets", "capabilities", "intercept", "lessons"], vec![], vec!["ops.widgets"]),
        ("sys.terminal", 30, vec!["conpty", "exec"], vec![], vec!["ops.widgets"]),
    ];
    let mut slots = SlotCore::with_root();
    let _ = slots.declare(SlotSpec {
        key: "ops.dock".into(),
        kind: SlotKind::Single,
        owner: "core.kernel".into(),
    });
    let _ = slots.declare(SlotSpec {
        key: "ops.widgets".into(),
        kind: SlotKind::List,
        owner: "core.kernel".into(),
    });
    let _ = slots.declare(SlotSpec {
        key: "conversation.view".into(),
        kind: SlotKind::Keyed,
        owner: "core.conversation".into(),
    });
    for (id, layer, caps, decls, claims) in core_specs {
        if let Ok(pid) = PluginId::new(id) {
            let _ = plugins.register(
                PluginManifest {
                    id: pid,
                    layer,
                    capabilities: caps.into_iter().map(str::to_owned).collect(),
                    slots_declared: decls.into_iter().map(str::to_owned).collect(),
                    slots_claimed: claims.into_iter().map(str::to_owned).collect(),
                },
                EffectScope::new(),
            );
        }
    }
    json!({
        "engine": "nexus-harness-core",
        "plugins": plugins.ordered_manifests(),
        "slots": slots.specs(),
    })
}

fn default_sequencer() -> Sequencer {
    let mut seq = Sequencer::new(DockState::single_pane("main"));
    let initial_tabs = [
        ("t-chat", "widget", "agent.chat", "Agent Chat"),
        ("t-term", "widget", "system.terminal", "Terminal"),
        ("t-guard", "widget", "aiguard.scan", "AI-Infra-Guard"),
        ("t-scope", "widget", "scope.scans", "ScopeSentry"),
        ("t-artex-tasks", "widget", "artex.tasks", "ARTEX Tasks"),
    ];
    for (tid, kind, cid, title) in initial_tabs {
        let op = plan_open_content(seq.state(), TabId(tid.into()), kind, cid, title);
        let _ = seq.commit(op);
    }
    seq
}

fn layout_store() -> &'static Mutex<HashMap<String, Sequencer>> {
    static STORE: OnceLock<Mutex<HashMap<String, Sequencer>>> = OnceLock::new();
    STORE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn sample_session_log(session_id: Uuid) -> SessionLog {
    let mut log = SessionLog::new(session_id);
    log.append(0, 0, "t0", SessionEventKind::TurnStart, 1, json!({}));
    log.append(
        0,
        0,
        "sys0",
        SessionEventKind::SystemMessage,
        2,
        json!({"text": "NexusZT Harness Core ready (model-visible == logged)."}),
    );
    log.append(
        0,
        0,
        "t0",
        SessionEventKind::TurnEnd,
        3,
        json!({"status": "ok"}),
    );
    log
}

#[derive(Debug, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum LayoutAction {
    Apply { op: LayoutOp },
    Undo,
    Redo,
}

/// `GET /api/harness/manifest`: ordered plugin tree and declared slots.
pub async fn manifest(Extension(_ctx): Extension<AuthContext>) -> Response {
    Json(default_manifest()).into_response()
}

/// `GET /api/harness/layout`: tenant-scoped `DockEngine` layout snapshot.
pub async fn get_layout(Extension(ctx): Extension<AuthContext>) -> Response {
    let mut store = layout_store().lock().unwrap_or_else(|e| e.into_inner());
    let seq = store
        .entry(ctx.tenant_id)
        .or_insert_with(default_sequencer);
    Json(json!({
        "state": seq.state(),
        "undoDepth": seq.undo_depth(),
        "redoDepth": seq.redo_depth(),
    }))
    .into_response()
}

/// `POST /api/harness/layout/op`: apply an invertible `LayoutOp`, undo, or redo.
pub async fn apply_layout_op(
    Extension(ctx): Extension<AuthContext>,
    Json(req): Json<LayoutAction>,
) -> Response {
    let mut store = layout_store().lock().unwrap_or_else(|e| e.into_inner());
    let seq = store
        .entry(ctx.tenant_id)
        .or_insert_with(default_sequencer);
    let res = match req {
        LayoutAction::Apply { op } => seq.commit(op),
        LayoutAction::Undo => seq.undo(),
        LayoutAction::Redo => seq.redo(),
    };
    match res {
        Ok(state) => Json(json!({
            "state": state,
            "undoDepth": seq.undo_depth(),
            "redoDepth": seq.redo_depth(),
        }))
        .into_response(),
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "layout_op_failed", "detail": err.to_string() })),
        )
            .into_response(),
    }
}

/// `GET /api/harness/sessions`: list available harness sessions.
pub async fn list_sessions(Extension(_ctx): Extension<AuthContext>) -> Response {
    let sid = Uuid::nil();
    Json(json!({
        "sessions": [
            { "id": sid, "title": "Default Control Session", "turns": 1 }
        ]
    }))
    .into_response()
}

/// `GET /api/harness/sessions/{session_id}/conversation`: assembled Chat & Trajectory snapshot.
pub async fn get_conversation(
    Extension(_ctx): Extension<AuthContext>,
    Path(session_id): Path<String>,
) -> Response {
    let Ok(sid) = Uuid::parse_str(&session_id) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "invalid_session_id", "detail": "session_id must be a UUID" })),
        )
            .into_response();
    };
    let log = sample_session_log(sid);
    let snapshot = ConversationAssembler::assemble(log.events());
    Json(json!({
        "sessionId": sid,
        "snapshot": snapshot,
    }))
    .into_response()
}

/// `GET /api/harness/events`: lightweight SSE heartbeat frame.
pub async fn events(Extension(ctx): Extension<AuthContext>) -> Response {
    let body = format!(
        "event: connected\ndata: {}\n\n",
        json!({ "engine": "nexus-harness-core", "tenant": ctx.tenant_id })
    );
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, "text/event-stream; charset=utf-8"),
            (header::CACHE_CONTROL, "no-cache"),
        ],
        body,
    )
        .into_response()
}
