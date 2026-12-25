//! Windows service wiring for the self-hosted gateway.
//!
//! This module is compiled only on Windows (`#[cfg(windows)]`) and is a no-op
//! on every other platform, so the portable build is unaffected. It lets the
//! same `nexus-gateway` binary run under the Windows Service Control Manager
//! (SCM) in addition to the `main` console entry point.
//!
//! The service entry point ([`run`]) hands control to the SCM dispatcher, which
//! invokes `service_main` on a background thread. That thread registers a
//! control handler, reports a *pending* start, and starts the gateway on a Tokio
//! runtime. The service reports `Running` only once the gateway has bound its
//! listener. If the gateway fails to start, crashes, or ends without being
//! asked to, the service ends with a failure exit code, so the SCM shows the
//! failure and applies the service's recovery actions instead of listing a
//! service that serves nothing as running. On a `Stop` control the gateway is
//! shut down gracefully and the service reports `Stopped`.
//!
//! The decisions (when the service is running, what counts as a failure, the
//! start and stop deadlines) live in [`crate::lifecycle`], which is plain Rust
//! and tested on every platform; the gateway itself is built by
//! [`crate::bootstrap`], shared with the console binary. This module only
//! translates between those and the Windows API.
//!
//! No production path in this module unwraps, expects, or panics: every fallible
//! operation is mapped to a typed `ServiceError` and logged.

use std::ffi::OsString;
use std::sync::mpsc;
use std::time::Duration;

use anyhow::Context as _;
use axum::ServiceExt as _;
use tokio::sync::oneshot;
use windows_service::service::{
    ServiceControl, ServiceControlAccept, ServiceExitCode, ServiceState, ServiceStatus, ServiceType,
};
use windows_service::service_control_handler::{self, ServiceControlHandlerResult};
use windows_service::{define_windows_service, service_dispatcher};

use crate::lifecycle::{self, Event, Status, Timings};
use crate::{bootstrap, build_app};

/// SCM service name. Must match the name used when registering the service.
const SERVICE_NAME: &str = "nexus-zt-v5";

/// The service runs in its own process.
const SERVICE_TYPE: ServiceType = ServiceType::OWN_PROCESS;

/// How long each transition may take, and how often progress is reported.
const TIMINGS: Timings = Timings {
    start: Duration::from_secs(60),
    stop: Duration::from_secs(30),
    tick: Duration::from_secs(2),
};

/// The wait hint sent with a pending status: the SCM treats the service as hung
/// if it sees no new checkpoint within this long.
const PENDING_WAIT_HINT: Duration = Duration::from_secs(10);

/// Service-specific exit code reported when the service ends abnormally.
const FAILURE_EXIT_CODE: u32 = 1;

/// How long to wait for the runtime's tasks before giving up on them.
const RUNTIME_SHUTDOWN_GRACE: Duration = Duration::from_secs(2);

