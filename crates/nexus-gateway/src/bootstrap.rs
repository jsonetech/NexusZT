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
use nexus_network::NetworkManager;
use nexus_providers::NvidiaKimiClient;
use nexus_secrets::{BasilSecretProvider, SecretProvider, StaticSecretProvider};

use crate::anchor::double_signer::DoubleSigner;
use crate::anchor::TsaAnchor;
use crate::response_cache::ResponseCache;
use crate::tenant_policy::TenantPolicyEngine;
use crate::tsa::provider::TsaProvider;
use crate::AppState;
use nexus_crypto::ml_dsa::MlDsaSigner;
use nexus_crypto::Ed25519ReceiptSigner;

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
    if let Some(ha) = &config.ha {
        ha.validate()
            .map_err(|e| anyhow::anyhow!("invalid [ha] configuration: {e}"))?;
    }
    Ok(config)
}

/// The `host:port` the HTTP listener binds to.
#[must_use]
pub fn bind_address(config: &Config) -> String {
    format!("{}:{}", config.gateway.host, config.gateway.port)
}

/// Validate the `[network]` section and build the outbound network manager.
///
/// `nexus-network` checks the WireGuard and Shadowsocks settings but never
/// brings either transport up, so a configured one would leave outbound requests
/// going out directly while the operator believes they are tunnelled. Starting
/// anyway would be a silent downgrade of a security setting, so it is an error.
///
/// # Errors
///
/// Returns an error if a configured transport is invalid, or valid but unable to
/// carry traffic (which is every configured transport in this build).
pub fn build_network(config: &Config) -> anyhow::Result<Arc<NetworkManager>> {
    let manager = NetworkManager::from_config(&config.network)
        .context("validating the [network] configuration")?;
    let unrouted = manager.unrouted_transports();
    if !unrouted.is_empty() {
        let sections: Vec<String> = unrouted
            .iter()
            .map(|name| format!("[network.{name}]"))
            .collect();
        anyhow::bail!(
            "{} configured, but this build only validates it and cannot send outbound \
             traffic through the transport: requests would leave this host directly. \
             Remove the section, or tunnel the gateway's traffic outside it (a WireGuard \
             interface or a system proxy)",
            if sections.len() == 1 {
                format!("{} is", sections[0])
            } else {
                format!("{} are", sections.join(" and "))
            }
        );
    }
    Ok(Arc::new(manager))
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
/// Returns an error if the crypto provider, the agent engine, the durable
/// ledger or the `[network]` section cannot be set up, or if the ACP state
/// directory cannot be located.
pub fn build_state(config: Config) -> anyhow::Result<AppState> {
    // The ACP Hub and receipt endpoints keep their files in this directory for as
    // long as the process runs. Without a home directory it used to be the
    // working directory, which a repository can fill with its own policy.
    let state_dir =
        nexus_acp::hub::try_default_state_dir().context("locating the ACP state directory")?;
    let network = build_network(&config)?;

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
    let agent = NexusAgent::new(&agent_cfg, Arc::clone(&secrets), model_id.clone())
        .context("building the agent engine")?;
    let agent = Arc::new(agent);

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
        .with_network(network)
        .with_secrets(Arc::clone(&secrets))
        .with_agent(
            agent,
            agent_cfg.clone(),
            model_id.clone(),
            Arc::clone(&secrets),
        )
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
    // TSA anchor: configured from `[tsa]` with explicit env var overrides
    // (`NEXUS_ZT_TSA_URL`, `NEXUS_ZT_TSA_TIMEOUT_SECS`, `NEXUS_ZT_TSA_TRUSTED_ROOTS`).
    // Fail-closed: invalid hex roots abort startup, and requests fail closed
    // when no verified token is returned against those roots.
    let tsa_url = std::env::var("NEXUS_ZT_TSA_URL")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .or_else(|| state.config.tsa.as_ref().and_then(|t| t.url.clone()));
    let state = if let Some(tsa_url) = tsa_url {
        let timeout_secs: u64 = std::env::var("NEXUS_ZT_TSA_TIMEOUT_SECS")
            .ok()
            .and_then(|v| v.parse().ok())
            .or_else(|| state.config.tsa.as_ref().map(|t| t.timeout_secs))
            .unwrap_or(5);
        let root_hex_values: Vec<String> = match std::env::var("NEXUS_ZT_TSA_TRUSTED_ROOTS") {
            Ok(raw) if !raw.trim().is_empty() => raw
                .split(',')
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty())
                .collect(),
            _ => state
                .config
                .tsa
                .as_ref()
                .map(|t| t.trusted_roots.clone())
                .unwrap_or_default(),
        };
        let mut trusted_roots_der = Vec::with_capacity(root_hex_values.len());
        for root_hex in &root_hex_values {
            let der = decode_hex_bytes(root_hex)
                .with_context(|| "invalid hex in TSA trusted_roots configuration")?;
            trusted_roots_der.push(der);
        }
        match TsaProvider::new(tsa_url, timeout_secs, trusted_roots_der) {
            Ok(provider) => {
                let anchor = TsaAnchor::new(move |root: &[u8; 32]| provider.request(root));
                state.with_tsa_anchor(Arc::new(anchor))
            }
            Err(err) => {
                tracing::warn!(error = %err, "TSA provider unavailable; tsa_anchor=absent");
                state
            }
        }
    } else {
        state
    };
    // DoubleSigner: wired when both ML-DSA-65 and Ed25519 seeds are configured.
    // Prefers `<NAME>_FILE` (secret mount) over plain `<NAME>` env vars and
    // fails closed on invalid seed hex.
    let ed_seed_hex = load_seed_hex("NEXUS_ZT_ED25519_SEED")?;
    let ml_seed_hex = load_seed_hex("NEXUS_ZT_ML_DSA_SEED")?;
    let mut state = if let (Some(ed_seed_hex), Some(ml_seed_hex)) = (ed_seed_hex, ml_seed_hex) {
        let ed_seed: [u8; 32] = parse_hex32(&ed_seed_hex).ok_or_else(|| {
            anyhow::anyhow!("invalid NEXUS_ZT_ED25519_SEED (expected 64 hex chars)")
        })?;
        let ml_seed: [u8; 32] = parse_hex32(&ml_seed_hex).ok_or_else(|| {
            anyhow::anyhow!("invalid NEXUS_ZT_ML_DSA_SEED (expected 64 hex chars)")
        })?;
        let ml_signer = MlDsaSigner::from_seed(&ml_seed)
            .map_err(|err| anyhow::anyhow!("failed to build ML-DSA-65 signer from seed: {err}"))?;
        let ed_signer = Ed25519ReceiptSigner::from_bytes(&ed_seed);
        let double_signer = DoubleSigner::new(ed_signer, ml_signer);
        state.with_double_signer(Arc::new(double_signer))
    } else {
        state
    };
    // Per-tenant verification policies loaded from `<state_dir>/tenants/`.
    // A malformed policy file aborts start-up (fail-closed).
    let tenants_dir = state_dir.join(crate::tenant_scope::TENANTS_DIR);
    match TenantPolicyEngine::load_from_dir(&tenants_dir) {
        Ok(engine) => {
            state = state.with_tenant_policy_engine(Arc::new(engine));
        }
        Err(err) => {
            return Err(anyhow::anyhow!(
                "loading tenant policies from {}: {err}",
                tenants_dir.display()
            ));
        }
    }
    // Active-Passive PostgreSQL HA: fail closed when configured without the
    // `postgres` feature; otherwise build the TLS pool and apply idempotent
    // schema migrations before serving traffic.
    let state = if let Some(ha) = state
        .config
        .ha
        .clone()
        .filter(|h| h.mode == nexus_core::config::HaMode::ActivePassivePostgres)
    {
        ha.validate()
            .map_err(|e| anyhow::anyhow!("invalid [ha] configuration: {e}"))?;
        #[cfg(not(feature = "postgres"))]
        {
            let _ = ha;
            anyhow::bail!(
                "ha.mode = active_passive_postgres requires rebuilding nexus-gateway with --features postgres"
            );
        }
        #[cfg(feature = "postgres")]
        {
            let url = ha
                .postgres_url
                .clone()
                .ok_or_else(|| anyhow::anyhow!("ha.postgres_url must be set"))?;
            let pool = crate::ha::postgres_store::build_pool(&url, ha.max_pool_size)
                .map_err(|e| anyhow::anyhow!("failed to build PostgreSQL pool: {e}"))?;
            let mig_pool = pool.clone();
            let applied = std::thread::spawn(move || {
                let rt = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .map_err(|e| e.to_string())?;
                rt.block_on(crate::ha::postgres_store::run_migrations(&mig_pool))
                    .map_err(|e| e.to_string())
            })
            .join()
            .map_err(|_| anyhow::anyhow!("migration worker thread panicked"))?
            .map_err(|e| anyhow::anyhow!("PostgreSQL migration failed: {e}"))?;
            tracing::info!(applied, holder_id = %ha.holder_id, "PostgreSQL HA pool ready");
            crate::anchor::set_pg_pool(pool.clone());
            crate::landmark::service().set_pg_pool(pool.clone());
            let pg_ops = crate::ha::pg_ops_store::PostgresOpsStore::new(pool.clone());
            if let Ok(pending) = pg_ops.load_anchor_pending() {
                if pending > 0 {
                    crate::anchor::seed_anchor_pending_base(pending);
                }
            }
            if let Ok(Some(snap)) = pg_ops.load_anchor_status() {
                let mut slot = state
                    .last_anchor
                    .write()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                *slot = Some(snap);
            }
            if let Err(err) = crate::landmark::service().hydrate_from_pg(&pg_ops) {
                tracing::warn!(error = %err, "failed to hydrate landmarks from PostgreSQL");
            }
            state.with_pg_pool(pool)
        }
    } else {
        state
    };
    if let Err(err) = crate::counter_reporter::install_global(&state.config) {
        return Err(anyhow::anyhow!("invalid [telemetry] configuration: {err}"));
    }
    Ok(state)
}

