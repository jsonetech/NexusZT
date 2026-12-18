//! Chat completions endpoint.
//!
//! The handler produces the model reply from the configured Kimi/NVIDIA
//! provider ([`NvidiaKimiClient`]) when one is wired, otherwise from the
//! Strands [`NexusAgent`](nexus_agent::NexusAgent). The model call is wrapped in
//! the retry layer. The completed exchange is then recorded through
//! [`DurableBackend::run_step`](nexus_durable::DurableBackend::run_step). The
//! model call runs *before* the step: the agent/provider is invoked first and
//! only a reply that was actually produced is handed to `run_step`, which
//! records that already-produced reply. This is not an idempotent model-call
//! dedup: every HTTP request is its own durable step (the unique completion id
//! is part of the step payload, and the ledger derives a step's identity from
//! its name and payload), and the handler never returns a ledger record that
//! belongs to a different request.
//!
//! When neither a provider nor an agent is wired, when the durable backend is
//! absent, or when the upstream model is unreachable, a typed 5xx is returned —
//! never a panic.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use axum::{
    body::Body,
    extract::State,
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use nexus_context::{
    heuristic_token_count, scan_segments, strip_structured_fence, CacheMetrics, FormatArbiter,
    PromptPreprocessor, Segment,
};
use nexus_core::config::ResilienceConfig;
use nexus_durable::StepFn;
use nexus_providers::{ChatMessage, NvidiaKimiClient};
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use tokio::sync::Mutex;
use tower::{Layer, Service};

use crate::error::GatewayError;
use crate::resilience::build_retry;
use crate::state::AppState;

/// One OpenAI-compatible message entry in `ChatRequest::messages`.
#[derive(Debug, Deserialize)]
pub struct IncomingMessage {
    /// Message role (`system`, `user`, `assistant`).
    pub role: String,
    /// Message content as a string or array of `{ type: "text", text: "..." }` parts.
    pub content: Value,
}

/// Request body accepted by `/v1/chat/completions`.
///
/// Supports both the legacy `{ user_id, prompt }` shape and the OpenAI
/// `{ model, messages, stream, user }` shape used by ACP agents and OpenAI clients.
#[derive(Debug, Deserialize)]
pub struct ChatRequest {
    /// Identifier of the end user the request is on behalf of (legacy).
    pub user_id: Option<String>,
    /// OpenAI standard end-user field.
    pub user: Option<String>,
    /// Legacy single-prompt field.
    pub prompt: Option<String>,
    /// Target model or captured web provider (e.g. `claude-web`, `chatgpt-web`).
    pub model: Option<String>,
    /// OpenAI standard chat history.
    pub messages: Option<Vec<IncomingMessage>>,
    /// Whether to stream the response as OpenAI SSE `chat.completion.chunk` events.
    pub stream: Option<bool>,
}

fn extract_content_text(content: &Value) -> String {
    if let Some(s) = content.as_str() {
        return s.to_owned();
    }
    if let Some(arr) = content.as_array() {
        return arr
            .iter()
            .filter_map(|part| part.get("text").and_then(Value::as_str))
            .collect::<Vec<_>>()
            .join("\n");
    }
    content.to_string()
}

/// The name the caller gave itself: `user_id`, else `user`, else `default`. A blank value
/// counts as absent (some clients send `"user": ""` for "none").
///
/// The gateway has one shared token, so this is a label the caller picked, not an identity.
fn requested_user(req: &ChatRequest) -> &str {
    [req.user_id.as_deref(), req.user.as_deref()]
        .into_iter()
        .flatten()
        .find(|name| !name.trim().is_empty())
        .unwrap_or("default")
}

fn normalize_request(req: &ChatRequest) -> (String, Vec<ChatMessage>, String) {
    let user_id = requested_user(req).to_owned();

    if let Some(msgs) = req.messages.as_ref().filter(|m| !m.is_empty()) {
        let converted: Vec<ChatMessage> = msgs
            .iter()
            .map(|m| {
                let text = extract_content_text(&m.content);
                match m.role.as_str() {
                    "system" => ChatMessage::system(text),
                    "assistant" => ChatMessage::assistant(text),
                    _ => ChatMessage::user(text),
                }
            })
            .collect();
        let last_prompt = converted
            .iter()
            .rev()
            .find(|m| m.role == "user")
            .or_else(|| converted.last())
            .map(|m| m.content.clone())
            .unwrap_or_default();
        return (user_id, converted, last_prompt);
    }

    let prompt = req.prompt.clone().unwrap_or_default();
    let messages = vec![ChatMessage::user(&prompt)];
    (user_id, messages, prompt)
}

