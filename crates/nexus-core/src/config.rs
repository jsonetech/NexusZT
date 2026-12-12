//! Central configuration for the NEXUS-ZT gateway.
//!
//! Configuration is read from TOML. Every `${NAME}` placeholder found in a
//! string field is replaced with the value of the `NAME` environment variable,
//! and `${NAME:-default}` falls back to `default` when `NAME` is unset or
//! empty (the default is literal text and is only expanded when it is used; it
//! may itself contain placeholders).
//!
//! Expansion is recursive: if an environment value itself contains a
//! placeholder, that placeholder is expanded too. A cycle is reported as an
//! error after a bounded number of expansions. A variable whose value is just
//! its own placeholder (`NAME=${NAME}`, an unfilled line copied from an
//! environment-file template) is treated as unset instead of being reported as
//! a cycle.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const MAX_EXPANSION_DEPTH: usize = 16;

/// Errors produced while loading or expanding configuration.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    /// The configuration file could not be read.
    #[error("failed to read config file {path}: {source}")]
    Read {
        /// Path of the file that could not be read.
        path: PathBuf,
        /// Underlying I/O error.
        #[source]
        source: std::io::Error,
    },

    /// The configuration file is not valid TOML for [`Config`].
    #[error("failed to parse config file {path}: {source}")]
    Parse {
        /// Path of the file that could not be parsed.
        path: PathBuf,
        /// Underlying TOML error.
        #[source]
        source: toml::de::Error,
    },

    /// A referenced environment variable is unset or not valid UTF-8.
    #[error("environment variable {0} is missing or not valid UTF-8")]
    MissingEnvVar(String),

    /// A `${NAME}` placeholder has no closing `}`.
    #[error("unterminated environment variable placeholder in {0:?}")]
    UnterminatedPlaceholder(String),

    /// A `${}` placeholder has an empty variable name.
    #[error("empty environment variable name in {0:?}")]
    EmptyEnvVarName(String),

    /// Expansion exceeded the recursion limit, which indicates a cycle.
    #[error("environment variable expansion exceeded {0} steps (possible cycle)")]
    ExpansionTooDeep(usize),

    /// A variable is still set to its own placeholder (`NAME=${NAME}`), which
    /// is what an unfilled environment-file template line looks like.
    #[error(
        "environment variable {0} is set to its own placeholder ${{{0}}}; put a real value in \
         your environment file or remove the line"
    )]
    UnfilledPlaceholder(String),

    /// The gateway bearer token is empty, so every protected request would be
    /// rejected.
    #[error(
        "gateway.token is empty: set NEXUS_ZT_TOKEN (every protected endpoint rejects requests \
         while the token is empty)"
    )]
    EmptyGatewayToken,
}

/// Top-level gateway configuration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Config {
    /// HTTP gateway settings.
    pub gateway: GatewayConfig,
    /// Browser pool settings.
    pub browser: BrowserConfig,
    /// Outbound network settings.
    pub network: NetworkConfig,
    /// Credential store settings.
    pub auth: AuthConfig,
    /// Upstream provider settings.
    pub providers: ProvidersConfig,
    /// Local secret broker settings introduced in v5.
    pub secrets: Option<SecretsConfig>,
    /// Cryptographic provider settings introduced in v5.
    pub crypto: Option<CryptoConfig>,
    /// Agent engine settings introduced in v5.
    pub agent: Option<AgentConfig>,
    /// Durable runtime settings introduced in v5.
    pub durable: Option<DurableConfig>,
    /// Resilience layer settings introduced in v5.
    ///
    /// Consumed by the gateway, which installs the tower-resilience layers
    /// (circuit breaker, time limiter, retry). Optional so existing v1 configs
    /// keep loading unchanged.
    pub resilience: Option<ResilienceConfig>,
    /// Multi-provider routing, per-session concurrency, and fallback chains.
    pub routing: RoutingConfig,
    /// Exact + semantic SQLite response cache settings.
    pub cache: ResponseCacheConfig,
    /// Per-user token budget enforced before an upstream model is called.
    pub budget: BudgetConfig,
}

impl Config {
    /// Read `path`, parse it as TOML, and expand all `${ENV_VAR}` references.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, ConfigError> {
        let path = path.as_ref();
        let raw = std::fs::read_to_string(path).map_err(|source| ConfigError::Read {
            path: path.to_owned(),
            source,
        })?;
        let mut config: Self = toml::from_str(&raw).map_err(|source| ConfigError::Parse {
            path: path.to_owned(),
            source,
        })?;
        config.expand_env()?;
        config.expand_tilde_paths();
        Ok(config)
    }

    /// Expand leading `~/` or `~\` in filesystem paths using `USERPROFILE` / `HOME`.
    fn expand_tilde_paths(&mut self) {
        self.auth.db_path = expand_tilde(&self.auth.db_path);
        if let MasterKeySource::File(path) = &mut self.auth.master_key_source {
            *path = expand_tilde(path);
        }
        if let Some(secrets) = &mut self.secrets {
            secrets.broker_socket = expand_tilde(&secrets.broker_socket);
        }
        if let Some(durable) = &mut self.durable {
            let DurableBackendConfig::SelfHosted { db_path } = &mut durable.backend;
            *db_path = expand_tilde(db_path);
        }
        self.cache.db_path = expand_tilde(&self.cache.db_path);
    }
}

fn expand_tilde(path: &Path) -> PathBuf {
    let raw = path.to_string_lossy();
    let rest = if raw == "~" {
        ""
    } else if let Some(s) = raw.strip_prefix("~/").or_else(|| raw.strip_prefix("~\\")) {
        s
    } else {
        return path.to_path_buf();
    };
    let Some(home) = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")) else {
        return path.to_path_buf();
    };
    let mut base = PathBuf::from(home);
    if !rest.is_empty() {
        base.push(rest);
    }
    base
}

