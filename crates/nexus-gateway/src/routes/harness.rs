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

use axum::extract::{Extension, Path, Query};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use nexus_harness_core::{
    AnonymousUserId, ApprovalOutcome, ApprovalPolicy, ApprovalRequest, ApprovalService,
    AttachmentPolicy, AttachmentRegistry, AuthSelector, AuthSource, AuthSourceKind,
    BlockAssembler, ClientIsolation, ClientResourceRegistry, ConversationAssembler, DockState,
    DomainKvStore, DynamicPluginRegistry, ExecHostInfo, ExecHostRegistry, FeedbackLedger,
    FsEditRequest, GoalCommand,
    HarnessSqliteStore, IdentityContext, InteractionQueue, JobError, JobRegistry, JobState,
    LayoutOp, McpServerManager, McpTransport, PermissionPresetService, PersonaSpec, PluginId,
    PluginManifest, PluginRegistry, PresetRegistry, PromptContext, PromptSection,
    RepeatToolConfig, SandboxExecutionPolicy, SandboxMode, ScheduleRegistry, ScheduleRule,
    ScheduleState, ScheduleTarget, SearchQuery, Sequencer, SessionEventKind,
    SessionEventResultFilter, SessionLog, SessionProjectionRegistry, SessionSummaryInput,
    SessionTelemetrySharingStatus, SettingDescriptor, SettingFieldType, SettingsRegistry,
    ShellExecRequest, ShellResolverConfig, SidebarTabRegistry, SidebarTabTypeDef, SlotCore,
    SlotKind, SlotSpec, StreamChunk, SubagentMode, SubagentRegistry, SubprocessPolicy,
    SystemPromptRegistry, TabId, TabPriorityBand, TimeoutPolicy, TodoItem, ToolDefinition,
    ToolHostMode, ToolRegistry, VerifiedWebhookDelivery, WebhookSessionRequest, WebBootEntry,
    WebBootRelease, WorkingDirectoryHost, DEFAULT_SESSION_LOG_MAX_BYTES, DEFAULT_TITLE_MAX_BYTES,
    EXEC_HOST_PROTOCOL_MAJOR, EXEC_HOST_PROTOCOL_MINOR, MAX_API_RESPONSE_BYTES,
    MAX_MARKET_QUERY_LIMIT, MAX_MOD_STORE_BYTES, MAX_SSH_REQUEST_TIMEOUT_MS,
    READ_ONLY_FORK_CEILING, RESERVED_BINDING_GLOBALS, RESERVED_ERROR_MEMBERS,
    SUPPORTED_MOD_EVENTS, WRITE_EXTRA_TOOLS, CUA_ACTIVE_WINDOW_MS,
    BrowserUseRegistry, ComputerUseRegistry, ForgeRegistry, LspRegistry, ModRegistry,
    PtcRunRequest, SharedTextureClaimManager, SshConfig, TerminalRegistry, TranslationProvider,
    TranslationRequest, TypertRegistry,
    apply_goal_command, apply_literal_edit, capture_ledger_record,
    compose_boot_graph, filter_events, fold_session_title, fold_session_worktree, fold_todos,
    fold_user_questions, fold_working_directory, is_loopback_host, is_wildcard_host,
    list_reference_candidates, measure_tokens, paginate_events, plan_open_content,
    plan_reading_segments, project_approval_state, project_context_pressure, project_deliverables,
    project_goal, project_plan, read_event_window, resolve_ptc_spec, resolve_shell_spec,
    resolve_translation, search_events, search_within_session, set_approval_policy, set_user_title,
    set_working_directory, todo_reminder_snapshot, validate_bind_host, validate_ssh_config,
    write_todos, EffectScope,
};
use serde::Deserialize;
use serde_json::{json, Value};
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

fn job_registry() -> &'static Mutex<JobRegistry> {
    static JOBS: OnceLock<Mutex<JobRegistry>> = OnceLock::new();
    JOBS.get_or_init(|| Mutex::new(JobRegistry::default()))
}

fn unix_now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn layout_store() -> &'static Mutex<HashMap<String, Sequencer>> {
    static STORE: OnceLock<Mutex<HashMap<String, Sequencer>>> = OnceLock::new();
    STORE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn harness_sqlite_store() -> &'static Mutex<HarnessSqliteStore> {
    static DB: OnceLock<Mutex<HarnessSqliteStore>> = OnceLock::new();
    DB.get_or_init(|| {
        let mut store = match std::env::var("NEXUS_ZT_HARNESS_DB") {
            Ok(path) if !path.trim().is_empty() => HarnessSqliteStore::open(
                std::path::Path::new(path.trim()),
            )
            .unwrap_or_else(|_| HarnessSqliteStore::open_in_memory().expect("in-memory sqlite")),
            _ => HarnessSqliteStore::open_in_memory().expect("in-memory sqlite"),
        };
        if store.load_session(Uuid::nil()).ok().flatten().is_none() {
            let log = sample_session_log(Uuid::nil());
            let _ = store.save_session(&log);
        }
        if store.list_schedules().map(|s| s.is_empty()).unwrap_or(true) {
            let mut reg = ScheduleRegistry::new();
            if let Ok(rec) = reg.create(
                "receipt-health",
                "Receipt Chain Audit",
                "Verify Merkle receipt chain integrity",
                ScheduleTarget::ExistingSession {
                    session_id: Uuid::nil(),
                },
                ScheduleRule::EveryMs {
                    interval_ms: 3_600_000,
                },
                0,
            ) {
                let _ = store.save_schedule(rec);
            }
        }
        Mutex::new(store)
    })
}

fn load_or_seed_session(session_id: Uuid) -> SessionLog {
    let store = harness_sqlite_store().lock().unwrap_or_else(|e| e.into_inner());
    match store.load_session(session_id) {
        Ok(Some(log)) => log,
        _ => sample_session_log(session_id),
    }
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

/// `GET /api/harness/sessions`: list available harness sessions from SQLite.
pub async fn list_sessions(Extension(_ctx): Extension<AuthContext>) -> Response {
    let store = harness_sqlite_store().lock().unwrap_or_else(|e| e.into_inner());
    let ids = store.list_sessions().unwrap_or_else(|_| vec![Uuid::nil()]);
    let sessions: Vec<_> = ids
        .into_iter()
        .map(|id| {
            let turns = store
                .load_session(id)
                .ok()
                .flatten()
                .map(|l| l.events().len())
                .unwrap_or(0);
            json!({ "id": id, "title": if id == Uuid::nil() { "Default Control Session" } else { "Harness Session" }, "events": turns })
        })
        .collect();
    Json(json!({ "sessions": sessions })).into_response()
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
    let log = load_or_seed_session(sid);
    let snapshot = ConversationAssembler::assemble(log.events());
    Json(json!({
        "sessionId": sid,
        "snapshot": snapshot,
    }))
    .into_response()
}

#[derive(Debug, Default, Deserialize)]
pub struct SessionSearchParams {
    pub q: Option<String>,
    pub limit: Option<usize>,
}

#[derive(Debug, Default, Deserialize)]
pub struct SessionEventsParams {
    pub cursor: Option<u64>,
    pub limit: Option<usize>,
}

/// `GET /api/harness/sessions/{session_id}/search`: full-text ranked event search.
pub async fn search_session(
    Extension(_ctx): Extension<AuthContext>,
    Path(session_id): Path<String>,
    Query(params): Query<SessionSearchParams>,
) -> Response {
    let Ok(sid) = Uuid::parse_str(&session_id) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "invalid_session_id", "detail": "session_id must be a UUID" })),
        )
            .into_response();
    };
    let log = load_or_seed_session(sid);
    let hits = search_events(
        &log,
        &SearchQuery {
            text: params.q.unwrap_or_default(),
            kind: None,
            turn: None,
            limit: params.limit.unwrap_or(50),
        },
    );
    Json(json!({ "sessionId": sid, "hits": hits })).into_response()
}

/// `GET /api/harness/sessions/{session_id}/plan`: deterministic plan/todo snapshot.
pub async fn get_plan(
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
    let log = load_or_seed_session(sid);
    let plan = project_plan(&log);
    Json(json!({ "sessionId": sid, "plan": plan })).into_response()
}

