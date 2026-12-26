//! Tenant API key administration: `GET/POST /v1/tenant/api-keys` and
//! `POST /v1/tenant/api-keys/{id}/revoke`.
//!
//! Owner-only (see `crate::policy::ROUTE_POLICIES`) and scoped to the caller's
//! tenant: a key of another tenant is invisible - it never appears in a list
//! and revoking it answers 404 exactly like an unknown id. The token is shown
//! once, at creation; the store keeps only its SHA-256 digest (see
//! [`crate::authn::api_keys`]).
//!
//! A created key acts as a machine identity of the tenant (operator role): it
//! can seal records and read the tenant's own log, and it cannot reach these
//! routes.

use axum::{
    extract::{Extension, Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Deserialize;
use serde_json::json;

use crate::{
    authn::{
        api_keys::{self, ApiKeyRow},
        context::{authn_unavailable, internal_server_error, AuthContext},
        sessions,
    },
    state::AppState,
};

use super::authn::bad_request;

/// Request body of `POST /v1/tenant/api-keys`.
///
/// The envelope is closed: a key has no role or expiry to choose, so a field
/// that suggests one is refused instead of ignored.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateApiKeyRequest {
    /// Operator-facing label, 1..=[`api_keys::MAX_NAME_CHARS`] characters.
    pub name: String,
}

/// The public fields of one key (never the token or its digest).
fn key_json(key: &ApiKeyRow) -> serde_json::Value {
    json!({
        "id": key.id,
        "name": key.name,
        "createdAt": key.created_at,
        "revokedAt": key.revoked_at,
    })
}

/// 404 for a key that does not exist in the caller's tenant.
fn not_found() -> Response {
    (StatusCode::NOT_FOUND, Json(json!({ "error": "not_found" }))).into_response()
}

/// `GET /v1/tenant/api-keys` - the caller tenant's keys, revoked ones included.
pub async fn list_api_keys(
    State(state): State<AppState>,
    Extension(context): Extension<AuthContext>,
) -> Response {
    #[cfg(feature = "postgres")]
    if let Some(pool) = &state.pg_pool {
        let pg = crate::ha::pg_auth_store::PostgresAuthStore::new(pool.clone());
        return match pg.list_api_keys(&context.tenant_id) {
            Ok(keys) => {
                let keys: Vec<_> = keys.iter().map(key_json).collect();
                (StatusCode::OK, Json(keys)).into_response()
            }
            Err(error) => {
                tracing::error!(error = %error, "postgres authentication database error");
                internal_server_error()
            }
        };
    }
    let Some(store) = state.authn.as_ref() else {
        return authn_unavailable();
    };
    let store = store.lock().await;
    match api_keys::list(store.connection(), &context.tenant_id) {
        Ok(keys) => {
            let keys: Vec<_> = keys.iter().map(key_json).collect();
            (StatusCode::OK, Json(keys)).into_response()
        }
        Err(error) => {
            tracing::error!(error = %error, "authentication database error");
            internal_server_error()
        }
    }
}

/// `POST /v1/tenant/api-keys` - mint one key; the token is answered once.
pub async fn create_api_key(
    State(state): State<AppState>,
    Extension(context): Extension<AuthContext>,
    Json(request): Json<CreateApiKeyRequest>,
) -> Response {
    let name = match api_keys::normalize_name(&request.name) {
        Ok(name) => name,
        Err(detail) => return bad_request(&detail),
    };
    let created_at = sessions::now_rfc3339();
    #[cfg(feature = "postgres")]
    if let Some(pool) = &state.pg_pool {
        let pg = crate::ha::pg_auth_store::PostgresAuthStore::new(pool.clone());
        return match pg.create_api_key(&context.tenant_id, &name, &created_at) {
            Ok((key, token)) => (
                StatusCode::CREATED,
                Json(json!({
                    "id": key.id,
                    "tenantId": key.tenant_id,
                    "name": key.name,
                    "token": token,
                    "createdAt": key.created_at,
                })),
            )
                .into_response(),
            Err(error) => {
                tracing::error!(error = %error, "postgres authentication database error");
                internal_server_error()
            }
        };
    }
    let Some(store) = state.authn.as_ref() else {
        return authn_unavailable();
    };
    let store = store.lock().await;
    match api_keys::create(store.connection(), &context.tenant_id, &name, &created_at) {
        Ok((key, token)) => (
            StatusCode::CREATED,
            Json(json!({
                "id": key.id,
                "tenantId": key.tenant_id,
                "name": key.name,
                "token": token,
                "createdAt": key.created_at,
            })),
        )
            .into_response(),
        Err(error) => {
            tracing::error!(error = %error, "authentication database error");
            internal_server_error()
        }
    }
}

/// `POST /v1/tenant/api-keys/{id}/revoke` - revoke one key of the caller's
/// tenant; idempotent for an already revoked key.
pub async fn revoke_api_key(
    State(state): State<AppState>,
    Extension(context): Extension<AuthContext>,
    Path(id): Path<String>,
) -> Response {
    let revoked_at = sessions::now_rfc3339();
    #[cfg(feature = "postgres")]
    if let Some(pool) = &state.pg_pool {
        let pg = crate::ha::pg_auth_store::PostgresAuthStore::new(pool.clone());
        return match pg.revoke_api_key(&context.tenant_id, &id, &revoked_at) {
            Ok(Some(key)) => (
                StatusCode::OK,
                Json(json!({ "id": key.id, "revokedAt": key.revoked_at })),
            )
                .into_response(),
            Ok(None) => not_found(),
            Err(error) => {
                tracing::error!(error = %error, "postgres authentication database error");
                internal_server_error()
            }
        };
    }
    let Some(store) = state.authn.as_ref() else {
        return authn_unavailable();
    };
    let store = store.lock().await;
    match api_keys::revoke(store.connection(), &context.tenant_id, &id, &revoked_at) {
        Ok(Some(key)) => (
            StatusCode::OK,
            Json(json!({ "id": key.id, "revokedAt": key.revoked_at })),
        )
            .into_response(),
        Ok(None) => not_found(),
        Err(error) => {
            tracing::error!(error = %error, "authentication database error");
            internal_server_error()
        }
    }
}
