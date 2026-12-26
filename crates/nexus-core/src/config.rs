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

use nexus_acp::receipt::ComplianceMap;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;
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

    /// A compliance map references an unknown receipt kind code.
    #[error("compliance map references unknown receipt kind code {kind_code} for regulation {regulation_id}")]
    InvalidComplianceMap {
        /// Unknown receipt kind code.
        kind_code: u32,
        /// Regulation ID that references it.
        regulation_id: String,
    },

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
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// HTTP gateway settings.
    pub gateway: GatewayConfig,
    /// Browser pool settings.
    pub browser: BrowserConfig,
    /// Outbound network settings.
    pub network: NetworkConfig,
    /// Credential store settings.
    pub auth: AuthConfig,
    /// Multi-tenant authentication (tenants, users, sessions) settings.
    pub authn: Option<AuthnConfig>,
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
    /// ACP anchoring settings.
    pub acp: Option<AcpConfig>,
    /// RFC 3161 TSA verification and endpoint settings.
    pub tsa: Option<TsaConfig>,
    /// Optional external transparency repository publishers for landmarks.
    pub transparency: Option<TransparencyConfig>,
    /// Optional Active-Passive PostgreSQL high-availability settings.
    pub ha: Option<HaConfig>,
    /// Optional anonymous global attestation counter reporting settings.
    pub telemetry: Option<TelemetryConfig>,
}

/// Optional opt-in telemetry settings (`[telemetry]`) for reporting anonymous,
/// Ed25519-signed `tree_size` snapshots to a global attestation counter.
///
/// Disabled by default: nothing is ever sent unless `counter_url` is set,
/// `counter_env == "production"`, and `counter_salt` is configured.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TelemetryConfig {
    /// Base URL of the attestation counter service (e.g. `https://counter.example.com`).
    pub counter_url: Option<String>,
    /// Explicit environment label. Only `"production"` is ever reported.
    pub counter_env: String,
    /// Optional public category slug (`[a-z0-9][a-z0-9_-]{0,31}`, e.g. `"sazn"`, `"kitkraft"`).
    pub counter_app_tag: String,
    /// Opaque per-instance salt used to derive `log_id_hash = SHA-256(salt || 0x0A || pubkey)`.
    pub counter_salt: Option<String>,
    /// Coalescing debounce interval in seconds (`0` sends each seal immediately).
    pub counter_debounce_secs: u64,
    /// Include `pubkey_b64` in reports (required for self-hosted `open_signed` servers).
    pub counter_include_pubkey: bool,
}

impl Default for TelemetryConfig {
    fn default() -> Self {
        Self {
            counter_url: None,
            counter_env: "development".to_owned(),
            counter_app_tag: "other".to_owned(),
            counter_salt: None,
            counter_debounce_secs: 5,
            counter_include_pubkey: false,
        }
    }
}

impl TelemetryConfig {
    /// Validates an opt-in attestation counter configuration.
    pub fn validate(&self) -> Result<(), String> {
        let Some(url) = self
            .counter_url
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        else {
            return Ok(());
        };
        let is_https = url.starts_with("https://");
        let is_loopback = url.starts_with("http://127.0.0.1")
            || url.starts_with("http://localhost")
            || url.starts_with("http://[::1]");
        if !is_https && !is_loopback {
            return Err(
                "telemetry.counter_url must use https:// (http:// is only allowed for loopback)"
                    .to_owned(),
            );
        }
        let tag = self.counter_app_tag.trim();
        let valid_tag = !tag.is_empty()
            && tag.len() <= 32
            && (tag.as_bytes()[0].is_ascii_lowercase() || tag.as_bytes()[0].is_ascii_digit())
            && tag
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-');
        if !valid_tag {
            return Err("telemetry.counter_app_tag must match [a-z0-9][a-z0-9_-]{0,31}".to_owned());
        }
        if self.counter_env.trim() == "production"
            && self
                .counter_salt
                .as_deref()
                .map(str::trim)
                .is_none_or(str::is_empty)
        {
            return Err(
                "telemetry.counter_salt must be set when telemetry.counter_env = \"production\""
                    .to_owned(),
            );
        }
        Ok(())
    }
}

