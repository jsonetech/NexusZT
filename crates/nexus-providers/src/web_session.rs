//! Web-session based LLM client using captured browser cookies.
//!
//! Enables zero-API-key execution against captured web sessions (`claude-web`,
//! `chatgpt-web`, `gemini-web`, `deepseek-web`, `kimi-web`, or custom web
//! endpoints) by replaying the encrypted cookie jar and user-agent captured
//! from the user's authenticated browser.

use std::time::Duration;

use reqwest::header::{COOKIE, USER_AGENT};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::nvidia_kimi::{ChatMessage, ChatOutcome, ProviderError, Usage};

const DEFAULT_TIMEOUT_SECS: u64 = 60;

/// One cookie entry serialized by the Chrome extension or browser capture API.
///
/// `Debug` shows a cookie's name and scope but never its value, which is a live credential for
/// the account it was captured from.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapturedCookie {
    /// Cookie name.
    pub name: String,
    /// Cookie value.
    pub value: String,
    /// Optional domain scope.
    #[serde(default)]
    pub domain: Option<String>,
    /// Optional path scope.
    #[serde(default)]
    pub path: Option<String>,
    /// Secure attribute.
    #[serde(default)]
    pub secure: bool,
    /// HttpOnly attribute.
    #[serde(default)]
    pub http_only: bool,
}

impl std::fmt::Debug for CapturedCookie {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Destructured, so that a field added later has to be considered here.
        let Self {
            name,
            value: _,
            domain,
            path,
            secure,
            http_only,
        } = self;
        f.debug_struct("CapturedCookie")
            .field("name", name)
            .field("value", &format_args!("<redacted>"))
            .field("domain", domain)
            .field("path", path)
            .field("secure", secure)
            .field("http_only", http_only)
            .finish()
    }
}

/// Known consumer web-LLM providers supported by session capture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WebProviderKind {
    /// `claude-web` (`https://claude.ai`)
    ClaudeWeb,
    /// `chatgpt-web` (`https://chatgpt.com`)
    ChatGptWeb,
    /// `gemini-web` (`https://gemini.google.com`)
    GeminiWeb,
    /// `deepseek-web` (`https://chat.deepseek.com`)
    DeepSeekWeb,
    /// `kimi-web` (`https://kimi.moonshot.cn`)
    KimiWeb,
    /// Any other captured provider id.
    Custom(String),
}

impl WebProviderKind {
    /// Classify a model/provider identifier (also strips `:account` suffix).
    #[must_use]
    pub fn from_id(id: &str) -> Self {
        let base = id.split(':').next().unwrap_or(id).trim();
        match base {
            "claude-web" | "claude" => Self::ClaudeWeb,
            "chatgpt-web" | "chatgpt" => Self::ChatGptWeb,
            "gemini-web" | "gemini" => Self::GeminiWeb,
            "deepseek-web" | "deepseek" => Self::DeepSeekWeb,
            "kimi-web" => Self::KimiWeb,
            other => Self::Custom(other.to_owned()),
        }
    }

    /// Whether `id` is a recognized built-in web provider alias.
    #[must_use]
    pub fn is_known_web_provider(id: &str) -> bool {
        !matches!(Self::from_id(id), Self::Custom(_))
    }

    /// Default origin URL for the provider.
    #[must_use]
    pub fn origin_url(&self) -> &str {
        match self {
            Self::ClaudeWeb => "https://claude.ai",
            Self::ChatGptWeb => "https://chatgpt.com",
            Self::GeminiWeb => "https://gemini.google.com",
            Self::DeepSeekWeb => "https://chat.deepseek.com",
            Self::KimiWeb => "https://kimi.moonshot.cn",
            Self::Custom(_) => "http://127.0.0.1",
        }
    }

