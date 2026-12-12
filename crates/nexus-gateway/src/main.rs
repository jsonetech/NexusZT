//! NEXUS-ZT gateway binary (self-hosted v5 profile).

use std::sync::Arc;

use anyhow::Result;
use axum::ServiceExt;
use nexus_agent::NexusAgent;
use nexus_core::config::Config;
use nexus_crypto::CryptoError;
use nexus_durable::{AgentscopeDurableBackend, DurableBackend};
use nexus_gateway::{build_app, AppState};
use nexus_providers::NvidiaKimiClient;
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
    match std::env::args().nth(1).as_deref() {
        Some("--setup") => return run_acp_setup(),
        Some("acp") => return run_acp_mode().await,
        Some("acp-agent") => return run_acp_agent_mode().await,
        _ => {}
    }

    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .with(tracing_subscriber::fmt::layer().json())
        .init();

    // On Windows, when the process is launched by the Service Control Manager
    // (SCM), hand control to the service dispatcher and block until the service
    // stops. When the process is NOT launched by the SCM (an ordinary console
    // run), fall through to the regular Axum gateway bootstrap below. Non-Windows
    // targets never compile this block and are unaffected.
    #[cfg(windows)]
    {
        match nexus_gateway::service::run() {
            Ok(()) => return Ok(()),
            Err(err) if is_console_launch(&err) => {
                tracing::info!(
                    "not launched by the Service Control Manager; starting in console mode"
                );
            }
            Err(err) => return Err(err.into()),
        }
    }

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

    // Capture the bind address before `config` is moved into the state.
    let addr = format!("{}:{}", config.gateway.host, config.gateway.port);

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

    // 9. SQLite exact + semantic response cache. Best-effort at startup.
    let response_cache = if config.cache.enabled {
        match nexus_gateway::response_cache::ResponseCache::open(&config.cache) {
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

    let app = build_app(state)?;
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!(%addr, "gateway listening");

    axum::serve(listener, app.into_make_service()).await?;
    Ok(())
}

/// Windows-only: returns `true` when [`nexus_gateway::service::run`] failed
/// because the process was not started by the Service Control Manager.
///
/// `StartServiceCtrlDispatcherW` reports `ERROR_FAILED_SERVICE_CONTROLLER_CONNECT`
/// (OS error 1063) for a normal console launch; that is the signal to continue
/// as a console process rather than propagate the error.
#[cfg(windows)]
fn is_console_launch(err: &windows_service::Error) -> bool {
    /// `ERROR_FAILED_SERVICE_CONTROLLER_CONNECT` from the Win32 API.
    const ERROR_FAILED_SERVICE_CONTROLLER_CONNECT: i32 = 1063;

    matches!(
        err,
        windows_service::Error::Winapi(io_err)
            if io_err.raw_os_error() == Some(ERROR_FAILED_SERVICE_CONTROLLER_CONNECT)
    )
}

fn acp_state_dir() -> std::path::PathBuf {
    if let Ok(dir) = std::env::var("NEXUS_ACP_STATE_DIR") {
        if !dir.trim().is_empty() {
            return std::path::PathBuf::from(dir);
        }
    }
    let home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from("."));
    home.join(".nexus-zt")
}

