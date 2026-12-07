//! WebDriver BiDi sidecar client for Firefox / Playwright.

use std::net::SocketAddr;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::{BrowserError, BrowserResult, FirefoxSidecarConfig};

/// WebDriver BiDi JSON-RPC command envelope.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BiDiCommand {
    /// Monotonic command id.
    pub id: u64,
    /// BiDi method name (e.g. `"browsingContext.navigate"`).
    pub method: String,
    /// JSON parameters.
    pub params: Value,
}

/// Client speaking WebDriver BiDi over the configured Playwright sidecar endpoint.
#[derive(Debug, Clone)]
pub struct FirefoxSidecarClient {
    config: FirefoxSidecarConfig,
    timeout: Duration,
}

impl FirefoxSidecarClient {
    /// Validate `config` (`ws://` or `wss://` endpoint) and create a client.
    ///
    /// # Errors
    ///
    /// Returns [`BrowserError::Sidecar`] if the endpoint scheme is invalid.
    pub fn new(config: FirefoxSidecarConfig) -> BrowserResult<Self> {
        let trimmed = config.endpoint.trim();
        if !trimmed.starts_with("ws://") && !trimmed.starts_with("wss://") {
            return Err(BrowserError::Sidecar(format!(
                "invalid BiDi endpoint scheme: {trimmed}"
            )));
        }
        Ok(Self {
            config,
            timeout: Duration::from_secs(10),
        })
    }

    /// Configured endpoint URL.
    #[must_use]
    pub fn endpoint(&self) -> &str {
        &self.config.endpoint
    }

    /// Whether `provider` is routed to this Firefox sidecar.
    #[must_use]
    pub fn handles_provider(&self, provider: &str) -> bool {
        self.config.providers.iter().any(|p| p == provider)
    }

    /// Build a `session.new` BiDi command.
    #[must_use]
    pub fn build_session_new(id: u64) -> BiDiCommand {
        BiDiCommand {
            id,
            method: "session.new".to_owned(),
            params: json!({ "capabilities": {} }),
        }
    }

    /// Build a `browsingContext.navigate` BiDi command.
    #[must_use]
    pub fn build_navigate(id: u64, context_id: &str, url: &str) -> BiDiCommand {
        BiDiCommand {
            id,
            method: "browsingContext.navigate".to_owned(),
            params: json!({
                "context": context_id,
                "url": url,
                "wait": "complete"
            }),
        }
    }

    /// Probe TCP reachability of the configured sidecar `host:port`.
    ///
    /// # Errors
    ///
    /// Returns [`BrowserError::Sidecar`] if the endpoint cannot be parsed or
    /// the TCP connect times out / is refused.
    pub async fn probe_reachable(&self) -> BrowserResult<()> {
        let host_port = self
            .config
            .endpoint
            .trim_start_matches("ws://")
            .trim_start_matches("wss://")
            .split('/')
            .next()
            .unwrap_or("");
        let addr: SocketAddr = host_port.parse().map_err(|err| {
            BrowserError::Sidecar(format!("invalid host:port '{host_port}': {err}"))
        })?;
        tokio::time::timeout(self.timeout, tokio::net::TcpStream::connect(addr))
            .await
            .map_err(|_| BrowserError::Sidecar(format!("timeout connecting to {addr}")))?
            .map_err(|err| BrowserError::Sidecar(format!("connect to {addr} failed: {err}")))?;
        Ok(())
    }
}
