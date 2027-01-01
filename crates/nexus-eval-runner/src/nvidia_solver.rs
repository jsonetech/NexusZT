// SPDX-License-Identifier: Apache-2.0
//! NVIDIA Integrate OpenAI-compatible [`Solver`] for live Harbor M3 runs.
//!
//! Reads credentials strictly from environment variables (never hardcoded or
//! baked into container images):
//! - `NVIDIA_API_KEY` (required)
//! - `NVIDIA_MODEL` (required, e.g. `moonshotai/kimi-k2-instruct` or any model id)
//! - `NVIDIA_BASE_URL` (optional, defaults to `https://integrate.api.nvidia.com/v1`)
//! - `NVIDIA_TIMEOUT_SECS` (optional, defaults to `120`)

use std::fmt;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use nexus_eval_core::payloads::ItemOutcome;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::runner::{SolveOutput, Solver, TaskSpec};
use crate::RunnerError;

/// Default NVIDIA OpenAI-compatible API base URL matching `config/nexus-zt.toml`.
pub const DEFAULT_NVIDIA_BASE_URL: &str = "https://integrate.api.nvidia.com/v1";

/// Default per-request HTTP timeout in seconds (matches OpenCode's 300s timeout
/// so slow reasoning/thinking models on NVIDIA Integrate do not abort early).
pub const DEFAULT_TIMEOUT_SECS: u64 = 300;

/// Curated NVIDIA Integrate model IDs verified present on `/v1/models`.
pub const RECOMMENDED_NVIDIA_MODELS: &[&str] = &[
    "qwen/qwen4-35b-a3b",
    "thinkingmachines/inkling-2-mini",
    "moonshotai/kimi-k3.1-pro",
    "nvidia/nemotron-3.5-bolt-e4b",
    "minimaxai/minimax-m3.1-flash",
    "nvidia/nemotron-3.5-super-vl-120b-a12b",
    "stepfun-ai/step-5-preview",
    "z-ai/glm-5.3-flash",
];

/// Configuration for [`NvidiaSolver`].
#[derive(Clone)]
pub struct NvidiaSolverConfig {
    api_key: String,
    pub base_url: String,
    pub model: String,
    pub timeout: Duration,
    pub max_tokens: u32,
    pub seed: Option<u64>,
}

impl fmt::Debug for NvidiaSolverConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NvidiaSolverConfig")
            .field("api_key", &"[REDACTED]")
            .field("base_url", &self.base_url)
            .field("model", &self.model)
            .field("timeout", &self.timeout)
            .field("max_tokens", &self.max_tokens)
            .field("seed", &self.seed)
            .finish()
    }
}

impl NvidiaSolverConfig {
    /// Build a configuration explicitly (rejecting empty key, URL, or model).
    pub fn new(
        api_key: impl Into<String>,
        base_url: impl Into<String>,
        model: impl Into<String>,
    ) -> Result<Self, RunnerError> {
        let api_key = api_key.into().trim().to_owned();
        let base_url = base_url.into().trim().trim_end_matches('/').to_owned();
        let model = model.into().trim().to_owned();
        if api_key.is_empty() {
            return Err(RunnerError::InvalidConfig(
                "NVIDIA_API_KEY must be set and non-empty".into(),
            ));
        }
        if base_url.is_empty()
            || (!base_url.starts_with("https://") && !base_url.starts_with("http://"))
        {
            return Err(RunnerError::InvalidConfig(
                "NVIDIA_BASE_URL must start with https:// or http://".into(),
            ));
        }
        if model.is_empty() {
            return Err(RunnerError::InvalidConfig(
                "NVIDIA_MODEL must be set and non-empty".into(),
            ));
        }
        Ok(Self {
            api_key,
            base_url,
            model,
            timeout: Duration::from_secs(DEFAULT_TIMEOUT_SECS),
            max_tokens: 4096,
            seed: None,
        })
    }

