// SPDX-License-Identifier: Apache-2.0
//! End-to-end integration tests for `/api/harness/*` routes.

use std::path::PathBuf;

use axum::body::Body;
use axum::http::{header::AUTHORIZATION, header::CONTENT_TYPE, Request, StatusCode};
use axum::Router;
use nexus_core::config::{AuthnConfig, Config};
use nexus_gateway::authn::{sessions, store::AuthStore};
use nexus_gateway::build_router;
use nexus_gateway::state::AppState;
use rusqlite::params;
use serde_json::{json, Value};
use tower::ServiceExt;

const OPERATOR_TOKEN: &str = "harness-routes-operator-token";
const CREATED: &str = "2026-01-01T00:00:00Z";
const FAR_FUTURE: &str = "2999-01-01T00:00:00Z";

struct TestApp {
    _dir: tempfile::TempDir,
    path: PathBuf,
}

impl TestApp {
    fn open(&self) -> AuthStore {
        AuthStore::open(&self.path).expect("open auth store")
    }

    fn router(&self) -> Router {
        let mut config = Config::default();
        config.gateway.token = OPERATOR_TOKEN.to_owned();
        config.authn = Some(AuthnConfig {
            database: Some(self.path.clone()),
        });
        build_router(AppState::new(config))
    }
}

fn seed_owner(store: &AuthStore) -> String {
    let conn = store.connection();
    conn.execute(
        "INSERT INTO tenants (id, name, created_at) VALUES ('acme', 'acme', ?1) \
         ON CONFLICT(id) DO NOTHING",
        params![CREATED],
    )
    .expect("tenant");
    conn.execute(
        "INSERT INTO users (id, tenant_id, email, password_hash, role, created_at) \
         VALUES ('u1', 'acme', 'u1@acme.test', 'hash', 'owner', ?1)",
        params![CREATED],
    )
    .expect("user");
    let token = sessions::generate_token();
    store
        .create_session("u1", &sessions::hash_token(&token), CREATED, FAR_FUTURE)
        .expect("session");
    token
}