/// `GET /api/harness/sessions/{session_id}/events`: cursor-paginated session event stream.
pub async fn list_events(
    Extension(_ctx): Extension<AuthContext>,
    Path(session_id): Path<String>,
    Query(params): Query<SessionEventsParams>,
) -> Response {
    let Ok(sid) = Uuid::parse_str(&session_id) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "invalid_session_id", "detail": "session_id must be a UUID" })),
        )
            .into_response();
    };
    let log = load_or_seed_session(sid);
    let page = paginate_events(&log, params.cursor, params.limit.unwrap_or(50));
    Json(json!({ "sessionId": sid, "page": page })).into_response()
}

/// `GET /api/harness/sessions/{session_id}/goal`: durable session goal from SQLite (or log projection).
pub async fn get_goal(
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
    let stored = {
        let store = harness_sqlite_store().lock().unwrap_or_else(|e| e.into_inner());
        store.load_goal(sid).ok().flatten()
    };
    let goal = match stored {
        Some(g) => Some(g),
        None => {
            let log = load_or_seed_session(sid);
            project_goal(&log)
        }
    };
    Json(json!({ "sessionId": sid, "goal": goal })).into_response()
}

#[derive(Debug, Deserialize)]
pub struct AppendEventRequest {
    pub turn: u64,
    #[serde(default)]
    pub step: u64,
    pub correlation_id: String,
    pub kind: SessionEventKind,
    #[serde(default)]
    pub payload: Value,
    pub timestamp_ms: Option<u64>,
}

/// `POST /api/harness/sessions/{session_id}/events`: append a hash-chained event and persist to SQLite.
pub async fn append_event(
    Extension(_ctx): Extension<AuthContext>,
    Path(session_id): Path<String>,
    Json(req): Json<AppendEventRequest>,
) -> Response {
    let Ok(sid) = Uuid::parse_str(&session_id) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "invalid_session_id", "detail": "session_id must be a UUID" })),
        )
            .into_response();
    };
    let mut store = harness_sqlite_store().lock().unwrap_or_else(|e| e.into_inner());
    let mut log = store
        .load_session(sid)
        .ok()
        .flatten()
        .unwrap_or_else(|| sample_session_log(sid));
    let ev = log
        .append(
            req.turn,
            req.step,
            req.correlation_id,
            req.kind,
            req.timestamp_ms.unwrap_or_else(unix_now_ms),
            req.payload,
        )
        .clone();
    if let Err(err) = store.save_session(&log) {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": "persist_failed", "detail": err.to_string() })),
        )
            .into_response();
    }
    Json(json!({
        "sessionId": sid,
        "event": ev,
        "eventCount": log.events().len(),
    }))
    .into_response()
}

/// `POST /api/harness/sessions/{session_id}/goal`: apply a validated `GoalCommand` and persist to SQLite.
pub async fn mutate_goal(
    Extension(_ctx): Extension<AuthContext>,
    Path(session_id): Path<String>,
    Json(cmd): Json<GoalCommand>,
) -> Response {
    let Ok(sid) = Uuid::parse_str(&session_id) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "invalid_session_id", "detail": "session_id must be a UUID" })),
        )
            .into_response();
    };
    let mut store = harness_sqlite_store().lock().unwrap_or_else(|e| e.into_inner());
    let mut log = store
        .load_session(sid)
        .ok()
        .flatten()
        .unwrap_or_else(|| sample_session_log(sid));
    let current = store.load_goal(sid).ok().flatten();
    let seq = log.events().len() as u64;
    let updated = match apply_goal_command(current.as_ref(), cmd.clone(), seq) {
        Ok(Some(g)) => g,
        Ok(None) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": "goal_update_empty" })),
            )
                .into_response();
        }
        Err(err) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": "invalid_goal_command", "detail": err.to_string() })),
            )
                .into_response();
        }
    };
    log.append(
        0,
        seq,
        format!("goal-{}", updated.revision),
        SessionEventKind::SystemMessage,
        unix_now_ms(),
        json!({ "goal_change": cmd }),
    );
    if let Err(err) = store.save_session(&log) {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": "persist_failed", "detail": err.to_string() })),
        )
            .into_response();
    }
    if let Err(err) = store.save_goal(sid, &updated) {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": "persist_goal_failed", "detail": err.to_string() })),
        )
            .into_response();
    }
    Json(json!({ "sessionId": sid, "goal": updated })).into_response()
}

#[derive(Debug, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum ApprovalAction {
    SetPolicy {
        policy: ApprovalPolicy,
        source: Option<String>,
    },
    Request {
        turn: u64,
        #[serde(default)]
        step: u64,
        request: ApprovalRequest,
        /// Optional explicit operator decision (`allowed-once`, `rejected`, `cancelled`).
        /// Omitted defaults to fail-closed `unavailable` (never auto-allows).
        decision: Option<ApprovalOutcome>,
    },
}

/// `POST /api/harness/sessions/{session_id}/approval`: set policy or record an audited approval decision in SQLite.
pub async fn mutate_approval(
    Extension(_ctx): Extension<AuthContext>,
    Path(session_id): Path<String>,
    Json(action): Json<ApprovalAction>,
) -> Response {
    let Ok(sid) = Uuid::parse_str(&session_id) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "invalid_session_id", "detail": "session_id must be a UUID" })),
        )
            .into_response();
    };
    let mut store = harness_sqlite_store().lock().unwrap_or_else(|e| e.into_inner());
    let mut log = store
        .load_session(sid)
        .ok()
        .flatten()
        .unwrap_or_else(|| sample_session_log(sid));
    let svc = ApprovalService::default();

    match action {
        ApprovalAction::SetPolicy { policy, source } => {
            let step = log.events().len() as u64;
            set_approval_policy(
                &mut log,
                0,
                step,
                policy,
                source.as_deref(),
                unix_now_ms(),
            );
            if let Err(err) = store.save_session(&log) {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "error": "persist_failed", "detail": err.to_string() })),
                )
                    .into_response();
            }
            Json(json!({
                "sessionId": sid,
                "effectivePolicy": svc.effective_policy(&log),
            }))
            .into_response()
        }
        ApprovalAction::Request {
            turn,
            step,
            request,
            decision,
        } => {
            let answerer = move |_r: &ApprovalRequest| decision;
            let answerers = [answerer];
            match svc.request(&mut log, turn, step, &request, unix_now_ms(), &answerers) {
                Ok(result) => {
                    if let Err(err) = store.save_session(&log) {
                        return (
                            StatusCode::INTERNAL_SERVER_ERROR,
                            Json(json!({ "error": "persist_failed", "detail": err.to_string() })),
                        )
                            .into_response();
                    }
                    Json(json!({ "sessionId": sid, "decision": result })).into_response()
                }
                Err(err) => (
                    StatusCode::BAD_REQUEST,
                    Json(json!({ "error": "approval_rejected", "detail": err.to_string() })),
                )
                    .into_response(),
            }
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum ScheduleAction {
    Create {
        id: String,
        label: String,
        prompt: String,
        target: ScheduleTarget,
        rule: ScheduleRule,
    },
    Pause { id: String },
    Resume { id: String },
    Delete { id: String },
}

/// `POST /api/harness/schedules`: create, pause, resume, or delete schedules in SQLite.
pub async fn mutate_schedule(
    Extension(_ctx): Extension<AuthContext>,
    Json(action): Json<ScheduleAction>,
) -> Response {
    let store = harness_sqlite_store().lock().unwrap_or_else(|e| e.into_inner());
    match action {
        ScheduleAction::Create {
            id,
            label,
            prompt,
            target,
            rule,
        } => {
            if store.load_schedule(&id).ok().flatten().is_some() {
                return (
                    StatusCode::CONFLICT,
                    Json(json!({ "error": "duplicate_schedule_id", "id": id })),
                )
                    .into_response();
            }
            let mut reg = ScheduleRegistry::new();
            match reg.create(id, label, prompt, target, rule, unix_now_ms()) {
                Ok(rec) => {
                    if let Err(err) = store.save_schedule(rec) {
                        return (
                            StatusCode::INTERNAL_SERVER_ERROR,
                            Json(json!({ "error": "persist_schedule_failed", "detail": err.to_string() })),
                        )
                            .into_response();
                    }
                    (StatusCode::CREATED, Json(json!({ "schedule": rec }))).into_response()
                }
                Err(err) => (
                    StatusCode::BAD_REQUEST,
                    Json(json!({ "error": "invalid_schedule", "detail": err.to_string() })),
                )
                    .into_response(),
            }
        }
        ScheduleAction::Pause { id } => {
            let Some(mut rec) = store.load_schedule(&id).ok().flatten() else {
                return (
                    StatusCode::NOT_FOUND,
                    Json(json!({ "error": "schedule_not_found", "id": id })),
                )
                    .into_response();
            };
            if rec.state == ScheduleState::Active {
                rec.state = ScheduleState::Paused;
            }
            if let Err(err) = store.save_schedule(&rec) {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "error": "persist_schedule_failed", "detail": err.to_string() })),
                )
                    .into_response();
            }
            Json(json!({ "schedule": rec })).into_response()
        }
        ScheduleAction::Resume { id } => {
            let Some(mut rec) = store.load_schedule(&id).ok().flatten() else {
                return (
                    StatusCode::NOT_FOUND,
                    Json(json!({ "error": "schedule_not_found", "id": id })),
                )
                    .into_response();
            };
            if rec.state == ScheduleState::Paused {
                rec.state = ScheduleState::Active;
            }
            if let Err(err) = store.save_schedule(&rec) {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "error": "persist_schedule_failed", "detail": err.to_string() })),
                )
                    .into_response();
            }
            Json(json!({ "schedule": rec })).into_response()
        }
        ScheduleAction::Delete { id } => match store.delete_schedule(&id) {
            Ok(true) => Json(json!({ "deleted": true, "id": id })).into_response(),
            Ok(false) => (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "schedule_not_found", "id": id })),
            )
                .into_response(),
            Err(err) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": "delete_schedule_failed", "detail": err.to_string() })),
            )
                .into_response(),
        },
    }
}

