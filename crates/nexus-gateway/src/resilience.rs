//! Resilience layers (circuit breaker, time limiter, concurrency limit, retry) wired from
//! [`ResilienceConfig`] and `gateway.max_concurrent_requests`.
//!
//! tower-resilience 0.13.0 layers wrap a `Service` and replace its error type
//! with their own (`CircuitBreakerError<_>`, `TimeLimiterError<_>`), which
//! compose into a single [`ResilienceError`] through the `From` impls the crate
//! provides. Axum's `Router` is a `Service` with `Error = Infallible`, so the
//! composed stack is adapted back to an infallible service by
//! [`ResilientService`], which renders a resilience failure as a JSON response.
//!
//! # What is guarded
//!
//! The circuit breaker, the time limiter and the concurrency limit guard only
//! [`MODEL_ROUTE`], the one route that calls a model. Every other route (the
//! liveness and readiness probes, `/metrics`, the admin API, the UI) goes
//! straight to the router: when the model is slow or the circuit is open those
//! are the routes an operator needs most, and a probe that fails together with
//! the model makes an orchestrator restart a gateway that is working.
//!
//! # What the circuit breaker counts
//!
//! A call fails when the route answers `502` (the provider or the agent
//! failed), `504` or `408` (too slow), or when the time limiter gives up on it.
//! Time spent queueing behind the single shared agent counts as slow. Budget
//! refusals (`429`), bad requests (`4xx`) and a gateway with no model
//! configured (`503`) say nothing about the model and do not count; neither do
//! calls turned away by the breaker or the concurrency limit themselves.
//!
//! The breaker judges the calls of the last [`ResilienceConfig::window_secs`]
//! seconds. tower-resilience's count-based window (the library default, and
//! what "sliding window of N calls" suggests) never forgets a call until the
//! circuit changes state, so on a gateway that has been healthy for a day it
//! would need as many failures as there were successes before it opened.
//!
//! # Retry
//!
//! The retry layer requires `Req: Clone`, which `Request<Body>` is not (the body
//! is a stream). Retry is therefore applied at the model-call grain in the chat
//! handler (where the request is a `String` prompt), not around the whole
//! router, and only for failures a second attempt can cure
//! ([`GatewayError::is_retryable`]).

use std::convert::Infallible;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};
use std::time::Duration;

use axum::{
    body::Body,
    http::{
        header::{CONTENT_TYPE, RETRY_AFTER},
        HeaderValue, Method, Request, StatusCode,
    },
    response::{IntoResponse, Response},
};
use nexus_core::config::ResilienceConfig;
use tokio::sync::Semaphore;
use tower::util::BoxCloneService;
use tower::{Service, ServiceBuilder, ServiceExt};
use tower_resilience::{
    circuitbreaker::{
        CircuitBreakerError, CircuitBreakerLayer, FailureClassifier, SlidingWindowType,
    },
    core::ResilienceError,
    retry::RetryLayer,
    timelimiter::{TimeLimiterError, TimeLimiterLayer},
};

use crate::error::GatewayError;

/// The route that calls a model, and so the only one the circuit breaker, the time limiter and
/// the concurrency limit apply to (for `POST`; a CORS preflight or a wrong method is answered
/// by the router without calling a model, and would only dilute the failure rate).
pub const MODEL_ROUTE: &str = "/v1/chat/completions";

/// How long the circuit stays open before one request is let through to test the model.
pub const OPEN_FOR: Duration = Duration::from_secs(30);

/// Whether a request goes through the resilience stack (see the module docs).
#[must_use]
pub fn is_guarded(method: &Method, path: &str) -> bool {
    method == Method::POST && path == MODEL_ROUTE
}

/// Whether a response of the model route says the model did not do its job (see the module docs).
#[must_use]
pub fn is_model_failure(status: StatusCode) -> bool {
    matches!(
        status,
        StatusCode::BAD_GATEWAY | StatusCode::GATEWAY_TIMEOUT | StatusCode::REQUEST_TIMEOUT
    )
}

/// What counts against the circuit: an error of the stack (the time limiter gave up), or a
/// response for which [`is_model_failure`] holds.
#[derive(Debug, Clone, Copy, Default)]
pub struct ModelFailures;

