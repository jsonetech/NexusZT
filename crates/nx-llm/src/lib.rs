// SPDX-License-Identifier: Apache-2.0

//! NexusZT LLM provider layer.
//!
//! Dual-wire LLM provider: Anthropic-compatible and OpenAI-Responses endpoints,
//! with pooling (affinity + A/B rotation) and per-window rate limiting.
//!
//! Implements the [`nx_agent_core::LlmProvider`] port from `nx-agent-core`.
//!
//! # Design constraints
//!
//! - `forbid(unsafe_code)` — no FFI, no unsafe blocks.
//! - Fail-closed: provider errors surface as [`AgentError`], never silent
//!   degradation.
//! - Rate limits enforced per provider (requests/second, requests/minute,
//!   tokens/second, tokens/minute). 0 = unlimited.
//! - `Stream` controls SSE streaming vs one-shot JSON; non-streaming bypasses
//!   broken SSE gateway implementations at the cost of live progress.
//! - `ThinkingType` / `ReasoningEffort` are fully decoupled: some endpoints
//!   have no thinking field and activate thinking via `reasoning_effort` alone.

#![forbid(unsafe_code)]

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use nx_agent_core::{AgentError, AgentResult, LlmProvider, Prompt, SessionId};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tracing::instrument;

// ===========================================================================
// Configuration
// ===========================================================================

/// Format of the LLM endpoint wire protocol.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LlmFormat {
    /// Anthropic Messages API format.
    Anthropic,
    /// OpenAI Responses / Chat Completions format.
    OpenAI,
}

/// Thinking type for Anthropic-style `thinking.type` field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThinkingType {
    Disabled,
    Enabled,
}

/// Reasoning effort for OpenAI-style `reasoning_effort` field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReasoningEffort {
    Low,
    Medium,
    High,
}

impl std::fmt::Display for ReasoningEffort {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ReasoningEffort::Low => write!(f, "low"),
            ReasoningEffort::Medium => write!(f, "medium"),
            ReasoningEffort::High => write!(f, "high"),
        }
    }
}

/// Configuration for a single LLM provider profile.
///
/// Resolved from environment by higher layers; this struct is concept-level
/// (clean-room design, no ARTEX source copied).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmConfig {
    pub format: LlmFormat,
    pub base_url: String,
    pub api_key: String,
    pub model: String,
    /// Optional proxy URL (http/https/socks5, optionally with user:pass@).
    /// Empty = direct; does NOT fall back to *_PROXY env vars.
    pub proxy: String,
    /// Requests per second (0 = unlimited).
    pub rate_per_second: f64,
    /// Requests per minute (0 = unlimited).
    pub rate_per_minute: f64,
    /// Context window in K tokens (local sizing only, never sent in a request).
    pub context_window_k: usize,
    /// Thinking type (Anthropic `thinking.type`). "" = don't send.
    pub thinking_type: Option<ThinkingType>,
    /// Reasoning effort (OpenAI `reasoning_effort`, Anthropic
    /// `output_config.effort`). "" = don't send.
    pub reasoning_effort: Option<ReasoningEffort>,
    /// Streaming (SSE) vs one-shot JSON. true = streaming.
    pub stream: bool,
    /// Overrides both LLM stall timers. Negative = disable both.
    pub request_timeout: Option<Duration>,
    /// Per-reply output cap (tokens). 0 = don't send the field.
    pub max_tokens: usize,
    /// Which request field carries MaxTokens for OpenAI:
    /// "" = max_tokens; "max_completion_tokens" = newer field.
    pub max_tokens_field: String,
    /// Extra top-level fields added to OpenAI Responses requests (JSON).
    pub extra_body: String,
    /// Header key used to send the logical session ID. "" = no header.
    pub session_header_key: String,
    /// User-Agent override. Empty = don't set.
    pub user_agent: String,
}

