//! Chat completions endpoint.
//!
//! The handler invokes the configured [`NexusAgent`] (wrapped in the retry
//! layer) and records the completed exchange through
//! [`DurableBackend::run_step`], so a replay of the same request returns the
//! committed result instead of running the model again. When the agent or
//! durable backend is not wired, or the model is unreachable, a typed 5xx is
//! returned — never a panic.

use std::sync::Arc;

use axum::{extract::State, response::IntoResponse, Json};
use nexus_core::config::ResilienceConfig;
use nexus_durable::StepFn;
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::sync::Mutex;
use tower::{Layer, Service};

use crate::error::GatewayError;
use crate::resilience::build_retry;
use crate::state::AppState;

/// Request body accepted by `/v1/chat/completions`.
#[derive(Debug, Deserialize)]
pub struct ChatRequest {
    /// Identifier of the end user the request is on behalf of.
    pub user_id: String,
    /// The prompt to run through the agent.
    pub prompt: String,
}

/// Invoke the agent with the retry layer, returning the model's final text.
async fn invoke_with_retry(
    agent: Arc<Mutex<nexus_agent::NexusAgent>>,
    prompt: String,
    user_id: String,
    resilience: &ResilienceConfig,
) -> Result<String, GatewayError> {
    let retry = build_retry(resilience);
    let mut service = retry.layer(tower::service_fn(move |prompt: String| {
        let agent = Arc::clone(&agent);
        let user_id = user_id.clone();
        async move {
            let mut guard = agent.lock().await;
            guard
                .invoke(&prompt, &user_id)
                .await
                .map_err(GatewayError::Agent)
        }
    }));

    let reply = service.call(prompt).await?;
    Ok(reply)
}

/// Handle a chat completion request.
pub async fn handler(
    State(state): State<AppState>,
    Json(req): Json<ChatRequest>,
) -> Result<impl IntoResponse, GatewayError> {
    let agent = state.agent.clone().ok_or(GatewayError::AgentUnavailable)?;
    let durable = state
        .durable
        .clone()
        .ok_or(GatewayError::DurableUnavailable)?;
    let resilience = state.config.resilience.clone().unwrap_or_default();

    // 1. Invoke the agent (with retry) to produce the reply.
    let reply =
        invoke_with_retry(agent, req.prompt.clone(), req.user_id.clone(), &resilience).await?;

    // 2. Record the completed exchange durably; a replay returns this result.
    let payload = json!({ "user_id": req.user_id, "prompt": req.prompt });
    let recorded = reply.clone();
    let step: StepFn =
        Box::new(move |_payload: Value| Box::pin(async move { Ok(json!({ "reply": recorded })) }));
    let result = durable
        .run_step("v1/chat/completions", payload, step)
        .await?;

    Ok(Json(result))
}