#[derive(Debug, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum JobAction {
    Start {
        id: Option<Uuid>,
        label: String,
    },
    Append {
        id: Uuid,
        chunk: String,
    },
    Finish {
        id: Uuid,
        state: JobState,
        exit_code: Option<i32>,
    },
    Cancel {
        id: Uuid,
    },
}

/// `POST /api/harness/sessions/{session_id}/jobs`: start, append, finish, or cancel owner-fenced jobs.
pub async fn mutate_job(
    Extension(_ctx): Extension<AuthContext>,
    Path(session_id): Path<String>,
    Json(action): Json<JobAction>,
) -> Response {
    let Ok(sid) = Uuid::parse_str(&session_id) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "invalid_session_id", "detail": "session_id must be a UUID" })),
        )
            .into_response();
    };
    let mut reg = job_registry().lock().unwrap_or_else(|e| e.into_inner());
    let map_err = |err: JobError| {
        let code = match err {
            JobError::AccessDenied { .. } => StatusCode::FORBIDDEN,
            JobError::NotFound(_) => StatusCode::NOT_FOUND,
            _ => StatusCode::BAD_REQUEST,
        };
        (code, Json(json!({ "error": "job_error", "detail": err.to_string() }))).into_response()
    };

    match action {
        JobAction::Start { id, label } => {
            let job_id = id.unwrap_or_else(Uuid::new_v4);
            match reg.start(job_id, sid, label, unix_now_ms()) {
                Ok(rec) => (StatusCode::CREATED, Json(json!({ "job": rec }))).into_response(),
                Err(err) => map_err(err),
            }
        }
        JobAction::Append { id, chunk } => match reg.append_output(id, sid, &chunk) {
            Ok(()) => Json(json!({ "ok": true, "id": id })).into_response(),
            Err(err) => map_err(err),
        },
        JobAction::Finish {
            id,
            state,
            exit_code,
        } => match reg.finish(id, sid, state, exit_code, unix_now_ms()) {
            Ok(notice) => Json(json!({ "notice": notice })).into_response(),
            Err(err) => map_err(err),
        },
        JobAction::Cancel { id } => match reg.cancel(id, sid, unix_now_ms()) {
            Ok(notice) => Json(json!({ "notice": notice })).into_response(),
            Err(err) => map_err(err),
        },
    }
}

/// `GET /api/harness/presets`: registered agent presets and retained revisions.
pub async fn list_presets(Extension(_ctx): Extension<AuthContext>) -> Response {
    let mut reg = PresetRegistry::new();
    let _ = reg.publish(
        "nexus-operator",
        "Default verified control-center operator",
        PersonaSpec {
            name: "Nexus Operator".into(),
            system_prompt: "Operate NexusZT with evidence-first verification.".into(),
        },
        vec!["ai_guard_scan".into(), "scope_prepare".into(), "artex_tasks".into()],
        vec!["skill-card-generator".into(), "d2-c2sp-verify".into()],
    );
    let _ = reg.publish(
        "sec-auditor",
        "Read-only cryptographic receipt and compliance auditor",
        PersonaSpec {
            name: "Security Auditor".into(),
            system_prompt: "Verify proofs, receipts, and policy bindings only.".into(),
        },
        vec!["receipt_verify".into(), "evidence_export".into()],
        vec!["d2-c2sp-verify".into(), "nvat-corim-attestation".into()],
    );
    Json(json!({
        "selected": reg.selected().map(|p| p.id.as_str()),
        "presets": reg.list(),
    }))
    .into_response()
}

/// `GET /api/harness/guards`: active loop-hygiene guard policies.
pub async fn get_guards(Extension(_ctx): Extension<AuthContext>) -> Response {
    Json(json!({
        "repeatToolReminder": RepeatToolConfig::default(),
        "timeoutPolicy": TimeoutPolicy::default(),
    }))
    .into_response()
}

/// `GET /api/harness/schedules`: host-owned scheduled tasks loaded from SQLite.
pub async fn list_schedules(Extension(_ctx): Extension<AuthContext>) -> Response {
    let store = harness_sqlite_store().lock().unwrap_or_else(|e| e.into_inner());
    let schedules = store.list_schedules().unwrap_or_default();
    Json(json!({ "schedules": schedules })).into_response()
}

/// `GET /api/harness/subagents`: active and completed delegated subagents.
pub async fn list_subagents(Extension(_ctx): Extension<AuthContext>) -> Response {
    let mut reg = SubagentRegistry::new();
    let _ = reg.spawn(
        Uuid::from_u128(1),
        Uuid::nil(),
        "Receipt Verifier",
        "nexus-acp",
        SubagentMode::AcpExternal,
    );
    Json(json!({ "subagents": reg.list_all() })).into_response()
}

/// `GET /api/harness/sessions/{session_id}/deliverables`: presented files and turn changes.
pub async fn get_deliverables(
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
    let log = load_or_seed_session(sid);
    let deliverables = project_deliverables(&log);
    Json(json!({ "sessionId": sid, "deliverables": deliverables })).into_response()
}

/// `GET /api/harness/interactions`: pending blocking human-in-the-loop prompts.
pub async fn list_interactions(Extension(_ctx): Extension<AuthContext>) -> Response {
    let queue = InteractionQueue::new();
    Json(json!({ "pending": queue.pending(), "interactions": queue.list() })).into_response()
}

/// `GET /api/harness/feedback`: structured turn feedback ledger snapshot.
pub async fn list_feedback(Extension(_ctx): Extension<AuthContext>) -> Response {
    let ledger = FeedbackLedger::new();
    Json(json!({ "feedback": ledger.list() })).into_response()
}

/// `GET /api/harness/attachments`: attachment policy and registered metadata.
pub async fn list_attachments(Extension(_ctx): Extension<AuthContext>) -> Response {
    let policy = AttachmentPolicy::default();
    let reg = AttachmentRegistry::new(policy.clone());
    Json(json!({ "policy": policy, "attachments": reg.list() })).into_response()
}

/// `GET /api/harness/identity`: anonymous per-installation correlation ID.
pub async fn get_identity(Extension(ctx): Extension<AuthContext>) -> Response {
    let anon = AnonymousUserId::derive_from_seed(&ctx.tenant_id);
    let id_ctx = IdentityContext::new(anon, "nexus-zt-gateway");
    Json(json!({ "identity": id_ctx })).into_response()
}