/// Typed errors raised while running the gateway as a Windows service.
#[derive(Debug, thiserror::Error)]
enum ServiceError {
    /// A Windows service control operation failed.
    #[error("windows service control error: {0}")]
    Windows(#[from] windows_service::Error),

    /// The Tokio runtime could not be created.
    #[error("failed to create async runtime: {0}")]
    Runtime(#[source] std::io::Error),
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
/// There is no stdout/stderr here, so failures are logged; set
/// `NEXUS_ZT_LOG_FILE` (the install script does) to keep those logs in a file.
fn service_main(_arguments: Vec<OsString>) {
    if let Err(err) = run_service() {
        tracing::error!(error = %err, "nexus-zt-v5 windows service failed");
    }
}

/// Translate a [`Status`] into the SCM's status structure.
fn service_status(status: &Status) -> ServiceStatus {
    let (current_state, controls_accepted, exit_code, checkpoint, wait_hint) = match status {
        Status::StartPending { checkpoint } => (
            ServiceState::StartPending,
            ServiceControlAccept::empty(),
            ServiceExitCode::Win32(0),
            *checkpoint,
            PENDING_WAIT_HINT,
        ),
        Status::Running => (
            ServiceState::Running,
            ServiceControlAccept::STOP,
            ServiceExitCode::Win32(0),
            0,
            Duration::default(),
        ),
        Status::StopPending { checkpoint } => (
            ServiceState::StopPending,
            ServiceControlAccept::empty(),
            ServiceExitCode::Win32(0),
            *checkpoint,
            PENDING_WAIT_HINT,
        ),
        Status::Stopped { failure } => (
            ServiceState::Stopped,
            ServiceControlAccept::empty(),
            if failure.is_some() {
                ServiceExitCode::ServiceSpecific(FAILURE_EXIT_CODE)
            } else {
                ServiceExitCode::Win32(0)
            },
            0,
            Duration::default(),
        ),
    };
    ServiceStatus {
        service_type: SERVICE_TYPE,
        current_state,
        controls_accepted,
        exit_code,
        checkpoint,
        wait_hint,
        process_id: None,
    }
}

/// Register the control handler, run the gateway, and report status transitions.
fn run_service() -> Result<(), ServiceError> {
    // Every input the supervisor reacts to arrives on this channel: the SCM's
    // control handler, the gateway task, and the task that watches it.
    let (event_tx, event_rx) = mpsc::channel::<Event>();

    let control_tx = event_tx.clone();
    let event_handler = move |control_event| -> ServiceControlHandlerResult {
        match control_event {
            // Always accept Interrogate, even as a no-op.
            ServiceControl::Interrogate => ServiceControlHandlerResult::NoError,
            // Stop: tell the supervisor and acknowledge.
            ServiceControl::Stop => {
                let _ = control_tx.send(Event::StopRequested);
                ServiceControlHandlerResult::NoError
            }
            _ => ServiceControlHandlerResult::NotImplemented,
        }
    };
    let status_handle = service_control_handler::register(SERVICE_NAME, event_handler)?;

    let mut report = |status: &Status| {
        if let Err(err) = status_handle.set_service_status(service_status(status)) {
            tracing::error!(error = %err, ?status, "could not report the service status to the SCM");
        }
    };

    // Build a multi-threaded runtime so the gateway is driven by worker threads
    // while this thread blocks on the supervisor's event channel.
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(source) => {
            let err = ServiceError::Runtime(source);
            tracing::error!(error = %err, "nexus-zt-v5 windows service could not start");
            report(&Status::Stopped {
                failure: Some(err.to_string()),
            });
            return Err(err);
        }
    };

    // A oneshot lets the supervisor trigger a graceful shutdown.
    let (stop_tx, stop_rx) = oneshot::channel::<()>();
    let gateway = runtime.spawn(serve_gateway(
        bootstrap::config_path(),
        stop_rx,
        event_tx.clone(),
    ));
    // Turn the gateway task's end (an error, a panic, or a plain return) into
    // an event, so the supervisor never waits on a gateway that is already gone.
    runtime.spawn(async move {
        let outcome = match gateway.await {
            Ok(Ok(())) => Ok(()),
            Ok(Err(err)) => Err(format!("{err:#}")),
            Err(join_error) => Err(format!("the gateway task failed: {join_error}")),
        };
        let _ = event_tx.send(Event::Exited(outcome));
    });

    let mut stop_tx = Some(stop_tx);
    let failure = lifecycle::supervise(&event_rx, TIMINGS, &mut report, || {
        if let Some(tx) = stop_tx.take() {
            let _ = tx.send(());
        }
    });

    if let Some(reason) = &failure {
        tracing::error!(%reason, "nexus-zt-v5 windows service is ending because of a failure");
    }
    // A gateway that was stopped has already finished; one that was not (a
    // missed deadline) is given a moment, then abandoned.
    runtime.shutdown_timeout(RUNTIME_SHUTDOWN_GRACE);
    // Flush spans buffered by the OTLP exporter before reporting the stop;
    // with no endpoint configured this is a no-op.
    crate::otel::shutdown();
    report(&Status::Stopped { failure });
    Ok(())
}

/// Build and serve the gateway until `stop` is signalled.
///
/// Sends [`Event::Ready`] once the listener is bound, which is the moment the
/// service may report that it is running. Everything before that (loading the
/// configuration, building the state, binding) is a start-up failure.
async fn serve_gateway(
    config_path: String,
    stop: oneshot::Receiver<()>,
    events: mpsc::Sender<Event>,
) -> anyhow::Result<()> {
    let config = bootstrap::load_config(&config_path)?;
    let addr = bootstrap::bind_address(&config);
    let state = bootstrap::build_state(config)?;

    let (shutdown_tx, shutdown_rx) = tokio::sync::watch::channel(false);
    let scheduler = bootstrap::start_landmark_scheduler(&state, shutdown_rx);

    let app = build_app(state)?;
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .with_context(|| format!("binding gateway listener on {addr}"))?;
    tracing::info!(%addr, "gateway listening (windows service)");

    // Bound and about to serve: only now is the service running.
    let _ = events.send(Event::Ready);

    let served = axum::serve(
        listener,
        app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .with_graceful_shutdown(async move {
        let _ = stop.await;
        let _ = shutdown_tx.send(true);
    })
    .await
    .context("serving gateway");
    if let Some(handle) = scheduler {
        let _ = handle.await;
    }
    served?;
    Ok(())
}
