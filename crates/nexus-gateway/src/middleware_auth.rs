//! Bearer-token authentication middleware.
//!
//! A request is admitted with any of three credentials: the configured static
//! gateway token (the legacy shared token, unchanged), a live `nxs_` session
//! token, or a live `nxa_` tenant API key from the multi-tenant authentication
//! store. The session-aware layers ([`crate::authn::context::session_auth`]
//! and [`crate::policy::guard`]) then resolve the credential into an identity
//! and enforce the plane and role matrix (a machine key only reaches the
//! routes the policy marks).

use axum::{
    extract::{Request, State},
    http::{header::AUTHORIZATION, HeaderValue, StatusCode},
    middleware::Next,
    response::Response,
};

use crate::{
    authn::{api_keys, sessions},
    state::AppState,
};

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

/// The non-empty bearer value of an `Authorization` header.
fn bearer_token(header: Option<&HeaderValue>) -> Option<&str> {
    header?
        .to_str()
        .ok()?
        .strip_prefix("Bearer ")
        .filter(|provided| !provided.is_empty())
}

/// Validate an `Authorization: Bearer <token>` header against the expected token.
fn bearer_token_valid(header: Option<&HeaderValue>, expected: &str) -> bool {
    // An empty configured token is a misconfiguration: never authenticate.
    if expected.is_empty() {
        return false;
    }

    let Some(provided) = bearer_token(header) else {
        return false;
    };

    constant_time_eq(provided.as_bytes(), expected.as_bytes())
}

/// Whether `token` is a live session token in the authentication store.
///
/// Fails closed: without a usable store, or when the store answers an error,
/// the only credential left is the configured static token.
async fn session_token_valid(state: &AppState, token: &str) -> bool {
    #[cfg(feature = "postgres")]
    if let Some(pool) = &state.pg_pool {
        let store = crate::ha::pg_auth_store::PostgresAuthStore::new(pool.clone());
        return match store.valid_session(&sessions::hash_token(token), &sessions::now_rfc3339()) {
            Ok(session) => session.is_some(),
            Err(error) => {
                tracing::error!(error = %error, "postgres authentication database error");
                false
            }
        };
    }
    let Some(store) = state.authn.as_ref() else {
        return false;
    };
    let store = store.lock().await;
    match store.valid_session(&sessions::hash_token(token), &sessions::now_rfc3339()) {
        Ok(session) => session.is_some(),
        Err(error) => {
            tracing::error!(error = %error, "authentication database error");
            false
        }
    }
}

/// Whether `token` is a live (not revoked) API key in the authentication store.
///
/// Fails closed like [`session_token_valid`].
async fn api_key_token_valid(state: &AppState, token: &str) -> bool {
    #[cfg(feature = "postgres")]
    if let Some(pool) = &state.pg_pool {
        let store = crate::ha::pg_auth_store::PostgresAuthStore::new(pool.clone());
        return match store.find_active_api_key(&sessions::hash_token(token)) {
            Ok(key) => key.is_some(),
            Err(error) => {
                tracing::error!(error = %error, "postgres authentication database error");
                false
            }
        };
    }
    let Some(store) = state.authn.as_ref() else {
        return false;
    };
    let store = store.lock().await;
    match api_keys::find_active(store.connection(), &sessions::hash_token(token)) {
        Ok(key) => key.is_some(),
        Err(error) => {
            tracing::error!(error = %error, "authentication database error");
            false
        }
    }
}

/// Reject requests that do not carry a valid bearer token: the configured
/// static token, a live `nxs_` session token, or a live `nxa_` API key.
pub async fn auth_middleware(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let authorization = req.headers().get(AUTHORIZATION);
    if bearer_token_valid(authorization, &state.config.gateway.token) {
        return Ok(next.run(req).await);
    }
    let Some(token) = bearer_token(authorization) else {
        return Err(StatusCode::UNAUTHORIZED);
    };
    let valid = if token.starts_with(api_keys::TOKEN_PREFIX) {
        api_key_token_valid(&state, token).await
    } else if token.starts_with(sessions::TOKEN_PREFIX) {
        session_token_valid(&state, token).await
    } else {
        false
    };
    if !valid {
        return Err(StatusCode::UNAUTHORIZED);
    }
    Ok(next.run(req).await)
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
