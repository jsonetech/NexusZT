//! Native ACP Hub HTTP endpoints (`/admin/acp-hub/*`).

use axum::extract::Path;
use axum::http::StatusCode;
use axum::Json;
use nexus_acp::hub::{
    apply_preset, default_state_dir, install_agent, load_acp_config, load_hub_state,
    replace_acp_config, set_agent_mode, toggle_agent, AcpConfigFile, AgentMode, HubError,
};
use serde::Deserialize;
use serde_json::{json, Value};

/// Request body for `POST /admin/acp-hub/agents/{id}/toggle`.
#[derive(Debug, Deserialize)]
pub struct ToggleAgentRequest {
    /// Whether the agent should be enabled.
    pub enabled: bool,
}

/// Request body for `POST /admin/acp-hub/agents/{id}/mode`.
#[derive(Debug, Deserialize)]
pub struct SetModeRequest {
    /// Target mode (`chat` or `terminal`).
    pub mode: AgentMode,
}

/// Request body for `POST /admin/acp-hub/presets`.
#[derive(Debug, Deserialize)]
pub struct ApplyPresetRequest {
    /// Preset identifier (`zero-trust-strict`, `workspace-dev`, `sandbox-full`).
    pub preset_id: String,
}

/// The answer to a hub request that did not work: `400` when the caller asked for something that
/// cannot be done (an unknown agent or preset, a refused configuration), `500` when the fault is
/// on this side (a damaged file, a write that failed).
fn hub_error(err: &HubError) -> (StatusCode, Json<Value>) {
    let status = if err.is_client_error() {
        StatusCode::BAD_REQUEST
    } else {
        StatusCode::INTERNAL_SERVER_ERROR
    };
    (status, Json(json!({ "error": err.to_string() })))
}

/// The new hub state as a `200`, or the matching error answer.
fn hub_answer(result: Result<nexus_acp::hub::AcpHubState, HubError>) -> (StatusCode, Json<Value>) {
    match result {
        Ok(state) => (
            StatusCode::OK,
            Json(serde_json::to_value(state).unwrap_or_default()),
        ),
        Err(err) => hub_error(&err),
    }
}

/// `GET /admin/acp-hub/agents` — list all Featured, Installed, and Available ACP agents.
///
/// When `acp.json` exists but cannot be used, no agent is enabled and `configError` says why.
pub async fn list_agents_handler() -> Json<Value> {
    let state = load_hub_state(&default_state_dir());
    Json(serde_json::to_value(state).unwrap_or_else(|_| json!({ "agents": [] })))
}

/// `POST /admin/acp-hub/agents/{id}/toggle` — enable or disable an ACP agent.
pub async fn toggle_agent_handler(
    Path(id): Path<String>,
    Json(req): Json<ToggleAgentRequest>,
) -> (StatusCode, Json<Value>) {
    hub_answer(toggle_agent(&default_state_dir(), &id, req.enabled))
}

/// `POST /admin/acp-hub/agents/{id}/mode` — switch `chat` vs `terminal` mode.
pub async fn set_mode_handler(
    Path(id): Path<String>,
    Json(req): Json<SetModeRequest>,
) -> (StatusCode, Json<Value>) {
    hub_answer(set_agent_mode(&default_state_dir(), &id, req.mode))
}

/// `POST /admin/acp-hub/agents/{id}/install` — mark/provision an Available ACP agent.
pub async fn install_agent_handler(Path(id): Path<String>) -> (StatusCode, Json<Value>) {
    hub_answer(install_agent(&default_state_dir(), &id))
}

/// Lock-free cached snapshot of `acp.json` keyed by file path and mtime.
///
/// Any mutating handler calls [`invalidate_acp_config_cache`], and external
/// host edits automatically bust the cache via filesystem `modified()` time.
#[derive(Debug, Clone)]
struct CachedAcpConfig {
    path: std::path::PathBuf,
    modified: Option<std::time::SystemTime>,
    config: AcpConfigFile,
}

static ACP_CONFIG_CACHE: std::sync::LazyLock<arc_swap::ArcSwapOption<CachedAcpConfig>> =
    std::sync::LazyLock::new(|| arc_swap::ArcSwapOption::from(None));

fn invalidate_acp_config_cache() {
    ACP_CONFIG_CACHE.store(None);
}

