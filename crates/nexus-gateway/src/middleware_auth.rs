//! Bearer-token authentication middleware.

use axum::{
    extract::{Request, State},
    http::{header::AUTHORIZATION, HeaderValue, StatusCode},
    middleware::Next,
    response::Response,
};

use crate::state::AppState;

/// Compare two byte strings in time proportional only to their length.
///
/// Length mismatches are rejected before comparison. Equal-length inputs are
/// always scanned in full, so a differing byte cannot short-circuit the loop
/// and leak its position through timing.
fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }

    let mut diff = 0u8;
    for (left, right) in a.iter().zip(b) {
        diff |= left ^ right;
    }
    diff == 0
}

/// Validate an `Authorization: Bearer <token>` header against the expected token.
fn bearer_token_valid(header: Option<&HeaderValue>, expected: &str) -> bool {
    // An empty configured token is a misconfiguration: never authenticate.
    if expected.is_empty() {
        return false;
    }

    let Some(header) = header else {
        return false;
    };
    let Ok(value) = header.to_str() else {
        return false;
    };
    let Some(provided) = value.strip_prefix("Bearer ") else {
        return false;
    };
    if provided.is_empty() {
        return false;
    }

    constant_time_eq(provided.as_bytes(), expected.as_bytes())
}

/// Reject requests that do not carry a valid bearer token.
pub async fn auth_middleware(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    if bearer_token_valid(
        req.headers().get(AUTHORIZATION),
        &state.config.gateway.token,
    ) {
        Ok(next.run(req).await)
    } else {
        Err(StatusCode::UNAUTHORIZED)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn header(value: &str) -> HeaderValue {
        HeaderValue::from_str(value).expect("test header value should be valid")
    }

    #[test]
    fn constant_time_eq_matches_identical_bytes() {
        assert!(constant_time_eq(b"secret", b"secret"));
        assert!(constant_time_eq(b"", b""));
    }

    #[test]
    fn constant_time_eq_rejects_different_lengths() {
        assert!(!constant_time_eq(b"secret", b"secre"));
        assert!(!constant_time_eq(b"", b"secret"));
    }

    #[test]
    fn constant_time_eq_rejects_differing_bytes() {
        assert!(!constant_time_eq(b"secret", b"secreT"));
        assert!(!constant_time_eq(b"aaaa", b"aaab"));
    }

    #[test]
    fn missing_header_is_rejected() {
        assert!(!bearer_token_valid(None, "secret"));
    }

    #[test]
    fn wrong_scheme_is_rejected() {
        assert!(!bearer_token_valid(Some(&header("Basic secret")), "secret"));
        assert!(!bearer_token_valid(
            Some(&header("bearer secret")),
            "secret"
        ));
        assert!(!bearer_token_valid(Some(&header("Bearer")), "secret"));
    }

    #[test]
    fn wrong_token_is_rejected() {
        assert!(!bearer_token_valid(Some(&header("Bearer wrong")), "secret"));
    }

    #[test]
    fn correct_token_is_accepted() {
        assert!(bearer_token_valid(Some(&header("Bearer secret")), "secret"));
    }

    #[test]
    fn empty_token_is_rejected() {
        assert!(!bearer_token_valid(Some(&header("Bearer ")), "secret"));
        assert!(!bearer_token_valid(Some(&header("Bearer ")), ""));
        assert!(!bearer_token_valid(None, ""));
    }
}