/// Operating mode for gateway high availability.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum HaMode {
    /// Default single-node SQLite / local JSONL mode.
    #[default]
    SingleNode,
    /// Multi-node Active-Passive PostgreSQL with advisory-lock fencing.
    ActivePassivePostgres,
}

/// Optional Active-Passive PostgreSQL HA settings (`[ha]`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct HaConfig {
    /// High-availability operating mode (defaults to `single_node`).
    pub mode: HaMode,
    /// PostgreSQL connection URL (e.g. `${NEXUS_ZT_POSTGRES_URL}`).
    pub postgres_url: Option<String>,
    /// Unique identifier for this gateway instance participating in election.
    pub holder_id: String,
    /// Advisory-lock heartbeat interval in seconds.
    pub heartbeat_secs: u64,
    /// Time after which a missing heartbeat triggers standby promotion.
    pub lease_timeout_secs: u64,
    /// Maximum connection pool size for `deadpool-postgres`.
    pub max_pool_size: usize,
}

impl Default for HaConfig {
    fn default() -> Self {
        Self {
            mode: HaMode::SingleNode,
            postgres_url: None,
            holder_id: "node-1".to_owned(),
            heartbeat_secs: 2,
            lease_timeout_secs: 10,
            max_pool_size: 16,
        }
    }
}

impl HaConfig {
    /// Validates HA configuration invariants fail-closed.
    pub fn validate(&self) -> Result<(), String> {
        if self.mode == HaMode::SingleNode {
            return Ok(());
        }
        let url = self
            .postgres_url
            .as_deref()
            .map(str::trim)
            .unwrap_or_default();
        if !(url.starts_with("postgres://") || url.starts_with("postgresql://")) {
            return Err("ha.postgres_url must start with postgres:// or postgresql://".to_owned());
        }
        if self.holder_id.trim().is_empty() {
            return Err("ha.holder_id must not be empty".to_owned());
        }
        if self.heartbeat_secs == 0 {
            return Err("ha.heartbeat_secs must be >= 1".to_owned());
        }
        if self.lease_timeout_secs <= self.heartbeat_secs {
            return Err("ha.lease_timeout_secs must exceed ha.heartbeat_secs".to_owned());
        }
        if self.max_pool_size == 0 {
            return Err("ha.max_pool_size must be >= 1".to_owned());
        }
        Ok(())
    }
}

/// RFC 3161 Time-Stamp Authority settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TsaConfig {
    /// HTTPS URL of the RFC 3161 Time-Stamp Authority.
    pub url: Option<String>,
    /// Request timeout in seconds.
    pub timeout_secs: u64,
    /// DER-encoded trusted X.509 root certificates as hex strings.
    pub trusted_roots: Vec<String>,
    /// Require verified TSA tokens before publishing checkpoints.
    pub require_verified: bool,
}

impl Default for TsaConfig {
    fn default() -> Self {
        Self {
            url: None,
            timeout_secs: 5,
            trusted_roots: Vec::new(),
            require_verified: true,
        }
    }
}

/// Optional external transparency repository targets for signed landmarks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub struct TransparencyConfig {
    /// GitHub Releases target (full release upload URL + bearer token env var name).
    pub github_release_url: Option<String>,
    /// Environment variable holding the GitHub API bearer token.
    pub github_token_env: Option<String>,
    /// CT-style HTTP transparency log endpoint URL.
    pub ct_log_url: Option<String>,
    /// S3/R2/IPFS HTTP endpoint URL for immutable landmark storage.
    pub object_store_url: Option<String>,
    /// Environment variable holding an optional bearer token for the object store.
    pub object_store_token_env: Option<String>,
}

/// ACP (Agent Client Protocol) settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub struct AcpConfig {
    /// External anchoring of receipt checkpoints.
    pub anchor: AnchorConfig,
}

/// External anchor settings for receipt checkpoints.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AnchorConfig {
    /// Whether checkpoints are anchored at all.
    pub enabled: bool,
    /// TSA endpoints, tried in order until one returns a valid token.
    pub providers: Vec<String>,
    /// PEM bundle of the TSA roots the gateway trusts.
    pub roots_file: Option<PathBuf>,
    /// Per-provider request timeout, in seconds.
    pub timeout_secs: u64,
    /// How often a checkpoint is published, in seconds.
    pub checkpoint_interval_secs: u64,
    /// Whether an anchor failure must fail the operation closed instead of
    /// degrading silently to an operator-only log.
    pub require_anchor: bool,
}

