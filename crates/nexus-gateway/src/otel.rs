//! Opt-in OpenTelemetry span export over OTLP/HTTP.
//!
//! Export is enabled only when [`ENDPOINT_ENV`] names an endpoint. With the
//! variable unset or blank nothing is built and the gateway's tracing
//! subscriber behaves exactly as it did before this module existed.
//!
//! The endpoint may be a collector base URL or a full traces URL: the
//! `/v1/traces` path is appended exactly once, so both forms name the same
//! target. [`shutdown`] flushes buffered spans on the gateway's shutdown
//! paths.

use std::ffi::OsString;
use std::sync::OnceLock;

use opentelemetry::trace::TracerProvider as _;
use opentelemetry::KeyValue;
use opentelemetry_otlp::WithExportConfig;
use opentelemetry_sdk::error::OTelSdkError;
use opentelemetry_sdk::trace::{SdkTracerProvider, Tracer};
use opentelemetry_sdk::Resource;

/// Environment variable naming the OTLP/HTTP traces endpoint the gateway
/// exports spans to: either a base URL (for example `http://localhost:4318`)
/// or a full traces URL ending in `/v1/traces`.
pub const ENDPOINT_ENV: &str = "NEXUS_ZT_OTLP_ENDPOINT";

/// The OTLP/HTTP path for trace export, appended to a base URL.
const TRACES_PATH: &str = "/v1/traces";

/// `service.name` reported with every exported span.
const SERVICE_NAME: &str = "nexus-gateway";

/// Keeps the OTLP tracer provider (and its batch span processor) alive for
/// the process lifetime.
///
/// `OnceLock` is used because the provider must never be dropped early:
/// dropping it shuts the exporter down. [`shutdown`] flushes it on the
/// gateway's shutdown paths; the periodic batch export bounds the loss if the
/// process is killed without one.
static PROVIDER: OnceLock<SdkTracerProvider> = OnceLock::new();

/// The OTLP tracer when [`ENDPOINT_ENV`] names an endpoint, otherwise `None`.
///
/// The caller installs the tracer in a `tracing_opentelemetry` layer; when
/// this returns `None` no layer is installed.
#[must_use]
pub fn tracer_from_env() -> Option<Tracer> {
    tracer(parse_endpoint(std::env::var_os(ENDPOINT_ENV)).as_deref())
}

/// Whether an OTLP exporter was installed (an endpoint was configured and the
/// exporter built). `false` keeps every caller on the pre-existing path.
#[must_use]
pub fn is_enabled() -> bool {
    PROVIDER.get().is_some()
}

/// Flush buffered spans and shut the exporter down, if one is running.
///
/// Call it from the gateway's shutdown paths so spans still queued when the
/// process stops are exported instead of lost. It does nothing when no
/// endpoint was configured, and a second call is not an error: the SDK
/// reports an already shut-down provider, which is expected when both the
/// service lifecycle and the process exit path flush.
pub fn shutdown() {
    let Some(provider) = PROVIDER.get() else {
        return;
    };
    match provider.shutdown() {
        Ok(()) | Err(OTelSdkError::AlreadyShutdown) => {}
        Err(err) => eprintln!("cannot flush the OTLP trace exporter: {err}"),
    }
}

/// An unset or blank value means "do not export spans". A base URL gets the
/// OTLP traces path appended; a URL that already ends in it is left alone.
fn parse_endpoint(value: Option<OsString>) -> Option<String> {
    let value = value?;
    let value = value.to_string_lossy();
    let value = value.trim().trim_end_matches('/');
    if value.is_empty() {
        return None;
    }
    if value.ends_with(TRACES_PATH) {
        Some(value.to_owned())
    } else {
        Some(format!("{value}{TRACES_PATH}"))
    }
}

/// The resource describing this process to the collector.
///
/// The gateway has no deployment-environment concept of its own, so no
/// `deployment.environment` attribute is invented here.
fn resource() -> Resource {
    Resource::builder()
        .with_service_name(SERVICE_NAME)
        .with_attribute(KeyValue::new("service.version", env!("CARGO_PKG_VERSION")))
        .build()
}

/// Build the OTLP provider and its tracer, or `None` if the exporter cannot
/// be built (the error goes to stderr because logging may not be up yet).
fn build_provider(endpoint: &str) -> Option<(SdkTracerProvider, Tracer)> {
    let exporter = match opentelemetry_otlp::SpanExporter::builder()
        .with_http()
        .with_endpoint(endpoint)
        .build()
    {
        Ok(exporter) => exporter,
        Err(err) => {
            // Logging is not up yet, so stderr is the only place to say so.
            eprintln!(
                "cannot start the OTLP trace exporter for {endpoint}: {err}; span export disabled"
            );
            return None;
        }
    };

    let provider = SdkTracerProvider::builder()
        .with_batch_exporter(exporter)
        .with_resource(resource())
        .build();
    let tracer = provider.tracer(SERVICE_NAME);
    Some((provider, tracer))
}