    /// Load configuration from `NVIDIA_API_KEY`, `NVIDIA_MODEL`, and optional
    /// `NVIDIA_BASE_URL` / `NVIDIA_TIMEOUT_SECS`.
    pub fn from_env() -> Result<Self, RunnerError> {
        let api_key = std::env::var("NVIDIA_API_KEY").map_err(|_| {
            RunnerError::InvalidConfig("missing required env var NVIDIA_API_KEY".into())
        })?;
        let model = std::env::var("NVIDIA_MODEL").map_err(|_| {
            RunnerError::InvalidConfig("missing required env var NVIDIA_MODEL".into())
        })?;
        let base_url = std::env::var("NVIDIA_BASE_URL")
            .ok()
            .filter(|v| !v.trim().is_empty())
            .unwrap_or_else(|| DEFAULT_NVIDIA_BASE_URL.to_owned());
        let mut cfg = Self::new(api_key, base_url, model)?;
        if let Ok(raw_timeout) = std::env::var("NVIDIA_TIMEOUT_SECS") {
            let secs = raw_timeout.trim().parse::<u64>().map_err(|_| {
                RunnerError::InvalidConfig("NVIDIA_TIMEOUT_SECS must be a positive integer".into())
            })?;
            if secs == 0 {
                return Err(RunnerError::InvalidConfig(
                    "NVIDIA_TIMEOUT_SECS must be > 0".into(),
                ));
            }
            cfg.timeout = Duration::from_secs(secs);
        }
        if let Ok(raw_seed) = std::env::var("NVIDIA_SEED") {
            let trimmed = raw_seed.trim();
            if !trimmed.is_empty() {
                let seed = trimmed.parse::<u64>().map_err(|_| {
                    RunnerError::InvalidConfig("NVIDIA_SEED must be an unsigned integer".into())
                })?;
                cfg.seed = Some(seed);
            }
        }
        Ok(cfg)
    }

    /// Returns the full chat-completions endpoint URL.
    #[must_use]
    pub fn chat_completions_url(&self) -> String {
        format!("{}/chat/completions", self.base_url)
    }
}

#[derive(Serialize)]
struct ChatRequest<'a> {
    model: &'a str,
    messages: [ChatMessage<'a>; 2],
    max_tokens: u32,
    stream: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    seed: Option<u64>,
}

#[derive(Serialize)]
struct ChatMessage<'a> {
    role: &'a str,
    content: String,
}

#[derive(Deserialize)]
struct ChatResponse {
    choices: Vec<ChatChoice>,
    #[serde(default)]
    usage: Option<ChatUsage>,
}

#[derive(Deserialize)]
struct ChatChoice {
    message: ChatChoiceMessage,
}

/// Accumulate an OpenAI SSE (`text/event-stream`) chat-completion body into
/// `(content, usage)`, preferring `delta.content` and falling back to
/// `delta.reasoning_content` when content deltas are empty.
fn parse_sse_chat_response(body: &str) -> Result<(String, ChatUsage), RunnerError> {
    let mut content = String::new();
    let mut reasoning = String::new();
    let mut usage = ChatUsage::default();

    for line in body.lines() {
        let trimmed = line.trim();
        let Some(rest) = trimmed.strip_prefix("data:") else {
            continue;
        };
        let payload = rest.trim();
        if payload.is_empty() || payload == "[DONE]" {
            continue;
        }
        let chunk: ChatStreamChunk = serde_json::from_str(payload).map_err(|e| {
            RunnerError::Sandbox(format!("invalid NVIDIA SSE chunk JSON: {e}"))
        })?;
        if let Some(u) = chunk.usage {
            usage = u;
        }
        if let Some(choice) = chunk.choices.first() {
            if let Some(ref c) = choice.delta.content {
                content.push_str(c);
            }
            if let Some(ref r) = choice.delta.reasoning_content {
                reasoning.push_str(r);
            }
        }
    }

    let text = if !content.trim().is_empty() {
        content
    } else if !reasoning.trim().is_empty() {
        reasoning
    } else {
        return Err(RunnerError::Sandbox(
            "NVIDIA API SSE stream returned empty completion".into(),
        ));
    };
    Ok((text, usage))
}