impl Default for AnchorConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            providers: Vec::new(),
            roots_file: None,
            timeout_secs: 10,
            checkpoint_interval_secs: 60,
            require_anchor: true,
        }
    }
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
        config.validate_compliance_maps()?;
        Ok(config)
    }

    /// Expand leading `~/` or `~\` in filesystem paths using `USERPROFILE` / `HOME`.
    fn expand_tilde_paths(&mut self) {
        self.auth.db_path = expand_tilde(&self.auth.db_path);
        if let MasterKeySource::File(path) = &mut self.auth.master_key_source {
            *path = expand_tilde(path);
        }
        if let Some(database) = self
            .authn
            .as_mut()
            .and_then(|authn| authn.database.as_mut())
        {
            *database = expand_tilde(database);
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

    /// Validate that every compliance map has at least one kind.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigError::InvalidComplianceMap`] when a compliance map
    /// has no kinds listed.
    fn validate_compliance_maps(&self) -> Result<(), ConfigError> {
        for cm in &self.gateway.compliance_maps {
            if cm.kinds.is_empty() {
                return Err(ConfigError::InvalidComplianceMap {
                    kind_code: 0,
                    regulation_id: cm.regulation_id.clone(),
                });
            }
        }
        Ok(())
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
#[serde(default, deny_unknown_fields)]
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
#[serde(default, deny_unknown_fields)]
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
#[serde(default, deny_unknown_fields)]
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
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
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
    /// Whether `POST /v1/auth/register` accepts self-registration. `false` (the default)
    /// admits only the first Owner of an empty installation (bootstrap) and users with
    /// an invitation; everyone else gets a typed 403.
    pub allow_registration: bool,
    /// Origins admitted by CORS (`scheme://host[:port]`, exact match). Empty (the
    /// default) denies every cross-origin request: the browser gets no
    /// `Access-Control-Allow-Origin` header.
    pub cors_allowed_origins: Vec<String>,
    /// Addresses (IP literals) of reverse proxies whose `X-Forwarded-For` header is
    /// trusted for the client address. Empty (the default): the header is ignored and
    /// the connection's peer address is the client.
    pub trusted_proxies: Vec<String>,
    /// Compliance maps: regulation ID -> set of trusted receipt kinds. Used to
    /// validate that a sealed receipt kind is trusted for the configured
    /// regulations (for example `EU AI Act` -> kind 7 `DomainAttestation`).
    /// Empty (the default) means every attested kind is accepted.
    pub compliance_maps: Vec<ComplianceMap>,
}

/// Browser pool settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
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
#[serde(default, deny_unknown_fields)]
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
#[serde(default, deny_unknown_fields)]
pub struct FirefoxSidecar {
    /// WebSocket endpoint of the Playwright BiDi sidecar.
    pub endpoint: String,
    /// Provider identifiers routed to the sidecar.
    pub providers: Vec<String>,
}

/// Outbound network configuration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub struct NetworkConfig {
    /// Optional WireGuard tunnel.
    pub wireguard: Option<WireGuardConfig>,
    /// Optional Shadowsocks proxy.
    pub shadowsocks: Option<ShadowsocksConfig>,
}

/// WireGuard tunnel parameters.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct WireGuardConfig {
    /// Tunnel private key.
    pub private_key: String,
    /// Peer public key.
    pub peer_public_key: String,
    /// Peer endpoint as `host:port`.
    pub endpoint: String,
}

/// Shadowsocks proxy parameters.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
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
#[serde(default, deny_unknown_fields)]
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

/// Multi-tenant authentication settings (tenants, users, sessions).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub struct AuthnConfig {
    /// Path to the authentication SQLite database.
    ///
    /// When unset, the gateway uses `tenants.sqlite3` in the ACP state
    /// directory.
    pub database: Option<PathBuf>,
}

/// Upstream provider configuration.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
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
#[serde(default, deny_unknown_fields)]
pub struct SecretsConfig {
    /// Path to the local broker socket.
    pub broker_socket: PathBuf,
    /// Logical names used to resolve credentials from the broker.
    pub credential_names: CredentialNames,
}

