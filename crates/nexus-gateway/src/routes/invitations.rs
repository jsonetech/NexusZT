//! `POST /v1/invitations` - an Owner invites a user to the tenant.
//!
//! While registration is closed (`gateway.allow_registration = false`, the
//! default) an invitation is how a new user joins: the token is returned once
//! and `POST /v1/auth/register` consumes it with `invitation_token`.
//!
//! Owner-only (see `crate::policy::ROUTE_POLICIES`): the invitation is created
//! inside the caller's tenant, never another one.

use axum::{
    extract::{Extension, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use nexus_acp_wire::format_rfc3339_utc;
use serde::Deserialize;
use serde_json::json;

use crate::{
    authn::{
        context::{authn_unavailable, internal_server_error, AuthContext},
        invitations,
        roles::Role,
        sessions,
    },
    state::AppState,
};

use super::authn::bad_request;

/// Request body of `POST /v1/invitations`.
#[derive(Debug, Deserialize)]
pub struct CreateInvitationRequest {
    /// Email the invited user must register with.
    pub email: String,
    /// Role the invited user gets (`owner`, `operator`, `verifier` or
    /// `auditor`).
    pub role: String,
    /// Lifetime of the invitation, in seconds. Defaults to
    /// [`invitations::DEFAULT_TTL_SECS`] and is clamped to
    /// [`invitations::MIN_TTL_SECS`]..=[`invitations::MAX_TTL_SECS`].
    pub expires_in_secs: Option<u64>,
}

/// `POST /v1/invitations` - create one invitation; the token is shown once.
pub async fn create_invitation(
    State(state): State<AppState>,
    Extension(context): Extension<AuthContext>,
    Json(request): Json<CreateInvitationRequest>,
) -> Response {
    let email = request.email.trim();
    if !email.contains('@') {
        return bad_request("email must contain '@'");
    }
    let Ok(role) = request.role.parse::<Role>() else {
        return bad_request("role must be one of owner, operator, verifier, auditor");
    };
    let ttl = request
        .expires_in_secs
        .unwrap_or(invitations::DEFAULT_TTL_SECS)
        .clamp(invitations::MIN_TTL_SECS, invitations::MAX_TTL_SECS);
    let now_secs = sessions::unix_now();
    let now = format_rfc3339_utc(now_secs);
    let expires_at = format_rfc3339_utc(now_secs.saturating_add(ttl));

    #[cfg(feature = "postgres")]
    if let Some(pool) = &state.pg_pool {
        let pg = crate::ha::pg_auth_store::PostgresAuthStore::new(pool.clone());
        return match pg.create_invitation(
            &context.tenant_id,
            email,
            role.as_str(),
            &now,
            &expires_at,
        ) {
            Ok((id, token)) => (
                StatusCode::CREATED,
                Json(json!({
                    "id": id,
                    "tenantId": context.tenant_id,
                    "email": email,
                    "role": role.as_str(),
                    "token": token,
                    "expiresAt": expires_at,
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
    match invitations::create(
        store.connection(),
        &context.tenant_id,
        email,
        role.as_str(),
        &now,
        &expires_at,
    ) {
        Ok((id, token)) => (
            StatusCode::CREATED,
            Json(json!({
                "id": id,
                "tenantId": context.tenant_id,
                "email": email,
                "role": role.as_str(),
                "token": token,
                "expiresAt": expires_at,
            })),
        )
            .into_response(),
        Err(error) => {
            tracing::error!(error = %error, "authentication database error");
            internal_server_error()
        }
    }
}
