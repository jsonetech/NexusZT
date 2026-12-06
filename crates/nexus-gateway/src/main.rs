//! NEXUS-ZT gateway binary (self-hosted v5 profile).

use std::sync::Arc;

use anyhow::Result;
use axum::ServiceExt;
use nexus_agent::NexusAgent;
use nexus_core::config::Config;
use nexus_crypto::CryptoError;
use nexus_durable::{AgentscopeDurableBackend, DurableBackend};
use nexus_gateway::{build_app, AppState};
use nexus_secrets::{BasilSecretProvider, SecretProvider, StaticSecretProvider};
use tokio::sync::Mutex;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

/// Default model id used when `NEXUS_ZT_MODEL_ID` is unset.
///
/// No live model is bundled in the self-hosted profile: the agent is built with
/// this Bedrock-style id, and if no reachable model is configured the chat
/// endpoint returns a typed 5xx rather than panicking.
const DEFAULT_MODEL_ID: &str = "anthropic.claude-3-5-sonnet-20241022-v2:0";

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .with(tracing_subscriber::fmt::layer().json())
        .init();

    let config_path =
        std::env::var("NEXUS_ZT_CONFIG").unwrap_or_else(|_| "config/nexus-zt.toml".to_owned());
    let config = Config::load(&config_path)?;

    // 1. Install the process-wide crypto provider before any TLS. A second call
    //    (already installed) is tolerated.
    if let Some(crypto) = &config.crypto {
        match nexus_crypto::install_crypto_provider(crypto.fips_enabled) {
            Ok(()) | Err(CryptoError::ProviderAlreadyInstalled) => {}
            Err(err) => return Err(err.into()),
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
    let agent = NexusAgent::new(&agent_cfg, Arc::clone(&secrets), model_id)?;
    let agent = Arc::new(Mutex::new(agent));

    // 4. Durable backend (self-hosted SQLite only in this profile).
    let durable_cfg = config.durable.clone().unwrap_or_default();
    let durable = AgentscopeDurableBackend::from_config(&durable_cfg)?;
    let durable: Arc<dyn DurableBackend> = Arc::new(durable);

    // Capture the bind address before `config` is moved into the state.
    let addr = format!("{}:{}", config.gateway.host, config.gateway.port);

    let state = AppState::new(config)
        .with_secrets(secrets)
        .with_agent(agent)
        .with_durable(durable);

    let app = build_app(state)?;
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!(%addr, "gateway listening");

    axum::serve(listener, app.into_make_service()).await?;
    Ok(())
}