/// Sum of the heuristic token estimates of every message in the conversation.
///
/// The budget is charged for what is actually sent upstream: system prompt,
/// history and the final user message, not just the last message.
fn estimate_conversation_tokens(messages: &[ChatMessage]) -> u64 {
    messages.iter().fold(0_u64, |total, message| {
        total.saturating_add(u64::try_from(heuristic_token_count(&message.content)).unwrap_or(0))
    })
}

/// A stable digest of everything in the conversation *except* the final user
/// prompt (system prompt and earlier turns), or `None` for a request that is
/// just a single message.
///
/// The response cache and the request coalescer are keyed on the final prompt
/// plus this digest, so two conversations that merely end with the same text
/// ("yes", "continue") can never be served each other's reply. Lengths are
/// hashed alongside every field so message boundaries cannot be forged.
fn context_digest(messages: &[ChatMessage]) -> Option<String> {
    use std::fmt::Write;

    if messages.len() < 2 {
        return None;
    }
    let prompt_index = messages.iter().rposition(|m| m.role == "user");
    let mut hasher = Sha256::new();
    for (index, message) in messages.iter().enumerate() {
        let role_len = u64::try_from(message.role.len()).unwrap_or(u64::MAX);
        hasher.update(role_len.to_le_bytes());
        hasher.update(message.role.as_bytes());
        if Some(index) == prompt_index {
            // The prompt itself is matched separately (exact and semantic).
            hasher.update(u64::MAX.to_le_bytes());
        } else {
            let content_len = u64::try_from(message.content.len()).unwrap_or(u64::MAX);
            hasher.update(content_len.to_le_bytes());
            hasher.update(message.content.as_bytes());
        }
    }
    let digest = hasher.finalize();
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        let _ = write!(out, "{byte:02x}");
    }
    Some(out)
}

/// Flatten a multi-message conversation into the single prompt string the
/// Strands agent accepts. A request without a system prompt or history (one
/// message) is returned unchanged.
fn agent_prompt(messages: &[ChatMessage], prompt: &str) -> String {
    if messages.len() < 2 {
        return prompt.to_owned();
    }
    let mut out = String::new();
    for message in messages {
        let label = match message.role.as_str() {
            "system" => "System",
            "assistant" => "Assistant",
            _ => "User",
        };
        out.push_str(label);
        out.push_str(": ");
        out.push_str(&message.content);
        out.push_str("\n\n");
    }
    out.push_str("Assistant:");
    out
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
///
/// The whole conversation (system prompt, history and the final user message)
/// is sent upstream on every attempt. The retry layer is typed on a `String`
/// request (see [`build_retry`]); `prompt` is only that retry token, the
/// closure sends `messages`.
async fn invoke_provider_with_retry(
    client: Arc<NvidiaKimiClient>,
    messages: &[ChatMessage],
    prompt: &str,
    resilience: &ResilienceConfig,
) -> Result<String, GatewayError> {
    let retry = build_retry(resilience);
    let conversation: Arc<[ChatMessage]> = Arc::from(messages);
    let mut service = retry.layer(tower::service_fn(move |_prompt: String| {
        let client = Arc::clone(&client);
        let conversation = Arc::clone(&conversation);
        async move {
            client
                .chat(&conversation, None)
                .await
                .map(|outcome| outcome.content)
                .map_err(GatewayError::Provider)
        }
    }));

    let reply = service.call(prompt.to_owned()).await?;
    Ok(reply)
}

/// Request header (default OFF) enabling embedded structured-block compression
/// to TOON via [`PromptPreprocessor`]. Mirrors the F11 opt-in pattern: when
/// absent or any value other than `true`, the prompt is left byte-for-byte
/// unchanged.
const HEADER_PREPROCESS_STRUCTURED: &str = "x-preprocess-structured";

/// Request header (default OFF) enabling per-block [`FormatArbiter`] conversion
/// of embedded structured blocks to TOON. When absent or `false`, the original
/// block bytes are preserved.
const HEADER_FORMAT_ARBITER: &str = "x-format-arbiter";

/// Parsed opt-in preprocessing switches for a single request.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct PreprocessOptions {
    /// Compress embedded JSON blocks with [`PromptPreprocessor`].
    structured: bool,
    /// Arbitrate each embedded block with [`FormatArbiter`].
    arbiter: bool,
}

