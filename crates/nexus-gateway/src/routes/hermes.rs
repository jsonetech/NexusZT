//! Hermes Agent programmatic integration bridge (`/admin/hermes/*`).
//!
//! Connects NEXUS-ZT's Web UI and Desktop app to a local Hermes Agent instance
//! via either:
//! 1. `hermes gateway attach --json` (`POST /admin/hermes/attach`) for the
//!    `hermes-gateway-v1` WebSocket protocol (`/api/ws`).
//! 2. Hermes API Server (`/v1/runs`, `/steer`, `/stop`, `/approval`).

use std::time::Duration;

use axum::{
    extract::{Path, Query},
    http::{HeaderMap, StatusCode},
    Json,
};
use serde::Deserialize;
use serde_json::{json, Value};

const DEFAULT_HERMES_API_URL: &str = "http://127.0.0.1:8642";

/// Request body for `POST /admin/hermes/attach`.
#[derive(Debug, Deserialize, Default)]
pub struct AttachRequest {
    /// Pass `--start` on the first attach attempt.
    #[serde(default)]
    pub start: bool,
    /// Pass `--recover` when recovering an existing owner.
    #[serde(default)]
    pub recover: bool,
}

/// Request body for `POST /admin/hermes/runs`.
#[derive(Debug, Deserialize)]
pub struct StartRunRequest {
    /// Hermes API Server base URL (defaults to `http://127.0.0.1:8080`).
    pub api_url: Option<String>,
    /// Optional Hermes API Server bearer key.
    pub api_key: Option<String>,
    /// Payload forwarded verbatim to Hermes `POST /v1/runs`.
    pub payload: Value,
}

/// Request body for `POST /admin/hermes/runs/{id}/{steer,stop,approval}`.
#[derive(Debug, Deserialize, Default)]
pub struct RunActionRequest {
    /// Hermes API Server base URL (defaults to `http://127.0.0.1:8080`).
    pub api_url: Option<String>,
    /// Optional Hermes API Server bearer key.
    pub api_key: Option<String>,
    /// Optional JSON body forwarded to Hermes.
    pub payload: Option<Value>,
}

/// Query parameters for `GET /admin/hermes/runs/{id}`.
#[derive(Debug, Deserialize, Default)]
pub struct RunStatusQuery {
    /// Hermes API Server base URL (defaults to `http://127.0.0.1:8080`).
    pub api_url: Option<String>,
}

fn http_client() -> reqwest::Client {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(15))
        .build()
        .unwrap_or_else(|_| reqwest::Client::new())
}

fn normalize_base(url: Option<&str>) -> String {
    url.map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(DEFAULT_HERMES_API_URL)
        .trim_end_matches('/')
        .to_owned()
}

/// `POST /admin/hermes/attach` — invoke `hermes gateway attach --json` locally.
pub async fn attach_handler(req: Option<Json<AttachRequest>>) -> (StatusCode, Json<Value>) {
    let opts = req.map(|j| j.0).unwrap_or_default();
    let mut cmd = tokio::process::Command::new("hermes");
    cmd.args(["gateway", "attach", "--json"]);
    if opts.start {
        cmd.arg("--start");
    } else if opts.recover {
        cmd.arg("--recover");
    }

    match cmd.output().await {
        Ok(out) => {
            let stdout = String::from_utf8_lossy(&out.stdout).trim().to_owned();
            let stderr = String::from_utf8_lossy(&out.stderr).trim().to_owned();
            let parsed = serde_json::from_str::<Value>(&stdout).ok();
            if out.status.success() {
                (
                    StatusCode::OK,
                    Json(json!({ "ok": true, "attach": parsed })),
                )
            } else {
                (
                    StatusCode::OK,
                    Json(json!({
                        "ok": false,
                        "exit_code": out.status.code(),
                        "verdict": parsed,
                        "stdout": stdout,
                        "stderr": stderr,
                    })),
                )
            }
        }
        Err(err) => (
            StatusCode::OK,
            Json(json!({
                "ok": false,
                "error": format!("failed to execute hermes CLI: {err}"),
            })),
        ),
    }
}

async fn forward_hermes(
    method: reqwest::Method,
    url: &str,
    api_key: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Json<Value>) {
    let client = http_client();
    let mut req = client.request(method, url);
    if let Some(key) = api_key.map(str::trim).filter(|s| !s.is_empty()) {
        req = req.bearer_auth(key);
    }
    if let Some(json_body) = body {
        req = req.json(&json_body);
    }
    match req.send().await {
        Ok(resp) => {
            let status =
                StatusCode::from_u16(resp.status().as_u16()).unwrap_or(StatusCode::BAD_GATEWAY);
            let text = resp.text().await.unwrap_or_default();
            let val =
                serde_json::from_str::<Value>(&text).unwrap_or_else(|_| json!({ "raw": text }));
            (status, Json(val))
        }
        Err(err) => (
            StatusCode::BAD_GATEWAY,
            Json(json!({ "error": format!("hermes API unreachable: {err}") })),
        ),
    }
}

/// `POST /admin/hermes/runs` — start a run on Hermes API Server (`/v1/runs`).
pub async fn start_run_handler(Json(req): Json<StartRunRequest>) -> (StatusCode, Json<Value>) {
    let base = normalize_base(req.api_url.as_deref());
    let url = format!("{base}/v1/runs");
    forward_hermes(
        reqwest::Method::POST,
        &url,
        req.api_key.as_deref(),
        Some(req.payload),
    )
    .await
}

/// `GET /admin/hermes/runs/{id}` — poll run status on Hermes API Server.
pub async fn get_run_handler(
    Path(id): Path<String>,
    Query(q): Query<RunStatusQuery>,
    headers: HeaderMap,
) -> (StatusCode, Json<Value>) {
    let base = normalize_base(q.api_url.as_deref());
    let url = format!("{base}/v1/runs/{id}");
    let key = headers.get("x-hermes-token").and_then(|v| v.to_str().ok());
    forward_hermes(reqwest::Method::GET, &url, key, None).await
}

/// `POST /admin/hermes/runs/{id}/steer` — inject mid-run guidance (`/steer`).
pub async fn steer_run_handler(
    Path(id): Path<String>,
    Json(req): Json<RunActionRequest>,
) -> (StatusCode, Json<Value>) {
    let base = normalize_base(req.api_url.as_deref());
    let url = format!("{base}/v1/runs/{id}/steer");
    forward_hermes(
        reqwest::Method::POST,
        &url,
        req.api_key.as_deref(),
        req.payload,
    )
    .await
}

/// `POST /admin/hermes/runs/{id}/stop` — interrupt an active Hermes run.
pub async fn stop_run_handler(
    Path(id): Path<String>,
    Json(req): Json<RunActionRequest>,
) -> (StatusCode, Json<Value>) {
    let base = normalize_base(req.api_url.as_deref());
    let url = format!("{base}/v1/runs/{id}/stop");
    forward_hermes(
        reqwest::Method::POST,
        &url,
        req.api_key.as_deref(),
        req.payload,
    )
    .await
}

/// `POST /admin/hermes/runs/{id}/approval` — answer a pending Hermes approval.
pub async fn approval_run_handler(
    Path(id): Path<String>,
    Json(req): Json<RunActionRequest>,
) -> (StatusCode, Json<Value>) {
    let base = normalize_base(req.api_url.as_deref());
    let url = format!("{base}/v1/runs/{id}/approval");
    forward_hermes(
        reqwest::Method::POST,
        &url,
        req.api_key.as_deref(),
        req.payload,
    )
    .await
}