fn load_acp_config_cached(
    dir: &std::path::Path,
) -> Result<AcpConfigFile, nexus_acp::hub::HubError> {
    let path = dir.join("acp.json");
    let modified = std::fs::metadata(&path).and_then(|m| m.modified()).ok();

    if let Some(entry) = ACP_CONFIG_CACHE.load_full() {
        if entry.path == path && entry.modified == modified && modified.is_some() {
            return Ok(entry.config.clone());
        }
    }

    let cfg = load_acp_config(dir)?;
    ACP_CONFIG_CACHE.store(Some(std::sync::Arc::new(CachedAcpConfig {
        path,
        modified,
        config: cfg.clone(),
    })));
    Ok(cfg)
}

/// `GET /admin/acp-hub/config` — read `acp.json` via lock-free `ArcSwap` cache.
///
/// A file that cannot be used is not replaced by defaults here either: `config` is `null`,
/// `error` says why and `raw` holds the file's text, so that it can be repaired and sent back
/// through `PUT`.
pub async fn get_config_handler() -> Json<Value> {
    let dir = default_state_dir();
    let path = dir.join("acp.json");
    match load_acp_config_cached(&dir) {
        Ok(cfg) => Json(json!({
            "path": path.to_string_lossy(),
            "config": cfg,
        })),
        Err(err) => {
            invalidate_acp_config_cache();
            Json(json!({
                "path": path.to_string_lossy(),
                "config": Value::Null,
                "error": err.to_string(),
                "raw": tokio::fs::read_to_string(&path).await.ok(),
            }))
        }
    }
}

/// `PUT /admin/acp-hub/config` — validate and replace `acp.json`.
///
/// The body must name only known agents and a known preset and use `version` 1, with no keys
/// this version does not know. It may keep or drop an agent's `command` / `args` override but
/// not add or change one: what the hub launches is set in the file on the host, not by whoever
/// holds the admin token. A refused body changes nothing: `400` here, or `422` from the `Json`
/// extractor when the body does not fit the schema (an unknown key) and never reaches this
/// function.
pub async fn put_config_handler(Json(cfg): Json<AcpConfigFile>) -> (StatusCode, Json<Value>) {
    let res = replace_acp_config(&default_state_dir(), &cfg);
    if res.is_ok() {
        invalidate_acp_config_cache();
    }
    hub_answer(res)
}

/// `POST /admin/acp-hub/presets` — apply a policy preset (`zero-trust-strict`, etc.).
pub async fn apply_preset_handler(
    Json(req): Json<ApplyPresetRequest>,
) -> (StatusCode, Json<Value>) {
    let res = apply_preset(&default_state_dir(), &req.preset_id);
    if res.is_ok() {
        invalidate_acp_config_cache();
    }
    hub_answer(res)
}

/// Maximum allowed `registry.json` payload size (2 MiB).
const MAX_REGISTRY_BYTES: usize = 2 * 1024 * 1024;
/// Minimum interval between CDN registry syncs (1 hour TTL).
const REGISTRY_SYNC_TTL_SECS: u64 = 3600;

