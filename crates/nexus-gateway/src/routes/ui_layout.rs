//! Layout endpoints: read, save, reset, export and import of the UI layout
//! (blueprint UI §2.2, F1-V3).
//!
//! Every route is session-authenticated (see `crate::policy::ROUTE_POLICIES`)
//! and touches only the caller's own user layout; the role layout is read for
//! the caller's tenant and role. A tenant without an active profile has no
//! widgets to compose: `GET` answers the documented legacy shape
//! (`legacy: true`, `layout: null`) and the writing routes answer 409
//! `profile_required`.
//!
//! Answers:
//!
//! - `LAYOUT_INVALID` (400): `{ "error": "LAYOUT_INVALID", "field": "widgets[2].config.pageSize", "code": "maximum" }`
//! - `WIDGET_NOT_ALLOWED` (403): `{ "error": "WIDGET_NOT_ALLOWED", "field": "widgets[1].widgetId", "widgetId": "seal.form", "reason": "role_not_admitted" }`

use axum::{
    body::Bytes,
    extract::{Extension, Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Deserialize;
use serde_json::json;

use crate::{
    authn::{
        context::{authn_unavailable, internal_server_error, AuthContext},
        sessions,
        store::AuthStore,
    },
    layout::{
        parse_document,
        resolver::resolve,
        validator::{validate_layout, LayoutPolicy},
        Breakpoint, LayoutDocument, LayoutError, ResolvedLayout,
    },
    profile::{
        loader::ProfileCatalog,
        schema::{Capability, Profile},
    },
    state::AppState,
};

use super::authn::bad_request;

/// Query of `GET /v1/ui/layout` and `GET /v1/ui/layout/export`.
#[derive(Debug, Deserialize)]
pub struct LayoutQuery {
    /// Breakpoint class; defaults to `desktop`.
    pub breakpoint: Option<String>,
    /// Profile to compose for; defaults to the tenant's active profile.
    pub profile_id: Option<String>,
}

/// Query of `POST /v1/ui/layout/reset`.
#[derive(Debug, Deserialize)]
pub struct BreakpointQuery {
    /// Breakpoint class; defaults to `desktop` (and, when resetting, the
    /// omitted value resets every breakpoint).
    pub breakpoint: Option<String>,
}

/// Parses the optional breakpoint query parameter; absent means `desktop`.
fn parse_breakpoint(value: Option<&str>) -> Result<Breakpoint, Response> {
    match value {
        None => Ok(Breakpoint::Desktop),
        Some(value) => value
            .parse::<Breakpoint>()
            .map_err(|_| bad_request("breakpoint must be one of desktop, tablet, mobile")),
    }
}

/// Maps a validator error to its blueprint code and status.
fn layout_error(error: LayoutError) -> Response {
    match error {
        LayoutError::Invalid { field, code } => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "LAYOUT_INVALID", "field": field, "code": code })),
        )
            .into_response(),
        LayoutError::WidgetNotAllowed {
            field,
            widget_id,
            reason,
        } => (
            StatusCode::FORBIDDEN,
            Json(json!({
                "error": "WIDGET_NOT_ALLOWED",
                "field": field,
                "widgetId": widget_id,
                "reason": reason,
            })),
        )
            .into_response(),
    }
}

/// 409 for a writing route with no active profile to validate against.
fn profile_required() -> Response {
    (
        StatusCode::CONFLICT,
        Json(json!({ "error": "profile_required" })),
    )
        .into_response()
}

/// The shipped catalog, or the 500 answer when a compiled-in profile is broken.
fn catalog() -> Result<ProfileCatalog, Response> {
    ProfileCatalog::load().map_err(|error| {
        tracing::error!(error = %error, "the embedded industry profiles are invalid");
        internal_server_error()
    })
}

/// The profile with `id`, or the 500 answer when the stored id is not in this
/// build's catalog.
fn catalog_profile(id: &str) -> Result<Profile, Response> {
    catalog()?.get(id).cloned().ok_or_else(|| {
        tracing::error!(profile_id = %id, "the tenant's profile is not in the catalog");
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": "profile_unavailable" })),
        )
            .into_response()
    })
}

/// Logs a database error and answers 500.
fn database_error(error: impl std::fmt::Display) -> Response {
    tracing::error!(error = %error, "authentication database error");
    internal_server_error()
}

/// The capabilities a profile enables, parsed from its closed enum.
fn enabled_capabilities(profile: &Profile) -> Vec<Capability> {
    profile
        .capabilities
        .items
        .iter()
        .filter_map(|id| Capability::from_id(id))
        .collect()
}