/// Logical credential names resolved through the secret broker.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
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
#[serde(default, deny_unknown_fields)]
pub struct CryptoConfig {
    /// Whether a FIPS-validated `aws-lc-rs` build is required.
    pub fips_enabled: bool,
    /// Whether to prefer post-quantum key exchange (X25519MLKEM768).
    pub pqc_enabled: bool,
}

/// Agent engine settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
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
#[serde(default, deny_unknown_fields)]
pub struct DurableConfig {
    /// Selected durable backend.
    pub backend: DurableBackendConfig,
}

/// Durable execution backend available in the self-hosted profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum DurableBackendConfig {
    /// SQLite-backed local runtime.
    SelfHosted {
        /// Path to the SQLite database holding durable state.
        db_path: PathBuf,
    },
}

/// A secret as `Debug` shows it: whether there is one, never what it is.
///
/// The `Debug` impls of the configuration structs that hold a credential print it through this
/// type, so logging a configuration (`{:?}`, `tracing::debug!(?config)`) or a panic message that
/// embeds one cannot leak the bearer token, a key or a password. A secret that is empty (or only
/// whitespace) is shown as `<empty>`, which is what a half-filled configuration looks like.
#[derive(Clone, Copy)]
pub struct Redacted {
    present: bool,
}

impl Redacted {
    /// Describe `secret` without revealing it.
    #[must_use]
    pub fn of(secret: impl AsRef<[u8]>) -> Self {
        Self {
            present: !secret.as_ref().iter().all(u8::is_ascii_whitespace),
        }
    }
}

impl fmt::Debug for Redacted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(if self.present {
            "<redacted>"
        } else {
            "<empty>"
        })
    }
}

impl fmt::Debug for GatewayConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Destructured, so that a new field cannot be left out of this impl by accident.
        let Self {
            host,
            port,
            token,
            max_concurrent_requests,
            request_timeout_secs,
            allow_registration,
            cors_allowed_origins,
            trusted_proxies,
            compliance_maps,
        } = self;
        f.debug_struct("GatewayConfig")
            .field("host", host)
            .field("port", port)
            .field("token", &Redacted::of(token))
            .field("max_concurrent_requests", max_concurrent_requests)
            .field("request_timeout_secs", request_timeout_secs)
            .field("allow_registration", allow_registration)
            .field("cors_allowed_origins", cors_allowed_origins)
            .field("trusted_proxies", trusted_proxies)
            .field("compliance_maps", &compliance_maps)
            .finish()
    }
}

impl fmt::Debug for WireGuardConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            private_key,
            peer_public_key,
            endpoint,
        } = self;
        f.debug_struct("WireGuardConfig")
            .field("private_key", &Redacted::of(private_key))
            .field("peer_public_key", peer_public_key)
            .field("endpoint", endpoint)
            .finish()
    }
}

impl fmt::Debug for ShadowsocksConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            server,
            password,
            method,
        } = self;
        f.debug_struct("ShadowsocksConfig")
            .field("server", server)
            .field("password", &Redacted::of(password))
            .field("method", method)
            .finish()
    }
}

impl fmt::Debug for ProvidersConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            kimi_api_key,
            nvidia_base_url,
        } = self;
        f.debug_struct("ProvidersConfig")
            .field("kimi_api_key", &kimi_api_key.as_ref().map(Redacted::of))
            .field("nvidia_base_url", nvidia_base_url)
            .finish()
    }
}