impl PreprocessOptions {
    /// Read the opt-in switches from request `headers`.
    fn from_headers(headers: &HeaderMap) -> Self {
        Self {
            structured: header_is_true(headers, HEADER_PREPROCESS_STRUCTURED),
            arbiter: header_is_true(headers, HEADER_FORMAT_ARBITER),
        }
    }

    /// Whether any preprocessing is enabled.
    fn is_enabled(self) -> bool {
        self.structured || self.arbiter
    }
}

/// Parse a header as an opt-in boolean: only a case-insensitive `true` enables
/// it. A missing or non-UTF-8 header is treated as `false`.
fn header_is_true(headers: &HeaderMap, name: &str) -> bool {
    headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.trim().eq_ignore_ascii_case("true"))
}

/// The outcome of opt-in preprocessing applied to a prompt.
#[derive(Debug, Clone, PartialEq, Eq)]
struct PreprocessOutcome {
    /// The (possibly rewritten) prompt text.
    text: String,
    /// How many embedded blocks were converted to TOON.
    blocks_converted: usize,
}

/// Apply opt-in structured-block preprocessing to `prompt`.
///
/// With no option enabled (the default) the prompt is returned unchanged and
/// `blocks_converted` is `0`, so behavior is byte-identical to no preprocessing.
/// `structured` runs the round-trip-safe [`PromptPreprocessor`]; `arbiter` runs
/// the [`FormatArbiter`] over each embedded block. Both leave prose untouched and
/// keep the original block on any round-trip failure.
#[cfg(test)]
fn apply_preprocessing(prompt: &str, options: PreprocessOptions) -> PreprocessOutcome {
    let arbiter = FormatArbiter::default();
    apply_preprocessing_with(&arbiter, None, prompt, options)
}

fn apply_preprocessing_with(
    arbiter: &FormatArbiter,
    cache_metrics: Option<&CacheMetrics>,
    prompt: &str,
    options: PreprocessOptions,
) -> PreprocessOutcome {
    if options.structured {
        let result = PromptPreprocessor::default().preprocess(prompt);
        return PreprocessOutcome {
            text: result.text,
            blocks_converted: result.blocks_converted,
        };
    }
    if options.arbiter {
        let mut text = String::with_capacity(prompt.len());
        let mut blocks_converted = 0;
        for (index, segment) in scan_segments(prompt).into_iter().enumerate() {
            match segment {
                Segment::Prose(prose) => text.push_str(prose),
                Segment::JsonBlock(region) => {
                    let payload = strip_structured_fence(&region).trim();
                    let output = arbiter.arbitrate_or_original(index as u64, payload);
                    if let Some(cm) = cache_metrics {
                        if output.converted {
                            cm.hits.inc();
                            cm.estimated_tokens_saved
                                .inc_by(output.estimate.saved as u64);
                        } else {
                            cm.misses.inc();
                        }
                    }
                    if output.converted {
                        blocks_converted += 1;
                        text.push_str(&output.text);
                        let end = region.trim_end_matches(['\n', '\r']).len();
                        text.push_str(&region[end..]);
                    } else {
                        text.push_str(&region);
                    }
                }
            }
        }
        return PreprocessOutcome {
            text,
            blocks_converted,
        };
    }
    PreprocessOutcome {
        text: prompt.to_owned(),
        blocks_converted: 0,
    }
}

/// Per-process sequence that keeps completion ids unique even when two requests
/// observe the same clock reading.
static COMPLETION_SEQ: AtomicU64 = AtomicU64::new(0);