/// Reads a stored document; a row that no longer parses is logged and
/// treated as absent instead of failing the dashboard.
fn stored_document(layout_json: &str) -> Option<LayoutDocument> {
    match parse_document(layout_json.as_bytes()) {
        Ok(document) => Some(document),
        Err(error) => {
            tracing::warn!(error = %error, "ignoring a stored layout that does not parse");
            None
        }
    }
}

/// The tenant's active profile id, read under the store lock.
fn active_profile_id(store: &AuthStore, tenant_id: &str) -> Result<Option<String>, Response> {
    store.get_profile(tenant_id).map_err(database_error)
}

/// Resolves the layout of a read request.
///
/// `Ok(None)` is the legacy state: no explicit profile and none active.
async fn load_resolution(
    state: &AppState,
    context: &AuthContext,
    breakpoint: Breakpoint,
    explicit_profile: Option<&str>,
) -> Result<Option<(Profile, ResolvedLayout)>, Response> {
    #[cfg(feature = "postgres")]
    if let Some(pool) = &state.pg_pool {
        let pg = crate::ha::pg_auth_store::PostgresAuthStore::new(pool.clone());
        let profile_id = match explicit_profile {
            Some(id) => {
                if catalog()?.get(id).is_none() {
                    return Err(bad_request(
                        "profile_id must be one of the catalog profiles",
                    ));
                }
                id.to_owned()
            }
            None => match pg.get_profile(&context.tenant_id).map_err(|e| {
                tracing::error!(error = %e, "postgres authentication database error");
                internal_server_error()
            })? {
                Some(id) => id,
                None => return Ok(None),
            },
        };
        let profile = catalog_profile(&profile_id)?;
        let user_json = pg
            .get_user_layout(&context.user_id, &profile_id, breakpoint.as_str())
            .map_err(|e| {
                tracing::error!(error = %e, "postgres authentication database error");
                internal_server_error()
            })?
            .map(|r| r.layout_json);
        let role_json = pg
            .get_role_layout(&context.tenant_id, context.role.as_str())
            .map_err(|e| {
                tracing::error!(error = %e, "postgres authentication database error");
                internal_server_error()
            })?;
        let user_document = user_json.as_deref().and_then(stored_document);
        let role_document = role_json.as_deref().and_then(stored_document);
        let resolved = resolve(
            &profile,
            context.role,
            breakpoint,
            user_document.as_ref(),
            role_document.as_ref(),
        );
        return Ok(Some((profile, resolved)));
    }
    let Some(store) = state.authn.as_ref() else {
        return Err(authn_unavailable());
    };
    let profile_id = match explicit_profile {
        Some(id) => {
            if catalog()?.get(id).is_none() {
                return Err(bad_request(
                    "profile_id must be one of the catalog profiles",
                ));
            }
            id.to_owned()
        }
        None => {
            let active = {
                let store = store.lock().await;
                active_profile_id(&store, &context.tenant_id)?
            };
            match active {
                Some(id) => id,
                None => return Ok(None),
            }
        }
    };
    let profile = catalog_profile(&profile_id)?;
    let (user_json, role_json) = {
        let store = store.lock().await;
        let user = store
            .get_user_layout(&context.user_id, &profile_id, breakpoint.as_str())
            .map_err(database_error)?;
        let role = store
            .get_role_layout(&context.tenant_id, context.role.as_str())
            .map_err(database_error)?;
        (user.map(|row| row.layout_json), role)
    };
    let user_document = user_json.as_deref().and_then(stored_document);
    let role_document = role_json.as_deref().and_then(stored_document);
    let resolved = resolve(
        &profile,
        context.role,
        breakpoint,
        user_document.as_ref(),
        role_document.as_ref(),
    );
    Ok(Some((profile, resolved)))
}

/// The body of a resolved layout answer.
fn resolved_body(profile_id: &str, resolved: &ResolvedLayout) -> serde_json::Value {
    json!({
        "profileId": profile_id,
        "legacy": false,
        "breakpoint": resolved.layout.breakpoint.as_str(),
        "source": resolved.source.as_str(),
        "layout": resolved.layout,
        "hidden": resolved.hidden,
    })
}

