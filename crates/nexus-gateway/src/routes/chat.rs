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
//! dedup — a replay of the same request re-invokes the model and then records
//! the fresh result under the same step name.
//!
//! When neither a provider nor an agent is wired, when the durable backend is
//! absent, or when the upstream model is unreachable, a typed 5xx is returned —
//! never a panic.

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
use nexus_providers::{ChatMessage, NvidiaKimiClient, WebProviderKind, WebSessionClient};
use serde::Deserialize;
use serde_json::{json, Value};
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
/// `{ model, messages, stream, user }` shape used by Hermes Agent and OpenCode.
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
    /// Optional HTTP endpoint override for custom/local web-session testing.
    pub endpoint_override: Option<String>,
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

fn normalize_request(req: &ChatRequest) -> (String, Vec<ChatMessage>, String) {
    let user_id = req
        .user_id
        .as_deref()
        .or(req.user.as_deref())
        .unwrap_or("default")
        .to_owned();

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

    // Enforce per-user token budget before invoking upstream model.
    let estimated_tokens = u64::try_from(heuristic_token_count(&effective_prompt)).unwrap_or(0);
    state
        .budget
        .check_and_reserve(&user_id, estimated_tokens)
        .map_err(GatewayError::Agent)?;

    // 1. Check Response Cache (exact SHA-256 + semantic trigram) before hitting upstreams.
    let requested_model = req.model.as_deref().unwrap_or("");
    let cache_model_key = if requested_model.trim().is_empty() {
        "default"
    } else {
        requested_model.trim()
    };
    let mut cache_header = "MISS";
    let (reply, used_model) = if let Some(hit) = state
        .response_cache
        .as_ref()
        .and_then(|c| c.lookup(cache_model_key, &effective_prompt))
    {
        cache_header = hit.kind.as_header();
        (hit.reply, hit.model)
    } else {
        let candidates = crate::smart_router::resolve_candidate_chain(
            requested_model,
            &effective_prompt,
            &state.config.routing,
        );
        let coalesce_key = format!("{cache_model_key}:{effective_prompt}");
        let state_ref = &state;
        let messages_ref = &messages;
        let endpoint_override = req.endpoint_override.as_deref();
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
                    endpoint_override,
                )
                .await
                .map_err(|e| match e {
                    GatewayError::AgentUnavailable | GatewayError::CaptureUnavailable => {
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

        if let Some(cache) = &state.response_cache {
            cache.insert(cache_model_key, &effective_prompt, &text);
        }
        (text, model_used)
    };

    // 2. Record the already-produced reply durably.
    let payload = json!({ "user_id": user_id, "model": used_model, "prompt": raw_prompt });
    let completion_tokens = u64::try_from(heuristic_token_count(&reply)).unwrap_or(0);
    let created_nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let completion_id = format!("chatcmpl-{created_nanos}");
    let created = u64::try_from(created_nanos / 1_000_000_000).unwrap_or(0);
    let recorded_reply = reply.clone();
    let recorded_model = used_model.clone();
    let recorded_id = completion_id.clone();
    let step: StepFn = Box::new(move |_payload: Value| {
        Box::pin(async move {
            Ok(json!({
                "id": recorded_id,
                "object": "chat.completion",
                "created": created,
                "model": recorded_model,
                "choices": [{
                    "index": 0,
                    "message": { "role": "assistant", "content": recorded_reply },
                    "finish_reason": "stop"
                }],
                "usage": {
                    "prompt_tokens": estimated_tokens,
                    "completion_tokens": completion_tokens,
                    "total_tokens": estimated_tokens + completion_tokens
                },
                "reply": recorded_reply
            }))
        })
    });
    let result = durable
        .run_step("v1/chat/completions", payload, step)
        .await?;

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

async fn execute_with_fallback(
    state: &AppState,
    candidates: &[String],
    messages: &[ChatMessage],
    prompt: &str,
    user_id: &str,
    resilience: &ResilienceConfig,
    endpoint_override: Option<&str>,
) -> Result<(String, String), GatewayError> {
    let mut last_err: Option<GatewayError> = None;

    for candidate in candidates {
        match try_execute_candidate(
            state,
            candidate,
            messages,
            prompt,
            user_id,
            resilience,
            endpoint_override,
        )
        .await
        {
            Ok(ok) => return Ok(ok),
            Err(err) => {
                tracing::warn!(candidate = %candidate, error = %err, "candidate failed; trying fallback");
                last_err = Some(err);
            }
        }
    }

    // No explicit candidate succeeded (or candidate list was empty): try default local backends.
    if candidates.is_empty() {
        return try_execute_default(
            state,
            messages,
            prompt,
            user_id,
            resilience,
            endpoint_override,
        )
        .await;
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
    endpoint_override: Option<&str>,
) -> Result<(String, String), GatewayError> {
    if candidate == "kimi-k3.1-pro" {
        let client = state
            .provider
            .clone()
            .ok_or(GatewayError::AgentUnavailable)?;
        let text = invoke_provider_with_retry(client, prompt.to_owned(), resilience).await?;
        return Ok((text, "kimi-k3.1-pro".to_owned()));
    }
    if candidate == "nexus-agent" {
        let agent = state.agent.clone().ok_or(GatewayError::AgentUnavailable)?;
        let text =
            invoke_agent_with_retry(agent, prompt.to_owned(), user_id.to_owned(), resilience)
                .await?;
        return Ok((text, "nexus-agent".to_owned()));
    }

    let (provider_id, account_opt) = match candidate.split_once(':') {
        Some((p, a)) => (p.trim(), Some(a.trim())),
        None => (candidate.trim(), None),
    };
    if let Some(store) = &state.capture {
        if let Some(record) = store
            .find_latest_for_provider(provider_id, account_opt, None)
            .await
            .map_err(GatewayError::Capture)?
        {
            let session_key = format!("{}:{}", record.provider, record.account_id);
            let _permit = state.session_queue.acquire(&session_key).await;
            let client = WebSessionClient::new();
            let outcome = client
                .chat(
                    &record.provider,
                    &record.cookies,
                    record.user_agent.as_deref(),
                    messages,
                    endpoint_override,
                )
                .await
                .map_err(GatewayError::Provider)?;
            return Ok((outcome.content, record.provider));
        }
    }

    if WebProviderKind::is_known_web_provider(provider_id) {
        return Err(GatewayError::CaptureUnavailable);
    }

    try_execute_default(
        state,
        messages,
        prompt,
        user_id,
        resilience,
        endpoint_override,
    )
    .await
}

async fn try_execute_default(
    state: &AppState,
    messages: &[ChatMessage],
    prompt: &str,
    user_id: &str,
    resilience: &ResilienceConfig,
    endpoint_override: Option<&str>,
) -> Result<(String, String), GatewayError> {
    if let Some(client) = state.provider.clone() {
        let text = invoke_provider_with_retry(client, prompt.to_owned(), resilience).await?;
        return Ok((text, "kimi-k3.1-pro".to_owned()));
    }
    if let Some(agent) = state.agent.clone() {
        let text =
            invoke_agent_with_retry(agent, prompt.to_owned(), user_id.to_owned(), resilience)
                .await?;
        return Ok((text, "nexus-agent".to_owned()));
    }
    if let Some(store) = &state.capture {
        let meta = store.list_metadata().await.map_err(GatewayError::Capture)?;
        if let Some(first) = meta.first() {
            if let Some(record) = store
                .find_latest_for_provider(&first.provider, Some(&first.account_id), None)
                .await
                .map_err(GatewayError::Capture)?
            {
                let session_key = format!("{}:{}", record.provider, record.account_id);
                let _permit = state.session_queue.acquire(&session_key).await;
                let client = WebSessionClient::new();
                let outcome = client
                    .chat(
                        &record.provider,
                        &record.cookies,
                        record.user_agent.as_deref(),
                        messages,
                        endpoint_override,
                    )
                    .await
                    .map_err(GatewayError::Provider)?;
                return Ok((outcome.content, record.provider));
            }
        }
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
}