/// Multi-provider routing, per-session concurrency, and fallback chains.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RoutingConfig {
    /// Maximum concurrent in-flight requests per `(provider, account_id)` session.
    pub max_in_flight_per_session: usize,
    /// Whether identical concurrent in-flight requests coalesce onto one upstream call.
    pub coalesce_in_flight: bool,
    /// Declarative fallback chains keyed by requested model/alias (plus `"default"`).
    pub fallback_chains: BTreeMap<String, Vec<String>>,
    /// Target model for lightweight prompts when `model = "auto"` / `"smart"`.
    pub smart_light_model: String,
    /// Target model for complex/code prompts when `model = "auto"` / `"smart"`.
    pub smart_heavy_model: String,
    /// Token threshold above which Smart Routing picks `smart_heavy_model`.
    pub smart_token_threshold: usize,
}

impl Default for RoutingConfig {
    fn default() -> Self {
        Self {
            max_in_flight_per_session: 1,
            coalesce_in_flight: true,
            fallback_chains: BTreeMap::new(),
            smart_light_model: "deepseek-web".to_owned(),
            smart_heavy_model: "claude-web".to_owned(),
            smart_token_threshold: 600,
        }
    }
}

/// Token budget enforced before an upstream model is called.
///
/// Usage is measured with the same heuristic as the `usage` block of a chat
/// completion (about four characters per token). A request is charged for its
/// prompt and its reply only when an upstream model answered it: a request that
/// fails, and a reply served from the response cache, cost nothing. Usage is
/// kept in memory, so it starts from zero after a restart.
///
/// The gateway authenticates with one shared token, so the `user` of a request
/// is a name the caller chose, not an identity: a caller can name a new user for
/// every request and never meet `max_tokens_per_user`. Set `max_tokens_total`
/// to bound what the token as a whole can spend.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct BudgetConfig {
    /// Tokens one user may use per window.
    pub max_tokens_per_user: u64,
    /// Tokens all users together may use per window, whatever users the
    /// requests name. `0` (the default) sets no such limit.
    pub max_tokens_total: u64,
    /// Length of the budget window in seconds, counted from the user's first
    /// charge in it. `0` turns the reset off: the allowance then lasts until the
    /// gateway restarts.
    pub window_secs: u64,
    /// Maximum number of distinct users tracked at once. Past it, the user whose
    /// window started longest ago is forgotten (and so starts from a full
    /// allowance again).
    pub max_tracked_users: usize,
}

impl Default for BudgetConfig {
    fn default() -> Self {
        Self {
            max_tokens_per_user: 1_000_000,
            max_tokens_total: 0,
            window_secs: 86_400,
            max_tracked_users: 10_000,
        }
    }
}

/// Exact + semantic SQLite response cache settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ResponseCacheConfig {
    /// Whether response caching is enabled.
    pub enabled: bool,
    /// Path to the SQLite response cache database (`~` is expanded).
    pub db_path: PathBuf,
    /// Entry time-to-live, in seconds.
    pub ttl_secs: u64,
    /// Semantic trigram cosine similarity threshold in percent (`0..=100`).
    ///
    /// `100` (the default) means exact matches only. Lower values (for example
    /// `90`) also serve a cached reply for a *similar* prompt, which can return
    /// the wrong answer for near-duplicates such as "...in Python" versus
    /// "...in Rust", so fuzzy matching is opt-in.
    pub semantic_threshold_pct: u8,
    /// Maximum number of cached entries retained in SQLite.
    pub max_entries: usize,
}

impl Default for ResponseCacheConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            db_path: expand_tilde(Path::new("~/.nexus-zt/v5/response_cache.db")),
            ttl_secs: 3600,
            semantic_threshold_pct: 100,
            max_entries: 2000,
        }
    }
}

/// HTTP listener and request limits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct GatewayConfig {
    /// Address to bind the HTTP listener to.
    pub host: String,
    /// TCP port for the HTTP listener.
    pub port: u16,
    /// Bearer token required on protected routes.
    pub token: String,
    /// Most chat-completion requests (`POST /v1/chat/completions`, the route that calls a model)
    /// handled at once. The next one is turned away with `503` and `Retry-After` instead of
    /// queueing. Other routes are not limited. At least 1.
    pub max_concurrent_requests: usize,
    /// Per-request timeout, in seconds.
    pub request_timeout_secs: u64,
}

/// Browser pool settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct BrowserConfig {
    /// Chromium instances reachable over the DevTools protocol.
    pub chromium_instances: Vec<ChromiumInstance>,
    /// Optional Firefox sidecar speaking WebDriver BiDi.
    pub firefox_sidecar: Option<FirefoxSidecar>,
    /// Whether browser profiles are discarded after each request.
    pub ephemeral: bool,
    /// Maximum number of concurrent browser contexts per user.
    pub max_contexts_per_user: usize,
}

/// One Chromium instance controlled over CDP.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChromiumInstance {
    /// CDP/DevTools port.
    pub port: u16,
    /// Provider identifiers routed to this instance.
    pub providers: Vec<String>,
    /// Optional path to a Chromium executable.
    pub executable_path: Option<String>,
}

/// Firefox sidecar configuration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct FirefoxSidecar {
    /// WebSocket endpoint of the Playwright BiDi sidecar.
    pub endpoint: String,
    /// Provider identifiers routed to the sidecar.
    pub providers: Vec<String>,
}

/// Outbound network configuration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct NetworkConfig {
    /// Optional WireGuard tunnel.
    pub wireguard: Option<WireGuardConfig>,
    /// Optional Shadowsocks proxy.
    pub shadowsocks: Option<ShadowsocksConfig>,
}

