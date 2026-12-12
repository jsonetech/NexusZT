//! Gateway start-up shared by the console binary and the Windows service.
//!
//! Both entry points must build the *same* gateway: the same secret provider,
//! agent, durable ledger, upstream provider, session store and response cache.
//! Keeping the construction in one place stops one of them from silently
//! missing a subsystem (the Windows service used to start without the
//! upstream provider, the session store and the response cache).

use std::sync::Arc;

use anyhow::Context as _;
use nexus_agent::NexusAgent;
use nexus_core::config::Config;
use nexus_crypto::CryptoError;
use nexus_durable::{AgentscopeDurableBackend, DurableBackend};
use nexus_providers::NvidiaKimiClient;
use nexus_secrets::{BasilSecretProvider, SecretProvider, StaticSecretProvider};
use tokio::sync::Mutex;

use crate::response_cache::ResponseCache;
use crate::AppState;

/// Model id used when `NEXUS_ZT_MODEL_ID` is unset.
///
/// No live model is bundled in the self-hosted profile: the agent is built with
/// this Bedrock-style id, and if no reachable model is configured the chat
/// endpoint returns a typed 5xx rather than panicking.
pub const DEFAULT_MODEL_ID: &str = "anthropic.claude-3-5-sonnet-20241022-v2:0";

/// Configuration file used when `NEXUS_ZT_CONFIG` is unset (relative to the
/// working directory).
pub const DEFAULT_CONFIG_PATH: &str = "config/nexus-zt.toml";

/// The configuration file to load: `NEXUS_ZT_CONFIG`, or
/// [`DEFAULT_CONFIG_PATH`].
#[must_use]
pub fn config_path() -> String {
    std::env::var("NEXUS_ZT_CONFIG").unwrap_or_else(|_| DEFAULT_CONFIG_PATH.to_owned())
}

/// Load the configuration at `path` and check that the gateway can actually
/// serve with it. With an empty token every protected request would be a 401,
/// so that is refused here, at start-up.
///
/// # Errors
///
/// Returns an error if the file cannot be read or parsed, references an unset
/// environment variable, or leaves the gateway token empty.
pub fn load_config(path: &str) -> anyhow::Result<Config> {
    let config =
        Config::load(path).with_context(|| format!("loading gateway configuration from {path}"))?;
    config
        .gateway
        .require_token()
        .context("validating gateway configuration")?;
    Ok(config)
}

/// The `host:port` the HTTP listener binds to.
#[must_use]
pub fn bind_address(config: &Config) -> String {
    format!("{}:{}", config.gateway.host, config.gateway.port)
}

/// Build the shared application state from a validated configuration.
///
/// Installs the process-wide crypto provider, then constructs the secret
/// provider, agent engine, durable ledger, optional upstream provider, session
/// store and response cache. The session store and the response cache degrade
/// to "absent" (and are logged) when they cannot be opened; everything else is
/// required and fails the start-up.
///
/// # Errors
///
/// Returns an error if the crypto provider, the agent engine or the durable
/// ledger cannot be set up.
pub fn build_state(config: Config) -> anyhow::Result<AppState> {
    // 1. Install the process-wide crypto provider before any TLS. A second call
    //    (already installed) is tolerated.
    if let Some(crypto) = &config.crypto {
        match nexus_crypto::install_crypto_provider(crypto.fips_enabled) {
            Ok(()) | Err(CryptoError::ProviderAlreadyInstalled) => {}
            Err(err) => {
                return Err(anyhow::Error::new(err).context("installing the crypto provider"))
            }
        }
    }

    // 2. Secret provider: a lazy Basil broker client when configured, otherwise
    //    an in-memory static provider for broker-less local runs.
    let secrets: Arc<dyn SecretProvider> = match &config.secrets {
        Some(cfg) => Arc::new(BasilSecretProvider::lazy(
            cfg.broker_socket.clone(),
            cfg.credential_names.clone(),
        )),
        None => Arc::new(StaticSecretProvider::default()),
    };

    // 3. Agent engine with a configurable model id.
    let agent_cfg = config.agent.clone().unwrap_or_default();
    let model_id =
        std::env::var("NEXUS_ZT_MODEL_ID").unwrap_or_else(|_| DEFAULT_MODEL_ID.to_owned());
    let agent = NexusAgent::new(&agent_cfg, Arc::clone(&secrets), model_id)
        .context("building the agent engine")?;
    let agent = Arc::new(Mutex::new(agent));

    // 4. Durable backend (self-hosted SQLite only in this profile).
    let durable_cfg = config.durable.clone().unwrap_or_default();
    let durable = AgentscopeDurableBackend::from_config(&durable_cfg)
        .context("opening the durable ledger")?;
    let durable: Arc<dyn DurableBackend> = Arc::new(durable);

    // 5. Kimi/NVIDIA provider client, built from config when both the API key
    //    and base URL are configured. When present, the chat endpoint routes
    //    through this real provider instead of the (model-less) agent.
    let provider = match (
        &config.providers.kimi_api_key,
        &config.providers.nvidia_base_url,
    ) {
        (Some(key), Some(base)) if !key.is_empty() && !base.is_empty() => {
            Some(Arc::new(NvidiaKimiClient::new(key.clone(), base.clone())))
        }
        _ => None,
    };

    // 6. Encrypted SQLite session store (nexus-auth). Best-effort at startup:
    //    a missing master key degrades to `auth_store_ready: false` without
    //    blocking the gateway.
    let auth = match nexus_auth::SessionStore::open(&config.auth) {
        Ok(store) => Some(Arc::new(store)),
        Err(err) => {
            tracing::warn!(error = %err, "session store unavailable; auth_store_ready=false");
            None
        }
    };

    // 7. SQLite exact + semantic response cache. Best-effort at startup.
    let response_cache = if config.cache.enabled {
        match ResponseCache::open(&config.cache) {
            Ok(cache) => Some(Arc::new(cache)),
            Err(err) => {
                tracing::warn!(error = %err, "response cache unavailable");
                None
            }
        }
    } else {
        None
    };

    let state = AppState::new(config)
        .with_secrets(secrets)
        .with_agent(agent)
        .with_durable(durable);
    let state = match provider {
        Some(provider) => state.with_provider(provider),
        None => state,
    };
    let state = match auth {
        Some(auth) => state.with_auth(auth),
        None => state,
    };
    let state = match response_cache {
        Some(cache) => state.with_response_cache(cache),
        None => state,
    };
    Ok(state)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_bind_address_is_loopback_on_the_documented_port() {
        assert_eq!(bind_address(&Config::default()), "127.0.0.1:3002");
    }

    #[test]
    fn the_bind_address_follows_the_configuration() {
        let mut config = Config::default();
        config.gateway.host = "0.0.0.0".to_owned();
        config.gateway.port = 8443;
        assert_eq!(bind_address(&config), "0.0.0.0:8443");
    }

    #[test]
    fn a_missing_configuration_file_is_reported_with_its_path() {
        let err = load_config("definitely/not/here.toml").expect_err("no such file");
        assert!(
            format!("{err:#}").contains("definitely/not/here.toml"),
            "{err:#}"
        );
    }
}