impl FailureClassifier<Response, ResilienceError<Infallible>> for ModelFailures {
    fn classify(&self, result: &Result<Response, ResilienceError<Infallible>>) -> bool {
        match result {
            Ok(response) => is_model_failure(response.status()),
            Err(_) => true,
        }
    }
}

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
/// The failure-rate percentage is clamped to 1–100, and the window and the number of calls
/// needed in it to at least 1, so the builder receives valid values.
///
/// # Errors
///
/// Returns [`GatewayError::Resilience`] if the layer cannot be built.
pub fn build_circuit_breaker(
    cfg: &ResilienceConfig,
) -> Result<CircuitBreakerLayer<ModelFailures>, GatewayError> {
    let percent = cfg.failure_rate_percent.clamp(1, 100);
    let threshold = f64::from(percent) / 100.0;
    CircuitBreakerLayer::builder()
        .name("model")
        .failure_rate_threshold(threshold)
        .sliding_window_type(SlidingWindowType::TimeBased)
        .sliding_window_duration(Duration::from_secs(cfg.window_secs.max(1)))
        .minimum_number_of_calls(cfg.sliding_window_size.max(1))
        .wait_duration_in_open(OPEN_FOR)
        .failure_classifier_type(ModelFailures)
        .build()
        .map_err(|err| GatewayError::Resilience(err.to_string()))
}

/// Build the retry layer used around the model call in the chat handler.
///
/// The request type is the `String` prompt and the error type is
/// [`GatewayError`]. Only failures that [`GatewayError::is_retryable`] accepts
/// are tried again: a rejected key, a bad request or an exhausted budget fail
/// at once instead of being sent two more times.
#[must_use]
pub fn build_retry(cfg: &ResilienceConfig) -> RetryLayer<String, String, GatewayError> {
    RetryLayer::<String, String, GatewayError>::builder()
        .max_attempts(cfg.retry_max_attempts.max(1))
        .retry_on(GatewayError::is_retryable)
        .build()
}

/// A router whose model route is wrapped with the circuit-breaker, time-limiter and
/// concurrency-limit guards, presenting an infallible error to axum by rendering resilience
/// failures as responses. Every other route is served by the bare router.
#[derive(Clone)]
pub struct ResilientService {
    /// The model route's stack: circuit breaker (if enabled) around the time limiter around the
    /// router.
    guarded: BoxCloneService<Request<Body>, Response, ResilienceError<Infallible>>,
    /// The router itself, for everything that is not the model route.
    bypass: BoxCloneService<Request<Body>, Response, Infallible>,
    /// One permit per model request in flight.
    permits: Arc<Semaphore>,
    /// The number of permits, for the error that is reported when none is left.
    max_concurrent: usize,
}

impl Service<Request<Body>> for ResilientService {
    type Response = Response;
    type Error = Infallible;
    type Future = Pin<Box<dyn Future<Output = Result<Response, Infallible>> + Send>>;

    fn poll_ready(&mut self, _cx: &mut Context<'_>) -> Poll<Result<(), Infallible>> {
        // Readiness is settled per request in `call` (`oneshot` below), because it depends on
        // the route: a circuit that is open must not hold up the probes.
        Poll::Ready(Ok(()))
    }

    fn call(&mut self, req: Request<Body>) -> Self::Future {
        if !is_guarded(req.method(), req.uri().path()) {
            return Box::pin(self.bypass.clone().oneshot(req));
        }
        let Ok(permit) = Arc::clone(&self.permits).try_acquire_owned() else {
            let response = resilience_error_response(&ResilienceError::BulkheadFull {
                concurrent_calls: self.max_concurrent,
                max_concurrent: self.max_concurrent,
            });
            return Box::pin(async move { Ok(response) });
        };
        let guarded = self.guarded.clone();
        Box::pin(async move {
            let outcome = guarded.oneshot(req).await;
            // Held until the reply is ready, so a request that is dropped (the client went
            // away, a timeout) gives its place back too.
            drop(permit);
            Ok(outcome.unwrap_or_else(|err| resilience_error_response(&err)))
        })
    }
}

