//! OpenAI-compatible `GET /v1/models` endpoint.
//!
//! Lists the models `/v1/chat/completions` can actually serve: the configured
//! upstream provider and the agent engine. ACP Hub agents are not listed: they
//! run in the user's editor over ACP, and a chat request naming one was answered
//! by whichever default backend was configured instead. `GET /admin/acp-hub/agents`
//! lists them.

use std::collections::BTreeSet;

use axum::{extract::State, Json};
use nexus_providers::DEFAULT_KIMI_MODEL;
use serde_json::{json, Value};

use crate::routes::chat::AGENT_MODEL;
use crate::state::AppState;

/// `GET /v1/models` — OpenAI model list.
pub async fn handler(State(state): State<AppState>) -> Json<Value> {
    let mut ids = BTreeSet::<String>::new();

    if state.provider.is_some() {
        ids.insert(DEFAULT_KIMI_MODEL.to_owned());
    }
    if state.agent.is_some() {
        ids.insert(AGENT_MODEL.to_owned());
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
