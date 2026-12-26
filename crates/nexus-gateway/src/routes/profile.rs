//! Industry profile endpoints: the tenant's active profile, the catalog, and
//! the Owner-only switch.
//!
//! Every route is session-authenticated (see `crate::policy::ROUTE_POLICIES`).
//! The JSON envelope uses camelCase field names; the profile document inside
//! keeps its TOML field names, so it reads exactly like `config/profiles/<id>.toml`.
//!
//! `GET /v1/profile` answers one of two documented shapes:
//!
//! - a tenant with a profile: `{ "profileId": "<id>", "legacy": false, "profile": { ... } }`
//! - a tenant without one (`profile_id` NULL, the pre-F1 tenants and the default
//!   tenant of the legacy bearer token): `{ "profileId": null, "legacy": true, "profile": null }`
//!   - the UI keeps rendering its legacy home, there is nothing to compose from.

use axum::{
    extract::{Extension, Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Deserialize;
use serde_json::json;

use crate::{
    authn::context::{authn_unavailable, internal_server_error, AuthContext},
    profile::loader::ProfileCatalog,
    state::AppState,
};

use super::authn::bad_request;

/// Request body of `PUT /admin/tenants/{id}/profile`.
#[derive(Debug, Deserialize)]
pub struct SetProfileRequest {
    /// Id of the profile to activate (one of the shipped catalog's ids).
    pub profile_id: String,
}

/// The shipped catalog, or the 500 answer when a compiled-in profile is broken
/// (the loader tests prove it is not).
fn catalog() -> Result<ProfileCatalog, Response> {
    ProfileCatalog::load().map_err(|error| {
        tracing::error!(error = %error, "the embedded industry profiles are invalid");
        internal_server_error()
    })
}

/// 403 for a request that names another tenant.
fn forbidden() -> Response {
    (StatusCode::FORBIDDEN, Json(json!({ "error": "forbidden" }))).into_response()
}

/// `GET /v1/profile` - the active industry profile of the caller's tenant.
///
/// A tenant without a profile gets the documented legacy shape (see the module
/// docs), not a 404: having no profile is a normal state.
pub async fn get_profile(
    State(state): State<AppState>,
    Extension(context): Extension<AuthContext>,
) -> Response {
    #[cfg(feature = "postgres")]
    let profile_id = if let Some(pool) = &state.pg_pool {
        let pg = crate::ha::pg_auth_store::PostgresAuthStore::new(pool.clone());
        match pg.get_profile(&context.tenant_id) {
            Ok(profile_id) => profile_id,
            Err(error) => {
                tracing::error!(error = %error, "postgres authentication database error");
                return internal_server_error();
            }
        }
    } else {
        let Some(store) = state.authn.as_ref() else {
            return authn_unavailable();
        };
        let store = store.lock().await;
        match store.get_profile(&context.tenant_id) {
            Ok(profile_id) => profile_id,
            Err(error) => {
                tracing::error!(error = %error, "authentication database error");
                return internal_server_error();
            }
        }
    };
    #[cfg(not(feature = "postgres"))]
    let profile_id = {
        let Some(store) = state.authn.as_ref() else {
            return authn_unavailable();
        };
        let store = store.lock().await;
        match store.get_profile(&context.tenant_id) {
            Ok(profile_id) => profile_id,
            Err(error) => {
                tracing::error!(error = %error, "authentication database error");
                return internal_server_error();
            }
        }
    };
    let Some(profile_id) = profile_id else {
        return (
            StatusCode::OK,
            Json(json!({ "profileId": null, "legacy": true, "profile": null })),
        )
            .into_response();
    };
    let catalog = match catalog() {
        Ok(catalog) => catalog,
        Err(response) => return response,
    };
    match catalog.get(&profile_id) {
        Some(profile) => (
            StatusCode::OK,
            Json(json!({ "profileId": profile_id, "legacy": false, "profile": profile })),
        )
            .into_response(),
        // A stored id the catalog does not know means the database and this
        // build disagree; saying so beats rendering a half-empty home.
        None => {
            tracing::error!(profile_id = %profile_id, "the tenant's profile is not in the catalog");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": "profile_unavailable" })),
            )
                .into_response()
        }
    }
}

/// `GET /v1/profile/catalog` - every profile this build ships.
///
/// The full documents (questions, home, schemas) because the registration
/// wizard previews a candidate profile before choosing it.
pub async fn get_profile_catalog() -> Response {
    let catalog = match catalog() {
        Ok(catalog) => catalog,
        Err(response) => return response,
    };
    let profiles: Vec<_> = catalog.list().collect();
    (StatusCode::OK, Json(json!({ "profiles": profiles }))).into_response()
}

/// `PUT /admin/tenants/{id}/profile` - activate a profile for the caller's
/// tenant (Owner only, enforced by the route guard).
///
/// Answers 403 when `{id}` is not the caller's tenant (the tenant is never even
/// looked up), 400 for a profile id outside the catalog, and 200 with the
/// stored profile document.
pub async fn set_tenant_profile(
    State(state): State<AppState>,
    Extension(context): Extension<AuthContext>,
    Path(tenant_id): Path<String>,
    Json(request): Json<SetProfileRequest>,
) -> Response {
    if tenant_id != context.tenant_id {
        return forbidden();
    }
    let catalog = match catalog() {
        Ok(catalog) => catalog,
        Err(response) => return response,
    };
    let Some(profile) = catalog.get(request.profile_id.trim()) else {
        return bad_request("profile_id must be one of the catalog profiles");
    };
    #[cfg(feature = "postgres")]
    if let Some(pool) = &state.pg_pool {
        let pg = crate::ha::pg_auth_store::PostgresAuthStore::new(pool.clone());
        if let Err(error) = pg.set_profile(&context.tenant_id, Some(&profile.id)) {
            tracing::error!(error = %error, "postgres authentication database error");
            return internal_server_error();
        }
        return (
            StatusCode::OK,
            Json(json!({ "profileId": &profile.id, "legacy": false, "profile": profile })),
        )
            .into_response();
    }
    let Some(store) = state.authn.as_ref() else {
        return authn_unavailable();
    };
    {
        let store = store.lock().await;
        if let Err(error) = store.set_profile(&context.tenant_id, Some(&profile.id)) {
            tracing::error!(error = %error, "authentication database error");
            return internal_server_error();
        }
    }
    (
        StatusCode::OK,
        Json(json!({ "profileId": &profile.id, "legacy": false, "profile": profile })),
    )
        .into_response()
}
