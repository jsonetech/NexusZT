//! Typed async client for Kimi K3.1 Pro served through the NVIDIA-compatible
//! API.
//!
//! The client POSTs an OpenAI-style chat-completions request to
//! `{base_url}/chat/completions` with `Authorization: Bearer {api_key}` and a
//! JSON body of `{"model", "messages", "max_tokens"}`, then parses the first
//! choice's message content into a typed [`ChatOutcome`].
//!
//! Trust anchors: reqwest's `rustls-tls` feature verifies the upstream
//! certificate against the platform/bundled trust roots. This is independent of
//! the lower-level F3 `build_pqc_client_config` path (whose root store is still
//! empty); no certificates are fabricated here.
//!
//! No production path unwraps, expects, panics, or uses `unsafe`.

use std::time::Duration;

use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// Default model id for Kimi K3.1 Pro on the NVIDIA endpoint.
pub const DEFAULT_KIMI_MODEL: &str = "moonshotai/kimi-k3.1-pro";

/// Default maximum number of tokens to generate when the caller does not specify
/// a limit.
pub const DEFAULT_MAX_TOKENS: u32 = 65_536;

/// How long to wait for the connection to the upstream (TCP and TLS) before giving up.
///
/// Without a limit an unreachable host is only given up on when the operating system does, which
/// is minutes, and every retry would wait just as long.
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

/// How long one request may take, from sending it to reading the whole reply, unless
/// [`NvidiaKimiClient::with_timeout`] says otherwise.
pub const DEFAULT_REQUEST_TIMEOUT: Duration = Duration::from_secs(120);

/// An HTTP client that gives up on a connection after [`CONNECT_TIMEOUT`] and on a request after
/// `timeout`.
fn http_client(timeout: Duration) -> Client {
    Client::builder()
        .connect_timeout(CONNECT_TIMEOUT)
        .timeout(timeout)
        .build()
        // Only fails when no TLS backend can be initialised, which `Client::new()` (what this
        // client used before it had timeouts) cannot survive either.
        .unwrap_or_else(|_| Client::new())
}

/// Errors produced by the NVIDIA Kimi provider client.
#[derive(Debug, thiserror::Error)]
pub enum ProviderError {
    /// The configured base URL is empty or is not an absolute HTTP(S) URL.
    #[error("invalid NVIDIA base URL {0:?}: {1}")]
    InvalidBaseUrl(String, String),

    /// The HTTP request could not be sent or the response body could not be
    /// read.
    #[error("transport error: {0}")]
    Transport(#[from] reqwest::Error),

    /// The upstream returned a non-success HTTP status.
    #[error("upstream returned HTTP status {status}")]
    UpstreamStatus {
        /// The numeric HTTP status code.
        status: u16,
        /// The response body, captured for diagnostics.
        body: String,
    },

    /// The response body was not valid JSON or did not match the expected shape.
    #[error("failed to decode upstream response: {0}")]
    Decode(#[source] serde_json::Error),

    /// The response JSON contained no chat choices.
    #[error("upstream response contained no choices")]
    EmptyChoices,
}

/// One chat message in OpenAI-style format.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatMessage {
    /// Role of the message author (for example `system`, `user`, `assistant`).
    pub role: String,
    /// Text content of the message.
    pub content: String,
}

impl ChatMessage {
    /// Construct a message from a role and content.
    pub fn new(role: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            role: role.into(),
            content: content.into(),
        }
    }

    /// Construct a `user` message.
    pub fn user(content: impl Into<String>) -> Self {
        Self::new("user", content)
    }

    /// Construct a `system` message.
    pub fn system(content: impl Into<String>) -> Self {
        Self::new("system", content)
    }

    /// Construct an `assistant` message.
    pub fn assistant(content: impl Into<String>) -> Self {
        Self::new("assistant", content)
    }
}

/// Token usage reported by the upstream, when present.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Usage {
    /// Tokens consumed by the prompt.
    pub prompt_tokens: u64,
    /// Tokens produced in the completion.
    pub completion_tokens: u64,
    /// Total tokens (prompt plus completion).
    pub total_tokens: u64,
}

/// The result of a successful chat completion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatOutcome {
    /// The assistant reply text (`choices[0].message.content`).
    pub content: String,
    /// The model id reported by the upstream, when present.
    pub model: Option<String>,
    /// Token usage reported by the upstream, when present.
    pub usage: Option<Usage>,
}