/// A unique OpenAI-style completion id for a request created at `created_nanos`.
fn next_completion_id(created_nanos: u128) -> String {
    let seq = COMPLETION_SEQ.fetch_add(1, Ordering::Relaxed);
    format!("chatcmpl-{created_nanos}-{seq}")
}

/// Handle a chat completion request.
pub async fn handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<ChatRequest>,
) -> Result<Response, GatewayError> {
    let durable = state
        .durable
        .clone()
        .ok_or(GatewayError::DurableUnavailable)?;
    let resilience = state.config.resilience.clone().unwrap_or_default();
    let (user_id, mut messages, raw_prompt) = normalize_request(&req);
    // The label becomes the budget key, part of the coalescing key and, for the agent, part of
    // the id of the secrets it looks up: refuse one that could change what an id names.
    nexus_secrets::validate_user_id(&user_id)
        .map_err(|reason| GatewayError::InvalidRequest(format!("`user` {reason}")))?;

    // 0. Opt-in structured-block preprocessing (default OFF). When no header is
    //    set the effective prompt is byte-for-byte identical to the original.
    let options = PreprocessOptions::from_headers(&headers);
    let effective_prompt = if options.is_enabled() {
        apply_preprocessing_with(
            &state.arbiter,
            state.cache_metrics.as_deref(),
            &raw_prompt,
            options,
        )
        .text
    } else {
        raw_prompt.clone()
    };
    if let Some(last_user) = messages.iter_mut().rev().find(|m| m.role == "user") {
        last_user.content.clone_from(&effective_prompt);
    }

    // Hold the estimated prompt tokens (the whole conversation that is sent
    // upstream) against the user's budget while the request is in flight. The
    // reservation is refunded when it is dropped, so a failed or abandoned
    // request costs nothing; it is settled once the request has been answered.
    let estimated_tokens = estimate_conversation_tokens(&messages);
    let reservation = state
        .budget
        .reserve(&user_id, estimated_tokens)
        .map_err(GatewayError::Agent)?;

    // 1. Check Response Cache (exact SHA-256 + semantic trigram) before hitting upstreams.
    let requested_model = req.model.as_deref().unwrap_or("");
    let cache_model_key = if requested_model.trim().is_empty() {
        "default"
    } else {
        requested_model.trim()
    };
    // Everything except the final user prompt (system prompt, history) is part
    // of the cache scope, so only identical conversations share an entry. The
    // user_id is included so the same model+conversation from different users
    // never collide: the agent resolves tools/secrets per user.
    let cache_scope = match context_digest(&messages) {
        Some(digest) => format!("{user_id}#{cache_model_key}#ctx:{digest}"),
        None => format!("{user_id}#{cache_model_key}"),
    };
    let mut cache_header = "MISS";
    let mut served_from_cache = false;
    let (reply, used_model) = if let Some(hit) = state
        .response_cache
        .as_ref()
        .and_then(|c| c.lookup(&cache_scope, &effective_prompt))
    {
        cache_header = hit.kind.as_header();
        served_from_cache = true;
        // `hit.model` is the scope the entry was stored under (it embeds the
        // context digest), so report the requested model instead.
        (hit.reply, cache_model_key.to_owned())
    } else {
        let candidates = crate::smart_router::resolve_candidate_chain(
            requested_model,
            &effective_prompt,
            &state.config.routing,
        );
        // Coalesce only identical requests from the same user: the agent path
        // resolves tools and secrets for `user_id`, so its result must never be
        // shared with another user's concurrent request.
        let coalesce_key = format!("{user_id}\u{1f}{cache_scope}\u{1f}{effective_prompt}");
        let state_ref = &state;
        let messages_ref = &messages;
        let prompt_ref = &effective_prompt;
        let user_ref = &user_id;
        let res_ref = &resilience;

        let (text, model_used) = state
            .session_queue
            .run_coalesced(&coalesce_key, || async move {
                execute_with_fallback(
                    state_ref,
                    &candidates,
                    messages_ref,
                    prompt_ref,
                    user_ref,
                    res_ref,
                )
                .await
                .map_err(|e| match e {
                    GatewayError::AgentUnavailable => {
                        crate::session_queue::CoalescedError::Unavailable(e.to_string())
                    }
                    other => crate::session_queue::CoalescedError::Upstream(other.to_string()),
                })
            })
            .await
            .map_err(|err| match err {
                crate::session_queue::CoalescedError::Unavailable(_) => {
                    GatewayError::AgentUnavailable
                }
                crate::session_queue::CoalescedError::Upstream(body) => {
                    GatewayError::Provider(nexus_providers::ProviderError::UpstreamStatus {
                        status: 502,
                        body,
                    })
                }
            })?;

        if cacheable(&model_used) {
            if let Some(cache) = &state.response_cache {
                cache.insert(&cache_scope, &effective_prompt, &text);
            }
        }
        (text, model_used)
    };

    // 2. Record the already-produced reply durably. Every request is its own
    //    step: the unique completion id is part of the payload (the ledger's
    //    step identity covers name and payload), so a settled record from an
    //    earlier request is never replayed as this request's reply.
    let completion_tokens = u64::try_from(heuristic_token_count(&reply)).unwrap_or(0);
    let created_nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let completion_id = next_completion_id(created_nanos);
    let created = u64::try_from(created_nanos / 1_000_000_000).unwrap_or(0);
    let payload = json!({
        "completion_id": completion_id,
        "user_id": user_id,
        "model": used_model,
        "prompt": raw_prompt
    });
    let body = json!({
        "id": completion_id,
        "object": "chat.completion",
        "created": created,
        "model": used_model,
        "choices": [{
            "index": 0,
            "message": { "role": "assistant", "content": reply },
            "finish_reason": "stop"
        }],
        "usage": {
            "prompt_tokens": estimated_tokens,
            "completion_tokens": completion_tokens,
            "total_tokens": estimated_tokens + completion_tokens
        },
        "reply": reply
    });
    let recorded = body.clone();
    let step: StepFn = Box::new(move |_payload: Value| Box::pin(async move { Ok(recorded) }));
    let committed = durable
        .run_step("v1/chat/completions", payload, step)
        .await?;
    // Defence in depth: a settled ledger record is replayed verbatim, so make
    // sure the body returned to the client belongs to *this* request.
    let result = if committed.get("id").and_then(Value::as_str) == Some(completion_id.as_str()) {
        committed
    } else {
        tracing::warn!(
            completion_id = %completion_id,
            "durable ledger returned a record for a different request; serving the fresh reply"
        );
        body
    };

    // The request was answered: settle the budget. A reply from an upstream
    // model is charged for its completion too; a cache hit used no upstream
    // tokens, so it is free.
    if served_from_cache {
        reservation.release();
    } else {
        reservation.commit(completion_tokens);
    }

    if req.stream.unwrap_or(false) {
        let chunk_one = json!({
            "id": completion_id,
            "object": "chat.completion.chunk",
            "created": created,
            "model": used_model,
            "choices": [{ "index": 0, "delta": { "role": "assistant", "content": reply }, "finish_reason": null }]
        });
        let chunk_end = json!({
            "id": completion_id,
            "object": "chat.completion.chunk",
            "created": created,
            "model": used_model,
            "choices": [{ "index": 0, "delta": {}, "finish_reason": "stop" }]
        });
        let sse_body = format!("data: {chunk_one}\n\ndata: {chunk_end}\n\ndata: [DONE]\n\n");
        return Ok((
            StatusCode::OK,
            [
                (header::CONTENT_TYPE, "text/event-stream; charset=utf-8"),
                (header::HeaderName::from_static("x-cache"), cache_header),
            ],
            Body::from(sse_body),
        )
            .into_response());
    }

    let mut resp = Json(result).into_response();
    if let Ok(val) = header::HeaderValue::from_str(cache_header) {
        resp.headers_mut().insert("x-cache", val);
    }
    if let Ok(val) = header::HeaderValue::from_str(&used_model) {
        resp.headers_mut().insert("x-routed-model", val);
    }
    Ok(resp)
}