/// WireGuard tunnel parameters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WireGuardConfig {
    /// Tunnel private key.
    pub private_key: String,
    /// Peer public key.
    pub peer_public_key: String,
    /// Peer endpoint as `host:port`.
    pub endpoint: String,
}

/// Shadowsocks proxy parameters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShadowsocksConfig {
    /// Proxy server as `host:port`.
    pub server: String,
    /// Proxy password.
    pub password: String,
    /// Cipher method.
    pub method: String,
}

/// Credential store configuration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AuthConfig {
    /// Path to the SQLite session database.
    pub db_path: PathBuf,
    /// Where the master encryption key is obtained.
    pub master_key_source: MasterKeySource,
}

/// Source of the master encryption key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum MasterKeySource {
    /// Read the key from the OS keyring.
    #[default]
    Keyring,
    /// Read the key from a file on disk.
    File(PathBuf),
}

/// Upstream provider configuration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProvidersConfig {
    /// API key for Kimi via the NVIDIA endpoint, if configured.
    pub kimi_api_key: Option<String>,
    /// Base URL of the NVIDIA-compatible API.
    pub nvidia_base_url: Option<String>,
}

/// Local secret broker settings.
///
/// In the self-hosted profile the broker is a local basil-core service, not the
/// kernel-authorized `credsd` daemon described in the v5 roadmap. The roadmap
/// field `credsd_socket` is therefore named `broker_socket` here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SecretsConfig {
    /// Path to the local broker socket.
    pub broker_socket: PathBuf,
    /// Logical names used to resolve credentials from the broker.
    pub credential_names: CredentialNames,
}

/// Logical credential names resolved through the secret broker.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CredentialNames {
    /// Name of the browser session-cookie bundle.
    pub session_cookies: String,
    /// Name of the upstream provider token bundle.
    pub provider_tokens: String,
    /// Name of the audit signing key.
    pub audit_signing_key: String,
}

/// Cryptographic provider settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct CryptoConfig {
    /// Whether a FIPS-validated `aws-lc-rs` build is required.
    pub fips_enabled: bool,
    /// Whether to prefer post-quantum key exchange (X25519MLKEM768).
    pub pqc_enabled: bool,
}

/// Agent engine settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AgentConfig {
    /// Maximum number of agent loop iterations per request.
    pub max_iterations: usize,
    /// Strategy used when the conversation context exceeds its budget.
    pub context_manager: ContextStrategy,
}

/// Strategy applied when the agent context exceeds its budget.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ContextStrategy {
    /// Compact older messages into a summary.
    #[default]
    Summarize,
    /// Move older messages to external storage.
    Offload,
    /// Drop the oldest messages to fit the budget.
    EmergencyTruncate,
}

/// Durable runtime settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct DurableConfig {
    /// Selected durable backend.
    pub backend: DurableBackendConfig,
}

/// Durable execution backend available in the self-hosted profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DurableBackendConfig {
    /// SQLite-backed local runtime.
    SelfHosted {
        /// Path to the SQLite database holding durable state.
        db_path: PathBuf,
    },
}

impl Default for GatewayConfig {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".to_owned(),
            port: 3002,
            token: String::new(),
            max_concurrent_requests: 100,
            request_timeout_secs: 120,
        }
    }
}

impl GatewayConfig {
    /// Check that a bearer token is configured.
    ///
    /// The authentication middleware never authenticates against an empty
    /// token, so a gateway started without one would boot and then answer every
    /// protected request with `401`. Binaries call this right after loading the
    /// configuration to fail fast with an actionable message instead.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigError::EmptyGatewayToken`] when the token is empty or
    /// only whitespace.
    pub fn require_token(&self) -> Result<(), ConfigError> {
        if self.token.trim().is_empty() {
            return Err(ConfigError::EmptyGatewayToken);
        }
        Ok(())
    }
}

impl Default for BrowserConfig {
    fn default() -> Self {
        Self {
            chromium_instances: Vec::new(),
            firefox_sidecar: None,
            ephemeral: true,
            max_contexts_per_user: 5,
        }
    }
}

impl Default for ChromiumInstance {
    fn default() -> Self {
        Self {
            port: 9222,
            providers: Vec::new(),
            executable_path: None,
        }
    }
}

impl Default for FirefoxSidecar {
    fn default() -> Self {
        Self {
            endpoint: "ws://127.0.0.1:9224/bidi".to_owned(),
            providers: Vec::new(),
        }
    }
}

impl Default for WireGuardConfig {
    fn default() -> Self {
        Self {
            private_key: String::new(),
            peer_public_key: String::new(),
            endpoint: "vpn.example.com:51820".to_owned(),
        }
    }
}

impl Default for ShadowsocksConfig {
    fn default() -> Self {
        Self {
            server: "127.0.0.1:8388".to_owned(),
            password: String::new(),
            method: "aes-256-gcm".to_owned(),
        }
    }
}

impl Default for AuthConfig {
    fn default() -> Self {
        Self {
            db_path: expand_tilde(Path::new("~/.nexus-zt/sessions.db")),
            master_key_source: MasterKeySource::Keyring,
        }
    }
}

impl Default for ProvidersConfig {
    fn default() -> Self {
        Self {
            kimi_api_key: None,
            nvidia_base_url: Some("https://integrate.api.nvidia.com/v1".to_owned()),
        }
    }
}

impl Default for SecretsConfig {
    fn default() -> Self {
        Self {
            broker_socket: expand_tilde(Path::new("~/.nexus-zt/basil/broker.sock")),
            credential_names: CredentialNames::default(),
        }
    }
}

