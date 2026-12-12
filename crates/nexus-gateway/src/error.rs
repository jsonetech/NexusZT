//! Typed error surface for the gateway.
//!
//! Every fallible handler returns a [`GatewayError`], which renders itself as a
//! JSON HTTP response via [`IntoResponse`]. No production path unwraps, expects,
//! panics, or uses `unsafe`.

use axum::{
    http::{header, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

/// Errors produced while serving gateway requests.
#[derive(Debug, thiserror::Error)]
pub enum GatewayError {
    /// The agent engine is not wired into the shared state.
    #[error("agent engine is not configured")]
    AgentUnavailable,

    /// The durable backend is not wired into the shared state.
    #[error("durable backend is not configured")]
    DurableUnavailable,

    /// The agent invocation failed (for example, no live model is reachable).
    #[error("agent invocation failed: {0}")]
    Agent(#[from] nexus_agent::AgentError),

    /// The upstream model provider call failed.
    #[error("provider call failed: {0}")]
    Provider(#[from] nexus_providers::ProviderError),

    /// A durable step failed.
    #[error("durable step failed: {0}")]
    Durable(#[from] nexus_durable::DurableBackendError),

    /// A resilience layer could not be built from configuration.
    #[error("resilience layer misconfigured: {0}")]
    Resilience(String),

    /// The request is well-formed JSON but cannot be served as it is.
    #[error("invalid request: {0}")]
    InvalidRequest(String),
}

impl GatewayError {
    /// The HTTP status and stable machine-readable code for this error.
    fn parts(&self) -> (StatusCode, &'static str) {
        match self {
            Self::AgentUnavailable => (StatusCode::SERVICE_UNAVAILABLE, "agent_unavailable"),
            Self::DurableUnavailable => (StatusCode::SERVICE_UNAVAILABLE, "durable_unavailable"),
            Self::Agent(
                nexus_agent::AgentError::BudgetExceeded { .. }
                | nexus_agent::AgentError::TotalBudgetExceeded { .. },
            ) => (StatusCode::TOO_MANY_REQUESTS, "budget_exceeded"),
            Self::Agent(_) => (StatusCode::BAD_GATEWAY, "agent_error"),
            Self::Provider(_) => (StatusCode::BAD_GATEWAY, "provider_error"),
            Self::Durable(_) => (StatusCode::INTERNAL_SERVER_ERROR, "durable_error"),
            Self::Resilience(_) => (StatusCode::INTERNAL_SERVER_ERROR, "resilience_error"),
            Self::InvalidRequest(_) => (StatusCode::BAD_REQUEST, "invalid_request"),
        }
    }

    /// Seconds after which a caller that was turned away may try again, if
    /// waiting would help.
    fn retry_after_secs(&self) -> Option<u64> {
        match self {
            Self::Agent(
                nexus_agent::AgentError::BudgetExceeded {
                    retry_after_secs, ..
                }
                | nexus_agent::AgentError::TotalBudgetExceeded { retry_after_secs },
            ) => *retry_after_secs,
            _ => None,
        }
    }
}

impl IntoResponse for GatewayError {
    fn into_response(self) -> Response {
        let (status, code) = self.parts();
        let retry_after = self.retry_after_secs();
        let mut response = (
            status,
            Json(json!({ "error": code, "message": self.to_string() })),
        )
            .into_response();
        if let Some(secs) = retry_after {
            response
                .headers_mut()
                .insert(header::RETRY_AFTER, HeaderValue::from(secs));
        }
        response
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn budget_error(retry_after_secs: Option<u64>) -> GatewayError {
        GatewayError::Agent(nexus_agent::AgentError::BudgetExceeded {
            max: 100,
            requested: 130,
            retry_after_secs,
        })
    }

    #[test]
    fn an_exhausted_budget_is_a_429_with_a_retry_after_header() {
        let response = budget_error(Some(90)).into_response();
        assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(
            response
                .headers()
                .get(header::RETRY_AFTER)
                .and_then(|value| value.to_str().ok()),
            Some("90")
        );
    }

    #[test]
    fn a_budget_that_never_resets_has_no_retry_after_header() {
        let response = budget_error(None).into_response();
        assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
        assert!(response.headers().get(header::RETRY_AFTER).is_none());
    }

    #[test]
    fn the_ceiling_over_all_users_is_a_429_too_and_says_no_numbers() {
        let ceiling = GatewayError::Agent(nexus_agent::AgentError::TotalBudgetExceeded {
            retry_after_secs: Some(120),
        });
        assert_eq!(
            ceiling.parts(),
            (StatusCode::TOO_MANY_REQUESTS, "budget_exceeded")
        );
        assert!(
            !ceiling.to_string().chars().any(|c| c.is_ascii_digit()),
            "the body is what every caller reads: {ceiling}"
        );
        let response = ceiling.into_response();
        assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(
            response
                .headers()
                .get(header::RETRY_AFTER)
                .and_then(|value| value.to_str().ok()),
            Some("120")
        );

        let never = GatewayError::Agent(nexus_agent::AgentError::TotalBudgetExceeded {
            retry_after_secs: None,
        });
        assert!(never
            .into_response()
            .headers()
            .get(header::RETRY_AFTER)
            .is_none());
    }

    #[test]
    fn an_unusable_request_is_a_400_that_says_why() {
        let error = GatewayError::InvalidRequest("`user` is empty".to_owned());
        assert_eq!(error.parts(), (StatusCode::BAD_REQUEST, "invalid_request"));
        assert_eq!(error.to_string(), "invalid request: `user` is empty");
        assert_eq!(error.into_response().status(), StatusCode::BAD_REQUEST);
    }

    #[test]
    fn the_budget_error_has_its_own_machine_readable_code() {
        assert_eq!(budget_error(None).parts().1, "budget_exceeded");
        assert_eq!(
            GatewayError::AgentUnavailable.parts(),
            (StatusCode::SERVICE_UNAVAILABLE, "agent_unavailable")
        );
    }
}
