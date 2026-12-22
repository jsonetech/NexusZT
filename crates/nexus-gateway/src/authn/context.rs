//! Session authentication middleware: the request [`AuthContext`], the
//! session resolver and the role guard.
//!
//! These layers sit inside the gateway bearer middleware (`middleware_auth`),
//! which stays unchanged: [`session_auth`] resolves an `nxs_` session token
//! into an [`AuthContext`], and [`require_role`] admits only the roles that
//! [`ROUTE_ROLES`] assigns to the route.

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
}

/// Every role: routes that admit any authenticated user.
pub const ANY_ROLE: &[Role] = &Role::ALL;

/// Only owners: tenant administration routes.
pub const OWNER_ONLY: &[Role] = &[Role::Owner];

/// Roles admitted by each session-authenticated route.
///
/// This table is the single authority for the session role matrix: the
/// router wires each route with exactly the roles listed here (see
/// `build_router`), and a session-authenticated route is not added without a
/// row.
pub const ROUTE_ROLES: &[(&str, &[Role])] = &[
    ("GET /v1/auth/me", ANY_ROLE),
    ("POST /v1/auth/logout", ANY_ROLE),
    ("GET /admin/authn/users", OWNER_ONLY),
    ("POST /admin/authn/users", OWNER_ONLY),
    ("PATCH /admin/authn/users/{id}", OWNER_ONLY),
    ("POST /admin/authn/users/{id}/revoke-sessions", OWNER_ONLY),
    ("GET /v1/tenant/keys", OWNER_ONLY),
    ("GET /v1/profile", ANY_ROLE),
    ("GET /v1/profile/catalog", ANY_ROLE),
    ("PUT /admin/tenants/{id}/profile", OWNER_ONLY),
    ("GET /v1/ui/layout", ANY_ROLE),
    ("PUT /v1/ui/layout", ANY_ROLE),
    ("POST /v1/ui/layout/reset", ANY_ROLE),
    ("GET /v1/ui/layout/export", ANY_ROLE),
    ("PUT /v1/ui/layout/import", ANY_ROLE),
];

/// Authenticates `Authorization: Bearer nxs_...` and inserts the resolved
/// [`AuthContext`] into the request extensions.
///
/// A missing, malformed, expired or revoked token answers 401 with a JSON
/// body; a stored role outside [`Role`] is rejected the same way instead of
/// defaulting. An accepted request touches its session, pushing the expiry one
/// idle time-to-live forward.
pub async fn session_auth(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Response {
    let Some(token) = bearer_token(request.headers()) else {
        return unauthorized();
    };
    if !token.starts_with(sessions::TOKEN_PREFIX) {
        return unauthorized();
    }
    let Some(store) = state.authn.as_ref() else {
        return authn_unavailable();
    };

    let now_secs = sessions::unix_now();
    let now = format_rfc3339_utc(now_secs);
    let context = {
        let store = store.lock().await;
        match resolve_session(&store, token, &now, now_secs) {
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
fn unauthorized() -> Response {
    (
        StatusCode::UNAUTHORIZED,
        Json(json!({ "error": "unauthorized" })),
    )
        .into_response()
}

/// 403 for an authenticated request whose role is not admitted.
fn forbidden() -> Response {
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
    fn the_role_matrix_is_well_formed() {
        let mut routes: Vec<&str> = ROUTE_ROLES.iter().map(|(route, _)| *route).collect();
        let count = routes.len();
        routes.sort_unstable();
        routes.dedup();
        assert_eq!(routes.len(), count, "each route appears once");
        for (route, roles) in ROUTE_ROLES {
            assert!(!roles.is_empty(), "{route} admits nobody");
            for role in *roles {
                assert!(Role::ALL.contains(role), "{route}: unknown role {role}");
            }
        }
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