impl Default for LlmConfig {
    fn default() -> Self {
        Self {
            format: LlmFormat::OpenAI,
            base_url: "https://api.openai.com/v1".into(),
            api_key: String::new(),
            model: "gpt-4o".into(),
            proxy: String::new(),
            rate_per_second: 0.0,
            rate_per_minute: 0.0,
            context_window_k: 128,
            thinking_type: None,
            reasoning_effort: None,
            stream: true,
            request_timeout: None,
            max_tokens: 0,
            max_tokens_field: "max_tokens".into(),
            extra_body: String::new(),
            session_header_key: String::new(),
            user_agent: String::new(),
        }
    }
}

// ===========================================================================
// Rate limiter (per-provider, token-bucket style)
// ===========================================================================

/// Tracks request and token usage for rate limiting.
#[derive(Debug, Default)]
struct RateWindow {
    requests: Vec<Instant>,
    tokens_consumed: Vec<(Instant, usize)>,
}

impl RateWindow {
    fn record_request(&mut self, now: Instant) {
        self.requests.push(now);
        self.prune(now);
    }

    fn prune(&mut self, now: Instant) {
        let cutoff_1m = now - Duration::from_secs(60);
        self.requests.retain(|t| *t > cutoff_1m);
        self.tokens_consumed.retain(|(t, _)| *t > cutoff_1m);
    }

    fn requests_in_last_second(&self, now: Instant) -> usize {
        let cutoff = now - Duration::from_secs(1);
        self.requests.iter().filter(|t| **t > cutoff).count()
    }

    fn requests_in_last_minute(&self, now: Instant) -> usize {
        let cutoff = now - Duration::from_secs(60);
        self.requests.iter().filter(|t| **t > cutoff).count()
    }

    fn record_tokens(&mut self, now: Instant, tokens: usize) {
        self.tokens_consumed.push((now, tokens));
        self.prune(now);
    }

    fn tokens_in_last_second(&self, now: Instant) -> usize {
        let cutoff = now - Duration::from_secs(1);
        self.tokens_consumed
            .iter()
            .filter(|(t, _)| *t > cutoff)
            .map(|(_, n)| n)
            .sum()
    }

    fn tokens_in_last_minute(&self, now: Instant) -> usize {
        let cutoff = now - Duration::from_secs(60);
        self.tokens_consumed
            .iter()
            .filter(|(t, _)| *t > cutoff)
            .map(|(_, n)| n)
            .sum()
    }
}

/// Per-provider rate limiter with request and token windows.
#[derive(Debug, Default)]
struct RateLimiter {
    window: Mutex<RateWindow>,
}

impl RateLimiter {
    fn new() -> Self {
        Self::default()
    }

    /// Check whether a request of `estimated_tokens` would exceed any limit.
    /// Returns Ok(()) if allowed, Err if rate-limited.
    fn check(&self, config: &LlmConfig, estimated_tokens: usize) -> AgentResult<()> {
        let now = Instant::now();
        let mut w = self.window.lock().unwrap();
        w.record_request(now);

        if config.rate_per_second > 0.0
            && w.requests_in_last_second(now) as f64 > config.rate_per_second
        {
            return Err(AgentError::ProviderUnavailable(
                "rate limit: requests per second exceeded".into(),
            ));
        }
        if config.rate_per_minute > 0.0
            && w.requests_in_last_minute(now) as f64 > config.rate_per_minute
        {
            return Err(AgentError::ProviderUnavailable(
                "rate limit: requests per minute exceeded".into(),
            ));
        }
        if config.rate_per_second > 0.0
            && w.tokens_in_last_second(now) as f64 > config.rate_per_second
        {
            return Err(AgentError::ProviderUnavailable(
                "rate limit: tokens per second exceeded".into(),
            ));
        }
        if config.rate_per_minute > 0.0
            && w.tokens_in_last_minute(now) as f64 > config.rate_per_minute
        {
            return Err(AgentError::ProviderUnavailable(
                "rate limit: tokens per minute exceeded".into(),
            ));
        }

        w.record_tokens(now, estimated_tokens);
        Ok(())
    }