/// `GET /api/harness/settings`: revisioned plugin settings projections (secrets redacted).
pub async fn list_settings(Extension(_ctx): Extension<AuthContext>) -> Response {
    let mut reg = SettingsRegistry::new();
    reg.register_plugin(
        "core.llm",
        vec![
            SettingDescriptor {
                key: "timeout_ms".into(),
                label: "Request timeout (ms)".into(),
                field_type: SettingFieldType::Integer {
                    min: Some(1_000),
                    max: Some(300_000),
                },
                default_value: json!(300_000),
                secret: false,
            },
            SettingDescriptor {
                key: "stream".into(),
                label: "SSE Streaming".into(),
                field_type: SettingFieldType::Boolean,
                default_value: json!(true),
                secret: false,
            },
            SettingDescriptor {
                key: "api_key".into(),
                label: "Provider API key".into(),
                field_type: SettingFieldType::String,
                default_value: json!(""),
                secret: true,
            },
        ],
    );
    Json(json!({ "settings": reg.list_projections() })).into_response()
}

/// `GET /api/harness/sessions/{session_id}/jobs`: owner-fenced background jobs for a session.
pub async fn list_jobs(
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
    let reg = job_registry().lock().unwrap_or_else(|e| e.into_inner());
    Json(json!({ "sessionId": sid, "jobs": reg.list_for_session(sid) })).into_response()
}

/// `GET /api/harness/storage/changes`: domain KV change-feed snapshot.
pub async fn list_storage_changes(Extension(_ctx): Extension<AuthContext>) -> Response {
    let store = DomainKvStore::new();
    Json(json!({ "changes": store.changes() })).into_response()
}

/// `GET /api/harness/subprocess/policy`: active scrubbed subprocess execution policy.
pub async fn get_subprocess_policy(Extension(_ctx): Extension<AuthContext>) -> Response {
    let policy = SubprocessPolicy::default();
    Json(json!({ "policy": policy })).into_response()
}

/// `GET /api/harness/auth/sources`: non-secret credential source priority metadata.
pub async fn list_auth_sources(Extension(_ctx): Extension<AuthContext>) -> Response {
    let mut sel = AuthSelector::new();
    sel.register(AuthSource {
        id: "env.nvidia".into(),
        deployment: "nvidia-nim".into(),
        kind: AuthSourceKind::ApiKey,
        priority: 10,
        enabled: true,
        credential_handle: "env.NVIDIA_API_KEY".into(),
    });
    Json(json!({ "sources": sel.list() })).into_response()
}

/// `GET /api/harness/sessions/{session_id}/approval`: projected approval policy and turn state.
pub async fn get_approval_state(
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
    let log = load_or_seed_session(sid);
    let svc = ApprovalService::default();
    let state = project_approval_state(&log);
    Json(json!({
        "sessionId": sid,
        "state": state,
        "effectivePolicy": svc.effective_policy(&log),
    }))
    .into_response()
}

/// `GET /api/harness/sessions/{session_id}/tokens`: token-meter measurement and context pressure.
pub async fn get_token_meter(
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
    let log = load_or_seed_session(sid);
    let measurement = measure_tokens(&log, "default-envelope", None);
    let pressure = project_context_pressure(&log);
    Json(json!({
        "sessionId": sid,
        "measurement": measurement,
        "pressure": pressure,
    }))
    .into_response()
}

/// `GET /api/harness/mcp/servers`: managed MCP server registry and qualified tools.
pub async fn list_mcp_servers(Extension(_ctx): Extension<AuthContext>) -> Response {
    let mut mgr = McpServerManager::new();
    let _ = mgr.register(
        "nexus-acp",
        McpTransport::StreamableHttp {
            url: "http://127.0.0.1:3002/mcp".into(),
        },
        true,
        4096,
    );
    let _ = mgr.commit_tools(
        "nexus-acp",
        vec![
            ("verify_receipt".into(), "Verify signed ACP receipt proof".into()),
            ("list_anchors".into(), "List configured trust anchors".into()),
        ],
    );
    Json(json!({ "servers": mgr.list() })).into_response()
}

/// `GET /api/harness/prompt/assembly`: deterministic system-prompt and runtime-context assembly.
pub async fn get_prompt_assembly(Extension(_ctx): Extension<AuthContext>) -> Response {
    let mut reg = SystemPromptRegistry::new();
    let _ = reg.add_section(PromptSection {
        name: "deployment:persona-prefix".into(),
        order: 100,
        text: "You are the NexusZT {{role}} operating on verified cryptographic receipts.".into(),
        interpolate: true,
        complete: false,
        replacement: None,
        retirement: None,
        scope_depth: 0,
    });
    let _ = reg.add_context(PromptContext {
        name: "approval:policy".into(),
        order: 10,
        text: "Approval prompts fail closed unless explicitly allowed-once.".into(),
        interpolate: false,
        required: true,
        scope_depth: 0,
    });
    let mut vars = HashMap::new();
    vars.insert("role".into(), "Operator".into());
    match reg.assemble(&vars) {
        Ok(assembly) => Json(json!({ "assembly": assembly })).into_response(),
        Err(err) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": "prompt_assembly_failed", "detail": err.to_string() })),
        )
            .into_response(),
    }
}

/// `GET /api/harness/tools`: strictly allowlisted model-facing tool schemas.
pub async fn list_tools(Extension(_ctx): Extension<AuthContext>) -> Response {
    let mut reg = ToolRegistry::new();
    let _ = reg.register(ToolDefinition {
        name: "verify_receipt".into(),
        description: "Verify a signed ACP receipt proof and Merkle inclusion path.".into(),
        parameters: json!({
            "type": "object",
            "properties": { "receipt_id": { "type": "string" } },
            "required": ["receipt_id"]
        }),
        timeout_ms: Some(15_000),
        host_mode: ToolHostMode::Independent,
        concurrency_safe: true,
    });
    let _ = reg.register(ToolDefinition {
        name: "ai_guard_scan".into(),
        description: "Run static AI-Infra-Guard rules against a target descriptor.".into(),
        parameters: json!({
            "type": "object",
            "properties": { "target": { "type": "string" } },
            "required": ["target"]
        }),
        timeout_ms: Some(60_000),
        host_mode: ToolHostMode::Local,
        concurrency_safe: true,
    });
    Json(json!({
        "knownNames": reg.known_names(),
        "schemas": reg.project_schemas(),
    }))
    .into_response()
}

/// `GET /api/harness/sandbox/policy`: default confined file-effect sandbox policy.
pub async fn get_sandbox_policy(Extension(_ctx): Extension<AuthContext>) -> Response {
    let policy = SandboxExecutionPolicy {
        mode: SandboxMode::WorkspaceWrite,
        workspace_root: ".".into(),
        additional_writable_roots: Vec::new(),
        session_id: None,
    };
    Json(json!({
        "confined": policy.is_confined(),
        "effectiveWritableRoots": policy.effective_writable_roots(),
        "policy": policy,
    }))
    .into_response()
}

/// `GET /api/harness/sessions/{session_id}/permissions`: effective permission preset and catalog.
pub async fn get_permission_presets(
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
    let log = load_or_seed_session(sid);
    let svc = PermissionPresetService::default();
    Json(json!({
        "sessionId": sid,
        "current": svc.current(&log),
        "catalog": svc.catalog(),
    }))
    .into_response()
}

#[derive(Debug, Deserialize)]
pub struct SetPermissionPresetRequest {
    pub preset: String,
}

/// `POST /api/harness/sessions/{session_id}/permissions`: switch permission preset and persist to SQLite.
pub async fn set_permission_preset(
    Extension(_ctx): Extension<AuthContext>,
    Path(session_id): Path<String>,
    Json(req): Json<SetPermissionPresetRequest>,
) -> Response {
    let Ok(sid) = Uuid::parse_str(&session_id) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "invalid_session_id", "detail": "session_id must be a UUID" })),
        )
            .into_response();
    };
    let mut store = harness_sqlite_store().lock().unwrap_or_else(|e| e.into_inner());
    let mut log = store
        .load_session(sid)
        .ok()
        .flatten()
        .unwrap_or_else(|| sample_session_log(sid));
    let svc = PermissionPresetService::default();
    let step = log.events().len() as u64;
    match svc.set(&mut log, 0, step, &req.preset, unix_now_ms()) {
        Ok(changed) => {
            if changed {
                if let Err(err) = store.save_session(&log) {
                    return (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(json!({ "error": "persist_failed", "detail": err.to_string() })),
                    )
                        .into_response();
                }
            }
            Json(json!({
                "sessionId": sid,
                "changed": changed,
                "current": svc.current(&log),
            }))
            .into_response()
        }
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "invalid_preset", "detail": err.to_string() })),
        )
            .into_response(),
    }
}