/// Terminal Auth provisioning (`nexus-gateway --setup`).
///
/// Creates/loads the Ed25519 receipt signing keypair and default workspace
/// root policy under `~/.nexus-zt/` without printing any secret material.
fn run_acp_setup() -> Result<()> {
    let state_dir = acp_state_dir();
    std::fs::create_dir_all(&state_dir)?;

    let key_path = state_dir.join("acp-signing-key.hex");
    let signer = if key_path.exists() {
        let raw = std::fs::read_to_string(&key_path)?;
        let decoded = nexus_acp::decode_hex(raw.trim())?;
        let seed: [u8; 32] = decoded.try_into().map_err(|_| {
            anyhow::anyhow!("invalid 32-byte Ed25519 seed in {}", key_path.display())
        })?;
        nexus_crypto::Ed25519ReceiptSigner::from_bytes(&seed)
    } else {
        let (seed, signer) = nexus_crypto::Ed25519ReceiptSigner::generate_with_seed()?;
        std::fs::write(&key_path, nexus_acp::encode_hex(&seed))?;
        signer
    };

    let policy_path = state_dir.join("acp-policy.json");
    if !policy_path.exists() {
        let cwd = std::env::current_dir()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_else(|_| ".".to_owned());
        let policy = nexus_acp::Policy::with_roots(vec![cwd]);
        std::fs::write(&policy_path, serde_json::to_string_pretty(&policy)?)?;
    }

    let pub_hex = nexus_acp::encode_hex(&signer.public_key_bytes());
    let receipt_log = state_dir.join("acp-receipts.jsonl");
    println!("NEXUS-ZT ACP setup complete.");
    println!("Public key : {pub_hex}");
    println!("Policy file: {}", policy_path.display());
    println!("Receipt log: {}", receipt_log.display());
    Ok(())
}

/// Runs the ACP Policy Gate Proxy over stdio (`nexus-gateway acp`).
async fn run_acp_mode() -> Result<()> {
    // Reserve stdout exclusively for ACP JSON-RPC 2.0 frames; route logs to stderr.
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("warn")))
        .with(
            tracing_subscriber::fmt::layer()
                .json()
                .with_writer(std::io::stderr),
        )
        .init();

    let state_dir = acp_state_dir();
    let key_path = state_dir.join("acp-signing-key.hex");
    let signer = if key_path.exists() {
        let raw = std::fs::read_to_string(&key_path)?;
        let decoded = nexus_acp::decode_hex(raw.trim())?;
        let seed: [u8; 32] = decoded.try_into().map_err(|_| {
            anyhow::anyhow!("invalid 32-byte Ed25519 seed in {}", key_path.display())
        })?;
        nexus_crypto::Ed25519ReceiptSigner::from_bytes(&seed)
    } else {
        nexus_crypto::Ed25519ReceiptSigner::generate()?
    };

    let policy_path = state_dir.join("acp-policy.json");
    let policy = if policy_path.exists() {
        let raw = std::fs::read_to_string(&policy_path)?;
        serde_json::from_str::<nexus_acp::Policy>(&raw)?
    } else if let Ok(roots) = std::env::var("NEXUS_ACP_ROOTS") {
        let list = roots
            .split([';', ','])
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .collect();
        nexus_acp::Policy::with_roots(list)
    } else {
        let cwd = std::env::current_dir()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_else(|_| ".".to_owned());
        nexus_acp::Policy::with_roots(vec![cwd])
    };

    let receipt_log_path = std::env::var("NEXUS_ACP_RECEIPT_LOG")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| state_dir.join("acp-receipts.jsonl"));

    let chains = nexus_acp::ReceiptStore::new(&receipt_log_path)
        .load_last_chains()
        .unwrap_or_default();

    let gate = nexus_acp_wire::PolicyGate::try_new(
        std::env::var("NEXUS_ACP_TENANT").unwrap_or_else(|_| "default".to_owned()),
        Arc::new(nexus_acp_nexus::StaticBudgetView::default()),
        Arc::new(nexus_acp_wire::SystemClock),
        Arc::new(nexus_acp_wire::StaticPolicySource::new(policy)),
        Arc::new(nexus_acp_nexus::CryptoReceiptSigner::new(signer)),
        Arc::new(nexus_acp_nexus::FileReceiptSink::new(receipt_log_path)),
    )?
    .with_initial_chains(chains);

    nexus_acp_wire::run_stdio_proxy(gate)
        .await
        .map_err(|e| anyhow::anyhow!("{e}"))
}

/// Runs the standalone NEXUS-ZT ACP terminal agent over stdio (`nexus-gateway acp-agent`).
async fn run_acp_agent_mode() -> Result<()> {
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("warn")))
        .with(
            tracing_subscriber::fmt::layer()
                .json()
                .with_writer(std::io::stderr),
        )
        .init();

    nexus_acp_wire::run_stdio_agent()
        .await
        .map_err(|e| anyhow::anyhow!("{e}"))
}