impl Default for GatewayConfig {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".to_owned(),
            port: 3002,
            token: String::new(),
            max_concurrent_requests: 100,
            request_timeout_secs: 120,
            allow_registration: false,
            cors_allowed_origins: Vec::new(),
            trusted_proxies: Vec::new(),
            compliance_maps: Vec::new(),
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
#[serde(default, deny_unknown_fields)]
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
        self.cors_allowed_origins.expand_env()?;
        self.trusted_proxies.expand_env()?;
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

impl ExpandEnv for BudgetConfig {
    fn expand_env(&mut self) -> Result<(), ConfigError> {
        // Numbers only.
        Ok(())
    }
}

/// The values are expanded; the keys (model names) are taken literally.
impl<T: ExpandEnv> ExpandEnv for BTreeMap<String, T> {
    fn expand_env(&mut self) -> Result<(), ConfigError> {
        for value in self.values_mut() {
            value.expand_env()?;
        }
        Ok(())
    }
}

impl ExpandEnv for RoutingConfig {
    fn expand_env(&mut self) -> Result<(), ConfigError> {
        self.fallback_chains.expand_env()?;
        self.smart_light_model.expand_env()?;
        self.smart_heavy_model.expand_env()?;
        Ok(())
    }
}

impl ExpandEnv for ResponseCacheConfig {
    fn expand_env(&mut self) -> Result<(), ConfigError> {
        self.db_path.expand_env()?;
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
        self.routing.expand_env()?;
        self.cache.expand_env()?;
        self.budget.expand_env()?;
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
        assert!(
            !config.gateway.allow_registration,
            "registration is closed by default"
        );
        assert!(
            config.gateway.cors_allowed_origins.is_empty(),
            "no cross-origin access by default"
        );
        assert!(
            config.gateway.trusted_proxies.is_empty(),
            "no proxy is trusted by default"
        );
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
    fn the_exposure_controls_are_read_from_the_gateway_section() {
        let source = r#"
[gateway]
allow_registration = true
cors_allowed_origins = ["https://console.example"]
trusted_proxies = ["10.0.0.1"]
"#;
        let config: Config = toml::from_str(source).expect("valid TOML");
        assert!(config.gateway.allow_registration);
        assert_eq!(
            config.gateway.cors_allowed_origins,
            vec!["https://console.example".to_owned()]
        );
        assert_eq!(config.gateway.trusted_proxies, vec!["10.0.0.1".to_owned()]);
        // The rest of the section keeps its defaults.
        assert_eq!(config.gateway.port, 3002);
    }

    #[test]
    fn the_gateway_debug_shows_no_secret_and_the_exposure_controls() {
        let gateway = GatewayConfig {
            token: "super-secret".to_owned(),
            allow_registration: true,
            cors_allowed_origins: vec!["https://console.example".to_owned()],
            ..GatewayConfig::default()
        };
        let shown = format!("{gateway:?}");
        assert!(!shown.contains("super-secret"), "{shown}");
        assert!(shown.contains("<redacted>"), "{shown}");
        assert!(shown.contains("allow_registration: true"), "{shown}");
        assert!(shown.contains("https://console.example"), "{shown}");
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

    // --- Strictness, expansion and redaction, checked over the whole configuration ----------

    /// Every section and key of [`Config`], with a placeholder in every string that can hold one
    /// (`FULLVAR` is replaced by the name of a test variable).
    ///
    /// Adding a field to the configuration makes `the_full_config_names_every_field` fail until
    /// it is added here, and that is what brings it under the expansion and strictness tests
    /// below: neither can be forgotten for a new section.
    const FULL_CONFIG: &str = r#"
[gateway]
host = "${FULLVAR}"
port = 3002
token = "${FULLVAR}"
max_concurrent_requests = 100
request_timeout_secs = 120
allow_registration = true
cors_allowed_origins = ["${FULLVAR}"]
trusted_proxies = ["${FULLVAR}"]

[browser]
ephemeral = true
max_contexts_per_user = 5

[[browser.chromium_instances]]
port = 9222
providers = ["${FULLVAR}", "kimi-web"]
executable_path = "${FULLVAR}"

[browser.firefox_sidecar]
endpoint = "${FULLVAR}"
providers = ["${FULLVAR}"]

[network.wireguard]
private_key = "${FULLVAR}"
peer_public_key = "${FULLVAR}"
endpoint = "${FULLVAR}"

[network.shadowsocks]
server = "${FULLVAR}"
password = "${FULLVAR}"
method = "${FULLVAR}"

[auth]
db_path = "${FULLVAR}"
master_key_source = { File = "${FULLVAR}" }

[providers]
kimi_api_key = "${FULLVAR}"
nvidia_base_url = "${FULLVAR}"

[secrets]
broker_socket = "${FULLVAR}"

[secrets.credential_names]
session_cookies = "${FULLVAR}"
provider_tokens = "${FULLVAR}"
audit_signing_key = "${FULLVAR}"

[crypto]
fips_enabled = false
pqc_enabled = false

[agent]
max_iterations = 10
context_manager = "Offload"

[durable.backend.SelfHosted]
db_path = "${FULLVAR}"

[resilience]
circuit_breaker_enabled = true
failure_rate_percent = 50
sliding_window_size = 10
window_secs = 60
timeout_secs = 120
retry_max_attempts = 3

[routing]
max_in_flight_per_session = 1
coalesce_in_flight = true
smart_light_model = "${FULLVAR}"
smart_heavy_model = "${FULLVAR}"
smart_token_threshold = 600

[routing.fallback_chains]
default = ["${FULLVAR}", "fallback-${FULLVAR}"]

[cache]
enabled = true
db_path = "${FULLVAR}"
ttl_secs = 3600
semantic_threshold_pct = 100
max_entries = 2000

[budget]
max_tokens_per_user = 1000
max_tokens_total = 0
window_secs = 60
max_tracked_users = 10
"#;

    fn full_config_text(var: &str) -> String {
        FULL_CONFIG.replace("FULLVAR", var)
    }

    /// The path of every key below `value`, `[]` standing for "an element of an array".
    fn key_paths(value: &toml::Value, prefix: &str, out: &mut std::collections::BTreeSet<String>) {
        match value {
            toml::Value::Table(table) => {
                for (key, inner) in table {
                    let path = if prefix.is_empty() {
                        key.clone()
                    } else {
                        format!("{prefix}.{key}")
                    };
                    key_paths(inner, &path, out);
                }
            }
            toml::Value::Array(items) => {
                for item in items {
                    key_paths(item, &format!("{prefix}[]"), out);
                }
            }
            _ => {
                out.insert(prefix.to_owned());
            }
        }
    }

    /// Every string below `value`.
    fn strings_of<'a>(value: &'a toml::Value, out: &mut Vec<&'a str>) {
        match value {
            toml::Value::String(text) => out.push(text),
            toml::Value::Table(table) => table.values().for_each(|inner| strings_of(inner, out)),
            toml::Value::Array(items) => items.iter().for_each(|inner| strings_of(inner, out)),
            _ => {}
        }
    }

    /// The location of every table in `value` (the root included), as the keys and array
    /// indexes that lead to it.
    fn table_locations(value: &toml::Value, here: &mut Vec<String>, out: &mut Vec<Vec<String>>) {
        match value {
            toml::Value::Table(table) => {
                out.push(here.clone());
                for (key, inner) in table {
                    here.push(key.clone());
                    table_locations(inner, here, out);
                    here.pop();
                }
            }
            toml::Value::Array(items) => {
                for (index, item) in items.iter().enumerate() {
                    here.push(index.to_string());
                    table_locations(item, here, out);
                    here.pop();
                }
            }
            _ => {}
        }
    }

    fn table_at<'a>(root: &'a mut toml::Value, location: &[String]) -> &'a mut toml::Table {
        let mut here = root;
        for step in location {
            here = match here {
                toml::Value::Table(table) => table.get_mut(step).expect("a key on the path"),
                toml::Value::Array(items) => items
                    .get_mut(step.parse::<usize>().expect("an index on the path"))
                    .expect("an element on the path"),
                _ => unreachable!("the path leads through tables and arrays only"),
            };
        }
        match here {
            toml::Value::Table(table) => table,
            _ => unreachable!("the path ends at a table"),
        }
    }