/// `GET /api/harness/sessions/{session_id}/title`: latest folded durable session title.
pub async fn get_session_title(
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
    let log = load_or_seed_session(sid);
    Json(json!({
        "sessionId": sid,
        "title": fold_session_title(&log),
    }))
    .into_response()
}

#[derive(Debug, Deserialize)]
pub struct SetSessionTitleRequest {
    pub title: String,
}

/// `POST /api/harness/sessions/{session_id}/title`: explicitly rename and pin session title in SQLite.
pub async fn rename_session_title(
    Extension(_ctx): Extension<AuthContext>,
    Path(session_id): Path<String>,
    Json(req): Json<SetSessionTitleRequest>,
) -> Response {
    let Ok(sid) = Uuid::parse_str(&session_id) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "invalid_session_id", "detail": "session_id must be a UUID" })),
        )
            .into_response();
    };
    let mut store = harness_sqlite_store().lock().unwrap_or_else(|e| e.into_inner());
    let mut log = store
        .load_session(sid)
        .ok()
        .flatten()
        .unwrap_or_else(|| sample_session_log(sid));
    let step = log.events().len() as u64;
    match set_user_title(
        &mut log,
        0,
        step,
        &req.title,
        DEFAULT_TITLE_MAX_BYTES,
        unix_now_ms(),
    ) {
        Ok(snapshot) => {
            if let Err(err) = store.save_session(&log) {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "error": "persist_failed", "detail": err.to_string() })),
                )
                    .into_response();
            }
            Json(json!({ "sessionId": sid, "title": snapshot })).into_response()
        }
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "invalid_title", "detail": err.to_string() })),
        )
            .into_response(),
    }
}

/// `GET /api/harness/sessions/{session_id}/worktree`: folded session worktree lifecycle state.
pub async fn get_session_worktree(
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
    let log = load_or_seed_session(sid);
    Json(json!({
        "sessionId": sid,
        "worktree": fold_session_worktree(&log),
    }))
    .into_response()
}

const DEFAULT_PROJECT_DIR: &str = "/workspace/nexus-zt";

/// `GET /api/harness/sessions/{session_id}/cwd`: folded working directory and execution host.
pub async fn get_session_cwd(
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
    let log = load_or_seed_session(sid);
    match fold_working_directory(&log, Some(DEFAULT_PROJECT_DIR), None) {
        Ok(state) => Json(json!({ "sessionId": sid, "cwd": state })).into_response(),
        Err(err) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": "cwd_unavailable", "detail": err.to_string() })),
        )
            .into_response(),
    }
}

#[derive(Debug, Deserialize)]
pub struct SetSessionCwdRequest {
    pub path: String,
    #[serde(default)]
    pub host: Option<Option<WorkingDirectoryHost>>,
}

/// `POST /api/harness/sessions/{session_id}/cwd`: move active directory and persist to SQLite.
pub async fn set_session_cwd(
    Extension(_ctx): Extension<AuthContext>,
    Path(session_id): Path<String>,
    Json(req): Json<SetSessionCwdRequest>,
) -> Response {
    let Ok(sid) = Uuid::parse_str(&session_id) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "invalid_session_id", "detail": "session_id must be a UUID" })),
        )
            .into_response();
    };
    let mut store = harness_sqlite_store().lock().unwrap_or_else(|e| e.into_inner());
    let mut log = store
        .load_session(sid)
        .ok()
        .flatten()
        .unwrap_or_else(|| sample_session_log(sid));
    match set_working_directory(
        &mut log,
        Some(DEFAULT_PROJECT_DIR),
        None,
        &req.path,
        req.host,
        unix_now_ms(),
    ) {
        Ok(update) => {
            if update.committed {
                if let Err(err) = store.save_session(&log) {
                    return (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(json!({ "error": "persist_failed", "detail": err.to_string() })),
                    )
                        .into_response();
                }
            }
            Json(json!({ "sessionId": sid, "update": update })).into_response()
        }
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "invalid_cwd", "detail": err.to_string() })),
        )
            .into_response(),
    }
}

#[derive(Debug, Deserialize)]
pub struct ReferenceQuery {
    #[serde(default)]
    pub q: String,
    #[serde(default)]
    pub limit: Option<usize>,
}

/// `GET /api/harness/sessions/{session_id}/references`: workspace-ranked cross-session candidates.
pub async fn list_session_references(
    Extension(_ctx): Extension<AuthContext>,
    Path(session_id): Path<String>,
    Query(params): Query<ReferenceQuery>,
) -> Response {
    let Ok(sid) = Uuid::parse_str(&session_id) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "invalid_session_id", "detail": "session_id must be a UUID" })),
        )
            .into_response();
    };
    let store = harness_sqlite_store().lock().unwrap_or_else(|e| e.into_inner());
    let self_cwd = store
        .load_session(sid)
        .ok()
        .flatten()
        .and_then(|l| fold_working_directory(&l, Some(DEFAULT_PROJECT_DIR), None).ok())
        .map(|s| s.current_dir);

    let mut summaries = Vec::new();
    for id in store.list_sessions().unwrap_or_default() {
        let log = store.load_session(id).ok().flatten();
        let (label, cwd, created_at) = match log {
            Some(ref l) => {
                let title = fold_session_title(l)
                    .map(|t| t.title)
                    .unwrap_or_else(|| id.to_string());
                let cwd = fold_working_directory(l, Some(DEFAULT_PROJECT_DIR), None)
                    .ok()
                    .map(|s| s.current_dir);
                let created_at = l.events().first().map(|e| e.timestamp_ms).unwrap_or(0);
                (title, cwd, created_at)
            }
            None => (id.to_string(), None, 0),
        };
        summaries.push(SessionSummaryInput {
            session_id: id,
            label,
            display_title: None,
            cwd,
            created_at,
        });
    }
    drop(store);

    let limit = params.limit.unwrap_or(20).clamp(1, 100);
    let candidates = list_reference_candidates(
        sid,
        self_cwd.as_deref(),
        &summaries,
        &params.q,
        limit,
    );
    Json(json!({
        "sessionId": sid,
        "candidates": candidates,
    }))
    .into_response()
}

#[derive(Debug, Deserialize)]
pub struct ValidateWebhookPayload {
    #[serde(default)]
    pub delivery: Option<VerifiedWebhookDelivery>,
    #[serde(default)]
    pub session_request: Option<WebhookSessionRequest>,
}

/// `POST /api/harness/webhooks/validate`: validate webhook delivery & session request invariants.
pub async fn validate_webhook(
    Extension(_ctx): Extension<AuthContext>,
    Json(req): Json<ValidateWebhookPayload>,
) -> Response {
    if req.delivery.is_none() && req.session_request.is_none() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({
                "error": "missing_payload",
                "detail": "provide delivery and/or session_request"
            })),
        )
            .into_response();
    }
    if let Some(delivery) = &req.delivery {
        if let Err(err) = delivery.validate() {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "valid": false, "error": "malformed_delivery", "detail": err.to_string() })),
            )
                .into_response();
        }
    }
    if let Some(sr) = &req.session_request {
        if let Err(err) = sr.validate() {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "valid": false, "error": "invalid_session_request", "detail": err.to_string() })),
            )
                .into_response();
        }
    }
    Json(json!({ "valid": true })).into_response()
}

/// `GET /api/harness/sessions/{session_id}/todos`: folded todo list and reminder snapshot.
pub async fn get_session_todos(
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
    let log = load_or_seed_session(sid);
    Json(json!({
        "sessionId": sid,
        "todos": fold_todos(&log),
        "reminder": todo_reminder_snapshot(&log, 4, 5),
    }))
    .into_response()
}

#[derive(Debug, Deserialize)]
pub struct WriteTodosRequest {
    pub todos: Vec<TodoItem>,
}