impl Default for CredentialNames {
    fn default() -> Self {
        Self {
            session_cookies: "nexus/session-cookies".to_owned(),
            provider_tokens: "nexus/provider-tokens".to_owned(),
            audit_signing_key: "nexus/audit-signing-key".to_owned(),
        }
    }
}

impl Default for AgentConfig {
    fn default() -> Self {
        Self {
            max_iterations: 20,
            context_manager: ContextStrategy::Summarize,
        }
    }
}

impl Default for DurableBackendConfig {
    fn default() -> Self {
        Self::SelfHosted {
            db_path: expand_tilde(Path::new("~/.nexus-zt/v5/durable.db")),
        }
    }
}

/// Resilience layer settings consumed by the gateway.
///
/// The v5 roadmap references `nexus_core::v4::ResilienceConfig`; this project
/// deliberately has no `v4` module, so the type lives here and is wired by the
/// gateway. The failure rate is expressed as an integer percentage (0–100) so
/// the type stays `Eq` (the parent [`Config`] derives `Eq`).
///
/// The circuit breaker and the time limiter guard the chat-completion route
/// only; the health, metrics, admin and UI routes are never refused by them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ResilienceConfig {
    /// Whether the circuit breaker guards the chat-completion route.
    pub circuit_breaker_enabled: bool,
    /// Share of the calls in the window that must fail to open the circuit, as a
    /// percentage (1–100). A call fails when the model route answers `502`,
    /// `504` or `408`, or runs past `timeout_secs`; budget refusals (`429`),
    /// bad requests (`4xx`) and a gateway with no model configured (`503`) do not
    /// count.
    pub failure_rate_percent: u32,
    /// Calls the window must hold before the failure rate is judged, so that one
    /// failure out of one call does not open the circuit. At least 1.
    pub sliding_window_size: usize,
    /// How far back the circuit breaker looks, in seconds. Older calls are
    /// forgotten. At least 1.
    pub window_secs: u64,
    /// Per-request time-limiter timeout, in seconds. It also bounds one call of
    /// the upstream provider.
    pub timeout_secs: u64,
    /// Maximum attempts (including the first) for the retry layer. Only a
    /// failure that a second attempt can cure is retried (a network error, or an
    /// upstream `408`/`425`/`429`/`500`/`502`/`503`/`504`).
    pub retry_max_attempts: usize,
}

impl Default for ResilienceConfig {
    fn default() -> Self {
        Self {
            circuit_breaker_enabled: true,
            failure_rate_percent: 50,
            sliding_window_size: 10,
            window_secs: 60,
            timeout_secs: 120,
            retry_max_attempts: 3,
        }
    }
}

/// Recursive expansion of `${ENV_VAR}` references in every string field.
trait ExpandEnv {
    fn expand_env(&mut self) -> Result<(), ConfigError>;
}

/// Index of the `}` that closes a placeholder whose body starts at `tail[0]`.
///
/// Nested `${...}` inside the body (a default that is itself a placeholder) are
/// balanced, so `${A:-${B}}` closes at the outer brace.
fn placeholder_end(tail: &str) -> Option<usize> {
    let bytes = tail.as_bytes();
    let mut depth = 1usize;
    let mut index = 0usize;
    while index < bytes.len() {
        match bytes[index] {
            b'$' if bytes.get(index + 1) == Some(&b'{') => {
                depth += 1;
                index += 2;
                continue;
            }
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(index);
                }
            }
            _ => {}
        }
        index += 1;
    }
    None
}

fn expand_env_string(input: &str) -> Result<String, ConfigError> {
    let mut current = input.to_owned();
    let mut steps = 0usize;

    while let Some(start) = current.find("${") {
        let tail = &current[start + 2..];
        let end = placeholder_end(tail)
            .ok_or_else(|| ConfigError::UnterminatedPlaceholder(current.clone()))?;
        let body = &tail[..end];
        let (name, default) = match body.split_once(":-") {
            Some((name, default)) => (name, Some(default)),
            None => (body, None),
        };
        if name.is_empty() {
            return Err(ConfigError::EmptyEnvVarName(current.clone()));
        }

        let value = match std::env::var(name) {
            Ok(value) => Some(value),
            Err(std::env::VarError::NotPresent) => None,
            Err(std::env::VarError::NotUnicode(_)) => {
                return Err(ConfigError::MissingEnvVar(name.to_owned()));
            }
        };
        // `NAME=${NAME}` is an unfilled template line, not a value.
        let unfilled = value
            .as_deref()
            .is_some_and(|value| value.trim() == format!("${{{name}}}"));
        let replacement = match (value, default) {
            (Some(_), Some(default)) if unfilled => default.to_owned(),
            (Some(value), Some(default)) => {
                if value.is_empty() {
                    default.to_owned()
                } else {
                    value
                }
            }
            (None, Some(default)) => default.to_owned(),
            (Some(_), None) if unfilled => {
                return Err(ConfigError::UnfilledPlaceholder(name.to_owned()));
            }
            (Some(value), None) => value,
            (None, None) => return Err(ConfigError::MissingEnvVar(name.to_owned())),
        };
        let stop = start + 2 + end + 1;
        current.replace_range(start..stop, &replacement);

        steps += 1;
        if steps > MAX_EXPANSION_DEPTH {
            return Err(ConfigError::ExpansionTooDeep(MAX_EXPANSION_DEPTH));
        }
    }

    Ok(current)
}

impl ExpandEnv for String {
    fn expand_env(&mut self) -> Result<(), ConfigError> {
        *self = expand_env_string(self)?;
        Ok(())
    }
}

impl ExpandEnv for PathBuf {
    fn expand_env(&mut self) -> Result<(), ConfigError> {
        *self = PathBuf::from(expand_env_string(&self.to_string_lossy())?);
        Ok(())
    }
}

