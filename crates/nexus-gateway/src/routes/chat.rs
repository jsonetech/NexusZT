//! Chat completions endpoint.
//!
//! The handler produces the model reply from the configured Kimi/NVIDIA
//! provider ([`NvidiaKimiClient`]) when one is wired, otherwise from the
//! Strands [`NexusAgent`](nexus_agent::NexusAgent). The model call is wrapped in
//! the retry layer. The completed exchange is then recorded through
//! [`DurableBackend::run_step`](nexus_durable::DurableBackend::run_step), so a
//! replay of the same request returns the committed result.
//!
//! When neither a provider nor an agent is wired, when the durable backend is
//! absent, or when the upstream model is unreachable, a typed 5xx is returned —
//! never a panic.

use std::sync::Arc;

use axum::{extract::State, response::IntoResponse, Json};
use nexus_core::config::ResilienceConfig;
use nexus_durable::StepFn;
use nexus_providers::{ChatMessage, NvidiaKimiClient};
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
    /// The prompt to run through the model.
    pub prompt: String,
}

/// Invoke the Strands agent with the retry layer, returning the model's final
/// text.
async fn invoke_agent_with_retry(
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

/// Invoke the Kimi/NVIDIA provider with the retry layer, returning its reply
/// text.
async fn invoke_provider_with_retry(
    client: Arc<NvidiaKimiClient>,
    prompt: String,
    resilience: &ResilienceConfig,
) -> Result<String, GatewayError> {
    let retry = build_retry(resilience);
    let mut service = retry.layer(tower::service_fn(move |prompt: String| {
        let client = Arc::clone(&client);
        async move {
            let messages = [ChatMessage::user(&prompt)];
            client
                .chat(&messages, None)
                .await
                .map(|outcome| outcome.content)
                .map_err(GatewayError::Provider)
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
    let durable = state
        .durable
        .clone()
        .ok_or(GatewayError::DurableUnavailable)?;
    let resilience = state.config.resilience.clone().unwrap_or_default();

    // 1. Produce the reply. A configured Kimi/NVIDIA provider is preferred;
    //    otherwise fall back to the Strands agent. Either path is retried.
    let reply = if let Some(client) = state.provider.clone() {
        invoke_provider_with_retry(client, req.prompt.clone(), &resilience).await?
    } else {
        let agent = state.agent.clone().ok_or(GatewayError::AgentUnavailable)?;
        invoke_agent_with_retry(agent, req.prompt.clone(), req.user_id.clone(), &resilience).await?
    };

    // 2. Record the completed exchange durably; a replay returns this result.
    //    The model call runs above, outside the step closure, so a failed
    //    upstream call returns a typed 5xx without being committed to the
    //    durable ledger as an unknown step; the step only records a reply that
    //    was actually produced.
    let payload = json!({ "user_id": req.user_id, "prompt": req.prompt });
    let recorded = reply.clone();
    let step: StepFn =
        Box::new(move |_payload: Value| Box::pin(async move { Ok(json!({ "reply": recorded })) }));
    let result = durable
        .run_step("v1/chat/completions", payload, step)
        .await?;

    Ok(Json(result))
}