/// Loads a hex seed from `<name>_FILE` (preferred secret-file mount) or falls
/// back to `<name>` env var with an explicit startup warning.
fn load_seed_hex(name: &str) -> anyhow::Result<Option<String>> {
    let file_var = format!("{name}_FILE");
    if let Ok(path) = std::env::var(&file_var) {
        let content = std::fs::read_to_string(&path)
            .map_err(|err| anyhow::anyhow!("failed to read {file_var} ({path}): {err}"))?;
        return Ok(Some(content.trim().to_owned()));
    }
    if let Ok(val) = std::env::var(name) {
        tracing::warn!(
            env = name,
            "loading signing seed from plaintext env var; prefer {file_var} secret mount or KMS/HSM in production"
        );
        return Ok(Some(val.trim().to_owned()));
    }
    Ok(None)
}

/// Start the periodic MTC landmark scheduler when anchoring or transparency
/// repositories are configured.
///
/// Shares one startup helper across both the console binary (`main.rs`) and
/// the Windows service (`service.rs`).
#[must_use]
pub fn start_landmark_scheduler(
    state: &AppState,
    shutdown: tokio::sync::watch::Receiver<bool>,
) -> Option<tokio::task::JoinHandle<()>> {
    let anchor_cfg = state.config.acp.as_ref().map(|a| &a.anchor);
    let anchor_enabled = anchor_cfg.is_some_and(|a| a.enabled);
    let timeout_secs = anchor_cfg.map_or(10, |a| a.timeout_secs.max(1));
    let interval_secs = anchor_cfg.map_or(60, |a| a.checkpoint_interval_secs.max(1));
    let publishers = state
        .config
        .transparency
        .as_ref()
        .map(|cfg| {
            let (pubs, errors) = crate::anchor::transparency::build_publishers_checked(
                cfg,
                std::time::Duration::from_secs(timeout_secs),
            );
            for err in errors {
                tracing::error!(error = %err, "transparency publisher misconfigured");
            }
            pubs
        })
        .unwrap_or_default();

    if !anchor_enabled && publishers.is_empty() {
        return None;
    }

    tracing::info!(
        interval_secs,
        publishers = publishers.len(),
        double_signer = state.double_signer.is_some(),
        "starting periodic landmark scheduler"
    );
    Some(crate::landmark_scheduler::spawn_scheduler(
        interval_secs,
        state.double_signer.clone(),
        Arc::new(publishers),
        shutdown,
    ))
}

