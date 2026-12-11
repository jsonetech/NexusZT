//! Native ACP Hub HTTP endpoints (`/admin/acp-hub/*`).

use axum::extract::Path;
use axum::http::StatusCode;
use axum::Json;
use nexus_acp::hub::{
    apply_preset, default_state_dir, install_agent, load_acp_config, load_hub_state,
    save_acp_config, set_agent_mode, toggle_agent, AcpConfigFile, AgentMode,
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

/// `GET /admin/acp-hub/agents` — list all Featured, Installed, and Available ACP agents.
pub async fn list_agents_handler() -> Json<Value> {
    let state = load_hub_state(&default_state_dir());
    Json(serde_json::to_value(state).unwrap_or_else(|_| json!({ "agents": [] })))
}

/// `POST /admin/acp-hub/agents/{id}/toggle` — enable or disable an ACP agent.
pub async fn toggle_agent_handler(
    Path(id): Path<String>,
    Json(req): Json<ToggleAgentRequest>,
) -> (StatusCode, Json<Value>) {
    match toggle_agent(&default_state_dir(), &id, req.enabled) {
        Ok(state) => (
            StatusCode::OK,
            Json(serde_json::to_value(state).unwrap_or_default()),
        ),
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": err.to_string() })),
        ),
    }
}

/// `POST /admin/acp-hub/agents/{id}/mode` — switch `chat` vs `terminal` mode.
pub async fn set_mode_handler(
    Path(id): Path<String>,
    Json(req): Json<SetModeRequest>,
) -> (StatusCode, Json<Value>) {
    match set_agent_mode(&default_state_dir(), &id, req.mode) {
        Ok(state) => (
            StatusCode::OK,
            Json(serde_json::to_value(state).unwrap_or_default()),
        ),
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": err.to_string() })),
        ),
    }
}

/// `POST /admin/acp-hub/agents/{id}/install` — mark/provision an Available ACP agent.
pub async fn install_agent_handler(Path(id): Path<String>) -> (StatusCode, Json<Value>) {
    match install_agent(&default_state_dir(), &id) {
        Ok(state) => (
            StatusCode::OK,
            Json(serde_json::to_value(state).unwrap_or_default()),
        ),
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": err.to_string() })),
        ),
    }
}

/// `GET /admin/acp-hub/config` — read raw `acp.json`.
pub async fn get_config_handler() -> Json<Value> {
    let dir = default_state_dir();
    let cfg = load_acp_config(&dir);
    Json(json!({
        "path": dir.join("acp.json").to_string_lossy(),
        "config": cfg,
    }))
}

/// `PUT /admin/acp-hub/config` — validate and save raw `acp.json`.
pub async fn put_config_handler(Json(cfg): Json<AcpConfigFile>) -> (StatusCode, Json<Value>) {
    let dir = default_state_dir();
    match save_acp_config(&dir, &cfg) {
        Ok(()) => (
            StatusCode::OK,
            Json(serde_json::to_value(load_hub_state(&dir)).unwrap_or_default()),
        ),
        Err(err) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": err.to_string() })),
        ),
    }
}

/// `POST /admin/acp-hub/presets` — apply a policy preset (`zero-trust-strict`, etc.).
pub async fn apply_preset_handler(
    Json(req): Json<ApplyPresetRequest>,
) -> (StatusCode, Json<Value>) {
    match apply_preset(&default_state_dir(), &req.preset_id) {
        Ok(state) => (
            StatusCode::OK,
            Json(serde_json::to_value(state).unwrap_or_default()),
        ),
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": err.to_string() })),
        ),
    }
}

/// Maximum allowed `registry.json` payload size (2 MiB).
const MAX_REGISTRY_BYTES: usize = 2 * 1024 * 1024;
/// Minimum interval between CDN registry syncs (1 hour TTL).
const REGISTRY_SYNC_TTL_SECS: u64 = 3600;

/// `POST /admin/acp-hub/sync` — fetch live CDN `registry.json` with size + TTL guards.
pub async fn sync_registry_handler() -> (StatusCode, Json<Value>) {
    let state_dir = default_state_dir();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());

    let cache_path = state_dir.join("registry-cache.json");
    if let Ok(raw_cache) = std::fs::read_to_string(&cache_path) {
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