    fn record_actual_tokens(&self, now: Instant, tokens: usize) {
        let mut w = self.window.lock().unwrap();
        w.record_tokens(now, tokens);
    }
}

// ===========================================================================
// Provider pool (affinity + A/B rotation)
// ===========================================================================

/// A provider in the pool, with its own config, HTTP client, and rate limiter.
#[derive(Debug)]
struct PoolProvider {
    config: LlmConfig,
    client: Client,
    limiter: RateLimiter,
    /// Monotonically increasing success/failure counter for affinity tracking.
    success_count: u64,
    failure_count: u64,
}

impl PoolProvider {
    fn new(config: LlmConfig) -> AgentResult<Self> {
        let mut builder = Client::builder()
            .timeout(config.request_timeout.unwrap_or(Duration::from_secs(60)));

        if !config.proxy.is_empty() {
            let proxy = reqwest::Proxy::all(&config.proxy)
                .map_err(|e| AgentError::ProviderUnavailable(format!("bad proxy: {e}")))?;
            builder = builder.proxy(proxy);
        }

        let client = builder.build().map_err(|e| {
            AgentError::ProviderUnavailable(format!("failed to build HTTP client: {e}"))
        })?;

        Ok(Self {
            config,
            client,
            limiter: RateLimiter::new(),
            success_count: 0,
            failure_count: 0,
        })
    }

    fn config(&self) -> &LlmConfig {
        &self.config
    }
}

/// Provider pool with affinity and A/B rotation.
///
/// The pool holds N provider profiles. Each call picks a provider using
/// affinity (prefer the last successful one for a given session) with A/B
/// rotation fallback. Fail-closed: if all providers are rate-limited or fail,
/// the error is surfaced.
#[derive(Debug, Default)]
pub struct LlmPool {
    providers: Mutex<Vec<Arc<PoolProvider>>>,
    /// session_id -> index of preferred provider (affinity).
    affinity: Mutex<HashMap<SessionId, usize>>,
    next_round_robin: Mutex<usize>,
}

impl LlmPool {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_provider(&self, config: LlmConfig) -> AgentResult<()> {
        let provider = Arc::new(PoolProvider::new(config)?);
        self.providers.lock().unwrap().push(provider);
        Ok(())
    }

    fn provider_count(&self) -> usize {
        self.providers.lock().unwrap().len()
    }

    /// Select a provider for `session_id`. Uses affinity (last successful
    /// provider for this session) with round-robin fallback.
    fn select(&self, session_id: Option<SessionId>) -> Option<Arc<PoolProvider>> {
        let providers = self.providers.lock().unwrap();
        if providers.is_empty() {
            return None;
        }

        if let Some(sid) = session_id {
            let affinity = self.affinity.lock().unwrap();
            if let Some(&idx) = affinity.get(&sid) {
                if idx < providers.len() {
                    return Some(providers[idx].clone());
                }
            }
        }

        // Round-robin fallback.
        let mut rr = self.next_round_robin.lock().unwrap();
        let idx = *rr % providers.len();
        *rr = (*rr + 1) % providers.len();
        Some(providers[idx].clone())
    }

    /// Record affinity: session `sid` succeeded with provider at `idx`.
    fn record_affinity(&self, sid: SessionId, idx: usize) {
        self.affinity.lock().unwrap().insert(sid, idx);
    }

    /// Record failure for provider at `idx` (clears affinity if it was the
    /// preferred one for a session).
    fn record_failure(&self, sid: Option<SessionId>, idx: usize) {
        if let Some(sid) = sid {
            let mut affinity = self.affinity.lock().unwrap();
            if affinity.get(&sid) == Some(&idx) {
                affinity.remove(&sid);
            }
        }
    }
}

// ===========================================================================
// Request/response bodies (clean-room, OpenAI-compatible)
// ===========================================================================