    #[test]
    fn the_full_config_names_every_field() {
        let text = full_config_text("UNUSED");
        let config: Config = toml::from_str(&text).expect("the full config parses");
        let (mut written, mut read) = (Default::default(), Default::default());
        key_paths(
            &toml::from_str::<toml::Value>(&text).expect("valid TOML"),
            "",
            &mut written,
        );
        key_paths(
            &toml::Value::try_from(&config).expect("a config serialises"),
            "",
            &mut read,
        );
        assert_eq!(
            written, read,
            "FULL_CONFIG and `Config` disagree on the keys: add the new field to FULL_CONFIG \
             (and to `ExpandEnv` if it holds a string or a path)"
        );
    }

    #[test]
    fn every_string_in_every_section_is_expanded() {
        let var = test_env("FULL");
        std::env::set_var(&var, "expanded");
        let text = full_config_text(&var);
        let mut config: Config = toml::from_str(&text).expect("the full config parses");
        let expansion = config.expand_env();
        std::env::remove_var(&var);
        expansion.expect("every placeholder is set");

        let mut before = Vec::new();
        let input: toml::Value = toml::from_str(&text).expect("valid TOML");
        strings_of(&input, &mut before);
        let with_placeholders = before.iter().filter(|text| text.contains("${")).count();
        assert!(
            with_placeholders >= 25,
            "the full config has many placeholders"
        );

        let output = toml::Value::try_from(&config).expect("a config serialises");
        let mut after = Vec::new();
        strings_of(&output, &mut after);
        let left: Vec<_> = after.iter().filter(|text| text.contains("${")).collect();
        assert!(left.is_empty(), "placeholders left unexpanded: {left:?}");
        let expanded = after
            .iter()
            .filter(|text| text.contains("expanded"))
            .count();
        assert_eq!(expanded, with_placeholders, "{after:?}");
    }