async fn send(
    router: Router,
    method: &str,
    uri: &str,
    body: Option<Value>,
    token: &str,
) -> (StatusCode, Value) {
    let builder = Request::builder()
        .method(method)
        .uri(uri)
        .header(AUTHORIZATION, format!("Bearer {token}"));
    let req = match body {
        Some(b) => builder
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(b.to_string()))
            .expect("req"),
        None => builder.body(Body::empty()).expect("req"),
    };
    let resp = router.oneshot(req).await.expect("resp");
    let status = resp.status();
    let bytes = axum::body::to_bytes(resp.into_body(), 1024 * 1024)
        .await
        .expect("bytes");
    (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

#[tokio::test]
async fn harness_manifest_layout_undo_redo_and_conversation_work() {
    let dir = tempfile::tempdir().expect("dir");
    let app = TestApp {
        path: dir.path().join("tenants.sqlite3"),
        _dir: dir,
    };
    let token = seed_owner(&app.open());
    let router = app.router();

    let (st, m) = send(router.clone(), "GET", "/api/harness/manifest", None, &token).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(m["engine"], "nexus-harness-core");
    assert!(m["plugins"].as_array().is_some_and(|a| a.len() >= 5));

    let (st_l, layout) = send(router.clone(), "GET", "/api/harness/layout", None, &token).await;
    assert_eq!(st_l, StatusCode::OK);
    assert_eq!(layout["undoDepth"], 5);

    let (st_u, undone) = send(
        router.clone(),
        "POST",
        "/api/harness/layout/op",
        Some(json!({ "action": "undo" })),
        &token,
    )
    .await;
    assert_eq!(st_u, StatusCode::OK);
    assert_eq!(undone["redoDepth"], 1);

    let (st_s, sessions) = send(router.clone(), "GET", "/api/harness/sessions", None, &token).await;
    assert_eq!(st_s, StatusCode::OK);
    let sid = sessions["sessions"][0]["id"].as_str().unwrap();

    for path in [
        format!("/api/harness/sessions/{sid}/search?q=Harness"),
        format!("/api/harness/sessions/{sid}/plan"),
        format!("/api/harness/sessions/{sid}/events?limit=10"),
        format!("/api/harness/sessions/{sid}/goal"),
        format!("/api/harness/sessions/{sid}/deliverables"),
        "/api/harness/presets".to_owned(),
        "/api/harness/guards".to_owned(),
        "/api/harness/schedules".to_owned(),
        "/api/harness/subagents".to_owned(),
        "/api/harness/interactions".to_owned(),
        "/api/harness/feedback".to_owned(),
        "/api/harness/attachments".to_owned(),
        "/api/harness/identity".to_owned(),
        "/api/harness/settings".to_owned(),
        format!("/api/harness/sessions/{sid}/jobs"),
        "/api/harness/storage/changes".to_owned(),
        "/api/harness/subprocess/policy".to_owned(),
        "/api/harness/auth/sources".to_owned(),
        format!("/api/harness/sessions/{sid}/approval"),
        format!("/api/harness/sessions/{sid}/tokens"),
        "/api/harness/mcp/servers".to_owned(),
        "/api/harness/prompt/assembly".to_owned(),
        "/api/harness/tools".to_owned(),
        "/api/harness/sandbox/policy".to_owned(),
        format!("/api/harness/sessions/{sid}/permissions"),
        format!("/api/harness/sessions/{sid}/title"),
        format!("/api/harness/sessions/{sid}/worktree"),
        format!("/api/harness/sessions/{sid}/cwd"),
        format!("/api/harness/sessions/{sid}/references"),
        format!("/api/harness/sessions/{sid}/todos"),
        "/api/harness/exec-hosts".to_owned(),
        format!("/api/harness/sessions/{sid}/questions"),
        format!("/api/harness/sessions/{sid}/projections"),
        format!("/api/harness/sessions/{sid}/query/events?seq=0&before=1&after=1"),
        format!("/api/harness/sessions/{sid}/telemetry/ledger"),
        "/api/harness/scopes".to_owned(),
        format!("/api/harness/sessions/{sid}/search/fields?q=Harness"),
        "/api/harness/sidebar/tabs".to_owned(),
        "/api/harness/client/boot-graph".to_owned(),
        "/api/harness/client/resources".to_owned(),
        "/api/harness/extensions".to_owned(),
        "/api/harness/boot/status".to_owned(),
        "/api/harness/account/status".to_owned(),
        "/api/harness/typert/status".to_owned(),
        "/api/harness/otel/status".to_owned(),
        "/api/harness/lsp/providers".to_owned(),
        "/api/harness/forge/providers".to_owned(),
        "/api/harness/im/status".to_owned(),
        "/api/harness/liveshare/policy".to_owned(),
        "/api/harness/terminal/sessions".to_owned(),
        "/api/harness/web/providers".to_owned(),
        "/api/harness/web-client/read-state".to_owned(),
        "/api/harness/claude-code-mods".to_owned(),
        "/api/harness/browser-use/status".to_owned(),
        "/api/harness/computer-use/status".to_owned(),
        "/api/harness/office-kit/status".to_owned(),
        "/api/harness/shared-texture/status".to_owned(),
        "/api/harness/voice-input/providers".to_owned(),
        "/api/harness/adapters/speech/status".to_owned(),
    ] {
        let (st_ep, _body) = send(router.clone(), "GET", &path, None, &token).await;
        assert_eq!(st_ep, StatusCode::OK, "GET {path} must return 200");
    }

    // Exercise mutating POST endpoints backed by SQLite & owner-fenced JobRegistry.
    let mut_sid = "00000000-0000-0000-0000-000000000077";
    let other_sid = "00000000-0000-0000-0000-000000000088";

    // Open a turn and append a real hash-chained event.
    let (st_ev, ev_body) = send(
        router.clone(),
        "POST",
        &format!("/api/harness/sessions/{mut_sid}/events"),
        Some(json!({
            "turn": 1,
            "step": 0,
            "correlation_id": "t1",
            "kind": "turn_start",
            "payload": {}
        })),
        &token,
    )
    .await;
    assert_eq!(st_ev, StatusCode::OK);
    assert!(ev_body["event"]["self_hash"].as_str().is_some_and(|h| h.len() == 64));

    // Create and persist a real goal in SQLite, then read it back.
    let (st_gc, gc_body) = send(
        router.clone(),
        "POST",
        &format!("/api/harness/sessions/{mut_sid}/goal"),
        Some(json!({
            "op": "create",
            "id": "goal-live",
            "objective": "Verify SQLite POST persistence",
            "criteria": ["roundtrip"]
        })),
        &token,
    )
    .await;
    assert_eq!(st_gc, StatusCode::OK);
    assert_eq!(gc_body["goal"]["state"], "active");

    let (st_gr, gr_body) = send(
        router.clone(),
        "GET",
        &format!("/api/harness/sessions/{mut_sid}/goal"),
        None,
        &token,
    )
    .await;
    assert_eq!(st_gr, StatusCode::OK);
    assert_eq!(gr_body["goal"]["id"], "goal-live");

    // Set approval policy to `never`, then verify request resolves deterministically to `rejected`.
    let (st_ap, ap_body) = send(
        router.clone(),
        "POST",
        &format!("/api/harness/sessions/{mut_sid}/approval"),
        Some(json!({ "action": "set_policy", "policy": "never", "source": "operator" })),
        &token,
    )
    .await;
    assert_eq!(st_ap, StatusCode::OK);
    assert_eq!(ap_body["effectivePolicy"], "never");

    let (st_ar, ar_body) = send(
        router.clone(),
        "POST",
        &format!("/api/harness/sessions/{mut_sid}/approval"),
        Some(json!({
            "action": "request",
            "turn": 1,
            "step": 1,
            "request": { "tool_name": "shell", "call_id": "c1", "reason": "test", "cancelled": false },
            "decision": "allowed-once"
        })),
        &token,
    )
    .await;
    assert_eq!(st_ar, StatusCode::OK);
    assert_eq!(ar_body["decision"]["outcome"], "rejected");

    // Create, pause, and delete a real schedule in SQLite.
    let (st_sc, _sc_body) = send(
        router.clone(),
        "POST",
        "/api/harness/schedules",
        Some(json!({
            "action": "create",
            "id": "sched-post-test",
            "label": "POST Test",
            "prompt": "check",
            "target": { "kind": "new_session", "title": "Audit" },
            "rule": { "kind": "every_ms", "interval_ms": 60000 }
        })),
        &token,
    )
    .await;
    assert_eq!(st_sc, StatusCode::CREATED);

    let (st_sp, sp_body) = send(
        router.clone(),
        "POST",
        "/api/harness/schedules",
        Some(json!({ "action": "pause", "id": "sched-post-test" })),
        &token,
    )
    .await;
    assert_eq!(st_sp, StatusCode::OK);
    assert_eq!(sp_body["schedule"]["state"], "paused");

    let (st_sd, sd_body) = send(
        router.clone(),
        "POST",
        "/api/harness/schedules",
        Some(json!({ "action": "delete", "id": "sched-post-test" })),
        &token,
    )
    .await;
    assert_eq!(st_sd, StatusCode::OK);
    assert_eq!(sd_body["deleted"], true);

    // Start an owner-fenced job, verify cross-session cancel returns 403, then finish it.
    let (st_js, js_body) = send(
        router.clone(),
        "POST",
        &format!("/api/harness/sessions/{mut_sid}/jobs"),
        Some(json!({ "action": "start", "label": "verify-job" })),
        &token,
    )
    .await;
    assert_eq!(st_js, StatusCode::CREATED);
    let job_id = js_body["job"]["id"].as_str().unwrap();

    let (st_cross, _) = send(
        router.clone(),
        "POST",
        &format!("/api/harness/sessions/{other_sid}/jobs"),
        Some(json!({ "action": "cancel", "id": job_id })),
        &token,
    )
    .await;
    assert_eq!(st_cross, StatusCode::FORBIDDEN);

    let (st_jf, jf_body) = send(
        router.clone(),
        "POST",
        &format!("/api/harness/sessions/{mut_sid}/jobs"),
        Some(json!({ "action": "finish", "id": job_id, "state": "completed", "exit_code": 0 })),
        &token,
    )
    .await;
    assert_eq!(st_jf, StatusCode::OK);
    assert_eq!(jf_body["notice"]["state"], "completed");

    // Switch permission preset and persist to SQLite.
    let (st_perm, perm_body) = send(
        router.clone(),
        "POST",
        &format!("/api/harness/sessions/{mut_sid}/permissions"),
        Some(json!({ "preset": "danger-full-access" })),
        &token,
    )
    .await;
    assert_eq!(st_perm, StatusCode::OK);
    assert_eq!(perm_body["changed"], true);
    assert_eq!(perm_body["current"], "danger-full-access");

    // Explicitly rename and pin session title in SQLite.
    let (st_title, title_body) = send(
        router.clone(),
        "POST",
        &format!("/api/harness/sessions/{mut_sid}/title"),
        Some(json!({ "title": "  Wave 13   Audit  " })),
        &token,
    )
    .await;
    assert_eq!(st_title, StatusCode::OK);
    assert_eq!(title_body["title"]["title"], "Wave 13 Audit");
    assert_eq!(title_body["title"]["source"]["kind"], "user");

    // Move session working directory and persist to SQLite.
    let (st_cwd, cwd_body) = send(
        router.clone(),
        "POST",
        &format!("/api/harness/sessions/{mut_sid}/cwd"),
        Some(json!({ "path": "crates/nexus-harness-core" })),
        &token,
    )
    .await;
    assert_eq!(st_cwd, StatusCode::OK);
    assert_eq!(cwd_body["update"]["committed"], true);
    assert_eq!(cwd_body["update"]["queue_notice"], true);

    // Validate webhook delivery and session request XOR rule.
    let (st_wh_bad, _) = send(
        router.clone(),
        "POST",
        "/api/harness/webhooks/validate",
        Some(json!({
            "session_request": {
                "workspace_id": "ws-1",
                "workspace_path": "/repo",
                "title": "PR",
                "prompt": "Review",
                "agent_preset": "default",
                "permission_preset": "workspace-write"
            }
        })),
        &token,
    )
    .await;
    assert_eq!(st_wh_bad, StatusCode::BAD_REQUEST);

    let (st_wh_ok, wh_ok) = send(
        router.clone(),
        "POST",
        "/api/harness/webhooks/validate",
        Some(json!({
            "delivery": {
                "kind": "github",
                "source": "org/repo",
                "delivery_id": "dlv-1",
                "event": { "action": "opened" },
                "received_at": 1700000000000u64
            },
            "session_request": {
                "workspace_id": "ws-1",
                "title": "PR",
                "prompt": "Review",
                "agent_preset": "default",
                "permission_preset": "workspace-write"
            }
        })),
        &token,
    )
    .await;
    assert_eq!(st_wh_ok, StatusCode::OK);
    assert_eq!(wh_ok["valid"], true);

    // Replace session todo list and verify SQLite persistence.
    let (st_td, td_body) = send(
        router.clone(),
        "POST",
        &format!("/api/harness/sessions/{mut_sid}/todos"),
        Some(json!({
            "todos": [
                { "content": "Port Wave 15", "status": "completed" },
                { "content": "Verify gateway", "status": "in_progress" }
            ]
        })),
        &token,
    )
    .await;
    assert_eq!(st_td, StatusCode::OK);
    assert_eq!(td_body["todos"].as_array().map(Vec::len), Some(2));
    assert_eq!(td_body["reminder"]["unfinished_count"], 1);

    // Resolve shell request and verify DSH_* namespace isolation.
    let (st_sh, sh_body) = send(
        router.clone(),
        "POST",
        "/api/harness/shell/resolve",
        Some(json!({
            "command": "echo ok",
            "timeout_ms": 999999,
            "env": { "DSH_SESSION_ID": "spoof", "KEEP": "1" },
            "dsh_env": { "DSH_SESSION_ID": "trusted" }
        })),
        &token,
    )
    .await;
    assert_eq!(st_sh, StatusCode::OK);
    assert_eq!(sh_body["spec"]["timeout_ms"], 120000);
    assert_eq!(sh_body["spec"]["env"]["DSH_SESSION_ID"], "trusted");

    // Preview literal fs edit.
    let (st_fs, fs_body) = send(
        router.clone(),
        "POST",
        "/api/harness/fs/edit/preview",
        Some(json!({
            "content": "hello\r\nworld\r\n",
            "old_string": "world",
            "new_string": "nexus",
            "replace_all": false
        })),
        &token,
    )
    .await;
    assert_eq!(st_fs, StatusCode::OK);
    assert_eq!(fs_body["after"], "hello\nnexus\n");

    // Assemble stream chunks and verify max-tokens drops tool calls.
    let (st_asm, asm_body) = send(
        router.clone(),
        "POST",
        "/api/harness/stream/assemble",
        Some(json!({
            "chunks": [
                { "type": "text-delta", "index": 0, "text": "partial" },
                { "type": "tool-call-delta", "index": 1, "id": "c1", "name": "shell", "arguments_delta": "{\"cmd\":" },
                { "type": "finish", "reason": { "kind": "max-tokens", "max_tokens": 16 } }
            ]
        })),
        &token,
    )
    .await;
    assert_eq!(st_asm, StatusCode::OK);
    assert_eq!(asm_body["blocks"].as_array().map(Vec::len), Some(1));

    // Wave 20-22 POST validators & planners.
    let (st_ssh, ssh_body) = send(
        router.clone(),
        "POST",
        "/api/harness/ssh/validate",
        Some(json!({
            "host": "example.internal",
            "launch": { "kind": "executable" },
            "helper": "/usr/local/bin/dsh-helper",
            "helper_hash": "0000000000000000000000000000000000000000000000000000000000000000",
            "workspace": "/work"
        })),
        &token,
    )
    .await;
    assert_eq!(st_ssh, StatusCode::OK);
    assert_eq!(ssh_body["valid"], true);

    let (st_ptc, ptc_body) = send(
        router.clone(),
        "POST",
        "/api/harness/ptc/resolve",
        Some(json!({ "program": "return 1;", "bindings": ["tools"] })),
        &token,
    )
    .await;
    assert_eq!(st_ptc, StatusCode::OK);
    assert!(ptc_body["spec"].is_object());

    let (st_ws, ws_body) = send(
        router.clone(),
        "POST",
        "/api/harness/web-server/validate-host",
        Some(json!({ "host": "127.0.0.1" })),
        &token,
    )
    .await;
    assert_eq!(st_ws, StatusCode::OK);
    assert_eq!(ws_body["loopback"], true);
    assert_eq!(ws_body["wildcard"], false);

    let (st_ra, ra_body) = send(
        router.clone(),
        "POST",
        "/api/harness/read-aloud/plan",
        Some(json!({ "text": "Hello world. Second sentence.", "max_chars": 20 })),
        &token,
    )
    .await;
    assert_eq!(st_ra, StatusCode::OK);
    assert!(ra_body["segmentCount"].as_u64().is_some_and(|n| n >= 2));

    let (st_tr, tr_body) = send(
        router.clone(),
        "POST",
        "/api/harness/translation/resolve",
        Some(json!({ "text": "hola", "target_language": "en" })),
        &token,
    )
    .await;
    assert_eq!(st_tr, StatusCode::OK);
    assert_eq!(tr_body["ok"], true);

    // Live external I/O adapter guards (fail-closed without requiring external network).
    let (st_sp, sp_body) = send(
        router.clone(),
        "POST",
        "/api/harness/adapters/ssh/probe",
        Some(json!({
            "host": "example.internal",
            "launch": { "kind": "executable" },
            "helper": "/usr/local/bin/dsh-helper",
            "helper_hash": "0000000000000000000000000000000000000000000000000000000000000000",
            "workspace": "/work"
        })),
        &token,
    )
    .await;
    assert_eq!(st_sp, StatusCode::OK);
    assert_eq!(sp_body["valid_config"], true);

    let (st_wf_block, _) = send(
        router.clone(),
        "POST",
        "/api/harness/adapters/web/fetch",
        Some(json!({ "url": "http://127.0.0.1/secret" })),
        &token,
    )
    .await;
    assert_eq!(st_wf_block, StatusCode::BAD_REQUEST);

    let (st_otel_block, _) = send(
        router.clone(),
        "POST",
        "/api/harness/adapters/otel/export",
        Some(json!({ "endpoint": "http://otel.example.com/v1/logs", "payloads": [] })),
        &token,
    )
    .await;
    assert_eq!(st_otel_block, StatusCode::BAD_REQUEST);

    let (st_tts_unconf, _) = send(
        router.clone(),
        "POST",
        "/api/harness/adapters/speech/tts",
        Some(json!({ "text": "hello" })),
        &token,
    )
    .await;
    assert_eq!(st_tts_unconf, StatusCode::BAD_REQUEST);

    let (st_c, conv) = send(
        router,
        "GET",
        &format!("/api/harness/sessions/{sid}/conversation"),
        None,
        &token,
    )
    .await;
    assert_eq!(st_c, StatusCode::OK);
    assert_eq!(conv["snapshot"]["trajectory"].as_array().map(Vec::len), Some(3));
    assert_eq!(conv["snapshot"]["chat_nodes"].as_array().map(Vec::len), Some(1));
}
