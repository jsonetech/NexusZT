//! Windows service wiring for the self-hosted gateway.
//!
//! This module is compiled only on Windows (`#[cfg(windows)]`) and is a no-op
//! on every other platform, so the portable build is unaffected. It lets the
//! same `nexus-gateway` binary run under the Windows Service Control Manager
//! (SCM) in addition to the `main` console entry point.
//!
//! The service entry point ([`run`]) hands control to the SCM dispatcher, which
//! invokes [`service_main`] on a background thread. That thread registers a
//! control handler, reports `Running`, starts the gateway on a Tokio runtime,
//! and blocks until the SCM sends a `Stop` (or `Interrogate`) control. On stop
//! it triggers a graceful shutdown of the Axum server and reports `Stopped`.
//!
//! No production path in this module unwraps, expects, or panics: every fallible
//! operation is mapped to a typed [`ServiceError`] and logged.

use std::ffi::OsString;
use std::sync::Arc;

use crate::{build_app, AppState};
use anyhow::Context as _;
use axum::ServiceExt as _;
use nexus_agent::NexusAgent;
use nexus_core::config::Config;
use nexus_crypto::CryptoError;
use nexus_durable::{AgentscopeDurableBackend, DurableBackend};
use nexus_secrets::{BasilSecretProvider, SecretProvider, StaticSecretProvider};
use tokio::sync::{oneshot, Mutex};
use windows_service::service::{
    ServiceControl, ServiceControlAccept, ServiceExitCode, ServiceState, ServiceStatus, ServiceType,
};
use windows_service::service_control_handler::{self, ServiceControlHandlerResult};
use windows_service::{define_windows_service, service_dispatcher};

/// SCM service name. Must match the name used when registering the service.
const SERVICE_NAME: &str = "nexus-zt-v5";

/// The service runs in its own process.
const SERVICE_TYPE: ServiceType = ServiceType::OWN_PROCESS;

/// Default model id used when `NEXUS_ZT_MODEL_ID` is unset.
///
/// Mirrors the console binary: no live model is bundled, and an unreachable
/// model surfaces as a typed 5xx from the chat endpoint rather than a panic.
const DEFAULT_MODEL_ID: &str = "anthropic.claude-3-5-sonnet-20241022-v2:0";

/// Typed errors raised while running the gateway as a Windows service.
#[derive(Debug, thiserror::Error)]
enum ServiceError {
    /// A Windows service control operation failed.
    #[error("windows service control error: {0}")]
    Windows(#[from] windows_service::Error),

    /// The Tokio runtime could not be created.
    #[error("failed to create async runtime: {0}")]
    Runtime(#[source] std::io::Error),

    /// The gateway failed while serving.
    #[error("gateway terminated with error: {0}")]
    Gateway(String),
}

/// Start the gateway as a Windows service, blocking the calling thread.
///
/// This is the entry point the binary should call (instead of the console
/// `main`) when launched by the Service Control Manager. It registers the
/// generated `ffi_service_main` with the SCM and blocks until the service stops.
///
/// # Errors
///
/// Returns a [`windows_service::Error`] if the dispatcher cannot start.
pub fn run() -> windows_service::Result<()> {
    service_dispatcher::start(SERVICE_NAME, ffi_service_main)
}

// Generate the low-level service entry point that parses SCM arguments and
// forwards them to `service_main`.
define_windows_service!(ffi_service_main, service_main);

/// Service entry point invoked by the SCM on a background thread.
///
/// There is no stdout/stderr here, so failures are captured in the tracing
/// subscriber (configure a file appender in the environment if needed).
fn service_main(_arguments: Vec<OsString>) {
    if let Err(err) = run_service() {
        tracing::error!(error = %err, "nexus-zt-v5 windows service failed");
    }
}

/// Register the control handler, run the gateway, and report status transitions.
fn run_service() -> Result<(), ServiceError> {
    // Channel used by the control handler (SCM thread) to request a stop.
    let (shutdown_tx, shutdown_rx) = std::sync::mpsc::channel::<()>();

    let event_handler = move |control_event| -> ServiceControlHandlerResult {
        match control_event {
            // Always accept Interrogate, even as a no-op.
            ServiceControl::Interrogate => ServiceControlHandlerResult::NoError,
            // Stop: signal the service thread and acknowledge.
            ServiceControl::Stop => {
                let _ = shutdown_tx.send(());
                ServiceControlHandlerResult::NoError
            }
            _ => ServiceControlHandlerResult::NotImplemented,
        }
    };

    let status_handle = service_control_handler::register(SERVICE_NAME, event_handler)?;

    // Report the service as running with STOP control accepted.
    status_handle.set_service_status(ServiceStatus {
        service_type: SERVICE_TYPE,
        current_state: ServiceState::Running,
        controls_accepted: ServiceControlAccept::STOP,
        exit_code: ServiceExitCode::Win32(0),
        checkpoint: 0,
        wait_hint: std::time::Duration::default(),
        process_id: None,
    })?;

    // Build a multi-threaded runtime so the gateway is driven by worker threads
    // while this thread blocks on the SCM control channel.
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(ServiceError::Runtime)?;

    let config_path =
        std::env::var("NEXUS_ZT_CONFIG").unwrap_or_else(|_| "config/nexus-zt.toml".to_owned());

    // A oneshot lets the service thread trigger a graceful shutdown.
    let (stop_tx, stop_rx) = oneshot::channel::<()>();
    let gateway = runtime.spawn(async move {
        if let Err(err) = serve_gateway(&config_path, stop_rx).await {
            return Err(ServiceError::Gateway(format!("{err:#}")));
        }
        Ok(())
    });

    // Block until the SCM requests stop (or the channel disconnects).
    match shutdown_rx.recv() {
        Ok(()) | Err(std::sync::mpsc::RecvError) => {}
    }

    // Trigger graceful shutdown and wait for the gateway to finish.
    let _ = stop_tx.send(());
    if let Err(join_err) = runtime.block_on(gateway) {
        tracing::error!(error = %join_err, "gateway task did not complete cleanly");
    }

    // Report the service as stopped.
    status_handle.set_service_status(ServiceStatus {
        service_type: SERVICE_TYPE,
        current_state: ServiceState::Stopped,
        controls_accepted: ServiceControlAccept::empty(),
        exit_code: ServiceExitCode::Win32(0),
        checkpoint: 0,
        wait_hint: std::time::Duration::default(),
        process_id: None,
    })?;

    Ok(())
}

/// Build and serve the gateway until `stop` is signalled.
///
/// This mirrors the console `main` bootstrap (crypto provider, secret provider,
/// agent, durable backend, router) and adds a graceful shutdown wired to the
/// provided oneshot receiver.
async fn serve_gateway(config_path: &str, stop: oneshot::Receiver<()>) -> anyhow::Result<()> {
    let config = Config::load(config_path).context("loading gateway configuration")?;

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
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .context("binding gateway listener")?;
    tracing::info!(%addr, "gateway listening (windows service)");

    axum::serve(listener, app.into_make_service())
        .with_graceful_shutdown(async {
            let _ = stop.await;
        })
        .await
        .context("serving gateway")?;
    Ok(())
}