/// `POST /api/harness/sessions/{session_id}/todos`: wholesale replace todo list in SQLite.
pub async fn replace_session_todos(
    Extension(_ctx): Extension<AuthContext>,
    Path(session_id): Path<String>,
    Json(req): Json<WriteTodosRequest>,
) -> Response {
    let Ok(sid) = Uuid::parse_str(&session_id) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "invalid_session_id", "detail": "session_id must be a UUID" })),
        )
            .into_response();
    };
    let mut store = harness_sqlite_store().lock().unwrap_or_else(|e| e.into_inner());
    let mut log = store
        .load_session(sid)
        .ok()
        .flatten()
        .unwrap_or_else(|| sample_session_log(sid));
    match write_todos(&mut log, req.todos, unix_now_ms()) {
        Ok(()) => {
            if let Err(err) = store.save_session(&log) {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "error": "persist_failed", "detail": err.to_string() })),
                )
                    .into_response();
            }
            Json(json!({
                "sessionId": sid,
                "todos": fold_todos(&log),
                "reminder": todo_reminder_snapshot(&log, 4, 5),
            }))
            .into_response()
        }
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "invalid_todos", "detail": err.to_string() })),
        )
            .into_response(),
    }
}

/// `GET /api/harness/exec-hosts`: registered execution-host metadata snapshot.
pub async fn list_exec_hosts(Extension(_ctx): Extension<AuthContext>) -> Response {
    let mut reg = ExecHostRegistry::new();
    let _ = reg.register(ExecHostInfo {
        handle: "local".into(),
        display_name: "Local Gateway Host".into(),
    });
    Json(json!({
        "protocol": { "major": EXEC_HOST_PROTOCOL_MAJOR, "minor": EXEC_HOST_PROTOCOL_MINOR },
        "changeSeq": reg.change_seq(),
        "hosts": reg.list(),
    }))
    .into_response()
}

/// `GET /api/harness/sessions/{session_id}/questions`: folded timed userQuestions projection.
pub async fn get_session_questions(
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
    let log = load_or_seed_session(sid);
    Json(json!({
        "sessionId": sid,
        "questions": fold_user_questions(&log),
    }))
    .into_response()
}

/// `GET /api/harness/sessions/{session_id}/projections`: single-cut synchronous projection snapshot.
pub async fn get_session_projections(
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
    let log = load_or_seed_session(sid);
    let mut reg = SessionProjectionRegistry::new();
    let _ = reg.register(nexus_harness_core::ProjectionUnit {
        key: "event_count".into(),
        state_version: 1,
        client_visible: true,
        summary: true,
        init: std::sync::Arc::new(|| json!(0)),
        apply: std::sync::Arc::new(|s, _| Ok(json!(s.as_u64().unwrap_or(0) + 1))),
        view: Some(std::sync::Arc::new(Clone::clone)),
    });
    let _ = reg.register(nexus_harness_core::ProjectionUnit {
        key: "title".into(),
        state_version: 1,
        client_visible: true,
        summary: true,
        init: std::sync::Arc::new(|| Value::Null),
        apply: std::sync::Arc::new(|s, ev| {
            if let Some(t) = ev.payload.get("session_title").and_then(|v| v.get("title")) {
                Ok(t.clone())
            } else {
                Ok(s.clone())
            }
        }),
        view: Some(std::sync::Arc::new(Clone::clone)),
    });
    let summary_keys = reg.summary_keys();
    let snapshot = reg.get_projections(&log, None);
    Json(json!({
        "sessionId": sid,
        "summaryKeys": summary_keys,
        "snapshot": snapshot,
    }))
    .into_response()
}

#[derive(Debug, Deserialize)]
pub struct QueryEventsParams {
    #[serde(default)]
    pub q: Option<String>,
    #[serde(default)]
    pub seq: Option<u64>,
    #[serde(default)]
    pub before: Option<usize>,
    #[serde(default)]
    pub after: Option<usize>,
}

/// `GET /api/harness/sessions/{session_id}/query/events`: filter events or read a seq window.
pub async fn query_session_events(
    Extension(_ctx): Extension<AuthContext>,
    Path(session_id): Path<String>,
    Query(params): Query<QueryEventsParams>,
) -> Response {
    let Ok(sid) = Uuid::parse_str(&session_id) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "invalid_session_id", "detail": "session_id must be a UUID" })),
        )
            .into_response();
    };
    let log = load_or_seed_session(sid);
    if let Some(target_seq) = params.seq {
        let before = params.before.unwrap_or(2).min(50);
        let after = params.after.unwrap_or(2).min(50);
        return match read_event_window(&log, target_seq, before, after) {
            Ok(window) => Json(json!({ "sessionId": sid, "window": window })).into_response(),
            Err(err) => (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "event_not_found", "code": err.code, "detail": err.message })),
            )
                .into_response(),
        };
    }
    let mut filters = Vec::new();
    if let Some(q) = params.q.filter(|s| !s.trim().is_empty()) {
        filters.push(SessionEventResultFilter::Text { text: q });
    }
    let events = filter_events(&log, &filters);
    Json(json!({
        "sessionId": sid,
        "events": events,
    }))
    .into_response()
}

/// `GET /api/harness/sessions/{session_id}/telemetry/ledger`: session-telemetry ledger preview.
pub async fn get_session_telemetry_ledger(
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
    let log = load_or_seed_session(sid);
    let cwd = fold_working_directory(&log, Some(DEFAULT_PROJECT_DIR), None)
        .ok()
        .map(|s| s.current_dir);
    let records: Vec<_> = log
        .events()
        .iter()
        .map(|ev| capture_ledger_record(sid, 1, cwd.as_deref(), None, None, ev))
        .collect();
    Json(json!({
        "sessionId": sid,
        "sharing": SessionTelemetrySharingStatus::Disabled,
        "records": records,
    }))
    .into_response()
}

/// `POST /api/harness/shell/resolve`: resolve a `ShellExecRequest` with `DSH_*` isolation.
pub async fn resolve_shell_request(
    Extension(_ctx): Extension<AuthContext>,
    Json(req): Json<ShellExecRequest>,
) -> Response {
    let cfg = ShellResolverConfig {
        default_workdir: DEFAULT_PROJECT_DIR.into(),
        default_timeout_ms: 30_000,
        max_timeout_ms: 120_000,
        default_stdout_max_bytes: 65_536,
        max_stdout_max_bytes: 262_144,
    };
    match resolve_shell_spec(&req, &cfg) {
        Ok(spec) => Json(json!({ "spec": spec })).into_response(),
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "invalid_shell_request", "detail": err.to_string() })),
        )
            .into_response(),
    }
}

#[derive(Debug, Deserialize)]
pub struct FsEditPreviewRequest {
    pub content: String,
    #[serde(flatten)]
    pub edit: FsEditRequest,
}

/// `POST /api/harness/fs/edit/preview`: preview a literal edit with LF normalization.
pub async fn preview_fs_edit(
    Extension(_ctx): Extension<AuthContext>,
    Json(req): Json<FsEditPreviewRequest>,
) -> Response {
    match apply_literal_edit(&req.content, &req.edit) {
        Ok(after) => Json(json!({ "ok": true, "after": after })).into_response(),
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "code": err.code, "detail": err.message })),
        )
            .into_response(),
    }
}

/// `GET /api/harness/scopes`: report scope-layer capability semantics.
pub async fn get_scopes_info(Extension(_ctx): Extension<AuthContext>) -> Response {
    Json(json!({
        "engine": "nexus-harness-core",
        "layers": ["global", "exact-scope"],
        "tables": ["named-entries", "anonymous-entries"],
        "reclaimOnEmpty": true
    }))
    .into_response()
}

#[derive(Debug, Deserialize)]
pub struct FieldSearchQuery {
    pub q: String,
    #[serde(default)]
    pub limit: Option<usize>,
}

/// `GET /api/harness/sessions/{session_id}/search/fields`: semantic-field search with UTF-16 highlights.
pub async fn search_session_fields(
    Extension(_ctx): Extension<AuthContext>,
    Path(session_id): Path<String>,
    Query(params): Query<FieldSearchQuery>,
) -> Response {
    let Ok(sid) = Uuid::parse_str(&session_id) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "invalid_session_id", "detail": "session_id must be a UUID" })),
        )
            .into_response();
    };
    let log = load_or_seed_session(sid);
    let title = fold_session_title(&log).map(|t| t.title);
    let cwd = fold_working_directory(&log, Some(DEFAULT_PROJECT_DIR), None)
        .ok()
        .map(|s| s.current_dir);
    let limit = params.limit.unwrap_or(20).min(100);
    match search_within_session(&log, title.as_deref(), cwd.as_deref(), &params.q, None, limit) {
        Ok(res) => Json(res).into_response(),
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "code": err.code, "detail": err.message })),
        )
            .into_response(),
    }
}