/// Client for the Kimi K3.1 Pro model served through the NVIDIA-compatible API.
pub struct NvidiaKimiClient {
    client: Client,
    api_key: String,
    base_url: String,
    model: String,
}

impl NvidiaKimiClient {
    /// Create a client for `base_url` authenticating with `api_key` and using the
    /// default model ([`DEFAULT_KIMI_MODEL`]). A connection is given up on after
    /// [`CONNECT_TIMEOUT`] and a request after [`DEFAULT_REQUEST_TIMEOUT`].
    pub fn new(api_key: impl Into<String>, base_url: impl Into<String>) -> Self {
        Self {
            client: http_client(DEFAULT_REQUEST_TIMEOUT),
            api_key: api_key.into(),
            base_url: base_url.into(),
            model: DEFAULT_KIMI_MODEL.to_owned(),
        }
    }

    /// Give up on a request after `timeout` (sending it and reading the whole reply), instead of
    /// [`DEFAULT_REQUEST_TIMEOUT`].
    #[must_use]
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.client = http_client(timeout);
        self
    }

    /// Override the model id used for subsequent calls.
    #[must_use]
    pub fn with_model(mut self, model: impl Into<String>) -> Self {
        self.model = model.into();
        self
    }

    /// Send one chat completion request and return the typed outcome.
    ///
    /// `max_tokens` defaults to [`DEFAULT_MAX_TOKENS`] when `None`.
    ///
    /// # Errors
    ///
    /// Returns a [`ProviderError`] when the base URL is invalid, the request
    /// cannot be sent, the upstream returns a non-success status, or the
    /// response cannot be decoded.
    pub async fn chat(
        &self,
        messages: &[ChatMessage],
        max_tokens: Option<u32>,
    ) -> Result<ChatOutcome, ProviderError> {
        let url = endpoint(&self.base_url)?;
        let max_tokens = max_tokens.unwrap_or(DEFAULT_MAX_TOKENS);
        let body = request_body(&self.model, messages, max_tokens);

        let response = self
            .client
            .post(url)
            .bearer_auth(&self.api_key)
            .json(&body)
            .send()
            .await?;

        let status = response.status();
        if !status.is_success() {
            let code = status.as_u16();
            let body = response.text().await.unwrap_or_default();
            return Err(ProviderError::UpstreamStatus { status: code, body });
        }

        let body = response.text().await?;
        parse_response(&body)
    }
}

/// Build the `/chat/completions` endpoint URL from a base URL, rejecting empty
/// or non-HTTP(S) values.
fn endpoint(base_url: &str) -> Result<String, ProviderError> {
    let trimmed = base_url.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        return Err(ProviderError::InvalidBaseUrl(
            base_url.to_owned(),
            "base URL is empty".to_owned(),
        ));
    }
    if !(trimmed.starts_with("http://") || trimmed.starts_with("https://")) {
        return Err(ProviderError::InvalidBaseUrl(
            base_url.to_owned(),
            "base URL must start with http:// or https://".to_owned(),
        ));
    }
    Ok(format!("{trimmed}/chat/completions"))
}

/// Build the JSON request body for a chat completion.
fn request_body(model: &str, messages: &[ChatMessage], max_tokens: u32) -> Value {
    json!({
        "model": model,
        "messages": messages,
        "max_tokens": max_tokens,
    })
}

/// Parse an OpenAI-style chat-completions response body into a [`ChatOutcome`].
fn parse_response(body: &str) -> Result<ChatOutcome, ProviderError> {
    let response: ChatResponse = serde_json::from_str(body).map_err(ProviderError::Decode)?;
    let choice = response
        .choices
        .into_iter()
        .next()
        .ok_or(ProviderError::EmptyChoices)?;
    Ok(ChatOutcome {
        content: choice.message.content.unwrap_or_default(),
        model: response.model,
        usage: response.usage,
    })
}

/// The subset of the upstream response this client consumes.
#[derive(Debug, Deserialize)]
struct ChatResponse {
    #[serde(default)]
    model: Option<String>,
    #[serde(default)]
    choices: Vec<Choice>,
    #[serde(default)]
    usage: Option<Usage>,
}

#[derive(Debug, Deserialize)]
struct Choice {
    message: ResponseMessage,
}