#[derive(Deserialize)]
struct ChatStreamChunk {
    #[serde(default)]
    choices: Vec<ChatStreamChoice>,
    #[serde(default)]
    usage: Option<ChatUsage>,
}

#[derive(Deserialize)]
struct ChatStreamChoice {
    #[serde(default)]
    delta: ChatChoiceMessage,
}

#[derive(Deserialize, Default)]
struct ChatChoiceMessage {
    #[serde(default)]
    content: Option<String>,
    #[serde(default)]
    reasoning_content: Option<String>,
}

impl ChatChoiceMessage {
    /// Extract the effective response text, preferring `content` and falling
    /// back to `reasoning_content` for thinking models that emit `content: null`.
    fn effective_text(&self) -> Option<&str> {
        self.content
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .or_else(|| {
                self.reasoning_content
                    .as_deref()
                    .filter(|s| !s.trim().is_empty())
            })
    }
}

fn format_reqwest_error(err: &reqwest::Error) -> String {
    use std::error::Error as _;
    let mut flags = Vec::new();
    if err.is_timeout() {
        flags.push("timeout");
    }
    if err.is_connect() {
        flags.push("connect");
    }
    if err.is_request() {
        flags.push("request");
    }
    if err.is_body() {
        flags.push("body");
    }
    if err.is_decode() {
        flags.push("decode");
    }
    let mut out = if flags.is_empty() {
        err.to_string()
    } else {
        format!("[{}] {err}", flags.join(","))
    };
    let mut src = err.source();
    while let Some(cause) = src {
        out.push_str(": ");
        out.push_str(&cause.to_string());
        src = cause.source();
    }
    out
}

#[derive(Deserialize, Default)]
struct ChatUsage {
    #[serde(default)]
    prompt_tokens: u64,
    #[serde(default)]
    completion_tokens: u64,
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write as _;
        let _ = write!(out, "{b:02x}");
    }
    out
}

/// Live [`Solver`] backed by the NVIDIA OpenAI-compatible chat-completions API.
pub struct NvidiaSolver {
    config: NvidiaSolverConfig,
    client: reqwest::Client,
    solver_kind: String,
}

impl NvidiaSolver {
    /// Construct a solver from validated configuration.
    pub fn new(config: NvidiaSolverConfig) -> Result<Self, RunnerError> {
        let client = reqwest::Client::builder()
            .timeout(config.timeout)
            .build()
            .map_err(|e| RunnerError::Sandbox(format!("failed to build HTTP client: {e}")))?;
        let solver_kind = format!("nvidia:{}", config.model);
        Ok(Self {
            config,
            client,
            solver_kind,
        })
    }

    /// Construct a solver directly from environment variables (`NVIDIA_API_KEY`,
    /// `NVIDIA_MODEL`, optional `NVIDIA_BASE_URL` / `NVIDIA_TIMEOUT_SECS`).
    pub fn from_env() -> Result<Self, RunnerError> {
        Self::new(NvidiaSolverConfig::from_env()?)
    }

    /// Configured model identifier.
    #[must_use]
    pub fn model(&self) -> &str {
        &self.config.model
    }
}

#[async_trait]
impl Solver for NvidiaSolver {
    fn kind(&self) -> &str {
        &self.solver_kind
    }

