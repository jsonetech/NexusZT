//! NEXUS-ZT gateway binary (self-hosted v5 profile).

use anyhow::Result;
use axum::ServiceExt;
use nexus_gateway::{bootstrap, build_app, logging, otel};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

/// Initialise gateway logging: JSON lines on stdout, or appended to the file
/// named by `NEXUS_ZT_LOG_FILE` (a Windows service has no console).
///
/// When `NEXUS_ZT_OTLP_ENDPOINT` names an endpoint, spans are also exported
/// over OTLP/HTTP; otherwise the subscriber is the plain JSON one.
fn init_gateway_tracing() {
    let otel_layer = otel::tracer_from_env().map(tracing_opentelemetry::OpenTelemetryLayer::new);

    let registry = tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .with(otel_layer);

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
    // The ACP/enforcement command path lives in `nexus-sentinel` so that the
    // dedicated sentinel binary can run without network/secrets dependencies.
    match std::env::args().nth(1).as_deref() {
        Some("--setup") => return nexus_sentinel::run_acp_setup(),
        Some("acp") => return nexus_sentinel::run_acp_mode().await,
        Some("acp-agent") => return nexus_sentinel::run_acp_agent_mode().await,
        Some("posture") => return nexus_sentinel::run_posture_mode(),
        Some("verify") => return nexus_sentinel::run_verify_mode(),
        Some("--migrate-sqlite-to-postgres") => {
            let Some(pg_url) = std::env::args().nth(2) else {
                anyhow::bail!("usage: nexus-gateway --migrate-sqlite-to-postgres <postgres_url>");
            };
            #[cfg(not(feature = "postgres"))]
            {
                let _ = pg_url;
                anyhow::bail!(
                    "--migrate-sqlite-to-postgres requires rebuilding nexus-gateway with --features postgres"
                );
            }
            #[cfg(feature = "postgres")]
            {
                let state_dir = nexus_acp::hub::try_default_state_dir()?;
                let report = nexus_gateway::ha::migrate::migrate_state_dir(&state_dir, &pg_url)
                    .await
                    .map_err(|e| anyhow::anyhow!("migration failed: {e}"))?;
                println!("{}", serde_json::to_string_pretty(&report)?);
                return Ok(());
            }
        }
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
            Err(err) => {
                // Flush buffered spans before exiting on the error path;
                // with no endpoint configured this is a no-op.
                otel::shutdown();
                return Err(err.into());
            }
        }
    }

    let config = bootstrap::load_config(&bootstrap::config_path())?;
    let addr = bootstrap::bind_address(&config);
    let state = bootstrap::build_state(config)?;

    let (shutdown_tx, shutdown_rx) = tokio::sync::watch::channel(false);
    let scheduler = bootstrap::start_landmark_scheduler(&state, shutdown_rx.clone());
    let ha_leader = bootstrap::start_ha_leader_loop(&state, shutdown_rx);

    let app = build_app(state)?;
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!(%addr, "gateway listening");

    let served = axum::serve(
        listener,
        app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .with_graceful_shutdown(async move {
        shutdown_signal().await;
        let _ = shutdown_tx.send(true);
    })
    .await;
    if let Some(handle) = scheduler {
        let _ = handle.await;
    }
    if let Some(handle) = ha_leader {
        let _ = handle.await;
    }
    // Flush spans buffered by the OTLP exporter on both the clean and the
    // error exit path; with no endpoint configured this is a no-op.
    otel::shutdown();
    served?;
    Ok(())
}

/// Resolves when the operator asks the gateway to stop (Ctrl+C), so the
/// console run winds down gracefully and buffered spans can be flushed.
async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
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

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn only_error_1063_means_the_process_was_not_started_by_the_service_manager() {
        let winapi = |code| windows_service::Error::Winapi(std::io::Error::from_raw_os_error(code));
        assert!(is_console_launch(&winapi(1063)));
        assert!(
            !is_console_launch(&winapi(5)),
            "access denied is a real failure"
        );
        assert!(!is_console_launch(&winapi(0)));
    }
}