/// Render a resilience failure as an HTTP response, in the same `{ "error", "message" }` shape as
/// the errors of the handlers behind it.
fn resilience_error_response(err: &ResilienceError<Infallible>) -> Response {
    let (status, code, message, retry_after) = match err {
        ResilienceError::Timeout { .. } => (
            StatusCode::GATEWAY_TIMEOUT,
            "upstream_timeout",
            "the model did not answer in time",
            None,
        ),
        ResilienceError::CircuitOpen { .. } => (
            StatusCode::SERVICE_UNAVAILABLE,
            "circuit_open",
            "the model has been failing; requests are paused, try again shortly",
            Some(OPEN_FOR.as_secs()),
        ),
        // A place frees up as soon as one of the requests in flight is answered.
        ResilienceError::BulkheadFull { .. } => (
            StatusCode::SERVICE_UNAVAILABLE,
            "overloaded",
            "too many requests are being handled; try again shortly",
            Some(1),
        ),
        ResilienceError::RateLimited { .. } => (
            StatusCode::TOO_MANY_REQUESTS,
            "rate_limited",
            "too many requests; try again shortly",
            Some(1),
        ),
        ResilienceError::InstanceEjected { .. } => (
            StatusCode::SERVICE_UNAVAILABLE,
            "unavailable",
            "the model is not available",
            None,
        ),
        // The inner router is infallible, so this arm is unreachable in practice.
        ResilienceError::Application(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            "internal_error",
            "internal error",
            None,
        ),
    };
    let body = format!(r#"{{"error":"{code}","message":"{message}"}}"#);
    let mut response = (status, [(CONTENT_TYPE, "application/json")], body).into_response();
    if let Some(secs) = retry_after {
        response
            .headers_mut()
            .insert(RETRY_AFTER, HeaderValue::from(secs));
    }
    response
}

/// Wrap the model route of `router` with the guards from `cfg` and `max_concurrent_requests`.
///
/// * the time limiter (`cfg.timeout_secs`, at least 1 s) always;
/// * the circuit breaker around it, unless `cfg.circuit_breaker_enabled` is off;
/// * at most `max_concurrent_requests` (at least 1) requests to the model at once; the next
///   one is turned away at once with `503` and `Retry-After`, not queued.
///
/// Requests for any other route are passed on to `router` untouched.
///
/// # Errors
///
/// Returns [`GatewayError::Resilience`] if the circuit-breaker layer cannot be
/// built.
pub fn into_resilient_service<S>(
    router: S,
    cfg: &ResilienceConfig,
    max_concurrent_requests: usize,
) -> Result<ResilientService, GatewayError>
where
    S: Service<Request<Body>, Response = Response, Error = Infallible> + Clone + Send + 'static,
    S::Future: Send + 'static,
{
    let bypass = BoxCloneService::new(router.clone());

    let time_limiter = TimeLimiterLayer::builder()
        .timeout_duration(Duration::from_secs(cfg.timeout_secs.max(1)))
        .build();
    // ServiceBuilder applies the first layer as the outermost. The `map_err`
    // steps flatten each layer's error into `ResilienceError`.
    let limited = ServiceBuilder::new()
        .map_err(flatten_limiter)
        .layer(time_limiter)
        .service(router);
    let guarded: BoxCloneService<Request<Body>, Response, ResilienceError<Infallible>> =
        if cfg.circuit_breaker_enabled {
            let breaker = build_circuit_breaker(cfg)?;
            BoxCloneService::new(
                ServiceBuilder::new()
                    .map_err(flatten_breaker)
                    .layer(breaker)
                    .service(limited),
            )
        } else {
            BoxCloneService::new(limited)
        };

    let max_concurrent = max_concurrent_requests.max(1);
    Ok(ResilientService {
        guarded,
        bypass,
        permits: Arc::new(Semaphore::new(max_concurrent)),
        max_concurrent,
    })
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU16, AtomicUsize, Ordering};

    use axum::body::to_bytes;
    use tower::{service_fn, Layer};

    use super::*;

    /// Settings under which four calls are enough to judge the model.
    fn small_window() -> ResilienceConfig {
        ResilienceConfig {
            failure_rate_percent: 50,
            sliding_window_size: 4,
            window_secs: 60,
            ..ResilienceConfig::default()
        }
    }

    fn request(method: Method, path: &str) -> Request<Body> {
        Request::builder()
            .method(method)
            .uri(path)
            .body(Body::empty())
            .expect("a valid request")
    }

    fn ask_model() -> Request<Body> {
        request(Method::POST, MODEL_ROUTE)
    }

    fn model_status(status: StatusCode) -> Arc<AtomicU16> {
        Arc::new(AtomicU16::new(status.as_u16()))
    }

    /// A stand-in for the router: `POST` to the model route answers the status in `model`, every
    /// other request answers 200. Counts the requests it gets.
    fn router(
        model: &Arc<AtomicU16>,
        calls: &Arc<AtomicUsize>,
    ) -> BoxCloneService<Request<Body>, Response, Infallible> {
        let (model, calls) = (Arc::clone(model), Arc::clone(calls));
        BoxCloneService::new(service_fn(move |req: Request<Body>| {
            let (model, calls) = (Arc::clone(&model), Arc::clone(&calls));
            async move {
                calls.fetch_add(1, Ordering::SeqCst);
                let status = if is_guarded(req.method(), req.uri().path()) {
                    StatusCode::from_u16(model.load(Ordering::SeqCst)).expect("a valid status")
                } else {
                    StatusCode::OK
                };
                Ok::<_, Infallible>((status, "from the router").into_response())
            }
        }))
    }

    async fn send(service: &mut ResilientService, req: Request<Body>) -> Response {
        service.call(req).await.expect("the service is infallible")
    }

    async fn status_of(service: &mut ResilientService, req: Request<Body>) -> StatusCode {
        send(service, req).await.status()
    }

    fn header<'a>(response: &'a Response, name: &axum::http::HeaderName) -> Option<&'a str> {
        response.headers().get(name).and_then(|v| v.to_str().ok())
    }

    async fn body_text(response: Response) -> String {
        let bytes = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("a readable body");
        String::from_utf8_lossy(&bytes).into_owned()
    }

    #[test]
    fn only_a_post_to_the_model_route_is_guarded() {
        assert!(is_guarded(&Method::POST, "/v1/chat/completions"));
        assert!(!is_guarded(&Method::GET, "/v1/chat/completions"));
        assert!(!is_guarded(&Method::OPTIONS, "/v1/chat/completions"));
        for path in [
            "/health",
            "/ready",
            "/metrics",
            "/v1/models",
            "/admin/network",
            "/ui/",
        ] {
            assert!(!is_guarded(&Method::POST, path), "{path}");
        }
        assert!(!is_guarded(&Method::POST, "/v1/chat/completions/x"));
    }

    #[test]
    fn only_the_statuses_that_blame_the_model_count_as_failures() {
        for status in [
            StatusCode::BAD_GATEWAY,
            StatusCode::GATEWAY_TIMEOUT,
            StatusCode::REQUEST_TIMEOUT,
        ] {
            assert!(is_model_failure(status), "{status}");
        }
        for status in [
            StatusCode::OK,
            StatusCode::BAD_REQUEST,
            StatusCode::UNAUTHORIZED,
            StatusCode::TOO_MANY_REQUESTS,
            StatusCode::INTERNAL_SERVER_ERROR,
            StatusCode::SERVICE_UNAVAILABLE,
        ] {
            assert!(!is_model_failure(status), "{status}");
        }
    }

    #[test]
    fn the_breaker_builds_from_any_setting() {
        for (percent, window, secs) in [
            (0, 0, 0),
            (1, 1, 1),
            (50, 10, 60),
            (100, 1_000, 3_600),
            (250, 7, 1),
        ] {
            let cfg = ResilienceConfig {
                failure_rate_percent: percent,
                sliding_window_size: window,
                window_secs: secs,
                ..ResilienceConfig::default()
            };
            assert!(
                build_circuit_breaker(&cfg).is_ok(),
                "{percent}% {window} {secs}s"
            );
        }
    }

    #[tokio::test]
    async fn failures_of_the_model_open_the_circuit_but_never_the_probes() {
        let (model, calls) = (
            model_status(StatusCode::BAD_GATEWAY),
            Arc::new(AtomicUsize::new(0)),
        );
        let mut service = into_resilient_service(router(&model, &calls), &small_window(), 100)
            .expect("it builds");

        // The window wants four calls before it judges: three failures do not open the circuit.
        for _ in 0..4 {
            assert_eq!(
                status_of(&mut service, ask_model()).await,
                StatusCode::BAD_GATEWAY
            );
        }
        assert_eq!(calls.load(Ordering::SeqCst), 4);

        // Four calls out of four failed: the circuit is open and the model is left alone.
        let refused = send(&mut service, ask_model()).await;
        assert_eq!(refused.status(), StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(header(&refused, &RETRY_AFTER), Some("30"));
        assert_eq!(header(&refused, &CONTENT_TYPE), Some("application/json"));
        assert!(body_text(refused)
            .await
            .contains(r#""error":"circuit_open""#));
        assert_eq!(
            calls.load(Ordering::SeqCst),
            4,
            "nothing reached the router"
        );

        // What an operator needs while the model is down still answers.
        for path in ["/health", "/ready", "/admin/network"] {
            assert_eq!(
                status_of(&mut service, request(Method::GET, path)).await,
                StatusCode::OK,
                "{path}"
            );
        }
        // So does a preflight to the model route itself: it never reaches a model.
        assert_eq!(
            status_of(&mut service, request(Method::OPTIONS, MODEL_ROUTE)).await,
            StatusCode::OK
        );
        assert_eq!(calls.load(Ordering::SeqCst), 8);
    }

    #[tokio::test]
    async fn answers_that_say_nothing_about_the_model_do_not_open_the_circuit() {
        for status in [
            StatusCode::OK,
            StatusCode::BAD_REQUEST,
            StatusCode::TOO_MANY_REQUESTS,
            StatusCode::INTERNAL_SERVER_ERROR,
            StatusCode::SERVICE_UNAVAILABLE,
        ] {
            let (model, calls) = (model_status(status), Arc::new(AtomicUsize::new(0)));
            let mut service = into_resilient_service(router(&model, &calls), &small_window(), 100)
                .expect("it builds");
            for _ in 0..20 {
                assert_eq!(status_of(&mut service, ask_model()).await, status);
            }
            assert_eq!(
                calls.load(Ordering::SeqCst),
                20,
                "{status}: every call reached the router"
            );
        }
    }

    #[tokio::test]
    async fn the_failure_rate_decides_when_the_circuit_opens() {
        // Two good answers and two failures: half of the four calls failed.
        for (percent, opens) in [(1, true), (50, true), (51, false), (100, false)] {
            let cfg = ResilienceConfig {
                failure_rate_percent: percent,
                ..small_window()
            };
            let (model, calls) = (model_status(StatusCode::OK), Arc::new(AtomicUsize::new(0)));
            let mut service =
                into_resilient_service(router(&model, &calls), &cfg, 100).expect("it builds");
            for status in [
                StatusCode::OK,
                StatusCode::OK,
                StatusCode::BAD_GATEWAY,
                StatusCode::BAD_GATEWAY,
            ] {
                model.store(status.as_u16(), Ordering::SeqCst);
                assert_eq!(status_of(&mut service, ask_model()).await, status);
            }

            let expected = if opens {
                StatusCode::SERVICE_UNAVAILABLE
            } else {
                StatusCode::BAD_GATEWAY
            };
            assert_eq!(
                status_of(&mut service, ask_model()).await,
                expected,
                "{percent}%"
            );
        }
    }

    #[tokio::test]
    async fn a_disabled_breaker_never_cuts_the_model_route_off() {
        let cfg = ResilienceConfig {
            circuit_breaker_enabled: false,
            ..small_window()
        };
        let (model, calls) = (
            model_status(StatusCode::BAD_GATEWAY),
            Arc::new(AtomicUsize::new(0)),
        );
        let mut service =
            into_resilient_service(router(&model, &calls), &cfg, 100).expect("it builds");
        for _ in 0..20 {
            assert_eq!(
                status_of(&mut service, ask_model()).await,
                StatusCode::BAD_GATEWAY
            );
        }
        assert_eq!(calls.load(Ordering::SeqCst), 20);
    }

    #[tokio::test]
    async fn a_model_that_never_answers_is_cut_off_and_counts_as_failing() {
        let cfg = ResilienceConfig {
            timeout_secs: 1,
            sliding_window_size: 2,
            ..small_window()
        };
        let calls = Arc::new(AtomicUsize::new(0));
        let slow = {
            let calls = Arc::clone(&calls);
            BoxCloneService::new(service_fn(move |_req: Request<Body>| {
                let calls = Arc::clone(&calls);
                async move {
                    calls.fetch_add(1, Ordering::SeqCst);
                    std::future::pending::<()>().await;
                    Ok::<_, Infallible>((StatusCode::OK, "too late").into_response())
                }
            }))
        };
        let mut service = into_resilient_service(slow, &cfg, 100).expect("it builds");

        for _ in 0..2 {
            let late = send(&mut service, ask_model()).await;
            assert_eq!(late.status(), StatusCode::GATEWAY_TIMEOUT);
            assert!(body_text(late)
                .await
                .contains(r#""error":"upstream_timeout""#));
        }
        assert_eq!(
            status_of(&mut service, ask_model()).await,
            StatusCode::SERVICE_UNAVAILABLE,
            "two calls out of two timed out"
        );
        assert_eq!(calls.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn a_timeout_of_zero_is_raised_to_one_second() {
        let cfg = ResilienceConfig {
            timeout_secs: 0,
            ..small_window()
        };
        let slowish = BoxCloneService::new(service_fn(|_req: Request<Body>| async {
            tokio::time::sleep(Duration::from_millis(50)).await;
            Ok::<_, Infallible>((StatusCode::OK, "answer").into_response())
        }));
        let mut service = into_resilient_service(slowish, &cfg, 100).expect("it builds");
        assert_eq!(status_of(&mut service, ask_model()).await, StatusCode::OK);
    }

    #[tokio::test]
    async fn a_window_of_zero_seconds_is_raised_to_one() {
        // A window that forgets every call at once could never see a failure rate.
        let cfg = ResilienceConfig {
            window_secs: 0,
            ..small_window()
        };
        let (model, calls) = (
            model_status(StatusCode::BAD_GATEWAY),
            Arc::new(AtomicUsize::new(0)),
        );
        let mut service =
            into_resilient_service(router(&model, &calls), &cfg, 100).expect("it builds");
        for _ in 0..4 {
            assert_eq!(
                status_of(&mut service, ask_model()).await,
                StatusCode::BAD_GATEWAY
            );
        }
        assert_eq!(
            status_of(&mut service, ask_model()).await,
            StatusCode::SERVICE_UNAVAILABLE
        );
    }

    #[tokio::test]
    async fn the_breaker_judges_a_window_of_time_not_all_history() {
        // Fifty good answers, then the model breaks. Judged over all history the failures would be
        // 7% of the calls and the circuit would stay closed; the good answers are older than the
        // window by then, so four failures in a row are all the breaker sees.
        let cfg = ResilienceConfig {
            window_secs: 1,
            ..small_window()
        };
        let (model, calls) = (model_status(StatusCode::OK), Arc::new(AtomicUsize::new(0)));
        let mut service =
            into_resilient_service(router(&model, &calls), &cfg, 100).expect("it builds");
        for _ in 0..50 {
            assert_eq!(status_of(&mut service, ask_model()).await, StatusCode::OK);
        }

        tokio::time::sleep(Duration::from_millis(1_300)).await;
        model.store(StatusCode::BAD_GATEWAY.as_u16(), Ordering::SeqCst);
        for _ in 0..4 {
            assert_eq!(
                status_of(&mut service, ask_model()).await,
                StatusCode::BAD_GATEWAY
            );
        }
        assert_eq!(
            status_of(&mut service, ask_model()).await,
            StatusCode::SERVICE_UNAVAILABLE
        );
    }

    #[tokio::test]
    async fn the_concurrency_limit_turns_the_next_request_away_and_gives_places_back() {
        let gate = Arc::new(Semaphore::new(0));
        let running = Arc::new(AtomicUsize::new(0));
        let waiting = {
            let (gate, running) = (Arc::clone(&gate), Arc::clone(&running));
            BoxCloneService::new(service_fn(move |req: Request<Body>| {
                let (gate, running) = (Arc::clone(&gate), Arc::clone(&running));
                async move {
                    if is_guarded(req.method(), req.uri().path()) {
                        running.fetch_add(1, Ordering::SeqCst);
                        // The model "thinks" until the test lets it answer.
                        gate.acquire().await.expect("the gate stays open").forget();
                    }
                    Ok::<_, Infallible>((StatusCode::OK, "answer").into_response())
                }
            }))
        };
        let service = into_resilient_service(waiting, &small_window(), 2).expect("it builds");

        // Spawned, as axum does: the future must be `Send` and every clone shares the limit.
        let in_flight: Vec<_> = (0..2)
            .map(|_| {
                let mut service = service.clone();
                tokio::spawn(async move { service.call(ask_model()).await })
            })
            .collect();
        tokio::time::timeout(Duration::from_secs(5), async {
            while running.load(Ordering::SeqCst) < 2 {
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("both requests reached the model");

        let mut service = service;
        let refused = tokio::time::timeout(Duration::from_secs(5), send(&mut service, ask_model()))
            .await
            .expect("a request over the limit is answered at once, not queued");
        assert_eq!(refused.status(), StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(header(&refused, &RETRY_AFTER), Some("1"));
        assert!(body_text(refused).await.contains(r#""error":"overloaded""#));
        assert_eq!(
            status_of(&mut service, request(Method::GET, "/health")).await,
            StatusCode::OK,
            "the probes do not queue behind the model"
        );
        assert_eq!(
            running.load(Ordering::SeqCst),
            2,
            "the refused request never reached it"
        );

        gate.add_permits(2);
        for task in in_flight {
            let response = task.await.expect("the task finishes").expect("infallible");
            assert_eq!(response.status(), StatusCode::OK);
        }

        gate.add_permits(1);
        assert_eq!(
            status_of(&mut service, ask_model()).await,
            StatusCode::OK,
            "the finished requests gave their places back"
        );
    }

    #[tokio::test]
    async fn a_request_that_is_dropped_gives_its_place_back() {
        let (model, calls) = (model_status(StatusCode::OK), Arc::new(AtomicUsize::new(0)));
        let mut service =
            into_resilient_service(router(&model, &calls), &small_window(), 1).expect("it builds");

        let abandoned = service.call(ask_model());
        assert_eq!(
            status_of(&mut service, ask_model()).await,
            StatusCode::SERVICE_UNAVAILABLE,
            "the only place is taken"
        );
        drop(abandoned);
        assert_eq!(status_of(&mut service, ask_model()).await, StatusCode::OK);
    }

    #[tokio::test]
    async fn the_limit_is_at_least_one() {
        let (model, calls) = (model_status(StatusCode::OK), Arc::new(AtomicUsize::new(0)));
        let mut service =
            into_resilient_service(router(&model, &calls), &small_window(), 0).expect("it builds");
        assert_eq!(status_of(&mut service, ask_model()).await, StatusCode::OK);
    }

    fn upstream(status: u16) -> GatewayError {
        GatewayError::Provider(nexus_providers::ProviderError::UpstreamStatus {
            status,
            body: String::new(),
        })
    }

    #[tokio::test]
    async fn the_retry_attempts_are_the_configured_ones_and_at_least_one() {
        for (configured, expected_calls) in [(0, 1), (1, 1), (2, 2), (5, 5)] {
            let cfg = ResilienceConfig {
                retry_max_attempts: configured,
                ..ResilienceConfig::default()
            };
            let calls = Arc::new(AtomicUsize::new(0));
            let service = build_retry(&cfg).layer(service_fn({
                let calls = Arc::clone(&calls);
                move |_prompt: String| {
                    let calls = Arc::clone(&calls);
                    async move {
                        calls.fetch_add(1, Ordering::SeqCst);
                        Err::<String, GatewayError>(upstream(503))
                    }
                }
            }));
            assert!(service.oneshot("prompt".to_owned()).await.is_err());
            assert_eq!(calls.load(Ordering::SeqCst), expected_calls, "{configured}");
        }
    }

    #[tokio::test]
    async fn only_a_failure_that_can_be_cured_is_retried() {
        let cfg = ResilienceConfig {
            retry_max_attempts: 3,
            ..ResilienceConfig::default()
        };
        let cases: [(fn() -> GatewayError, usize); 4] = [
            (|| upstream(503), 3),
            (|| upstream(401), 1),
            (
                || GatewayError::Provider(nexus_providers::ProviderError::EmptyChoices),
                1,
            ),
            (|| GatewayError::AgentUnavailable, 1),
        ];
        for (make_error, expected_calls) in cases {
            let calls = Arc::new(AtomicUsize::new(0));
            let service = build_retry(&cfg).layer(service_fn({
                let calls = Arc::clone(&calls);
                move |_prompt: String| {
                    let calls = Arc::clone(&calls);
                    async move {
                        calls.fetch_add(1, Ordering::SeqCst);
                        Err::<String, GatewayError>(make_error())
                    }
                }
            }));
            let outcome = service.oneshot("prompt".to_owned()).await;
            assert!(outcome.is_err());
            assert_eq!(
                calls.load(Ordering::SeqCst),
                expected_calls,
                "{:?}",
                outcome.err()
            );
        }
    }
}