/// The body of a tenant with no active profile: the UI keeps its legacy home.
fn legacy_body(breakpoint: Breakpoint) -> serde_json::Value {
    json!({
        "profileId": null,
        "legacy": true,
        "breakpoint": breakpoint.as_str(),
        "source": null,
        "layout": null,
        "hidden": [],
    })
}

/// `GET /v1/ui/layout` - the resolved layout and where it came from.
pub async fn get_layout(
    State(state): State<AppState>,
    Extension(context): Extension<AuthContext>,
    Query(query): Query<LayoutQuery>,
) -> Response {
    let breakpoint = match parse_breakpoint(query.breakpoint.as_deref()) {
        Ok(breakpoint) => breakpoint,
        Err(response) => return response,
    };
    match load_resolution(&state, &context, breakpoint, query.profile_id.as_deref()).await {
        Ok(Some((profile, resolved))) => {
            (StatusCode::OK, Json(resolved_body(&profile.id, &resolved))).into_response()
        }
        Ok(None) => (StatusCode::OK, Json(legacy_body(breakpoint))).into_response(),
        Err(response) => response,
    }
}

/// `PUT /v1/ui/layout` - validate and save the caller's layout.
pub async fn put_layout(
    State(state): State<AppState>,
    Extension(context): Extension<AuthContext>,
    body: Bytes,
) -> Response {
    save_layout(&state, &context, &body).await
}

/// `PUT /v1/ui/layout/import` - validate an exported layout against the
/// caller's tenant and role, then save it as the caller's own.
pub async fn import_layout(
    State(state): State<AppState>,
    Extension(context): Extension<AuthContext>,
    body: Bytes,
) -> Response {
    save_layout(&state, &context, &body).await
}

/// Validates `body` against the active profile, the caller's role and the
/// tenant's governance, then upserts it as the caller's layout.
async fn save_layout(state: &AppState, context: &AuthContext, body: &[u8]) -> Response {
    let document = match parse_document(body) {
        Ok(document) => document,
        Err(error) => return layout_error(error),
    };
    #[cfg(feature = "postgres")]
    if let Some(pool) = &state.pg_pool {
        let pg = crate::ha::pg_auth_store::PostgresAuthStore::new(pool.clone());
        let profile_id = match pg.get_profile(&context.tenant_id) {
            Ok(Some(id)) => id,
            Ok(None) => return profile_required(),
            Err(e) => {
                tracing::error!(error = %e, "postgres authentication database error");
                return internal_server_error();
            }
        };
        let profile = match catalog_profile(&profile_id) {
            Ok(profile) => profile,
            Err(response) => return response,
        };
        let role_json = match pg.get_role_layout(&context.tenant_id, context.role.as_str()) {
            Ok(layout) => layout,
            Err(e) => {
                tracing::error!(error = %e, "postgres authentication database error");
                return internal_server_error();
            }
        };
        let role_document = role_json.as_deref().and_then(stored_document);
        let capabilities = enabled_capabilities(&profile);
        let policy = LayoutPolicy {
            enabled: &capabilities,
            role: context.role,
            allowed_widgets: role_document
                .as_ref()
                .and_then(|document| document.allowed_widgets.as_deref()),
            governance: role_document.as_ref(),
            allow_governance_fields: false,
        };
        if let Err(error) = validate_layout(&document, &policy) {
            return layout_error(error);
        }
        let serialized = match serde_json::to_string(&document) {
            Ok(serialized) => serialized,
            Err(error) => {
                tracing::error!(error = %error, "could not serialize a validated layout");
                return internal_server_error();
            }
        };
        if let Err(e) = pg.put_user_layout(
            &context.user_id,
            &profile_id,
            document.breakpoint.as_str(),
            &serialized,
            &sessions::now_rfc3339(),
        ) {
            tracing::error!(error = %e, "postgres authentication database error");
            return internal_server_error();
        }
        let resolved = resolve(
            &profile,
            context.role,
            document.breakpoint,
            Some(&document),
            role_document.as_ref(),
        );
        return (StatusCode::OK, Json(resolved_body(&profile_id, &resolved))).into_response();
    }
    let Some(store) = state.authn.as_ref() else {
        return authn_unavailable();
    };
    let profile_id = {
        let store = store.lock().await;
        match active_profile_id(&store, &context.tenant_id) {
            Ok(Some(id)) => id,
            Ok(None) => return profile_required(),
            Err(response) => return response,
        }
    };
    let profile = match catalog_profile(&profile_id) {
        Ok(profile) => profile,
        Err(response) => return response,
    };
    let role_json = {
        let store = store.lock().await;
        match store.get_role_layout(&context.tenant_id, context.role.as_str()) {
            Ok(layout) => layout,
            Err(error) => return database_error(error),
        }
    };
    let role_document = role_json.as_deref().and_then(stored_document);

    let capabilities = enabled_capabilities(&profile);
    let policy = LayoutPolicy {
        enabled: &capabilities,
        role: context.role,
        allowed_widgets: role_document
            .as_ref()
            .and_then(|document| document.allowed_widgets.as_deref()),
        governance: role_document.as_ref(),
        allow_governance_fields: false,
    };
    if let Err(error) = validate_layout(&document, &policy) {
        return layout_error(error);
    }

    let serialized = match serde_json::to_string(&document) {
        Ok(serialized) => serialized,
        Err(error) => {
            tracing::error!(error = %error, "could not serialize a validated layout");
            return internal_server_error();
        }
    };
    {
        let store = store.lock().await;
        if let Err(error) = store.put_user_layout(
            &context.user_id,
            &profile_id,
            document.breakpoint.as_str(),
            &serialized,
            &sessions::now_rfc3339(),
        ) {
            return database_error(error);
        }
    }

    let resolved = resolve(
        &profile,
        context.role,
        document.breakpoint,
        Some(&document),
        role_document.as_ref(),
    );
    (StatusCode::OK, Json(resolved_body(&profile_id, &resolved))).into_response()
}