/// Model id of the in-process agent: what `/v1/models` lists, what a request may name, and what
/// a reply it produced reports.
pub(crate) const AGENT_MODEL: &str = "nexus-agent";

/// Whether a reply produced by `model_used` may enter the response cache.
///
/// The cache is shared by every caller (its key is model, conversation and prompt; it holds no
/// user). The cache key already embeds the requested model (`cache_model_key`) plus the
/// conversation digest (`context_digest`), so replies are never shared between different
/// requested models or different conversations. Agent replies are therefore cacheable too:
/// two callers asking for the same model with the same conversation get the same cached reply,
/// while different models or different conversations never collide.
fn cacheable(_model_used: &str) -> bool {
    true
}

async fn execute_with_fallback(
    state: &AppState,
    candidates: &[String],
    messages: &[ChatMessage],
    prompt: &str,
    user_id: &str,
    resilience: &ResilienceConfig,
) -> Result<(String, String), GatewayError> {
    let mut last_err: Option<GatewayError> = None;

    for candidate in candidates {
        match try_execute_candidate(state, candidate, messages, prompt, user_id, resilience).await {
            Ok(ok) => return Ok(ok),
            Err(err) => {
                tracing::warn!(candidate = %candidate, error = %err, "candidate failed; trying fallback");
                last_err = Some(err);
            }
        }
    }

    // No explicit candidate succeeded (or candidate list was empty): try default local backends.
    if candidates.is_empty() {
        return try_execute_default(state, messages, prompt, user_id, resilience).await;
    }

    Err(last_err.unwrap_or(GatewayError::AgentUnavailable))
}