impl<T: ExpandEnv> ExpandEnv for Option<T> {
    fn expand_env(&mut self) -> Result<(), ConfigError> {
        if let Some(inner) = self {
            inner.expand_env()?;
        }
        Ok(())
    }
}

impl<T: ExpandEnv> ExpandEnv for Vec<T> {
    fn expand_env(&mut self) -> Result<(), ConfigError> {
        for item in self {
            item.expand_env()?;
        }
        Ok(())
    }
}

impl ExpandEnv for GatewayConfig {
    fn expand_env(&mut self) -> Result<(), ConfigError> {
        self.host.expand_env()?;
        self.token.expand_env()?;
        Ok(())
    }
}

impl ExpandEnv for ChromiumInstance {
    fn expand_env(&mut self) -> Result<(), ConfigError> {
        self.executable_path.expand_env()?;
        self.providers.expand_env()?;
        Ok(())
    }
}

impl ExpandEnv for FirefoxSidecar {
    fn expand_env(&mut self) -> Result<(), ConfigError> {
        self.endpoint.expand_env()?;
        self.providers.expand_env()?;
        Ok(())
    }
}

impl ExpandEnv for BrowserConfig {
    fn expand_env(&mut self) -> Result<(), ConfigError> {
        self.chromium_instances.expand_env()?;
        self.firefox_sidecar.expand_env()?;
        Ok(())
    }
}

impl ExpandEnv for WireGuardConfig {
    fn expand_env(&mut self) -> Result<(), ConfigError> {
        self.private_key.expand_env()?;
        self.peer_public_key.expand_env()?;
        self.endpoint.expand_env()?;
        Ok(())
    }
}

impl ExpandEnv for ShadowsocksConfig {
    fn expand_env(&mut self) -> Result<(), ConfigError> {
        self.server.expand_env()?;
        self.password.expand_env()?;
        self.method.expand_env()?;
        Ok(())
    }
}

impl ExpandEnv for NetworkConfig {
    fn expand_env(&mut self) -> Result<(), ConfigError> {
        self.wireguard.expand_env()?;
        self.shadowsocks.expand_env()?;
        Ok(())
    }
}

impl ExpandEnv for MasterKeySource {
    fn expand_env(&mut self) -> Result<(), ConfigError> {
        if let Self::File(path) = self {
            path.expand_env()?;
        }
        Ok(())
    }
}

impl ExpandEnv for AuthConfig {
    fn expand_env(&mut self) -> Result<(), ConfigError> {
        self.db_path.expand_env()?;
        self.master_key_source.expand_env()?;
        Ok(())
    }
}

impl ExpandEnv for ProvidersConfig {
    fn expand_env(&mut self) -> Result<(), ConfigError> {
        self.kimi_api_key.expand_env()?;
        self.nvidia_base_url.expand_env()?;
        Ok(())
    }
}

impl ExpandEnv for CredentialNames {
    fn expand_env(&mut self) -> Result<(), ConfigError> {
        self.session_cookies.expand_env()?;
        self.provider_tokens.expand_env()?;
        self.audit_signing_key.expand_env()?;
        Ok(())
    }
}

impl ExpandEnv for SecretsConfig {
    fn expand_env(&mut self) -> Result<(), ConfigError> {
        self.broker_socket.expand_env()?;
        self.credential_names.expand_env()?;
        Ok(())
    }
}

impl ExpandEnv for CryptoConfig {
    fn expand_env(&mut self) -> Result<(), ConfigError> {
        Ok(())
    }
}

impl ExpandEnv for ContextStrategy {
    fn expand_env(&mut self) -> Result<(), ConfigError> {
        Ok(())
    }
}

impl ExpandEnv for AgentConfig {
    fn expand_env(&mut self) -> Result<(), ConfigError> {
        self.context_manager.expand_env()?;
        Ok(())
    }
}

impl ExpandEnv for DurableBackendConfig {
    fn expand_env(&mut self) -> Result<(), ConfigError> {
        let Self::SelfHosted { db_path } = self;
        db_path.expand_env()?;
        Ok(())
    }
}

impl ExpandEnv for DurableConfig {
    fn expand_env(&mut self) -> Result<(), ConfigError> {
        self.backend.expand_env()?;
        Ok(())
    }
}

impl ExpandEnv for ResilienceConfig {
    fn expand_env(&mut self) -> Result<(), ConfigError> {
        // No string or path fields to expand.
        Ok(())
    }
}