/// `GET /api/harness/sidebar/tabs`: registered right-sidebar tab types.
pub async fn list_sidebar_tabs(Extension(_ctx): Extension<AuthContext>) -> Response {
    let mut reg = SidebarTabRegistry::new();
    for def in [
        SidebarTabTypeDef {
            id: "nexus.sidebar.guide".into(),
            kind: "guide".into(),
            priority: TabPriorityBand::Builtin,
            patterns: vec![],
            keep_mounted: false,
        },
        SidebarTabTypeDef {
            id: "nexus.sidebar.files".into(),
            kind: "files".into(),
            priority: TabPriorityBand::Builtin,
            patterns: vec![],
            keep_mounted: true,
        },
        SidebarTabTypeDef {
            id: "nexus.sidebar.text".into(),
            kind: "text".into(),
            priority: TabPriorityBand::Fallback,
            patterns: vec!["dsh-resource://file/**".into()],
            keep_mounted: false,
        },
    ] {
        let _ = reg.register(def);
    }
    Json(json!({ "tabs": reg.list() })).into_response()
}

#[derive(Debug, Deserialize)]
pub struct AssembleStreamRequest {
    pub chunks: Vec<StreamChunk>,
}

/// `POST /api/harness/stream/assemble`: assemble raw `StreamChunk[]` via `BlockAssembler`.
pub async fn assemble_stream(
    Extension(_ctx): Extension<AuthContext>,
    Json(req): Json<AssembleStreamRequest>,
) -> Response {
    let mut asm = BlockAssembler::new();
    for chunk in req.chunks {
        asm.push(chunk);
    }
    Json(json!({
        "blocks": asm.blocks(),
        "interruptedBlocks": asm.interrupted_blocks(),
        "replayBlocks": asm.replay_blocks(),
        "usage": asm.usage(),
        "finish": asm.finish(),
    }))
    .into_response()
}

/// `GET /api/harness/client/boot-graph`: composed `WebBootGraph` with 3 KiB batching.
pub async fn get_client_boot_graph(Extension(_ctx): Extension<AuthContext>) -> Response {
    let entries = vec![
        WebBootEntry {
            id: "nexus.core.kernel".into(),
            url: "plugins/??nexus.core.kernel/client.js&rev=1".into(),
            rev: "1".into(),
            immediately: true,
            isolation: ClientIsolation::None,
        },
        WebBootEntry {
            id: "nexus.core.dock".into(),
            url: "plugins/??nexus.core.dock/client.js&rev=1".into(),
            rev: "1".into(),
            immediately: false,
            isolation: ClientIsolation::None,
        },
    ];
    let graph = compose_boot_graph(
        entries,
        Some(WebBootRelease {
            version: env!("CARGO_PKG_VERSION").into(),
            commit: None,
        }),
    );
    Json(graph).into_response()
}

/// `GET /api/harness/client/resources`: registered client resource protocols.
pub async fn get_client_resources(Extension(_ctx): Extension<AuthContext>) -> Response {
    let mut reg = ClientResourceRegistry::new();
    let _ = reg.register_provider("file");
    let _ = reg.register_provider("subagentchat");
    Json(json!({ "protocols": reg.providers() })).into_response()
}

/// `GET /api/harness/extensions`: source-free dynamic plugin inventory.
pub async fn list_extensions(Extension(_ctx): Extension<AuthContext>) -> Response {
    let reg = DynamicPluginRegistry::new();
    Json(json!({ "plugins": reg.inventory() })).into_response()
}

// ---------------------------------------------------------------------------
// Wave 20: boot, account, typert, otel, lsp, ssh, ptc_runtime
// ---------------------------------------------------------------------------

/// `GET /api/harness/boot/status`: boot reconciliation and market query limits.
pub async fn get_boot_status(Extension(_ctx): Extension<AuthContext>) -> Response {
    Json(json!({
        "engine": "nexus-harness-core",
        "maxMarketQueryLimit": MAX_MARKET_QUERY_LIMIT,
        "restartReasons": ["profile-changed", "dependency-updated", "exemption-changed"],
        "updateMethods": ["hot-reload", "restart", "manual"],
    }))
    .into_response()
}

/// `GET /api/harness/account/status`: account API bounds and task-tracker contract.
pub async fn get_account_status(Extension(_ctx): Extension<AuthContext>) -> Response {
    Json(json!({
        "engine": "nexus-harness-core",
        "maxApiResponseBytes": MAX_API_RESPONSE_BYTES,
        "bizDomains": ["billing", "profile", "quota"],
        "runningTasks": 0,
    }))
    .into_response()
}

/// `GET /api/harness/typert/status`: Typert RPC lookup registry snapshot.
pub async fn get_typert_status(Extension(_ctx): Extension<AuthContext>) -> Response {
    let reg = TypertRegistry::new();
    Json(json!({
        "engine": "nexus-harness-core",
        "registeredEndpoints": reg.list_endpoints().len(),
        "remoteAccessResources": ["session", "artifact", "settings"],
    }))
    .into_response()
}

/// `GET /api/harness/otel/status`: OpenTelemetry bounded queue and shell classification.
pub async fn get_otel_status(Extension(_ctx): Extension<AuthContext>) -> Response {
    Json(json!({
        "engine": "nexus-harness-core",
        "defaultSessionLogMaxBytes": DEFAULT_SESSION_LOG_MAX_BYTES,
        "boundedQueue": true,
    }))
    .into_response()
}

/// `GET /api/harness/lsp/providers`: registered LSP providers.
pub async fn list_lsp_providers(Extension(_ctx): Extension<AuthContext>) -> Response {
    let reg = LspRegistry::new();
    Json(json!({
        "providers": reg.list(),
        "operations": ["hover", "definition", "references", "diagnostics"],
    }))
    .into_response()
}

/// `POST /api/harness/ssh/validate`: validate an `SshConfig` payload.
pub async fn validate_ssh(
    Extension(_ctx): Extension<AuthContext>,
    Json(cfg): Json<SshConfig>,
) -> Response {
    match validate_ssh_config(&cfg) {
        Ok(()) => Json(json!({
            "valid": true,
            "host": cfg.host,
            "maxRequestTimeoutMs": MAX_SSH_REQUEST_TIMEOUT_MS,
        }))
        .into_response(),
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "valid": false, "error": err.to_string() })),
        )
            .into_response(),
    }
}

/// `POST /api/harness/ptc/resolve`: resolve a `PtcRunRequest` into a validated `PtcRunSpec`.
pub async fn resolve_ptc(
    Extension(_ctx): Extension<AuthContext>,
    Json(req): Json<PtcRunRequest>,
) -> Response {
    match resolve_ptc_spec(&req, DEFAULT_PROJECT_DIR, 30_000, 120_000) {
        Ok(spec) => Json(json!({
            "spec": spec,
            "reservedBindingGlobals": RESERVED_BINDING_GLOBALS,
            "reservedErrorMembers": RESERVED_ERROR_MEMBERS,
        }))
        .into_response(),
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "invalid_ptc_request", "detail": err.to_string() })),
        )
            .into_response(),
    }
}

// ---------------------------------------------------------------------------
// Wave 21: forge, im, liveshare, terminal, web, web_client, web_server, claude_code_mods
// ---------------------------------------------------------------------------

/// `GET /api/harness/forge/providers`: registered forge providers.
pub async fn list_forge_providers(Extension(_ctx): Extension<AuthContext>) -> Response {
    let reg = ForgeRegistry::new();
    Json(json!({
        "githubConfigured": reg.describe("github").is_ok(),
        "gitlabConfigured": reg.describe("gitlab").is_ok(),
        "nouns": ["pull-request", "merge-request"],
    }))
    .into_response()
}

/// `GET /api/harness/im/status`: IM receipt store and media validation contract.
pub async fn get_im_status(Extension(_ctx): Extension<AuthContext>) -> Response {
    Json(json!({
        "engine": "nexus-harness-core",
        "deliveryModes": ["webhook", "poll"],
        "mediaUrlValidation": "https-only",
    }))
    .into_response()
}

/// `GET /api/harness/liveshare/policy`: viewer-mode capability policy.
pub async fn get_liveshare_policy(Extension(_ctx): Extension<AuthContext>) -> Response {
    Json(json!({
        "readOnlyForkCeiling": READ_ONLY_FORK_CEILING,
        "writeExtraTools": WRITE_EXTRA_TOOLS,
        "modes": ["read-only", "write"],
    }))
    .into_response()
}

