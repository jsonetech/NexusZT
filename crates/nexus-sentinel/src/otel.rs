//! Opt-in OpenTelemetry span export over OTLP/HTTP for `nexus-sentinel`.
//!
//! Enabled only when [`ENDPOINT_ENV`] (or [`FALLBACK_ENDPOINT_ENV`]) names an
//! endpoint. When unset or blank, no exporter is constructed and stdout
//! remains strictly reserved for ACP JSON-RPC 2.0 frames.

use std::ffi::OsString;
use std::sync::OnceLock;

use opentelemetry::KeyValue;
use opentelemetry::trace::TracerProvider as _;
use opentelemetry_otlp::WithExportConfig;
use opentelemetry_sdk::Resource;
use opentelemetry_sdk::error::OTelSdkError;
use opentelemetry_sdk::trace::{SdkTracerProvider, Tracer};

/// Primary environment variable naming the OTLP/HTTP traces endpoint for `nexus-sentinel`.
pub const ENDPOINT_ENV: &str = "NEXUS_SENTINEL_OTLP_ENDPOINT";

/// Fallback shared environment variable matching `nexus-gateway`.
pub const FALLBACK_ENDPOINT_ENV: &str = "NEXUS_ZT_OTLP_ENDPOINT";

const TRACES_PATH: &str = "/v1/traces";
const SERVICE_NAME: &str = "nexus-sentinel";

static PROVIDER: OnceLock<SdkTracerProvider> = OnceLock::new();

/// Builds the OTLP tracer when an endpoint env var is set, otherwise returns `None`.
#[must_use]
pub fn tracer_from_env() -> Option<Tracer> {
    let raw = std::env::var_os(ENDPOINT_ENV).or_else(|| std::env::var_os(FALLBACK_ENDPOINT_ENV));
    tracer(parse_endpoint(raw).as_deref())
}

/// Returns whether an OTLP exporter was installed for this process.
#[must_use]
pub fn is_enabled() -> bool {
    PROVIDER.get().is_some()
}

/// Flushes buffered spans and shuts down the exporter, if enabled.
pub fn shutdown() {
    let Some(provider) = PROVIDER.get() else {
        return;
    };
    match provider.shutdown() {
        Ok(()) | Err(OTelSdkError::AlreadyShutdown) => {}
        Err(err) => eprintln!("cannot flush sentinel OTLP trace exporter: {err}"),
    }
}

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

fn resource() -> Resource {
    Resource::builder()
        .with_service_name(SERVICE_NAME)
        .with_attribute(KeyValue::new("service.version", env!("CARGO_PKG_VERSION")))
        .build()
}

fn build_provider(endpoint: &str) -> Option<(SdkTracerProvider, Tracer)> {
    let exporter = match opentelemetry_otlp::SpanExporter::builder()
        .with_http()
        .with_endpoint(endpoint)
        .build()
    {
        Ok(exporter) => exporter,
        Err(err) => {
            eprintln!(
                "cannot start sentinel OTLP trace exporter for {endpoint}: {err}; span export disabled"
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

fn tracer(endpoint: Option<&str>) -> Option<Tracer> {
    let endpoint = endpoint?;
    let (provider, tracer) = build_provider(endpoint)?;
    let _ = PROVIDER.set(provider);
    Some(tracer)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blank_or_unset_endpoint_disables_otlp() {
        assert_eq!(parse_endpoint(None), None);
        assert_eq!(parse_endpoint(Some(OsString::new())), None);
        assert_eq!(parse_endpoint(Some(OsString::from("   "))), None);
    }

    #[test]
    fn normalizes_base_and_full_traces_urls() {
        assert_eq!(
            parse_endpoint(Some(OsString::from("http://localhost:4318/"))),
            Some("http://localhost:4318/v1/traces".to_owned())
        );
        assert_eq!(
            parse_endpoint(Some(OsString::from("http://localhost:4318/v1/traces/"))),
            Some("http://localhost:4318/v1/traces".to_owned())
        );
    }

    #[test]
    fn default_path_is_a_no_op() {
        assert!(tracer(None).is_none());
        assert!(!is_enabled());
        shutdown();
    }
}
