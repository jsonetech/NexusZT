//! Resilience layers (circuit breaker, time limiter, retry) wired from
//! [`ResilienceConfig`].
//!
//! tower-resilience 0.13.0 layers wrap a `Service` and replace its error type
//! with their own (`CircuitBreakerError<_>`, `TimeLimiterError<_>`), which
//! compose into a single [`ResilienceError`] through the `From` impls the crate
//! provides. Axum's `Router` is a `Service` with `Error = Infallible`, so the
//! composed stack is adapted back to an infallible service by
//! [`ResilientService`], which renders a resilience failure as an HTTP response.
//!
//! The retry layer requires `Req: Clone`, which `Request<Body>` is not (the body
//! is a stream). Retry is therefore applied at the model-call grain in the chat
//! handler (where the request is a `String` prompt), not around the whole
//! router. The circuit breaker and time limiter wrap the whole router.

use std::convert::Infallible;
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::Duration;

use axum::{
    body::Body,
    http::{Request, StatusCode},
    response::{IntoResponse, Response},
};
use nexus_core::config::ResilienceConfig;
use tower::util::BoxCloneService;
use tower::{Service, ServiceBuilder};
use tower_resilience::{
    circuitbreaker::{CircuitBreakerError, CircuitBreakerLayer, DefaultClassifier},
    core::ResilienceError,
    retry::RetryLayer,
    timelimiter::{TimeLimiterError, TimeLimiterLayer},
};

use crate::error::GatewayError;

/// Flatten a time-limiter error into a [`ResilienceError`].
fn flatten_limiter(err: TimeLimiterError<Infallible>) -> ResilienceError<Infallible> {
    err.into()
}

/// Flatten a circuit-breaker error (wrapping a [`ResilienceError`]) into a
/// [`ResilienceError`].
fn flatten_breaker(
    err: CircuitBreakerError<ResilienceError<Infallible>>,
) -> ResilienceError<Infallible> {
    err.into()
}

/// Build the circuit-breaker layer from `cfg`.
///
/// The failure-rate percentage is clamped to 1–100 and the window to at least 1
/// so the builder receives valid values.
///
/// # Errors
///
/// Returns [`GatewayError::Resilience`] if the layer cannot be built.
pub fn build_circuit_breaker(
    cfg: &ResilienceConfig,
) -> Result<CircuitBreakerLayer<DefaultClassifier>, GatewayError> {
    let percent = cfg.failure_rate_percent.clamp(1, 100);
    let threshold = f64::from(percent) / 100.0;
    let window = cfg.sliding_window_size.max(1);
    let layer = CircuitBreakerLayer::builder()
        .failure_rate_threshold(threshold)
        .sliding_window_size(window)
        .build()
        .map_err(|err| GatewayError::Resilience(err.to_string()))?;
    Ok(layer)
}

/// Build the retry layer used around the model call in the chat handler.
///
/// The request type is the `String` prompt and the error type is
/// [`GatewayError`]; both satisfy the retry layer's `Clone`/`Send` bounds.
#[must_use]
pub fn build_retry(cfg: &ResilienceConfig) -> RetryLayer<String, String, GatewayError> {
    RetryLayer::<String, String, GatewayError>::builder()
        .max_attempts(cfg.retry_max_attempts.max(1))
        .build()
}

/// A router wrapped with the circuit-breaker and time-limiter layers, presenting
/// an infallible error to axum by rendering resilience failures as responses.
pub struct ResilientService {
    inner: BoxCloneService<Request<Body>, Response, ResilienceError<Infallible>>,
    deferred_error: Option<ResilienceError<Infallible>>,
}

impl ResilientService {
    fn new<S>(inner: S) -> Self
    where
        S: Service<Request<Body>, Response = Response, Error = ResilienceError<Infallible>>
            + Clone
            + Send
            + 'static,
        S::Future: Send + 'static,
    {
        Self {
            inner: BoxCloneService::new(inner),
            deferred_error: None,
        }
    }
}

impl Clone for ResilientService {
    fn clone(&self) -> Self {
        // A clone is a fresh worker: a deferred error is consumed by `call`, so
        // it is not carried over.
        Self {
            inner: self.inner.clone(),
            deferred_error: None,
        }
    }
}

impl Service<Request<Body>> for ResilientService {
    type Response = Response;
    type Error = Infallible;
    type Future = Pin<Box<dyn Future<Output = Result<Response, Infallible>> + Send>>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Infallible>> {
        match Pin::new(&mut self.inner).poll_ready(cx) {
            Poll::Ready(Ok(())) => Poll::Ready(Ok(())),
            Poll::Ready(Err(err)) => {
                // Defer the error to `call`, where it can become a response.
                self.deferred_error = Some(err);
                Poll::Ready(Ok(()))
            }
            Poll::Pending => Poll::Pending,
        }
    }

    fn call(&mut self, req: Request<Body>) -> Self::Future {
        if let Some(err) = self.deferred_error.take() {
            let response = resilience_error_response(err);
            return Box::pin(async { Ok(response) });
        }
        let future = self.inner.call(req);
        Box::pin(async move { Ok(future.await.unwrap_or_else(resilience_error_response)) })
    }
}

/// Render a resilience failure as an HTTP response.
fn resilience_error_response(err: ResilienceError<Infallible>) -> Response {
    let status = match &err {
        ResilienceError::Timeout { .. } => StatusCode::GATEWAY_TIMEOUT,
        ResilienceError::CircuitOpen { .. } => StatusCode::SERVICE_UNAVAILABLE,
        ResilienceError::BulkheadFull { .. } => StatusCode::SERVICE_UNAVAILABLE,
        ResilienceError::RateLimited { .. } => StatusCode::TOO_MANY_REQUESTS,
        ResilienceError::InstanceEjected { .. } => StatusCode::SERVICE_UNAVAILABLE,
        // The inner router is infallible, so this arm is unreachable in practice.
        ResilienceError::Application(_) => StatusCode::INTERNAL_SERVER_ERROR,
    };
    (status, err.to_string()).into_response()
}

/// Wrap `router` with the circuit-breaker and time-limiter layers from `cfg`.
///
/// # Errors
///
/// Returns [`GatewayError::Resilience`] if the circuit-breaker layer cannot be
/// built.
pub fn into_resilient_service<S>(
    router: S,
    cfg: &ResilienceConfig,
) -> Result<ResilientService, GatewayError>
where
    S: Service<Request<Body>, Response = Response, Error = Infallible> + Clone + Send + 'static,
    S::Future: Send + 'static,
{
    let breaker = build_circuit_breaker(cfg)?;
    let limiter = TimeLimiterLayer::builder()
        .timeout_duration(Duration::from_secs(cfg.timeout_secs.max(1)))
        .build();

    // ServiceBuilder applies the first layer as the outermost. The two
    // `map_err` steps flatten each layer's error into `ResilienceError`.
    let service = ServiceBuilder::new()
        .map_err(flatten_breaker)
        .layer(breaker)
        .map_err(flatten_limiter)
        .layer(limiter)
        .service(router);

    Ok(ResilientService::new(service))
}