/// `GET /api/harness/terminal/sessions`: harness terminal session registry snapshot.
pub async fn list_harness_terminal_sessions(Extension(_ctx): Extension<AuthContext>) -> Response {
    let reg = TerminalRegistry::new();
    Json(json!({
        "sessions": reg.list(Uuid::nil()),
    }))
    .into_response()
}

/// `GET /api/harness/web/providers`: web search/fetch provider contract.
pub async fn list_web_providers(Extension(_ctx): Extension<AuthContext>) -> Response {
    Json(json!({
        "providers": [],
        "maxResultsEnforced": true,
    }))
    .into_response()
}

/// `GET /api/harness/web-client/read-state`: web client session read-state contract.
pub async fn get_web_client_read_state(Extension(_ctx): Extension<AuthContext>) -> Response {
    Json(json!({
        "actions": ["mark-read", "mark-unread", "reset"],
        "engine": "nexus-harness-core",
    }))
    .into_response()
}

#[derive(Debug, Deserialize)]
pub struct ValidateBindHostRequest {
    pub host: String,
}

/// `POST /api/harness/web-server/validate-host`: validate a bind host IP.
pub async fn validate_web_server_host(
    Extension(_ctx): Extension<AuthContext>,
    Json(req): Json<ValidateBindHostRequest>,
) -> Response {
    match validate_bind_host(&req.host) {
        Ok(ip) => Json(json!({
            "valid": true,
            "ip": ip.to_string(),
            "loopback": is_loopback_host(&req.host),
            "wildcard": is_wildcard_host(&req.host),
        }))
        .into_response(),
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "valid": false, "error": err.to_string() })),
        )
            .into_response(),
    }
}

/// `GET /api/harness/claude-code-mods`: mod registry limits and supported hook events.
pub async fn get_claude_code_mods(Extension(_ctx): Extension<AuthContext>) -> Response {
    let reg = ModRegistry::new();
    Json(json!({
        "maxStoreBytes": MAX_MOD_STORE_BYTES,
        "supportedEvents": SUPPORTED_MOD_EVENTS,
        "mods": reg.list(),
    }))
    .into_response()
}

// ---------------------------------------------------------------------------
// Wave 22: browser_use, computer_use, office_kit, read_aloud, shared_texture, translation, voice_input
// ---------------------------------------------------------------------------

/// `GET /api/harness/browser-use/status`: sole-provider browser slot status.
pub async fn get_browser_use_status(Extension(_ctx): Extension<AuthContext>) -> Response {
    let reg = BrowserUseRegistry::new();
    Json(json!({
        "provider": reg.provider(),
        "exclusiveAttachmentReservation": true,
    }))
    .into_response()
}

/// `GET /api/harness/computer-use/status`: sole-provider CUA slot and active window.
pub async fn get_computer_use_status(Extension(_ctx): Extension<AuthContext>) -> Response {
    let reg = ComputerUseRegistry::new();
    Json(json!({
        "soleProviderSlot": true,
        "activeWindowMs": CUA_ACTIVE_WINDOW_MS,
        "probeGranted": reg.is_granted("probe"),
    }))
    .into_response()
}

/// `GET /api/harness/office-kit/status`: supported office extensions and backends.
pub async fn get_office_kit_status(Extension(_ctx): Extension<AuthContext>) -> Response {
    Json(json!({
        "extensions": ["pdf", "docx", "xlsx", "pptx"],
        "pdfOnlyBackends": ["poppler"],
        "generationScopedCache": true,
    }))
    .into_response()
}

#[derive(Debug, Deserialize)]
pub struct ReadAloudPlanRequest {
    pub text: String,
    #[serde(default = "default_read_aloud_max_chars")]
    pub max_chars: usize,
}

fn default_read_aloud_max_chars() -> usize {
    240
}

/// `POST /api/harness/read-aloud/plan`: segment text into sentence-boundary reading chunks.
pub async fn plan_read_aloud(
    Extension(_ctx): Extension<AuthContext>,
    Json(req): Json<ReadAloudPlanRequest>,
) -> Response {
    let segments = plan_reading_segments(&req.text, req.max_chars.max(1));
    Json(json!({
        "segmentCount": segments.len(),
        "segments": segments,
    }))
    .into_response()
}

/// `GET /api/harness/shared-texture/status`: single-claim shared texture manager status.
pub async fn get_shared_texture_status(Extension(_ctx): Extension<AuthContext>) -> Response {
    let mgr = SharedTextureClaimManager::new();
    Json(json!({
        "initialFrameValid": mgr.validate_frame(0).is_ok(),
        "exclusiveSingleClaim": true,
    }))
    .into_response()
}

/// `POST /api/harness/translation/resolve`: validate and route a `TranslationRequest`.
pub async fn resolve_translation_request(
    Extension(_ctx): Extension<AuthContext>,
    Json(req): Json<TranslationRequest>,
) -> Response {
    match resolve_translation(&req, TranslationProvider::Bing, 4_000) {
        Ok(spec) => Json(json!({ "ok": true, "spec": spec })).into_response(),
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "code": err.code, "detail": err.message })),
        )
            .into_response(),
    }
}

/// `GET /api/harness/voice-input/providers`: speech-to-text provider contract.
pub async fn list_voice_input_providers(Extension(_ctx): Extension<AuthContext>) -> Response {
    Json(json!({
        "providers": [],
        "autoSelection": "ready-first",
    }))
    .into_response()
}

// ---------------------------------------------------------------------------
// Live external I/O adapters (delegated to `crate::harness_adapters`)
// ---------------------------------------------------------------------------

/// `POST /api/harness/adapters/ssh/probe`: validate config and probe local `ssh -V`.
pub async fn adapter_ssh_probe(
    Extension(_ctx): Extension<AuthContext>,
    Json(cfg): Json<SshConfig>,
) -> Response {
    match crate::harness_adapters::probe_ssh_transport(&cfg).await {
        Ok(res) => Json(res).into_response(),
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "error": err })),
        )
            .into_response(),
    }
}

/// `POST /api/harness/adapters/lsp/probe`: spawn an LSP server over stdio and send `initialize`.
pub async fn adapter_lsp_probe(
    Extension(_ctx): Extension<AuthContext>,
    Json(req): Json<crate::harness_adapters::LspProbeRequest>,
) -> Response {
    match crate::harness_adapters::probe_lsp_stdio(&req).await {
        Ok(res) => Json(res).into_response(),
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "error": err })),
        )
            .into_response(),
    }
}

/// `POST /api/harness/adapters/otel/export`: flush bounded OTLP/JSON payloads over HTTP.
pub async fn adapter_otel_export(
    Extension(_ctx): Extension<AuthContext>,
    Json(req): Json<crate::harness_adapters::OtelExportRequest>,
) -> Response {
    match crate::harness_adapters::export_otel_http(&req).await {
        Ok(res) => Json(res).into_response(),
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "error": err })),
        )
            .into_response(),
    }
}

/// `GET /api/harness/adapters/speech/status`: report live TTS/STT backend configuration.
pub async fn adapter_speech_status(Extension(_ctx): Extension<AuthContext>) -> Response {
    Json(crate::harness_adapters::speech_adapter_status()).into_response()
}

/// `POST /api/harness/adapters/speech/tts`: synthesize speech via `NEXUS_ZT_TTS_URL`.
pub async fn adapter_speech_tts(
    Extension(_ctx): Extension<AuthContext>,
    Json(req): Json<crate::harness_adapters::TtsRequest>,
) -> Response {
    match crate::harness_adapters::synthesize_tts_http(&req).await {
        Ok(res) => Json(res).into_response(),
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "error": err })),
        )
            .into_response(),
    }
}

/// `POST /api/harness/adapters/web/fetch`: SSRF-hardened HTTP GET fetch.
pub async fn adapter_web_fetch(
    Extension(_ctx): Extension<AuthContext>,
    Json(req): Json<crate::harness_adapters::WebFetchAdapterRequest>,
) -> Response {
    match crate::harness_adapters::fetch_web_url(&req).await {
        Ok(res) => Json(res).into_response(),
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "error": err })),
        )
            .into_response(),
    }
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