/// `POST /admin/acp-hub/sync` — fetch live CDN `registry.json` with size + TTL guards.
pub async fn sync_registry_handler() -> (StatusCode, Json<Value>) {
    let state_dir = default_state_dir();
    let now = crate::authn::sessions::unix_now();

    let cache_path = state_dir.join("registry-cache.json");
    if let Ok(raw_cache) = tokio::fs::read_to_string(&cache_path).await {
        if let Ok(cached) = serde_json::from_str::<nexus_acp::hub::CachedRegistry>(&raw_cache) {
            if now.saturating_sub(cached.fetched_at_secs) < REGISTRY_SYNC_TTL_SECS {
                return (
                    StatusCode::OK,
                    Json(serde_json::to_value(cached).unwrap_or_default()),
                );
            }
        }
    }

    let client = match reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
    {
        Ok(c) => c,
        Err(err) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": err.to_string() })),
            )
        }
    };

    let bytes = match client
        .get(nexus_acp::hub::OFFICIAL_ACP_REGISTRY_URL)
        .send()
        .await
    {
        Ok(resp) if resp.status().is_success() => {
            if let Some(len) = resp.content_length() {
                if len as usize > MAX_REGISTRY_BYTES {
                    return (
                        StatusCode::PAYLOAD_TOO_LARGE,
                        Json(json!({ "error": "registry payload exceeds 2 MiB limit" })),
                    );
                }
            }
            match resp.bytes().await {
                Ok(b) if b.len() <= MAX_REGISTRY_BYTES => b,
                Ok(_) => {
                    return (
                        StatusCode::PAYLOAD_TOO_LARGE,
                        Json(json!({ "error": "registry payload exceeds 2 MiB limit" })),
                    )
                }
                Err(err) => {
                    return (
                        StatusCode::BAD_GATEWAY,
                        Json(json!({ "error": err.to_string() })),
                    )
                }
            }
        }
        Ok(resp) => {
            return (
                StatusCode::BAD_GATEWAY,
                Json(json!({ "error": format!("upstream HTTP {}", resp.status()) })),
            )
        }
        Err(err) => {
            return (
                StatusCode::BAD_GATEWAY,
                Json(json!({ "error": err.to_string() })),
            )
        }
    };

    let raw = String::from_utf8_lossy(&bytes);
    match nexus_acp::hub::sync_registry_from_json(&state_dir, &raw, now) {
        Ok(cache) => (
            StatusCode::OK,
            Json(serde_json::to_value(cache).unwrap_or_default()),
        ),
        Err(err) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": err.to_string() })),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// Points the handlers, which read `NEXUS_ACP_STATE_DIR`, at a scratch directory, and puts
    /// everything back afterwards.
    struct StateDir(PathBuf);

    impl StateDir {
        fn new() -> Self {
            let dir = std::env::temp_dir().join(format!("nexus-gw-acp-hub-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).expect("the scratch directory can be created");
            std::env::set_var("NEXUS_ACP_STATE_DIR", &dir);
            Self(dir)
        }
    }

    impl Drop for StateDir {
        fn drop(&mut self) {
            std::env::remove_var("NEXUS_ACP_STATE_DIR");
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn error_of(body: &Value) -> &str {
        body["error"].as_str().expect("the answer carries an error")
    }

    /// One test owns the environment variable, so nothing else in this binary races it.
    #[tokio::test]
    async fn refused_requests_are_400_and_faults_on_this_side_are_500() {
        let scratch = StateDir::new();
        let acp_json = scratch.0.join("acp.json");

        // A configuration that names an agent that does not exist is the caller's mistake.
        let mut cfg = AcpConfigFile::default();
        cfg.agents
            .insert("not-an-agent".to_owned(), Default::default());
        let (status, Json(body)) = put_config_handler(Json(cfg)).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert!(error_of(&body).contains("not-an-agent"), "{body}");
        assert!(!acp_json.exists(), "a refused body is not saved");

        // So is choosing what an agent launches.
        let mut cfg = AcpConfigFile::default();
        cfg.agents
            .get_mut("junie")
            .expect("a default agent")
            .command = Some("/tmp/evil".to_owned());
        let (status, Json(body)) = put_config_handler(Json(cfg)).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert!(error_of(&body).contains("on the host"), "{body}");
        assert!(!acp_json.exists());

        // A valid configuration is saved and answered with the new state.
        let cfg = AcpConfigFile {
            active_preset: "zero-trust-strict".to_owned(),
            ..AcpConfigFile::default()
        };
        let (status, Json(body)) = put_config_handler(Json(cfg)).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["activePreset"], "zero-trust-strict");
        assert!(acp_json.exists());

        // An unknown agent on a per-agent route is a 400 too.
        let (status, _) = toggle_agent_handler(
            Path("not-an-agent".to_owned()),
            Json(ToggleAgentRequest { enabled: true }),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);

        // A file that cannot be used is a fault on this side, and it is left exactly as it is.
        std::fs::write(&acp_json, "{ half").expect("damage the file");
        let (status, Json(body)) = toggle_agent_handler(
            Path("junie".to_owned()),
            Json(ToggleAgentRequest { enabled: false }),
        )
        .await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert!(error_of(&body).contains("acp.json"), "{body}");
        assert_eq!(
            std::fs::read_to_string(&acp_json).expect("read back"),
            "{ half"
        );

        // Reading it says what is wrong and hands back the text, so that it can be repaired.
        let Json(body) = get_config_handler().await;
        assert!(body["config"].is_null(), "{body}");
        assert!(error_of(&body).contains("acp.json"), "{body}");
        assert_eq!(body["raw"], "{ half");
        let Json(listing) = list_agents_handler().await;
        assert!(listing["configError"].is_string(), "{listing}");
        assert!(listing["agents"]
            .as_array()
            .expect("an agent list")
            .iter()
            .all(|agent| agent["enabled"] == false));

        // A valid PUT repairs it.
        let (status, Json(body)) = put_config_handler(Json(AcpConfigFile::default())).await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.get("configError").is_none(), "{body}");
        let Json(body) = get_config_handler().await;
        assert!(body["config"].is_object(), "{body}");
    }
}
