//! OpenAI-compatible `GET /v1/models` endpoint.
//!
//! Dynamically lists captured web-session providers from [`CaptureStore`]
//! alongside any configured API/agent models so local OpenAI clients (Hermes
//! Agent, OpenCode, etc.) can discover available zero-API-key targets.

use std::collections::BTreeSet;

use axum::{extract::State, Json};
use nexus_providers::DEFAULT_KIMI_MODEL;
use serde_json::{json, Value};

use crate::state::AppState;

/// `GET /v1/models` — OpenAI model list.
pub async fn handler(State(state): State<AppState>) -> Json<Value> {
    let mut ids = BTreeSet::<String>::new();

    if let Some(capture) = &state.capture {
        if let Ok(entries) = capture.list_metadata().await {
            for meta in entries {
                ids.insert(meta.provider.clone());
                if !meta.account_id.is_empty() && meta.account_id != "default" {
                    ids.insert(format!("{}:{}", meta.provider, meta.account_id));
                }
            }
        }
    }

    if state.provider.is_some() {
        ids.insert(DEFAULT_KIMI_MODEL.to_owned());
    }
    if state.agent.is_some() {
        ids.insert("nexus-agent".to_owned());
    }

    let data: Vec<Value> = ids
        .into_iter()
        .map(|id| {
            json!({
                "id": id,
                "object": "model",
                "created": 0,
                "owned_by": "nexus-zt",
            })
        })
        .collect();

    Json(json!({
        "object": "list",
        "data": data,
    }))
}