/// Start the background Active-Passive PostgreSQL leader election and
/// heartbeat loop when `[ha].mode = "active_passive_postgres"`.
#[must_use]
pub fn start_ha_leader_loop(
    state: &AppState,
    shutdown: tokio::sync::watch::Receiver<bool>,
) -> Option<tokio::task::JoinHandle<()>> {
    #[cfg(feature = "postgres")]
    {
        let ha = state
            .config
            .ha
            .clone()
            .filter(|h| h.mode == nexus_core::config::HaMode::ActivePassivePostgres)?;
        tracing::info!(
            holder_id = %ha.holder_id,
            heartbeat_secs = ha.heartbeat_secs,
            "starting HA leader election loop"
        );
        Some(crate::ha::postgres_store::spawn_leader_loop(
            ha,
            state.ha_status.clone(),
            shutdown,
        ))
    }
    #[cfg(not(feature = "postgres"))]
    {
        let _ = (state, shutdown);
        None
    }
}

/// Decode an even-length hex string into raw bytes.
fn decode_hex_bytes(s: &str) -> anyhow::Result<Vec<u8>> {
    let trimmed = s.trim();
    if trimmed.is_empty() || !trimmed.len().is_multiple_of(2) {
        anyhow::bail!("hex string must be non-empty and even length");
    }
    let bytes = trimmed.as_bytes();
    let mut out = Vec::with_capacity(bytes.len() / 2);
    let nibble = |b: u8| match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        b'A'..=b'F' => Ok(b - b'A' + 10),
        _ => Err(anyhow::anyhow!("invalid hex character")),
    };
    for i in (0..bytes.len()).step_by(2) {
        out.push((nibble(bytes[i])? << 4) | nibble(bytes[i + 1])?);
    }
    Ok(out)
}

