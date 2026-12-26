//! Session authentication middleware: the request [`AuthContext`], the
//! session resolver and the role guard.
//!
//! These layers sit inside the gateway bearer middleware (`middleware_auth`),
//! which stays unchanged: [`session_auth`] resolves an `nxs_` session token
//! into an [`AuthContext`], and the router's route policy
//! ([`crate::policy::guard`]) decides which plane and roles may reach each
//! route. [`require_role`] remains the standalone role primitive for routers
//! built around a single guarded route.

use std::future::Future;
use std::pin::Pin;

use axum::{
    extract::{Request, State},
    http::{header::AUTHORIZATION, HeaderMap, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use nexus_acp_wire::format_rfc3339_utc;
use rusqlite::{Connection, OptionalExtension};
use serde_json::json;

use super::{
    api_keys,
    roles::Role,
    sessions,
    store::{AuthStore, AuthStoreError},
};
use crate::state::AppState;

/// The identity of a request authenticated by a session token.
///
/// [`session_auth`] inserts it into the request extensions; handlers read it
/// with [`axum::Extension<AuthContext>`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthContext {
    /// Id of the authenticated user.
    pub user_id: String,
    /// Tenant of the user.
    pub tenant_id: String,
    /// Display name of the tenant.
    pub tenant_name: String,
    /// Email of the user.
    pub email: String,
    /// Role of the user inside the tenant.
    pub role: Role,
    /// Id of the session that authenticated the request, so `logout` revokes
    /// exactly the presented session.
    pub session_id: String,
    /// Id of the API key that authenticated the request, when it was a machine
    /// credential instead of a user session (`None` for sessions). Such a
    /// request has no user and no session: `user_id`, `email` and `session_id`
    /// are empty and the role is [`api_keys::KEY_ROLE`], and the route policy
    /// decides where a machine credential may go.
    pub api_key_id: Option<String>,
}

/// Every role: routes that admit any authenticated user.
pub const ANY_ROLE: &[Role] = &Role::ALL;

/// Only owners: tenant administration routes.
pub const OWNER_ONLY: &[Role] = &[Role::Owner];

/// Authenticates `Authorization: Bearer nxs_...` (a user session) or
/// `nxa_...` (a tenant API key) and inserts the resolved [`AuthContext`] into
/// the request extensions.
///
/// It runs inside the gateway bearer middleware, which has already accepted
/// the credential: a request without one of those tokens (the static operator
/// token) passes through untouched, and the route policy decides what it may
/// reach. A malformed, expired or revoked session token, or a revoked API key,
/// answers 401 with a JSON body; a stored role outside [`Role`] is rejected
/// the same way instead of defaulting. An accepted session request touches its
/// session, pushing the expiry one idle time-to-live forward.
pub async fn session_auth(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Response {
    let Some(token) = bearer_token(request.headers()) else {
        return next.run(request).await;
    };
    let is_api_key = token.starts_with(api_keys::TOKEN_PREFIX);
    if !is_api_key && !token.starts_with(sessions::TOKEN_PREFIX) {
        return next.run(request).await;
    }
    let now_secs = sessions::unix_now();
    let now = format_rfc3339_utc(now_secs);
    #[cfg(feature = "postgres")]
    if let Some(pool) = &state.pg_pool {
        let pg = crate::ha::pg_auth_store::PostgresAuthStore::new(pool.clone());
        let resolved = if is_api_key {
            resolve_api_key_pg(&pg, token)
        } else {
            resolve_session_pg(&pg, token, &now, now_secs)
        };
        let context = match resolved {
            Ok(Some(context)) => context,
            Ok(None) => return unauthorized(),
            Err(error) => {
                tracing::error!(error = %error, "postgres authentication database error");
                return internal_server_error();
            }
        };
        request.extensions_mut().insert(context);
        return next.run(request).await;
    }
    let Some(store) = state.authn.as_ref() else {
        return authn_unavailable();
    };

    let context = {
        let store = store.lock().await;
        let resolved = if is_api_key {
            resolve_api_key(&store, token)
        } else {
            resolve_session(&store, token, &now, now_secs)
        };
        match resolved {
            Ok(Some(context)) => context,
            Ok(None) => return unauthorized(),
            Err(error) => {
                tracing::error!(error = %error, "authentication database error");
                return internal_server_error();
            }
        }
    };

    request.extensions_mut().insert(context);
    next.run(request).await
}

/// Builds middleware that admits only the roles in `allowed`.
///
/// It must run after [`session_auth`], which inserts the [`AuthContext`]: a
/// request without one answers 401, and a request whose role is not in
/// `allowed` answers 403.
pub fn require_role(
    allowed: &'static [Role],
) -> impl Fn(Request, Next) -> Pin<Box<dyn Future<Output = Response> + Send>> + Clone {
    move |request: Request, next: Next| {
        Box::pin(async move {
            match request
                .extensions()
                .get::<AuthContext>()
                .map(|context| context.role)
            {
                Some(role) if allowed.contains(&role) => next.run(request).await,
                Some(_) => forbidden(),
                None => unauthorized(),
            }
        })
    }
}

/// A user row joined with its tenant, as the session middleware needs it.
struct UserRow {
    tenant_id: String,
    tenant_name: String,
    email: String,
    role: String,
    disabled: bool,
}

/// Resolves a session token to its context and touches the session.
///
/// Returns `Ok(None)` for every reason to refuse the caller (unknown, expired
/// or revoked session; missing or disabled user; stored role outside
/// [`Role`]) so the middleware answers one generic 401.
fn resolve_session(
    store: &AuthStore,
    token: &str,
    now: &str,
    now_secs: u64,
) -> Result<Option<AuthContext>, AuthStoreError> {
    let Some(session) = store.valid_session(&sessions::hash_token(token), now)? else {
        return Ok(None);
    };
    let Some(user) = lookup_user(store.connection(), &session.user_id)? else {
        return Ok(None);
    };
    if user.disabled {
        return Ok(None);
    }
    let Ok(role) = user.role.parse::<Role>() else {
        tracing::warn!(
            role = %user.role,
            user_id = %session.user_id,
            "rejecting a session whose user has an unknown role"
        );
        return Ok(None);
    };
    if let Err(error) = store.touch_session(&session.id, now, &sessions::expires_at(now_secs)) {
        // The session is valid; a missed touch only shortens its life.
        tracing::warn!(error = %error, "could not touch a session");
    }
    Ok(Some(AuthContext {
        user_id: session.user_id,
        tenant_id: user.tenant_id,
        tenant_name: user.tenant_name,
        email: user.email,
        role,
        session_id: session.id,
        api_key_id: None,
    }))
}

/// Resolves an `nxa_` API key token to its machine context.
///
/// A revoked or unknown key is `Ok(None)` (one generic 401, never which).
/// The context has no user and no session; it acts with
/// [`api_keys::KEY_ROLE`] inside the key's tenant.
fn resolve_api_key(store: &AuthStore, token: &str) -> Result<Option<AuthContext>, AuthStoreError> {
    let Some(key) = api_keys::find_active(store.connection(), &sessions::hash_token(token))? else {
        return Ok(None);
    };
    let tenant_name = store
        .connection()
        .query_row(
            "SELECT name FROM tenants WHERE id = ?1",
            [&key.tenant_id],
            |row| row.get::<_, String>(0),
        )
        .optional()?
        .unwrap_or_default();
    Ok(Some(AuthContext {
        user_id: String::new(),
        tenant_id: key.tenant_id,
        tenant_name,
        email: String::new(),
        role: api_keys::KEY_ROLE,
        session_id: String::new(),
        api_key_id: Some(key.id),
    }))
}

/// Resolves an `nxa_` API key token against PostgreSQL.
#[cfg(feature = "postgres")]
fn resolve_api_key_pg(
    store: &crate::ha::pg_auth_store::PostgresAuthStore,
    token: &str,
) -> Result<Option<AuthContext>, String> {
    let Some(key) = store.find_active_api_key(&sessions::hash_token(token))? else {
        return Ok(None);
    };
    let tenant_name = store.get_tenant_name(&key.tenant_id)?.unwrap_or_default();
    Ok(Some(AuthContext {
        user_id: String::new(),
        tenant_id: key.tenant_id,
        tenant_name,
        email: String::new(),
        role: api_keys::KEY_ROLE,
        session_id: String::new(),
        api_key_id: Some(key.id),
    }))
}

/// Resolves an `nxs_` session token against PostgreSQL and touches it.
#[cfg(feature = "postgres")]
fn resolve_session_pg(
    store: &crate::ha::pg_auth_store::PostgresAuthStore,
    token: &str,
    now: &str,
    now_secs: u64,
) -> Result<Option<AuthContext>, String> {
    let Some(session) = store.valid_session(&sessions::hash_token(token), now)? else {
        return Ok(None);
    };
    let Some(user) = store.lookup_user_with_tenant(&session.user_id)? else {
        return Ok(None);
    };
    if user.disabled {
        return Ok(None);
    }
    let Ok(role) = user.role.parse::<Role>() else {
        tracing::warn!(
            role = %user.role,
            user_id = %session.user_id,
            "rejecting a session whose user has an unknown role"
        );
        return Ok(None);
    };
    if let Err(error) = store.touch_session(&session.id, now, &sessions::expires_at(now_secs)) {
        tracing::warn!(error = %error, "could not touch a postgres session");
    }
    Ok(Some(AuthContext {
        user_id: session.user_id,
        tenant_id: user.tenant_id,
        tenant_name: user.tenant_name,
        email: user.email,
        role,
        session_id: session.id,
        api_key_id: None,
    }))
}

/// Loads a user and its tenant name by user id.
fn lookup_user(conn: &Connection, user_id: &str) -> rusqlite::Result<Option<UserRow>> {
    conn.query_row(
        "SELECT u.tenant_id, t.name, u.email, u.role, u.disabled \
         FROM users u JOIN tenants t ON t.id = u.tenant_id WHERE u.id = ?1",
        [user_id],
        |row| {
            Ok(UserRow {
                tenant_id: row.get(0)?,
                tenant_name: row.get(1)?,
                email: row.get(2)?,
                role: row.get(3)?,
                disabled: row.get::<_, i64>(4)? != 0,
            })
        },
    )
    .optional()
}

/// `Bearer <token>` from the request headers, if present and non-empty.
fn bearer_token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(AUTHORIZATION)?
        .to_str()
        .ok()?
        .strip_prefix("Bearer ")
        .filter(|token| !token.is_empty())
}

/// 401 for a request without a usable session.
pub(crate) fn unauthorized() -> Response {
    (
        StatusCode::UNAUTHORIZED,
        Json(json!({ "error": "unauthorized" })),
    )
        .into_response()
}

/// 403 for an authenticated request whose role is not admitted.
pub(crate) fn forbidden() -> Response {
    (StatusCode::FORBIDDEN, Json(json!({ "error": "forbidden" }))).into_response()
}

/// 500 answer shared with the authentication routes.
pub(crate) fn internal_server_error() -> Response {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(json!({ "error": "internal" })),
    )
        .into_response()
}

/// 503 answer when the authentication store is not available.
pub(crate) fn authn_unavailable() -> Response {
    (
        StatusCode::SERVICE_UNAVAILABLE,
        Json(json!({ "error": "authn_unavailable" })),
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use axum::http::HeaderValue;

    use super::*;

    fn headers_with(value: &'static str) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert(AUTHORIZATION, HeaderValue::from_static(value));
        headers
    }

    #[test]
    fn bearer_token_reads_only_a_non_empty_bearer_value() {
        assert_eq!(bearer_token(&HeaderMap::new()), None);
        assert_eq!(bearer_token(&headers_with("Basic abc")), None);
        assert_eq!(bearer_token(&headers_with("bearer nxs_abc")), None);
        assert_eq!(bearer_token(&headers_with("Bearer ")), None);
        assert_eq!(
            bearer_token(&headers_with("Bearer nxs_abc")),
            Some("nxs_abc")
        );
    }

    #[test]
    fn any_role_is_every_role() {
        assert_eq!(ANY_ROLE, &Role::ALL);
    }

    #[test]
    fn owner_only_is_the_owner_role() {
        assert_eq!(OWNER_ONLY, &[Role::Owner]);
    }
}