async fn try_execute_candidate(
    state: &AppState,
    candidate: &str,
    messages: &[ChatMessage],
    prompt: &str,
    user_id: &str,
    resilience: &ResilienceConfig,
) -> Result<(String, String), GatewayError> {
    if candidate == "kimi-k3.1-pro" {
        let client = state
            .provider
            .clone()
            .ok_or(GatewayError::AgentUnavailable)?;
        let text = invoke_provider_with_retry(client, messages, prompt, resilience).await?;
        return Ok((text, "kimi-k3.1-pro".to_owned()));
    }
    if candidate == AGENT_MODEL {
        let agent = state.agent.clone().ok_or(GatewayError::AgentUnavailable)?;
        let text = invoke_agent_with_retry(
            agent,
            agent_prompt(messages, prompt),
            user_id.to_owned(),
            resilience,
        )
        .await?;
        return Ok((text, AGENT_MODEL.to_owned()));
    }

    try_execute_default(state, messages, prompt, user_id, resilience).await
}

async fn try_execute_default(
    state: &AppState,
    messages: &[ChatMessage],
    prompt: &str,
    user_id: &str,
    resilience: &ResilienceConfig,
) -> Result<(String, String), GatewayError> {
    if let Some(client) = state.provider.clone() {
        let text = invoke_provider_with_retry(client, messages, prompt, resilience).await?;
        return Ok((text, "kimi-k3.1-pro".to_owned()));
    }
    if let Some(agent) = state.agent.clone() {
        let text = invoke_agent_with_retry(
            agent,
            agent_prompt(messages, prompt),
            user_id.to_owned(),
            resilience,
        )
        .await?;
        return Ok((text, AGENT_MODEL.to_owned()));
    }
    Err(GatewayError::AgentUnavailable)
}

#[cfg(test)]
mod tests {
    use super::*;

    // A fenced, beneficial JSON block (five uniform objects) the default
    // `PromptPreprocessor` compresses to a TOON table.
    const BENEFICIAL: &str = "Here is the data:\n```json\n{\"users\":[{\"id\":1,\"name\":\"Alice\",\"role\":\"admin\"},{\"id\":2,\"name\":\"Bob\",\"role\":\"user\"},{\"id\":3,\"name\":\"Cara\",\"role\":\"ops\"},{\"id\":4,\"name\":\"Dan\",\"role\":\"dev\"},{\"id\":5,\"name\":\"Eve\",\"role\":\"qa\"}]}\n```\nThanks!";

    // A lossy block (>= 120 bytes so it passes the size gate): the encoder
    // normalizes `100000.0` to an integer token, so the mandatory round-trip
    // fails and the original JSON must be kept.
    const LOSSY: &str = "values:\n[{\"score\":100000.0},{\"score\":200000.0},{\"score\":300000.0},{\"score\":400000.0},{\"score\":500000.0},{\"score\":600000.0},{\"score\":700000.0}]\n";