    #[test]
    fn routing_and_cache_settings_are_expanded() {
        let (model, dir) = (test_env("ROUTE_MODEL"), test_env("CACHE_DIR"));
        let unset = test_env("ROUTE_UNSET");
        std::env::set_var(&model, "kimi-k3.1-pro");
        std::env::set_var(&dir, "/srv/nexus");
        let text = format!(
            r#"
[routing]
smart_light_model = "${{{model}}}"
smart_heavy_model = "${{{unset}:-claude-web}}"

[routing.fallback_chains]
default = ["${{{model}}}", "claude-web"]

[cache]
db_path = "${{{dir}}}/cache.db"
"#
        );
        let mut config: Config = toml::from_str(&text).expect("valid config");
        let expansion = config.expand_env();
        std::env::remove_var(&model);
        std::env::remove_var(&dir);
        expansion.expect("the variables are set");

        assert_eq!(config.routing.smart_light_model, "kimi-k3.1-pro");
        assert_eq!(config.routing.smart_heavy_model, "claude-web");
        assert_eq!(
            config.routing.fallback_chains["default"],
            ["kimi-k3.1-pro", "claude-web"]
        );
        assert_eq!(config.cache.db_path, PathBuf::from("/srv/nexus/cache.db"));
    }

    #[test]
    fn a_placeholder_in_routing_or_cache_that_cannot_be_filled_is_an_error() {
        let missing = test_env("NEVER_SET");
        for section in [
            format!("[routing]\nsmart_light_model = \"${{{missing}}}\"\n"),
            format!("[routing.fallback_chains]\ndefault = [\"${{{missing}}}\"]\n"),
            format!("[cache]\ndb_path = \"${{{missing}}}\"\n"),
        ] {
            let mut config: Config = toml::from_str(&section).expect("valid config");
            assert!(
                matches!(config.expand_env(), Err(ConfigError::MissingEnvVar(name)) if name == missing),
                "{section}"
            );
        }
    }

    #[test]
    fn the_keys_of_a_fallback_chain_are_taken_literally() {
        let mut config: Config =
            toml::from_str("[routing.fallback_chains]\n\"${NOT_EXPANDED}\" = [\"a\"]\n")
                .expect("valid config");
        config.expand_env().expect("nothing to expand in a value");
        assert!(config
            .routing
            .fallback_chains
            .contains_key("${NOT_EXPANDED}"));
    }

    #[test]
    fn an_unknown_key_is_rejected_in_every_section() {
        let input: toml::Value = toml::from_str(&full_config_text("X")).expect("valid TOML");
        let (mut tables, mut here) = (Vec::new(), Vec::new());
        table_locations(&input, &mut here, &mut tables);
        assert!(
            tables.len() >= 15,
            "the full config has many tables: {tables:?}"
        );

        for location in tables {
            let mut doc = input.clone();
            table_at(&mut doc, &location).insert("zz_unknown".to_owned(), toml::Value::Integer(1));
            let text = toml::to_string(&doc).expect("a document serialises");
            let err = toml::from_str::<Config>(&text).expect_err("a stray key must not be ignored");
            // An externally tagged enum (`{ File = "..." }`, `{ SelfHosted = { .. } }`) is refused
            // for its shape ("wanted exactly 1 element") without naming the key; every struct
            // names it.
            let is_enum =
                location == ["auth", "master_key_source"] || location == ["durable", "backend"];
            if !is_enum {
                assert!(
                    err.to_string().contains("zz_unknown"),
                    "{location:?}: the error should name the key: {err}"
                );
            }
        }
    }