/// `POST /v1/ui/layout/reset` - drop the caller's saved layout so the role or
/// profile layout applies again.
pub async fn reset_layout(
    State(state): State<AppState>,
    Extension(context): Extension<AuthContext>,
    Query(query): Query<BreakpointQuery>,
) -> Response {
    let breakpoint = match parse_breakpoint(query.breakpoint.as_deref()) {
        Ok(breakpoint) => breakpoint,
        Err(response) => return response,
    };
    #[cfg(feature = "postgres")]
    if let Some(pool) = &state.pg_pool {
        let pg = crate::ha::pg_auth_store::PostgresAuthStore::new(pool.clone());
        let profile_id = match pg.get_profile(&context.tenant_id) {
            Ok(Some(id)) => id,
            Ok(None) => return profile_required(),
            Err(e) => {
                tracing::error!(error = %e, "postgres authentication database error");
                return internal_server_error();
            }
        };
        if let Err(e) =
            pg.delete_user_layouts(&context.user_id, &profile_id, query.breakpoint.as_deref())
        {
            tracing::error!(error = %e, "postgres authentication database error");
            return internal_server_error();
        }
        return match load_resolution(&state, &context, breakpoint, Some(&profile_id)).await {
            Ok(Some((profile, resolved))) => {
                (StatusCode::OK, Json(resolved_body(&profile.id, &resolved))).into_response()
            }
            Ok(None) => profile_required(),
            Err(response) => response,
        };
    }
    let Some(store) = state.authn.as_ref() else {
        return authn_unavailable();
    };
    let profile_id = {
        let store = store.lock().await;
        match active_profile_id(&store, &context.tenant_id) {
            Ok(Some(id)) => id,
            Ok(None) => return profile_required(),
            Err(response) => return response,
        }
    };
    {
        let store = store.lock().await;
        // No breakpoint resets every saved class; one resets only that class.
        if let Err(error) =
            store.delete_user_layouts(&context.user_id, &profile_id, query.breakpoint.as_deref())
        {
            return database_error(error);
        }
    }
    match load_resolution(&state, &context, breakpoint, Some(&profile_id)).await {
        Ok(Some((profile, resolved))) => {
            (StatusCode::OK, Json(resolved_body(&profile.id, &resolved))).into_response()
        }
        Ok(None) => profile_required(),
        Err(response) => response,
    }
}

/// `GET /v1/ui/layout/export` - the resolved layout as a portable document,
/// ready for `PUT /v1/ui/layout/import`.
pub async fn export_layout(
    State(state): State<AppState>,
    Extension(context): Extension<AuthContext>,
    Query(query): Query<BreakpointQuery>,
) -> Response {
    let breakpoint = match parse_breakpoint(query.breakpoint.as_deref()) {
        Ok(breakpoint) => breakpoint,
        Err(response) => return response,
    };
    match load_resolution(&state, &context, breakpoint, None).await {
        Ok(Some((_, resolved))) => (StatusCode::OK, Json(resolved.layout)).into_response(),
        Ok(None) => profile_required(),
        Err(response) => response,
    }
}