    /// Default chat endpoint URL for direct HTTP replay.
    #[must_use]
    pub fn default_chat_endpoint(&self) -> String {
        match self {
            Self::ClaudeWeb => "https://claude.ai/api/organizations".to_owned(),
            Self::ChatGptWeb => "https://chatgpt.com/backend-api/conversation".to_owned(),
            Self::GeminiWeb => {
                "https://gemini.google.com/_/BardChatUi/data/assistant.lamda.BardFrontendService/StreamGenerate"
                    .to_owned()
            }
            Self::DeepSeekWeb => "https://chat.deepseek.com/api/v0/chat/completion".to_owned(),
            Self::KimiWeb => "https://kimi.moonshot.cn/api/chat".to_owned(),
            Self::Custom(name) => format!("https://{name}/v1/chat/completions"),
        }
    }
}

/// Parse captured cookie-jar bytes into structured [`CapturedCookie`] entries.
///
/// Supports JSON arrays of cookie objects; falls back to parsing raw `k=v; ...`
/// cookie header strings so manual captures also work.
#[must_use]
pub fn parse_cookie_jar(raw: &[u8]) -> Vec<CapturedCookie> {
    if let Ok(list) = serde_json::from_slice::<Vec<CapturedCookie>>(raw) {
        return list;
    }
    let text = String::from_utf8_lossy(raw);
    text.split(';')
        .filter_map(|pair| {
            let (name, value) = pair.trim().split_once('=')?;
            let name = name.trim();
            if name.is_empty() {
                return None;
            }
            Some(CapturedCookie {
                name: name.to_owned(),
                value: value.trim().to_owned(),
                domain: None,
                path: None,
                secure: false,
                http_only: false,
            })
        })
        .collect()
}

/// Format parsed cookies as a standard HTTP `Cookie` request header value.
#[must_use]
pub fn build_cookie_header(cookies: &[CapturedCookie]) -> String {
    cookies
        .iter()
        .filter(|c| !c.name.is_empty())
        .map(|c| format!("{}={}", c.name, c.value))
        .collect::<Vec<_>>()
        .join("; ")
}

/// Async client that replays captured browser cookies against web LLM endpoints.
#[derive(Debug, Clone)]
pub struct WebSessionClient {
    http: reqwest::Client,
}

impl Default for WebSessionClient {
    fn default() -> Self {
        Self::new()
    }
}