    #[test]
    fn a_misspelled_section_is_an_error_that_names_it() {
        let path =
            std::env::temp_dir().join(format!("nexus-zt-test-{}-typo.toml", std::process::id()));
        std::fs::write(&path, "[buget]\nmax_tokens_per_user = 5\n").expect("temp config");
        let err = Config::load(&path).expect_err("`[buget]` is not a section");
        std::fs::remove_file(&path).expect("temp config removed");
        let text = err.to_string();
        assert!(matches!(err, ConfigError::Parse { .. }), "{text}");
        assert!(text.contains("unknown field `buget`"), "{text}");
        assert!(text.contains("budget"), "it lists what is expected: {text}");
    }

    #[test]
    fn the_shipped_configs_and_the_readme_sample_are_valid_configs() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
        for file in ["config/nexus-zt.toml", "config/nexus-zt-v5.toml"] {
            let text = std::fs::read_to_string(format!("{root}/{file}")).expect("a shipped config");
            if let Err(err) = toml::from_str::<Config>(&text) {
                panic!("{file}: {err}");
            }
        }

        let readme = std::fs::read_to_string(format!("{root}/README.md")).expect("the README");
        // The checkout may have CRLF line endings (core.autocrlf on Windows), so match the
        // fence without its newline and trim whatever line ending follows it.
        let sample = readme
            .split("## Configuration")
            .nth(1)
            .and_then(|rest| rest.split("```toml").nth(1))
            .and_then(|rest| rest.split("```").next())
            .map(|rest| rest.trim_start_matches(['\r', '\n']))
            .expect("a ```toml block under \"## Configuration\"");
        if let Err(err) = toml::from_str::<Config>(sample) {
            panic!("the README's configuration sample: {err}");
        }
    }

    #[test]
    fn debug_never_prints_a_credential() {
        let mut config: Config = toml::from_str(&full_config_text("X")).expect("full config");
        config.gateway.host = "gateway.example".to_owned();
        config.gateway.token = "canary-gateway-token".to_owned();
        config.providers.kimi_api_key = Some("canary-kimi-key".to_owned());
        let wireguard = config.network.wireguard.as_mut().expect("wireguard");
        wireguard.private_key = "canary-wireguard-key".to_owned();
        wireguard.peer_public_key = "visible-peer-key".to_owned();
        let shadowsocks = config.network.shadowsocks.as_mut().expect("shadowsocks");
        shadowsocks.password = "canary-shadowsocks-password".to_owned();

        for rendering in [format!("{config:?}"), format!("{config:#?}")] {
            for canary in [
                "canary-gateway-token",
                "canary-kimi-key",
                "canary-wireguard-key",
                "canary-shadowsocks-password",
            ] {
                assert!(!rendering.contains(canary), "{canary} leaked: {rendering}");
            }
            assert!(rendering.contains("<redacted>"), "{rendering}");
            // What is not a secret stays, so that the output is still useful.
            for visible in ["gateway.example", "visible-peer-key", "3002"] {
                assert!(
                    rendering.contains(visible),
                    "{visible} is missing: {rendering}"
                );
            }
        }
    }

    #[test]
    fn debug_tells_a_missing_secret_from_a_present_one() {
        let gateway = GatewayConfig::default();
        assert!(format!("{gateway:?}").contains("token: <empty>"));
        let gateway = GatewayConfig {
            token: "x".to_owned(),
            ..GatewayConfig::default()
        };
        assert!(format!("{gateway:?}").contains("token: <redacted>"));

        let providers = ProvidersConfig::default();
        assert!(format!("{providers:?}").contains("kimi_api_key: None"));
        let providers = ProvidersConfig {
            kimi_api_key: Some("x".to_owned()),
            ..ProvidersConfig::default()
        };
        assert!(format!("{providers:?}").contains("kimi_api_key: Some(<redacted>)"));

        assert_eq!(format!("{:?}", Redacted::of("")), "<empty>");
        assert_eq!(format!("{:?}", Redacted::of(" \t\n")), "<empty>");
        assert_eq!(format!("{:?}", Redacted::of(b"key")), "<redacted>");
        assert_eq!(format!("{:?}", Redacted::of(Vec::<u8>::new())), "<empty>");
    }
}