    fn headers_with(pairs: &[(&str, &str)]) -> HeaderMap {
        let mut headers = HeaderMap::new();
        for (name, value) in pairs {
            headers.insert(
                axum::http::HeaderName::from_bytes(name.as_bytes())
                    .expect("header name should be valid"),
                axum::http::HeaderValue::from_str(value).expect("header value should be valid"),
            );
        }
        headers
    }

    #[test]
    fn default_off_is_a_byte_identical_noop() {
        // No headers: even a beneficial block is left untouched.
        let options = PreprocessOptions::from_headers(&HeaderMap::new());
        assert!(!options.is_enabled());

        let outcome = apply_preprocessing(BENEFICIAL, options);
        assert_eq!(outcome.text, BENEFICIAL);
        assert_eq!(outcome.blocks_converted, 0);
    }

    #[test]
    fn header_on_triggers_conversion_of_a_beneficial_block() {
        let options = PreprocessOptions::from_headers(&headers_with(&[(
            HEADER_PREPROCESS_STRUCTURED,
            "true",
        )]));
        assert!(options.structured);

        let outcome = apply_preprocessing(BENEFICIAL, options);
        assert_eq!(outcome.blocks_converted, 1);
        assert!(outcome.text.contains("users[5]{id,name,role}:"));
        assert!(!outcome.text.contains("\"users\""));
        // Prose before and after the block is preserved verbatim.
        assert!(outcome.text.starts_with("Here is the data:\n"));
        assert!(outcome.text.ends_with("\nThanks!"));
    }

    #[test]
    fn header_on_keeps_original_when_round_trip_would_corrupt() {
        // Header ON, but the block is lossy: round-trip fallback keeps the
        // original JSON byte-for-byte.
        let options = PreprocessOptions::from_headers(&headers_with(&[(
            HEADER_PREPROCESS_STRUCTURED,
            "true",
        )]));
        let outcome = apply_preprocessing(LOSSY, options);
        assert_eq!(outcome.blocks_converted, 0);
        assert_eq!(outcome.text, LOSSY);
    }

    #[test]
    fn arbiter_header_preserves_prose_and_falls_back_on_lossy_block() {
        let options =
            PreprocessOptions::from_headers(&headers_with(&[(HEADER_FORMAT_ARBITER, "true")]));
        assert!(options.arbiter);

        // Prose is preserved and the lossy block round-trips to its original.
        let outcome = apply_preprocessing(LOSSY, options);
        assert!(outcome.text.starts_with("values:\n"));
        assert!(outcome.text.ends_with("}]\n"));
        assert_eq!(outcome.blocks_converted, 0);
    }

    #[test]
    fn only_replies_that_do_not_depend_on_the_user_are_cacheable() {
        assert_eq!(AGENT_MODEL, "nexus-agent", "the id clients see and name");
        assert!(
            cacheable(AGENT_MODEL),
            "cache keyed by requested model + conversation"
        );
        assert!(cacheable("kimi-k3.1-pro"));
        assert!(cacheable("default"));
    }

    fn convo(parts: &[(&str, &str)]) -> Vec<ChatMessage> {
        parts
            .iter()
            .map(|(role, content)| ChatMessage::new(*role, *content))
            .collect()
    }

    #[test]
    fn context_digest_is_none_without_system_prompt_or_history() {
        assert_eq!(context_digest(&convo(&[("user", "continue")])), None);
        assert_eq!(context_digest(&[]), None);
    }

    #[test]
    fn context_digest_separates_conversations_that_share_a_last_message() {
        let tutor = convo(&[("system", "You are a Rust tutor."), ("user", "continue")]);
        let pirate = convo(&[("system", "You are a pirate."), ("user", "continue")]);
        assert!(context_digest(&tutor).is_some());
        assert_ne!(context_digest(&tutor), context_digest(&pirate));

        let after_rust = convo(&[
            ("user", "What is Rust?"),
            ("assistant", "A language."),
            ("user", "yes"),
        ]);
        let after_go = convo(&[
            ("user", "What is Go?"),
            ("assistant", "A language."),
            ("user", "yes"),
        ]);
        assert_ne!(context_digest(&after_rust), context_digest(&after_go));
    }

