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

use axum::{extract::State, http::HeaderMap, response::IntoResponse, Json};
use nexus_context::{
    heuristic_token_count, scan_segments, strip_structured_fence, CacheMetrics, FormatArbiter,
    PromptPreprocessor, Segment,
};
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
) -> Result<impl IntoResponse, GatewayError> {
    let durable = state
        .durable
        .clone()
        .ok_or(GatewayError::DurableUnavailable)?;
    let resilience = state.config.resilience.clone().unwrap_or_default();

    // 0. Opt-in structured-block preprocessing (default OFF). When no header is
    //    set the effective prompt is byte-for-byte identical to `req.prompt`.
    let options = PreprocessOptions::from_headers(&headers);
    let effective_prompt = if options.is_enabled() {
        apply_preprocessing_with(
            &state.arbiter,
            state.cache_metrics.as_deref(),
            &req.prompt,
            options,
        )
        .text
    } else {
        req.prompt.clone()
    };

    // Enforce per-user token budget before invoking upstream model.
    let estimated_tokens = u64::try_from(heuristic_token_count(&effective_prompt)).unwrap_or(0);
    state
        .budget
        .check_and_reserve(&req.user_id, estimated_tokens)
        .map_err(GatewayError::Agent)?;

    // 1. Produce the reply. A configured Kimi/NVIDIA provider is preferred;
    //    otherwise fall back to the Strands agent. Either path is retried.
    let reply = if let Some(client) = state.provider.clone() {
        invoke_provider_with_retry(client, effective_prompt, &resilience).await?
    } else {
        let agent = state.agent.clone().ok_or(GatewayError::AgentUnavailable)?;
        invoke_agent_with_retry(agent, effective_prompt, req.user_id.clone(), &resilience).await?
    };

    // 2. Record the already-produced reply durably. The model call runs above,
    //    outside the step closure, so a failed upstream call returns a typed
    //    5xx without being committed to the durable ledger as an unknown step;
    //    the step only records a reply that was actually produced. This records
    //    the result under the step name — it is not an idempotent model-call
    //    dedup, so a replay re-invokes the model and records the fresh reply.
    let payload = json!({ "user_id": req.user_id, "prompt": req.prompt });
    let recorded = reply.clone();
    let step: StepFn =
        Box::new(move |_payload: Value| Box::pin(async move { Ok(json!({ "reply": recorded })) }));
    let result = durable
        .run_step("v1/chat/completions", payload, step)
        .await?;

    Ok(Json(result))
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