impl ExpandEnv for Config {
    fn expand_env(&mut self) -> Result<(), ConfigError> {
        self.gateway.expand_env()?;
        self.browser.expand_env()?;
        self.network.expand_env()?;
        self.auth.expand_env()?;
        self.providers.expand_env()?;
        self.secrets.expand_env()?;
        self.crypto.expand_env()?;
        self.agent.expand_env()?;
        self.durable.expand_env()?;
        self.resilience.expand_env()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn budget_defaults_to_one_million_tokens_per_day() {
        let budget = Config::default().budget;
        assert_eq!(budget.max_tokens_per_user, 1_000_000);
        assert_eq!(budget.window_secs, 86_400);
        assert_eq!(budget.max_tracked_users, 10_000);
        assert_eq!(budget.max_tokens_total, 0, "no ceiling over all users");
    }

    #[test]
    fn the_ceiling_over_all_users_is_read_from_the_budget_section() {
        let config: Config =
            toml::from_str("[budget]\nmax_tokens_total = 5000000\n").expect("valid TOML");
        assert_eq!(config.budget.max_tokens_total, 5_000_000);
        assert_eq!(
            config.budget.max_tokens_per_user,
            BudgetConfig::default().max_tokens_per_user
        );
    }

    #[test]
    fn budget_section_overrides_only_the_keys_it_names() {
        let config: Config =
            toml::from_str("[budget]\nmax_tokens_per_user = 500\nwindow_secs = 60\n")
                .expect("valid TOML");
        assert_eq!(config.budget.max_tokens_per_user, 500);
        assert_eq!(config.budget.window_secs, 60);
        assert_eq!(
            config.budget.max_tracked_users,
            BudgetConfig::default().max_tracked_users
        );
    }

    #[test]
    fn a_config_without_a_budget_section_uses_the_defaults() {
        let config: Config = toml::from_str("[gateway]\nport = 3002\n").expect("valid TOML");
        assert_eq!(config.budget, BudgetConfig::default());
    }

    #[test]
    fn resilience_defaults_let_a_small_gateway_trip_its_breaker() {
        let resilience = ResilienceConfig::default();
        assert!(resilience.circuit_breaker_enabled);
        assert_eq!(resilience.failure_rate_percent, 50);
        // A gateway that serves a few requests a minute never sees 100 calls in a window.
        assert_eq!(resilience.sliding_window_size, 10);
        assert_eq!(resilience.window_secs, 60);
        assert_eq!(resilience.timeout_secs, 120);
        assert_eq!(resilience.retry_max_attempts, 3);
    }

    #[test]
    fn a_resilience_section_overrides_only_the_keys_it_names() {
        let config: Config =
            toml::from_str("[resilience]\ncircuit_breaker_enabled = false\nwindow_secs = 30\n")
                .expect("valid TOML");
        let resilience = config.resilience.expect("the section is present");
        assert!(!resilience.circuit_breaker_enabled);
        assert_eq!(resilience.window_secs, 30);
        assert_eq!(
            resilience.failure_rate_percent,
            ResilienceConfig::default().failure_rate_percent
        );
        assert_eq!(
            resilience.sliding_window_size,
            ResilienceConfig::default().sliding_window_size
        );
    }

    fn test_env(name: &str) -> String {
        format!("NEXUS_ZT_TEST_{}_{}", std::process::id(), name)
    }

    #[test]
    fn defaults_are_usable() {
        let config = Config::default();
        assert_eq!(config.gateway.host, "127.0.0.1");
        assert_eq!(config.gateway.port, 3002);
        assert_eq!(config.gateway.max_concurrent_requests, 100);
        assert_eq!(config.gateway.request_timeout_secs, 120);
        assert!(config.browser.ephemeral);
        assert_eq!(config.browser.max_contexts_per_user, 5);
        assert!(config.network.wireguard.is_none());
        assert!(config.network.shadowsocks.is_none());
        assert!(matches!(
            config.auth.master_key_source,
            MasterKeySource::Keyring
        ));
    }

    #[test]
    fn expands_env_placeholders() {
        let key = test_env("BASIC");
        std::env::set_var(&key, "secret-value");
        let input = format!("prefix-${{{}}}-suffix", key);

        assert_eq!(
            expand_env_string(&input).expect("expansion should succeed"),
            "prefix-secret-value-suffix"
        );

        std::env::remove_var(&key);
    }

    #[test]
    fn expands_nested_env_placeholders() {
        let inner = test_env("INNER");
        let outer = test_env("OUTER");
        std::env::set_var(&inner, "deep-value");
        std::env::set_var(&outer, format!("${{{}}}", inner));
        let input = format!("${{{}}}", outer);

        assert_eq!(
            expand_env_string(&input).expect("nested expansion should succeed"),
            "deep-value"
        );

        std::env::remove_var(&outer);
        std::env::remove_var(&inner);
    }

    #[test]
    fn reports_missing_env_var() {
        let key = test_env("NEVER_SET");
        let input = format!("${{{}}}", key);
        assert!(matches!(
            expand_env_string(&input),
            Err(ConfigError::MissingEnvVar(name)) if name == key
        ));
    }

    #[test]
    fn default_applies_only_when_the_variable_is_unset_or_empty() {
        let unset = test_env("DEFAULT_UNSET");
        let empty = test_env("DEFAULT_EMPTY");
        let set = test_env("DEFAULT_SET");
        std::env::set_var(&empty, "");
        std::env::set_var(&set, "real");

        let with_default = |name: &str| expand_env_string(&format!("[${{{name}:-fallback}}]"));
        assert_eq!(with_default(&unset).expect("unset"), "[fallback]");
        assert_eq!(with_default(&empty).expect("empty"), "[fallback]");
        assert_eq!(with_default(&set).expect("set"), "[real]");

        // An empty default is allowed and yields an empty string.
        assert_eq!(
            expand_env_string(&format!("${{{unset}:-}}")).expect("empty default"),
            ""
        );
        // Without a default an empty value is still a value (unchanged behaviour).
        assert_eq!(
            expand_env_string(&format!("${{{empty}}}")).expect("empty value"),
            ""
        );

        std::env::remove_var(&empty);
        std::env::remove_var(&set);
    }

    #[test]
    fn default_may_be_a_placeholder_and_is_only_expanded_when_used() {
        let primary = test_env("NESTED_PRIMARY");
        let secondary = test_env("NESTED_SECONDARY");
        let never_set = test_env("NESTED_NEVER_SET");
        std::env::set_var(&secondary, "from-secondary");

        let input = format!("${{{primary}:-${{{secondary}}}}}");
        assert_eq!(
            expand_env_string(&input).expect("falls back to secondary"),
            "from-secondary"
        );

        // The default references a variable that does not exist, but the
        // primary is set, so the default is never evaluated.
        std::env::set_var(&primary, "from-primary");
        let input = format!("${{{primary}:-${{{never_set}}}}}");
        assert_eq!(
            expand_env_string(&input).expect("default is lazy"),
            "from-primary"
        );

        std::env::remove_var(&primary);
        std::env::remove_var(&secondary);
    }

    #[test]
    fn unfilled_template_line_is_not_reported_as_a_cycle() {
        let key = test_env("UNFILLED");
        std::env::set_var(&key, format!("${{{key}}}"));

        // No default: a precise error rather than "possible cycle".
        assert!(matches!(
            expand_env_string(&format!("${{{key}}}")),
            Err(ConfigError::UnfilledPlaceholder(name)) if name == key
        ));
        // With a default it behaves like an unset variable.
        assert_eq!(
            expand_env_string(&format!("${{{key}:-fallback}}")).expect("default applies"),
            "fallback"
        );

        std::env::remove_var(&key);
    }

    #[test]
    fn real_cycles_are_still_detected() {
        let a = test_env("CYCLE_A");
        let b = test_env("CYCLE_B");
        std::env::set_var(&a, format!("${{{b}}}"));
        std::env::set_var(&b, format!("${{{a}}}"));

        assert!(matches!(
            expand_env_string(&format!("${{{a}}}")),
            Err(ConfigError::ExpansionTooDeep(_))
        ));

        std::env::remove_var(&a);
        std::env::remove_var(&b);
    }

    #[test]
    fn require_token_rejects_empty_and_blank_tokens() {
        let mut gateway = GatewayConfig::default();
        assert!(matches!(
            gateway.require_token(),
            Err(ConfigError::EmptyGatewayToken)
        ));
        gateway.token = "   ".to_owned();
        assert!(matches!(
            gateway.require_token(),
            Err(ConfigError::EmptyGatewayToken)
        ));
        gateway.token = "secret".to_owned();
        assert!(gateway.require_token().is_ok());
    }

    #[test]
    fn reports_malformed_placeholders() {
        assert!(matches!(
            expand_env_string("value-${UNCLOSED"),
            Err(ConfigError::UnterminatedPlaceholder(_))
        ));
        assert!(matches!(
            expand_env_string("value-${}"),
            Err(ConfigError::EmptyEnvVarName(_))
        ));
    }

    #[test]
    fn parses_minimal_toml_with_defaults() {
        let source = r#"
[gateway]
host = "0.0.0.0"
port = 4002
"#;
        let config: Config = toml::from_str(source).expect("minimal TOML should parse");
        assert_eq!(config.gateway.host, "0.0.0.0");
        assert_eq!(config.gateway.port, 4002);
        assert_eq!(config.gateway.token, "");
        assert!(config.browser.ephemeral);
        assert!(config.providers.nvidia_base_url.is_some());
    }

    #[test]
    fn parses_file_master_key_source() {
        let source = r#"
[auth]
db_path = "sessions.db"
master_key_source = { File = "master.key" }
"#;
        let config: Config = toml::from_str(source).expect("TOML should parse");
        assert_eq!(
            config.auth.master_key_source,
            MasterKeySource::File(PathBuf::from("master.key"))
        );
    }

    #[test]
    fn expands_env_in_paths_vectors_and_options() {
        let key = test_env("EXEC");
        std::env::set_var(&key, "/opt/chrome/chrome");
        let source = format!(
            r#"
[[browser.chromium_instances]]
port = 9222
providers = ["web"]
executable_path = "${{{key}}}"

[auth]
db_path = "${{{key}}}/sessions.db"
"#,
            key = key
        );

        let mut config: Config = toml::from_str(&source).expect("TOML should parse");
        config.expand_env().expect("expansion should succeed");

        assert_eq!(
            config.browser.chromium_instances[0]
                .executable_path
                .as_deref(),
            Some("/opt/chrome/chrome")
        );
        assert_eq!(
            config.auth.db_path,
            PathBuf::from("/opt/chrome/chrome/sessions.db")
        );

        std::env::remove_var(&key);
    }

    #[test]
    fn load_reads_file_and_expands_nested_fields() {
        let token_key = test_env("TOKEN");
        let kimi_key = test_env("KIMI");
        std::env::set_var(&token_key, "token-from-env");
        std::env::set_var(&kimi_key, "key-from-env");

        let path = std::env::temp_dir().join(format!(
            "nexus-zt-config-{}-{}.toml",
            std::process::id(),
            "load"
        ));
        let text = format!(
            r#"
[gateway]
host = "127.0.0.1"
port = 3002
token = "${{{token}}}"

[providers]
kimi_api_key = "${{{kimi}}}"
"#,
            token = token_key,
            kimi = kimi_key
        );
        std::fs::write(&path, text).expect("temp config should be written");

        let config = Config::load(&path).expect("config should load");
        assert_eq!(config.gateway.token, "token-from-env");
        assert_eq!(
            config.providers.kimi_api_key.as_deref(),
            Some("key-from-env")
        );

        std::fs::remove_file(&path).expect("temp config should be removed");
        std::env::remove_var(&kimi_key);
        std::env::remove_var(&token_key);
    }

    #[test]
    fn v5_sections_are_optional_and_default_to_self_hosted_values() {
        let config = Config::default();
        assert!(config.secrets.is_none());
        assert!(config.crypto.is_none());
        assert!(config.agent.is_none());
        assert!(config.durable.is_none());

        let secrets = SecretsConfig::default();
        assert_eq!(
            secrets.broker_socket,
            expand_tilde(Path::new("~/.nexus-zt/basil/broker.sock"))
        );
        assert_eq!(
            secrets.credential_names.session_cookies,
            "nexus/session-cookies"
        );
        assert_eq!(
            secrets.credential_names.provider_tokens,
            "nexus/provider-tokens"
        );
        assert_eq!(
            secrets.credential_names.audit_signing_key,
            "nexus/audit-signing-key"
        );

        let crypto = CryptoConfig::default();
        assert!(!crypto.fips_enabled);
        assert!(!crypto.pqc_enabled);

        let agent = AgentConfig::default();
        assert_eq!(agent.max_iterations, 20);
        assert_eq!(agent.context_manager, ContextStrategy::Summarize);

        assert_eq!(
            DurableConfig::default().backend,
            DurableBackendConfig::SelfHosted {
                db_path: expand_tilde(Path::new("~/.nexus-zt/v5/durable.db"))
            }
        );
    }

    #[test]
    fn default_paths_expand_tilde_instead_of_staying_literal() {
        // Regression: defaults built via `unwrap_or_default()` (no TOML
        // section) bypass `expand_tilde_paths`, so each Default must expand
        // `~` itself. A literal `~` path makes sqlite open
        // `<cwd>/~/.nexus-zt/...` instead of the home directory.
        let home_set =
            std::env::var_os("USERPROFILE").is_some() || std::env::var_os("HOME").is_some();
        if !home_set {
            return;
        }
        let paths = [
            AuthConfig::default().db_path,
            ResponseCacheConfig::default().db_path,
            SecretsConfig::default().broker_socket,
            match DurableBackendConfig::default() {
                DurableBackendConfig::SelfHosted { db_path } => db_path,
            },
        ];
        for path in &paths {
            assert!(
                !path.starts_with("~"),
                "default path must not stay literal: {path:?}"
            );
            assert!(
                path.is_absolute(),
                "default path must be absolute after expansion: {path:?}"
            );
        }
    }

    #[test]
    fn parses_v5_sections_from_toml() {
        let source = r#"
[secrets]
broker_socket = "/run/basil/broker.sock"

[secrets.credential_names]
session_cookies = "custom/cookies"
provider_tokens = "custom/tokens"
audit_signing_key = "custom/audit-key"

[crypto]
fips_enabled = true
pqc_enabled = true

[agent]
max_iterations = 12
context_manager = "Offload"

[durable]
backend = { SelfHosted = { db_path = "/var/lib/nexus/durable.db" } }
"#;
        let config: Config = toml::from_str(source).expect("v5 TOML should parse");

        let secrets = config.secrets.expect("secrets section should be present");
        assert_eq!(
            secrets.broker_socket,
            PathBuf::from("/run/basil/broker.sock")
        );
        assert_eq!(secrets.credential_names.session_cookies, "custom/cookies");
        assert_eq!(secrets.credential_names.provider_tokens, "custom/tokens");
        assert_eq!(
            secrets.credential_names.audit_signing_key,
            "custom/audit-key"
        );

        let crypto = config.crypto.expect("crypto section should be present");
        assert!(crypto.fips_enabled);
        assert!(crypto.pqc_enabled);

        let agent = config.agent.expect("agent section should be present");
        assert_eq!(agent.max_iterations, 12);
        assert_eq!(agent.context_manager, ContextStrategy::Offload);

        let durable = config.durable.expect("durable section should be present");
        assert_eq!(
            durable.backend,
            DurableBackendConfig::SelfHosted {
                db_path: PathBuf::from("/var/lib/nexus/durable.db")
            }
        );
    }

    #[test]
    fn expands_env_in_v5_nested_fields() {
        let broker_key = test_env("V5_BROKER");
        let cookies_key = test_env("V5_COOKIES");
        let db_key = test_env("V5_DB");
        std::env::set_var(&broker_key, "/tmp/broker.sock");
        std::env::set_var(&cookies_key, "env/cookies");
        std::env::set_var(&db_key, "/tmp/durable.db");

        let source = format!(
            r#"
[secrets]
broker_socket = "${{{broker}}}"

[secrets.credential_names]
session_cookies = "${{{cookies}}}"

[durable]
backend = {{ SelfHosted = {{ db_path = "${{{db}}}" }} }}
"#,
            broker = broker_key,
            cookies = cookies_key,
            db = db_key
        );

        let mut config: Config = toml::from_str(&source).expect("TOML should parse");
        config.expand_env().expect("expansion should succeed");

        let secrets = config.secrets.expect("secrets section should be present");
        assert_eq!(secrets.broker_socket, PathBuf::from("/tmp/broker.sock"));
        assert_eq!(secrets.credential_names.session_cookies, "env/cookies");

        let durable = config.durable.expect("durable section should be present");
        assert_eq!(
            durable.backend,
            DurableBackendConfig::SelfHosted {
                db_path: PathBuf::from("/tmp/durable.db")
            }
        );

        std::env::remove_var(&db_key);
        std::env::remove_var(&cookies_key);
        std::env::remove_var(&broker_key);
    }

    #[test]
    fn load_expands_token_and_v5_secret_references() {
        let token_key = test_env("V5_TOKEN");
        let cookies_key = test_env("V5_LOAD_COOKIES");
        std::env::set_var(&token_key, "token-from-env");
        std::env::set_var(&cookies_key, "cookies-from-env");

        let path = std::env::temp_dir().join(format!(
            "nexus-zt-v5-config-{}-{}.toml",
            std::process::id(),
            "load"
        ));
        let text = format!(
            r#"
[gateway]
host = "127.0.0.1"
port = 3002
token = "${{{token}}}"

[secrets.credential_names]
session_cookies = "${{{cookies}}}"
"#,
            token = token_key,
            cookies = cookies_key
        );
        std::fs::write(&path, text).expect("temp config should be written");

        let config = Config::load(&path).expect("config should load");
        assert_eq!(config.gateway.token, "token-from-env");
        let secrets = config.secrets.expect("secrets section should be present");
        assert_eq!(secrets.credential_names.session_cookies, "cookies-from-env");
        assert_eq!(
            secrets.credential_names.provider_tokens,
            "nexus/provider-tokens"
        );

        std::fs::remove_file(&path).expect("temp config should be removed");
        std::env::remove_var(&cookies_key);
        std::env::remove_var(&token_key);
    }
}