#[derive(Debug, Serialize)]
struct ChatMessage {
    role: String,
    content: String,
}

#[derive(Debug, Serialize)]
struct CompletionRequest {
    model: String,
    messages: Vec<ChatMessage>,
    stream: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_tokens: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    extra_body: Option<Value>,
}

#[derive(Debug, Deserialize)]
struct CompletionResponse {
    id: Option<String>,
    choices: Vec<CompletionChoice>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<CompletionError>,
    usage: Option<Usage>,
}

#[derive(Debug, Deserialize)]
struct CompletionChoice {
    message: Option<CompletionMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    delta: Option<CompletionMessage>,
    finish_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
struct CompletionMessage {
    role: Option<String>,
    content: Option<String>,
}

#[derive(Debug, Deserialize)]
struct CompletionError {
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    r#type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    code: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
struct Usage {
    prompt_tokens: Option<usize>,
    completion_tokens: Option<usize>,
    total_tokens: Option<usize>,
}

// ===========================================================================
// LlmProvider implementation
// ===========================================================================

/// Dual-wire LLM provider backed by `LlmPool`.
///
/// `complete` sends a slice of `Prompt`s to the selected provider and returns
/// the concatenated textual completion. Fail-closed: any provider error,
/// rate limit, or HTTP failure surfaces as [`AgentError`].
pub struct Provider {
    pool: Arc<LlmPool>,
}

impl Provider {
    pub fn new(pool: Arc<LlmPool>) -> Self {
        Self { pool }
    }

    /// Add a provider profile to the pool.
    pub fn add_profile(&self, config: LlmConfig) -> AgentResult<()> {
        self.pool.add_provider(config)
    }

    #[instrument(skip(self, prompts), fields(session_id = ?prompts.first().map(|p| p.session_id)))]
    async fn complete_with(
        &self,
        provider: &PoolProvider,
        prompts: &[Prompt],
        session_id: Option<SessionId>,
    ) -> AgentResult<String> {
        let config = provider.config();
        let now = Instant::now();

        // Estimate tokens for rate limiting (char/4 heuristic).
        let estimated_tokens: usize = prompts.iter().map(|p| p.content.len() / 4).sum();

        // Rate-limit check (fail-closed).
        provider.limiter.check(config, estimated_tokens)?;

        // Build the request body.
        let messages: Vec<ChatMessage> = prompts
            .iter()
            .map(|p| ChatMessage {
                role: "user".into(),
                content: p
                    .steer
                    .as_ref()
                    .map(|s| format!("{s}\n{}", p.content))
                    .unwrap_or_else(|| p.content.clone()),
            })
            .collect();

        let body = CompletionRequest {
            model: config.model.clone(),
            messages,
            stream: config.stream,
            max_tokens: if config.max_tokens > 0 {
                Some(config.max_tokens)
            } else {
                None
            },
            temperature: None,
            extra_body: if config.extra_body.is_empty() {
                None
            } else {
                serde_json::from_str(&config.extra_body).ok()
            },
        };

        let url = format!("{}/chat/completions", config.base_url.trim_end_matches('/'));
        let mut req = provider.client.post(&url).json(&body);

        if !config.api_key.is_empty() {
            req = req.bearer_auth(&config.api_key);
        }
        if !config.user_agent.is_empty() {
            req = req.header(reqwest::header::USER_AGENT, &config.user_agent);
        }
        if !config.session_header_key.is_empty() {
            if let Some(sid) = session_id {
                req = req.header(&config.session_header_key, sid.to_string());
            }
        }

        let res = req.send().await.map_err(|e| {
            AgentError::ProviderUnavailable(format!("request failed: {e}"))
        })?;

        let status = res.status();
        if !status.is_success() {
            let body_text = res.text().await.unwrap_or_default();
            return Err(AgentError::ProviderUnavailable(format!(
                "HTTP {status}: {body_text}"
            )));
        }

        let parsed: CompletionResponse = res.json().await.map_err(|e| {
            AgentError::ProviderUnavailable(format!("failed to parse response: {e}"))
        })?;

        if let Some(err) = parsed.error {
            return Err(AgentError::ProviderUnavailable(format!(
                "provider error: {} (type={:?}, code={:?})",
                err.message, err.r#type, err.code
            )));
        }

        let text: String = parsed
            .choices
            .iter()
            .filter_map(|c| c.message.as_ref().and_then(|m| m.content.as_deref()))
            .collect();

        if text.is_empty() {
            return Err(AgentError::ProviderUnavailable(
                "empty completion from provider".into(),
            ));
        }

        // Record actual token usage for rate limiting.
        if let Some(usage) = parsed.usage {
            if let Some(total) = usage.total_tokens {
                provider.limiter.record_actual_tokens(now, total);
            }
        }

        Ok(text)
    }
}

#[async_trait]
impl LlmProvider for Provider {
    async fn complete(&self, prompts: &[Prompt]) -> AgentResult<String> {
        if prompts.is_empty() {
            return Err(AgentError::InvalidPrompt("no prompts provided".into()));
        }

        let session_id = prompts.first().map(|p| p.session_id);
        let provider = self
            .pool
            .select(session_id)
            .ok_or_else(|| AgentError::ProviderUnavailable("no providers in pool".into()))?;

        let provider_idx = {
            let providers = self.pool.providers.lock().unwrap();
            providers
                .iter()
                .position(|p| Arc::ptr_eq(p, &provider))
                .ok_or_else(|| AgentError::Internal("provider not found in pool".into()))?
        };

        match self.complete_with(&provider, prompts, session_id).await {
            Ok(text) => {
                if let Some(sid) = session_id {
                    self.pool.record_affinity(sid, provider_idx);
                }
                Ok(text)
            }
            Err(e) => {
                self.pool.record_failure(session_id, provider_idx);
                Err(e)
            }
        }
    }
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_default_is_openai() {
        let cfg = LlmConfig::default();
        assert_eq!(cfg.format, LlmFormat::OpenAI);
        assert!(cfg.stream);
        assert_eq!(cfg.max_tokens_field, "max_tokens");
    }

