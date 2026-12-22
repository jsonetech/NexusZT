//! Tenant administration endpoints: the users of the caller's tenant.
//!
//! Every route is Owner-only (see `authn::context::ROUTE_ROLES`) and every
//! query is scoped to `AuthContext::tenant_id`: a caller can never read or
//! change a user of another tenant, and a foreign user id answers 404 exactly
//! like an unknown one.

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
        context::{authn_unavailable, internal_server_error, AuthContext},
        passwords,
        roles::Role,
        sessions,
        store::{UserRecord, UserWriteError},
    },
    state::AppState,
};

use super::authn::{bad_request, conflict, MIN_PASSWORD_CHARS};

/// Request body of `POST /admin/authn/users`.
#[derive(Debug, Deserialize)]
pub struct CreateUserRequest {
    /// Login email, unique inside the tenant.
    pub email: String,
    /// Plaintext password; only its Argon2id hash is stored.
    pub password: String,
    /// Role label (`owner`, `operator`, `verifier` or `auditor`).
    pub role: String,
}

/// Request body of `PATCH /admin/authn/users/{id}`; omitted fields keep
/// their current value.
#[derive(Debug, Deserialize)]
pub struct UpdateUserRequest {
    /// New role label.
    pub role: Option<String>,
    /// New disabled flag; `true` also revokes every session of the user.
    pub disabled: Option<bool>,
}

/// The user fields the write routes answer with.
fn user_json(user: &UserRecord) -> serde_json::Value {
    json!({
        "id": user.id,
        "email": user.email,
        "role": user.role,
        "disabled": user.disabled,
    })
}

/// The user fields the list route answers with (plus the creation time).
fn user_list_json(user: &UserRecord) -> serde_json::Value {
    json!({
        "id": user.id,
        "email": user.email,
        "role": user.role,
        "disabled": user.disabled,
        "createdAt": user.created_at,
    })
}

/// 404 for a user that does not exist in the caller's tenant (whether it is
/// unknown or belongs to another tenant is never revealed).
fn not_found() -> Response {
    (StatusCode::NOT_FOUND, Json(json!({ "error": "not_found" }))).into_response()
}

/// 400 for a role label outside [`Role`].
fn invalid_role() -> Response {
    bad_request("role must be one of owner, operator, verifier, auditor")
}

/// `GET /admin/authn/users` - the users of the caller's tenant.
pub async fn list_users(
    State(state): State<AppState>,
    Extension(context): Extension<AuthContext>,
) -> Response {
    let Some(store) = state.authn.as_ref() else {
        return authn_unavailable();
    };
    let store = store.lock().await;
    match store.list_users(&context.tenant_id) {
        Ok(users) => {
            let users: Vec<_> = users.iter().map(user_list_json).collect();
            (StatusCode::OK, Json(users)).into_response()
        }
        Err(error) => {
            tracing::error!(error = %error, "authentication database error");
            internal_server_error()
        }
    }
}

/// `POST /admin/authn/users` - create a user inside the caller's tenant.
pub async fn create_user(
    State(state): State<AppState>,
    Extension(context): Extension<AuthContext>,
    Json(request): Json<CreateUserRequest>,
) -> Response {
    if request.email.trim().is_empty() {
        return bad_request("email must not be empty");
    }
    if request.password.chars().count() < MIN_PASSWORD_CHARS {
        return bad_request(&format!(
            "password must be at least {MIN_PASSWORD_CHARS} characters"
        ));
    }
    let Ok(role) = request.role.parse::<Role>() else {
        return invalid_role();
    };

    // Argon2 is deliberately slow, so it runs before the store is locked.
    let password_hash = match passwords::hash_password(&request.password) {
        Ok(hash) => hash,
        Err(error) => {
            tracing::error!(error = %error, "could not hash a password");
            return internal_server_error();
        }
    };

    let Some(store) = state.authn.as_ref() else {
        return authn_unavailable();
    };
    let store = store.lock().await;
    match store.create_user(
        &context.tenant_id,
        &request.email,
        &password_hash,
        role.as_str(),
        &sessions::now_rfc3339(),
    ) {
        Ok(user) => (StatusCode::CREATED, Json(user_json(&user))).into_response(),
        Err(UserWriteError::Conflict) => conflict("the email already exists in the tenant"),
        Err(error) => {
            tracing::error!(error = %error, "authentication database error");
            internal_server_error()
        }
    }
}

/// `PATCH /admin/authn/users/{id}` - change a user's role and/or disabled
/// flag.
///
/// A user of another tenant answers 404, the last enabled owner of the tenant
/// cannot be demoted or disabled (409), and disabling a user revokes every
/// session of that user.
pub async fn update_user(
    State(state): State<AppState>,
    Extension(context): Extension<AuthContext>,
    Path(user_id): Path<String>,
    Json(request): Json<UpdateUserRequest>,
) -> Response {
    let role = match request.role.as_deref() {
        Some(value) => match value.parse::<Role>() {
            Ok(role) => Some(role),
            Err(_) => return invalid_role(),
        },
        None => None,
    };
    let Some(store) = state.authn.as_ref() else {
        return authn_unavailable();
    };
    let store = store.lock().await;
    match store.update_user(
        &context.tenant_id,
        &user_id,
        role.map(Role::as_str),
        request.disabled,
        &sessions::now_rfc3339(),
    ) {
        Ok(user) => (StatusCode::OK, Json(user_json(&user))).into_response(),
        Err(UserWriteError::NotFound) => not_found(),
        Err(UserWriteError::LastOwner) => {
            conflict("the tenant must keep at least one enabled owner")
        }
        Err(error) => {
            tracing::error!(error = %error, "authentication database error");
            internal_server_error()
        }
    }
}

/// `POST /admin/authn/users/{id}/revoke-sessions` - revoke every live session
/// of one user of the caller's tenant.
pub async fn revoke_user_sessions(
    State(state): State<AppState>,
    Extension(context): Extension<AuthContext>,
    Path(user_id): Path<String>,
) -> Response {
    let Some(store) = state.authn.as_ref() else {
        return authn_unavailable();
    };
    let store = store.lock().await;
    match store.revoke_user_sessions(&context.tenant_id, &user_id, &sessions::now_rfc3339()) {
        Ok(revoked) => (StatusCode::OK, Json(json!({ "revoked": revoked }))).into_response(),
        Err(UserWriteError::NotFound) => not_found(),
        Err(error) => {
            tracing::error!(error = %error, "authentication database error");
            internal_server_error()
        }
    }
}
