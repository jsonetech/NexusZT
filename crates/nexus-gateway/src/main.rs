//! NEXUS-ZT gateway binary (self-hosted v5 profile).

use std::sync::Arc;

use anyhow::{Context, Result};
use axum::ServiceExt;
use nexus_gateway::{bootstrap, build_app, logging};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

/// Initialise gateway logging: JSON lines on stdout, or appended to the file
/// named by `NEXUS_ZT_LOG_FILE` (a Windows service has no console).
fn init_gateway_tracing() {
    let registry = tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")));

    let log_file = logging::log_file_from_env().and_then(|path| {
        match logging::open_log_file(&path) {
            Ok(file) => Some(file),
            Err(err) => {
                // Logging is not up yet, so stderr is the only place to say so.
                eprintln!(
                    "cannot open the log file {}: {err}; logging to stdout instead",
                    path.display()
                );
                None
            }
        }
    });

    match log_file {
        Some(file) => registry
            .with(
                tracing_subscriber::fmt::layer()
                    .json()
                    .with_writer(std::sync::Mutex::new(file)),
            )
            .init(),
        None => registry
            .with(tracing_subscriber::fmt::layer().json())
            .init(),
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    match std::env::args().nth(1).as_deref() {
        Some("--setup") => return run_acp_setup(),
        Some("acp") => return run_acp_mode().await,
        Some("acp-agent") => return run_acp_agent_mode().await,
        _ => {}
    }

    init_gateway_tracing();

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

    let config = bootstrap::load_config(&bootstrap::config_path())?;
    let addr = bootstrap::bind_address(&config);
    let state = bootstrap::build_state(config)?;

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