/// Parse a 64-character hex string into a 32-byte array.
/// Returns `None` if the string is not exactly 64 valid lowercase hex chars.
fn parse_hex32(s: &str) -> Option<[u8; 32]> {
    if s.len() != 64 {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, slot) in out.iter_mut().enumerate() {
        let hi = s.as_bytes()[i * 2];
        let lo = s.as_bytes()[i * 2 + 1];
        let nibble = |b: u8| match b {
            b'0'..=b'9' => Some(b - b'0'),
            b'a'..=b'f' => Some(b - b'a' + 10),
            b'A'..=b'F' => Some(b - b'A' + 10),
            _ => None,
        };
        let (Some(hi), Some(lo)) = (nibble(hi), nibble(lo)) else {
            return None;
        };
        *slot = (hi << 4) | lo;
    }
    Some(out)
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

    fn shadowsocks() -> nexus_core::config::ShadowsocksConfig {
        nexus_core::config::ShadowsocksConfig {
            server: "127.0.0.1:8388".to_owned(),
            password: "secret".to_owned(),
            method: "aes-256-gcm".to_owned(),
        }
    }

    #[test]
    fn no_network_section_means_no_transport_and_a_healthy_manager() {
        let manager = build_network(&Config::default()).expect("nothing to refuse");
        assert!(manager.is_healthy());
        assert!(manager.unrouted_transports().is_empty());
    }

    #[test]
    fn a_transport_that_cannot_carry_traffic_is_refused_at_start_up() {
        let mut config = Config::default();
        config.network.shadowsocks = Some(shadowsocks());
        let err = build_network(&config).expect_err("must not start with it");
        let text = format!("{err:#}");
        assert!(
            text.contains("[network.shadowsocks] is configured"),
            "{text}"
        );
        assert!(text.contains("leave this host directly"), "{text}");
    }

    #[test]
    fn an_invalid_transport_is_reported_as_invalid_not_as_unrouted() {
        let mut config = Config::default();
        config.network.shadowsocks = Some(nexus_core::config::ShadowsocksConfig {
            password: String::new(),
            ..shadowsocks()
        });
        let err = build_network(&config).expect_err("an empty password is invalid");
        let text = format!("{err:#}");
        assert!(text.contains("shadowsocks password is empty"), "{text}");
        assert!(text.contains("[network]"), "{text}");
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