impl WebSessionClient {
    /// Construct a new client using `rustls` TLS.
    ///
    /// # Panics
    ///
    /// Only panics if the system TLS backend fails to initialize.
    #[must_use]
    pub fn new() -> Self {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(DEFAULT_TIMEOUT_SECS))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        Self { http }
    }

    /// Execute a chat request using captured `cookies_raw` and optional
    /// `user_agent`.
    ///
    /// # Errors
    ///
    /// Returns [`ProviderError`] when the cookie jar is empty, the network
    /// request fails, or the upstream returns a non-success / unparseable
    /// response.
    pub async fn chat(
        &self,
        provider: &str,
        cookies_raw: &[u8],
        user_agent: Option<&str>,
        messages: &[ChatMessage],
        endpoint_override: Option<&str>,
    ) -> Result<ChatOutcome, ProviderError> {
        let cookies = parse_cookie_jar(cookies_raw);
        let cookie_header = build_cookie_header(&cookies);
        if cookie_header.is_empty() {
            return Err(ProviderError::UpstreamStatus {
                status: 401,
                body: format!("captured session for '{provider}' contains no usable cookies"),
            });
        }

        let kind = WebProviderKind::from_id(provider);
        let env_key = format!(
            "NEXUS_WEB_ENDPOINT_{}",
            provider
                .split(':')
                .next()
                .unwrap_or(provider)
                .to_ascii_uppercase()
                .replace('-', "_")
        );
        let endpoint = endpoint_override
            .map(ToOwned::to_owned)
            .or_else(|| {
                std::env::var(&env_key)
                    .ok()
                    .filter(|s| !s.trim().is_empty())
            })
            .unwrap_or_else(|| kind.default_chat_endpoint());

        let body = json!({
            "model": provider,
            "messages": messages,
            "stream": false,
        });

        let mut req = self
            .http
            .post(&endpoint)
            .header(COOKIE, cookie_header)
            .json(&body);

        if let Some(ua) = user_agent.filter(|s| !s.trim().is_empty()) {
            req = req.header(USER_AGENT, ua);
        }

        let resp = req.send().await?;
        let status = resp.status();
        let text = resp.text().await?;
        if !status.is_success() {
            return Err(ProviderError::UpstreamStatus {
                status: status.as_u16(),
                body: text,
            });
        }

        let parsed: Value = serde_json::from_str(&text).map_err(ProviderError::Decode)?;
        let content = parsed
            .pointer("/choices/0/message/content")
            .and_then(Value::as_str)
            .or_else(|| parsed.get("reply").and_then(Value::as_str))
            .or_else(|| parsed.get("text").and_then(Value::as_str))
            .or_else(|| parsed.get("content").and_then(Value::as_str))
            .ok_or(ProviderError::EmptyChoices)?
            .to_owned();

        let usage = parsed
            .get("usage")
            .and_then(|u| serde_json::from_value::<Usage>(u.clone()).ok());

        Ok(ChatOutcome {
            content,
            model: Some(provider.to_owned()),
            usage,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    #[test]
    fn parses_json_cookie_jar_and_raw_cookie_string() {
        let json_jar = br#"[{"name":"sessionKey","value":"sk-ant-123","domain":".claude.ai"}]"#;
        let parsed = parse_cookie_jar(json_jar);
        assert_eq!(parsed.len(), 1);
        assert_eq!(build_cookie_header(&parsed), "sessionKey=sk-ant-123");

        let raw = b"cf_clearance=abc; __Secure-next-auth.session-token=xyz";
        let parsed_raw = parse_cookie_jar(raw);
        assert_eq!(parsed_raw.len(), 2);
        assert_eq!(
            build_cookie_header(&parsed_raw),
            "cf_clearance=abc; __Secure-next-auth.session-token=xyz"
        );
    }

    #[test]
    fn debug_shows_which_cookies_there_are_but_never_their_values() {
        let jar = br#"[{"name":"sessionKey","value":"sk-ant-canary","domain":".claude.ai","secure":true}]"#;
        let cookies = parse_cookie_jar(jar);
        for rendering in [format!("{cookies:?}"), format!("{cookies:#?}")] {
            assert!(!rendering.contains("sk-ant-canary"), "{rendering}");
            assert!(rendering.contains("value: <redacted>"), "{rendering}");
            for shown in ["sessionKey", ".claude.ai"] {
                assert!(rendering.contains(shown), "{shown} is missing: {rendering}");
            }
        }
        // Only the rendering is redacted: the request still carries the real value.
        assert_eq!(build_cookie_header(&cookies), "sessionKey=sk-ant-canary");
    }

    #[tokio::test]
    async fn replays_captured_cookies_and_user_agent_to_http_endpoint() {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind mock server");
        let addr = listener.local_addr().expect("local addr");

        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.expect("accept");
            let mut buf = vec![0u8; 4096];
            let n = socket.read(&mut buf).await.expect("read");
            let req = String::from_utf8_lossy(&buf[..n]).to_string();
            assert!(req
                .to_ascii_lowercase()
                .contains("cookie: sessionkey=secret-cookie"));
            assert!(req
                .to_ascii_lowercase()
                .contains("user-agent: nexus-test-ua"));
            let body = r#"{"choices":[{"message":{"role":"assistant","content":"hello from web session"}}],"usage":{"prompt_tokens":5,"completion_tokens":4,"total_tokens":9}}"#;
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            socket.write_all(resp.as_bytes()).await.expect("write");
        });

        let client = WebSessionClient::new();
        let cookies = br#"[{"name":"sessionKey","value":"secret-cookie"}]"#;
        let endpoint = format!("http://{addr}/v1/chat/completions");
        let outcome = client
            .chat(
                "claude-web",
                cookies,
                Some("nexus-test-ua"),
                &[ChatMessage::user("hi")],
                Some(&endpoint),
            )
            .await
            .expect("web session chat should succeed");

        assert_eq!(outcome.content, "hello from web session");
        assert_eq!(outcome.usage.expect("usage").total_tokens, 9);
        server.await.expect("server task");
    }
}