/// Build the OTLP tracer (keeping its provider alive for the process) or
/// return `None` when no endpoint is configured.
fn tracer(endpoint: Option<&str>) -> Option<Tracer> {
    let endpoint = endpoint?;
    let (provider, tracer) = build_provider(endpoint)?;
    // `set` fails only if a provider is already installed; the first one wins
    // and the one built here would be dropped (and shut down) instead.
    let _ = PROVIDER.set(provider);
    Some(tracer)
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use super::*;

    // ---- endpoint normalization -----------------------------------------

    #[test]
    fn an_unset_or_blank_endpoint_disables_otlp() {
        assert_eq!(parse_endpoint(None), None);
        assert_eq!(parse_endpoint(Some(OsString::new())), None);
        assert_eq!(parse_endpoint(Some(OsString::from("   "))), None);
    }

    #[test]
    fn a_base_url_gets_the_otlp_traces_path() {
        assert_eq!(
            parse_endpoint(Some(OsString::from("http://localhost:4318"))),
            Some("http://localhost:4318/v1/traces".to_owned())
        );
    }

    #[test]
    fn a_full_traces_url_is_used_as_written() {
        assert_eq!(
            parse_endpoint(Some(OsString::from("http://localhost:4318/v1/traces"))),
            Some("http://localhost:4318/v1/traces".to_owned())
        );
    }

    #[test]
    fn trailing_slashes_are_trimmed_before_normalizing() {
        assert_eq!(
            parse_endpoint(Some(OsString::from("http://localhost:4318/"))),
            Some("http://localhost:4318/v1/traces".to_owned())
        );
        assert_eq!(
            parse_endpoint(Some(OsString::from("http://localhost:4318/v1/traces/"))),
            Some("http://localhost:4318/v1/traces".to_owned())
        );
    }

    // ---- resource --------------------------------------------------------

    #[test]
    fn the_resource_names_the_service_and_its_version() {
        use opentelemetry::{Key, Value};

        let resource = resource();
        assert_eq!(
            resource.get(&Key::new("service.name")),
            Some(Value::from("nexus-gateway"))
        );
        assert_eq!(
            resource.get(&Key::new("service.version")),
            Some(Value::from(env!("CARGO_PKG_VERSION")))
        );
    }

    // ---- default path ----------------------------------------------------

    #[test]
    fn without_an_endpoint_no_otel_layer_is_built_and_nothing_panics() {
        // No endpoint, no exporter, no network: the default path is unchanged.
        assert!(tracer(None).is_none());
        assert!(!is_enabled());
    }

    #[test]
    fn shutdown_without_a_provider_is_a_no_op() {
        // No test installs a process-wide provider, so this must do nothing.
        shutdown();
    }

    // ---- the collector stub ---------------------------------------------

    /// One request captured by the collector stub.
    struct Captured {
        method: axum::http::Method,
        path: String,
        content_type: Option<String>,
        body: Vec<u8>,
    }

    #[derive(Default)]
    struct Stub {
        captured: Vec<Captured>,
    }

    async fn record_traces(
        axum::extract::State(stub): axum::extract::State<Arc<Mutex<Stub>>>,
        method: axum::http::Method,
        uri: axum::http::Uri,
        headers: axum::http::HeaderMap,
        body: axum::body::Bytes,
    ) -> axum::http::StatusCode {
        let content_type = headers
            .get(axum::http::header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned);
        stub.lock().expect("stub lock").captured.push(Captured {
            method,
            path: uri.path().to_owned(),
            content_type,
            body: body.to_vec(),
        });
        axum::http::StatusCode::OK
    }

    #[test]
    fn a_span_reaches_a_local_collector_stub_as_one_otlp_post() {
        use opentelemetry::trace::{Span as _, Tracer as _};

        let stub = Arc::new(Mutex::new(Stub::default()));

        let app = axum::Router::new()
            .route("/v1/traces", axum::routing::post(record_traces))
            .with_state(Arc::clone(&stub));

        // The exporter's blocking reqwest client exports from its own thread,
        // so the stub must be served by a dedicated runtime on another thread
        // while this thread flushes.
        let (addr_tx, addr_rx) = std::sync::mpsc::channel();
        let (stop_tx, stop_rx) = tokio::sync::oneshot::channel::<()>();
        let server = std::thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("stub runtime");
            runtime.block_on(async move {
                // Loopback only: the listener never leaves 127.0.0.1, so the
                // test cannot touch anything beyond this machine.
                let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
                    .await
                    .expect("bind loopback");
                addr_tx
                    .send(listener.local_addr().expect("stub address"))
                    .expect("send stub address");
                // `select!` drops the server future (and its connections) on
                // stop instead of waiting for the client's keep-alive to end.
                tokio::select! {
                    result = axum::serve(listener, app) => result.expect("serve the stub collector"),
                    () = async {
                        let _ = stop_rx.await;
                    } => {}
                }
            });
        });
        let addr = addr_rx.recv().expect("stub address");

        // Go through the same normalization the environment value gets. The
        // process-wide `PROVIDER` is deliberately not used, so this test
        // cannot race the others.
        let endpoint = parse_endpoint(Some(OsString::from(format!("http://{addr}"))))
            .expect("a base URL is an endpoint");
        assert_eq!(endpoint, format!("http://{addr}/v1/traces"));

        let (provider, tracer) = build_provider(&endpoint).expect("build the OTLP provider");
        tracer.start("collector-stub-span").end();
        provider.force_flush().expect("flush the buffered span");
        provider.shutdown().expect("shut the provider down");

        stop_tx.send(()).expect("stop the stub collector");
        server.join().expect("join the stub collector");

        let stub = stub.lock().expect("stub lock");
        assert_eq!(stub.captured.len(), 1, "exactly one OTLP POST");
        let captured = &stub.captured[0];
        assert_eq!(captured.method, axum::http::Method::POST);
        assert_eq!(captured.path, "/v1/traces");
        assert!(
            captured
                .content_type
                .as_deref()
                .is_some_and(|value| value.contains("protobuf")),
            "OTLP protobuf content type, got {:?}",
            captured.content_type
        );
        assert!(!captured.body.is_empty(), "the OTLP payload is not empty");
    }
}