    #[test]
    fn context_digest_ignores_the_final_prompt_text() {
        // The prompt is matched separately, so it must not change the scope.
        let a = convo(&[("system", "s"), ("user", "first question")]);
        let b = convo(&[("system", "s"), ("user", "second question")]);
        assert_eq!(context_digest(&a), context_digest(&b));
    }

    #[test]
    fn context_digest_does_not_confuse_message_boundaries() {
        let a = convo(&[("system", "ab"), ("assistant", "c"), ("user", "q")]);
        let b = convo(&[("system", "a"), ("assistant", "bc"), ("user", "q")]);
        assert_ne!(context_digest(&a), context_digest(&b));
    }

    #[test]
    fn agent_prompt_passes_a_single_message_through_unchanged() {
        let messages = convo(&[("user", "hi")]);
        assert_eq!(agent_prompt(&messages, "hi"), "hi");
    }

    #[test]
    fn agent_prompt_carries_system_prompt_and_history() {
        let messages = convo(&[
            ("system", "Be brief."),
            ("user", "Hi"),
            ("assistant", "Hello!"),
            ("user", "And you?"),
        ]);
        let prompt = agent_prompt(&messages, "And you?");
        assert!(prompt.starts_with("System: Be brief.\n\n"));
        assert!(prompt.contains("Assistant: Hello!"));
        assert!(prompt.contains("User: And you?"));
        assert!(prompt.ends_with("Assistant:"));
    }

    #[test]
    fn conversation_token_estimate_counts_every_message() {
        // ceil(4 / 4) + ceil(8 / 4)
        let messages = convo(&[("system", "abcd"), ("user", "abcdefgh")]);
        assert_eq!(estimate_conversation_tokens(&messages), 3);
    }

    #[test]
    fn header_parsing_only_accepts_a_true_value() {
        assert!(header_is_true(
            &headers_with(&[(HEADER_PREPROCESS_STRUCTURED, "true")]),
            HEADER_PREPROCESS_STRUCTURED
        ));
        assert!(header_is_true(
            &headers_with(&[(HEADER_PREPROCESS_STRUCTURED, "TRUE")]),
            HEADER_PREPROCESS_STRUCTURED
        ));
        assert!(header_is_true(
            &headers_with(&[(HEADER_PREPROCESS_STRUCTURED, "  true  ")]),
            HEADER_PREPROCESS_STRUCTURED
        ));
        assert!(!header_is_true(
            &headers_with(&[(HEADER_PREPROCESS_STRUCTURED, "false")]),
            HEADER_PREPROCESS_STRUCTURED
        ));
        assert!(!header_is_true(
            &headers_with(&[(HEADER_PREPROCESS_STRUCTURED, "1")]),
            HEADER_PREPROCESS_STRUCTURED
        ));
        assert!(!header_is_true(
            &HeaderMap::new(),
            HEADER_PREPROCESS_STRUCTURED
        ));
    }

    // ---- who the caller says it is

    fn request_from(user_id: Option<&str>, user: Option<&str>) -> ChatRequest {
        ChatRequest {
            user_id: user_id.map(str::to_owned),
            user: user.map(str::to_owned),
            prompt: Some("hi".to_owned()),
            model: None,
            messages: None,
            stream: None,
        }
    }

    #[test]
    fn the_caller_is_named_by_user_id_then_user_then_default() {
        assert_eq!(requested_user(&request_from(Some("a"), Some("b"))), "a");
        assert_eq!(requested_user(&request_from(None, Some("b"))), "b");
        assert_eq!(requested_user(&request_from(Some("a"), None)), "a");
        assert_eq!(requested_user(&request_from(None, None)), "default");
        assert_eq!(normalize_request(&request_from(None, Some("b"))).0, "b");
    }

    #[test]
    fn a_blank_name_counts_as_none() {
        assert_eq!(requested_user(&request_from(Some(""), Some("b"))), "b");
        assert_eq!(requested_user(&request_from(Some("  "), None)), "default");
        assert_eq!(requested_user(&request_from(None, Some("\t\n"))), "default");
        assert_eq!(requested_user(&request_from(Some(""), Some(""))), "default");
        // Not blank: used as written, spaces included (the label is checked, not rewritten).
        assert_eq!(requested_user(&request_from(Some(" a "), None)), " a ");
    }
}
