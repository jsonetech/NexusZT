//! Central configuration for the NEXUS-ZT gateway.
//!
//! Configuration is read from TOML. Every `${NAME}` placeholder found in a
//! string field is replaced with the value of the `NAME` environment variable.
//! Expansion is recursive: if an environment value itself contains a
//! placeholder, that placeholder is expanded too. A cycle is reported as an
//! error after a bounded number of expansions.

use serde::{Deserialize, Serialize};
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
        Ok(config)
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
    /// Maximum number of in-flight requests.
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
            db_path: PathBuf::from("~/.nexus-zt/sessions.db"),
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

/// Recursive expansion of `${ENV_VAR}` references in every string field.
trait ExpandEnv {
    fn expand_env(&mut self) -> Result<(), ConfigError>;
}

fn expand_env_string(input: &str) -> Result<String, ConfigError> {
    let mut current = input.to_owned();
    let mut steps = 0usize;

    while let Some(start) = current.find("${") {
        let tail = &current[start + 2..];
        let end = tail
            .find('}')
            .ok_or_else(|| ConfigError::UnterminatedPlaceholder(current.clone()))?;
        let name = &tail[..end];
        if name.is_empty() {
            return Err(ConfigError::EmptyEnvVarName(current.clone()));
        }

        let value = std::env::var(name).map_err(|_| ConfigError::MissingEnvVar(name.to_owned()))?;
        let stop = start + 2 + end + 1;
        current.replace_range(start..stop, &value);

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

impl ExpandEnv for Config {
    fn expand_env(&mut self) -> Result<(), ConfigError> {
        self.gateway.expand_env()?;
        self.browser.expand_env()?;
        self.network.expand_env()?;
        self.auth.expand_env()?;
        self.providers.expand_env()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