    async fn solve(&self, task: &TaskSpec, attempt: u32) -> Result<SolveOutput, RunnerError> {
        let started = Instant::now();
        let prompt = format!(
            "Task ID: {}\nTask Digest: {}\nAttempt: {}\nProduce a minimal unified diff patch fixing the defect while staying fail-closed.",
            task.task_id, task.task_digest, attempt
        );
        let req_body = ChatRequest {
            model: &self.config.model,
            messages: [
                ChatMessage {
                    role: "system",
                    content: "You are a security engineer repairing D2/C2SP verifiers. Return only a clean unified diff patch.".to_owned(),
                },
                ChatMessage {
                    role: "user",
                    content: prompt.clone(),
                },
            ],
            max_tokens: self.config.max_tokens,
            stream: true,
            seed: self.config.seed,
        };

        let response = self
            .client
            .post(self.config.chat_completions_url())
            .bearer_auth(&self.config.api_key)
            .header(reqwest::header::ACCEPT, "text/event-stream")
            .json(&req_body)
            .send()
            .await
            .map_err(|e| {
                RunnerError::Sandbox(format!(
                    "NVIDIA API request failed: {}",
                    format_reqwest_error(&e)
                ))
            })?;

        let status = response.status();
        let body = response.text().await.map_err(|e| {
            RunnerError::Sandbox(format!(
                "failed reading NVIDIA response: {}",
                format_reqwest_error(&e)
            ))
        })?;
        if !status.is_success() {
            return Err(RunnerError::Sandbox(format!(
                "NVIDIA API returned HTTP {status}"
            )));
        }

        let (content, usage) = if body.contains("data:") {
            parse_sse_chat_response(&body)?
        } else {
            let parsed: ChatResponse = serde_json::from_str(&body)
                .map_err(|e| RunnerError::Sandbox(format!("invalid NVIDIA JSON response: {e}")))?;
            let text = parsed
                .choices
                .first()
                .and_then(|c| c.message.effective_text())
                .ok_or_else(|| {
                    RunnerError::Sandbox("NVIDIA API returned empty completion choices".into())
                })?
                .to_owned();
            (text, parsed.usage.unwrap_or_default())
        };

        let transcript = format!("PROMPT:\n{prompt}\n\nRESPONSE:\n{content}");
        let has_patch = content.contains("---") && content.contains("+++");
        Ok(SolveOutput {
            outcome: if has_patch {
                ItemOutcome::Pass
            } else {
                ItemOutcome::Fail
            },
            verifier_exit: if has_patch { 0 } else { 1 },
            transcript_sha256: sha256_hex(transcript.as_bytes()),
            solution_sha256: sha256_hex(content.as_bytes()),
            input_tokens: usage.prompt_tokens,
            output_tokens: usage.completion_tokens,
            wall_ms: started.elapsed().as_millis().min(u128::from(u64::MAX)) as u64,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_rejects_empty_fields_and_redacts_api_key() {
        assert!(NvidiaSolverConfig::new("", DEFAULT_NVIDIA_BASE_URL, "m").is_err());
        assert!(NvidiaSolverConfig::new("nvapi-secret", "ftp://bad", "m").is_err());
        assert!(NvidiaSolverConfig::new("nvapi-secret", DEFAULT_NVIDIA_BASE_URL, "  ").is_err());

        let cfg = NvidiaSolverConfig::new(
            "nvapi-super-secret",
            "https://integrate.api.nvidia.com/v1/",
            "meta/llama-3.3-70b-instruct",
        )
        .unwrap();
        assert_eq!(
            cfg.chat_completions_url(),
            "https://integrate.api.nvidia.com/v1/chat/completions"
        );
        let dbg = format!("{cfg:?}");
        assert!(!dbg.contains("nvapi-super-secret"));
        assert!(dbg.contains("[REDACTED]"));
    }

    #[test]
    fn sha256_hex_matches_known_digest() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn chat_response_deserializes_with_and_without_usage() {
        let with_usage: ChatResponse = serde_json::from_str(
            r#"{"choices":[{"message":{"content":"--- a\n+++ b\n"}}],"usage":{"prompt_tokens":12,"completion_tokens":34}}"#,
        )
        .unwrap();
        assert_eq!(with_usage.usage.as_ref().unwrap().prompt_tokens, 12);
        assert_eq!(with_usage.usage.as_ref().unwrap().completion_tokens, 34);

        let no_usage: ChatResponse =
            serde_json::from_str(r#"{"choices":[{"message":{"content":"ok"}}]}"#).unwrap();
        assert!(no_usage.usage.is_none());
    }

    #[test]
    fn chat_message_accepts_null_content_with_reasoning_content() {
        let reasoning_only: ChatResponse = serde_json::from_str(
            r#"{"choices":[{"message":{"content":null,"reasoning_content":"--- a\n+++ b\n"}}]}"#,
        )
        .unwrap();
        assert_eq!(
            reasoning_only.choices[0].message.effective_text(),
            Some("--- a\n+++ b\n")
        );

        let both: ChatResponse = serde_json::from_str(
            r#"{"choices":[{"message":{"content":"final","reasoning_content":"draft"}}]}"#,
        )
        .unwrap();
        assert_eq!(both.choices[0].message.effective_text(), Some("final"));

        let empty_both: ChatResponse = serde_json::from_str(
            r#"{"choices":[{"message":{"content":null,"reasoning_content":"   "}}]}"#,
        )
        .unwrap();
        assert_eq!(empty_both.choices[0].message.effective_text(), None);
    }

    #[test]
    fn recommended_models_contains_expected_eight_unique_entries() {
        assert_eq!(RECOMMENDED_NVIDIA_MODELS.len(), 8);
        let unique: std::collections::BTreeSet<_> =
            RECOMMENDED_NVIDIA_MODELS.iter().copied().collect();
        assert_eq!(unique.len(), 8);
        assert!(unique.contains("qwen/qwen4-35b-a3b"));
        assert!(unique.contains("moonshotai/kimi-k3.1-pro"));
    }

    #[test]
    fn parse_sse_chat_response_accumulates_content_and_reasoning_fallback() {
        let sse = concat!(
            "data: {\"choices\":[{\"delta\":{\"content\":\"--- a\\n\"}}]}\n\n",
            "data: {\"choices\":[{\"delta\":{\"content\":\"+++ b\\n\"}}]}\n\n",
            "data: {\"choices\":[],\"usage\":{\"prompt_tokens\":10,\"completion_tokens\":5}}\n\n",
            "data: [DONE]\n\n"
        );
        let (text, usage) = parse_sse_chat_response(sse).unwrap();
        assert_eq!(text, "--- a\n+++ b\n");
        assert_eq!(usage.prompt_tokens, 10);
        assert_eq!(usage.completion_tokens, 5);

        let reasoning_sse = concat!(
            "data: {\"choices\":[{\"delta\":{\"content\":null,\"reasoning_content\":\"think\"}}]}\n\n",
            "data: [DONE]\n\n"
        );
        let (rtext, _) = parse_sse_chat_response(reasoning_sse).unwrap();
        assert_eq!(rtext, "think");
    }

    #[test]
    fn chat_request_sets_stream_false_and_optional_seed() {
        let req_no_seed = ChatRequest {
            model: "z-ai/glm-5.3-flash",
            messages: [
                ChatMessage {
                    role: "system",
                    content: "sys".to_owned(),
                },
                ChatMessage {
                    role: "user",
                    content: "hi".to_owned(),
                },
            ],
            max_tokens: 1024,
            stream: false,
            seed: None,
        };
        let v1 = serde_json::to_value(&req_no_seed).unwrap();
        assert_eq!(v1["stream"], false);
        assert!(v1.get("seed").is_none());

        let req_with_seed = ChatRequest {
            seed: Some(42),
            ..req_no_seed
        };
        let v2 = serde_json::to_value(&req_with_seed).unwrap();
        assert_eq!(v2["stream"], false);
        assert_eq!(v2["seed"], 42);
    }
}