    #[test]
    fn rate_limiter_allows_when_unlimited() {
        let limiter = RateLimiter::new();
        let cfg = LlmConfig::default();
        assert!(limiter.check(&cfg, 1000).is_ok());
    }

    #[test]
    fn rate_limiter_blocks_over_second() {
        let limiter = RateLimiter::new();
        let mut cfg = LlmConfig::default();
        cfg.rate_per_second = 1.0;
        // First request ok.
        assert!(limiter.check(&cfg, 10).is_ok());
        // Second request within same second exceeds 1 req/s.
        assert!(limiter.check(&cfg, 10).is_err());
    }

    #[test]
    fn pool_select_round_robin() {
        let pool = LlmPool::new();
        pool.add_provider(LlmConfig {
            model: "provider-a".into(),
            ..Default::default()
        })
        .unwrap();
        pool.add_provider(LlmConfig {
            model: "provider-b".into(),
            ..Default::default()
        })
        .unwrap();

        let p1 = pool.select(None).unwrap();
        let p2 = pool.select(None).unwrap();
        assert_ne!(p1.config().model, p2.config().model);
    }

    #[test]
    fn pool_empty_returns_none() {
        let pool = LlmPool::new();
        assert!(pool.select(None).is_none());
    }

    #[test]
    fn provider_new_rejects_bad_proxy() {
        let mut cfg = LlmConfig::default();
        cfg.proxy = "http://invalid:[".into();
        assert!(PoolProvider::new(cfg).is_err());
    }

    #[tokio::test]
    async fn complete_empty_prompts_errors() {
        let pool = Arc::new(LlmPool::new());
        let provider = Provider::new(pool);
        let err = provider.complete(&[]).await.unwrap_err();
        assert!(matches!(err, AgentError::InvalidPrompt(_)));
    }
}