#[derive(Debug, Deserialize)]
struct ResponseMessage {
    #[serde(default)]
    content: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = r#"{
        "id": "chatcmpl-123",
        "object": "chat.completion",
        "model": "moonshotai/kimi-k3.1-pro",
        "choices": [
            {
                "index": 0,
                "message": { "role": "assistant", "content": "Hello from Kimi" },
                "finish_reason": "stop"
            }
        ],
        "usage": { "prompt_tokens": 11, "completion_tokens": 7, "total_tokens": 18 }
    }"#;

    #[test]
    fn endpoint_appends_chat_completions_path() {
        let url = endpoint("https://integrate.api.nvidia.com/v1").expect("valid base URL");
        assert_eq!(url, "https://integrate.api.nvidia.com/v1/chat/completions");
    }

    #[test]
    fn endpoint_trims_trailing_slashes() {
        let url = endpoint("https://example.com/v1///").expect("valid base URL");
        assert_eq!(url, "https://example.com/v1/chat/completions");
    }

    #[test]
    fn endpoint_rejects_empty_base_url() {
        assert!(matches!(
            endpoint("   "),
            Err(ProviderError::InvalidBaseUrl(_, _))
        ));
    }

    #[test]
    fn endpoint_rejects_non_http_scheme() {
        assert!(matches!(
            endpoint("ftp://example.com"),
            Err(ProviderError::InvalidBaseUrl(_, _))
        ));
    }

    #[test]
    fn request_body_carries_model_messages_and_max_tokens() {
        let messages = [ChatMessage::user("hi")];
        let body = request_body(DEFAULT_KIMI_MODEL, &messages, DEFAULT_MAX_TOKENS);
        assert_eq!(body["model"], DEFAULT_KIMI_MODEL);
        assert_eq!(body["max_tokens"], DEFAULT_MAX_TOKENS);
        assert_eq!(body["messages"][0]["role"], "user");
        assert_eq!(body["messages"][0]["content"], "hi");
    }

    #[test]
    fn parse_response_extracts_content_model_and_usage() {
        let outcome = parse_response(FIXTURE).expect("fixture should parse");
        assert_eq!(outcome.content, "Hello from Kimi");
        assert_eq!(outcome.model.as_deref(), Some("moonshotai/kimi-k3.1-pro"));
        let usage = outcome.usage.expect("usage should be present");
        assert_eq!(usage.prompt_tokens, 11);
        assert_eq!(usage.completion_tokens, 7);
        assert_eq!(usage.total_tokens, 18);
    }

    #[test]
    fn parse_response_defaults_missing_content_to_empty() {
        let body = r#"{"choices":[{"message":{"role":"assistant"}}]}"#;
        let outcome = parse_response(body).expect("body without content should parse");
        assert_eq!(outcome.content, "");
        assert!(outcome.model.is_none());
        assert!(outcome.usage.is_none());
    }

    #[test]
    fn parse_response_reports_empty_choices() {
        let body = r#"{"choices":[]}"#;
        assert!(matches!(
            parse_response(body),
            Err(ProviderError::EmptyChoices)
        ));
    }

    #[test]
    fn parse_response_reports_decode_error() {
        assert!(matches!(
            parse_response("not json"),
            Err(ProviderError::Decode(_))
        ));
    }

    #[tokio::test]
    async fn a_server_that_never_answers_is_given_up_on_after_the_timeout() {
        // A listener that accepts the connection (the kernel does, from its backlog) and then
        // says nothing.
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind a local port");
        let port = listener.local_addr().expect("local address").port();
        let client = NvidiaKimiClient::new("nvapi-test", format!("http://127.0.0.1:{port}"))
            .with_timeout(Duration::from_millis(200));

        let started = std::time::Instant::now();
        let result = client.chat(&[ChatMessage::user("hi")], None).await;

        match result {
            Err(ProviderError::Transport(err)) => assert!(err.is_timeout(), "{err}"),
            other => panic!("expected a timeout, got {other:?}"),
        }
        assert!(
            started.elapsed() < Duration::from_secs(5),
            "it must not wait for the operating system"
        );
        drop(listener);
    }

    #[tokio::test]
    async fn chat_with_invalid_base_url_is_typed_without_network() {
        let client = NvidiaKimiClient::new("nvapi-test", "not-a-url");
        let messages = [ChatMessage::user("hi")];
        let result = client.chat(&messages, None).await;
        assert!(matches!(result, Err(ProviderError::InvalidBaseUrl(_, _))));
    }
}
