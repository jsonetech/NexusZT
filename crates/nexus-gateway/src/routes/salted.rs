//! HTTP endpoints for salted evidence commitments:
//! - `POST /v1/records/salted-commitment`
//! - `POST /v1/records/verify-commitment`
//! - `GET  /v1/records/salted-commitments`

use axum::extract::{Extension, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use nexus_acp::hub;
use nexus_acp::receipt::decode_hex;
use nexus_acp::salted_commitment::SaltedCommitment;
use serde::Deserialize;
use serde_json::json;

use crate::authn::context::AuthContext;
use crate::payload_store::shared;
use crate::state::AppState;
use crate::tenant_scope::TenantScope;

/// Request body for `POST /v1/records/salted-commitment`.
#[derive(Debug, Deserialize)]
pub struct CreateSaltedCommitmentRequest {
    /// Secret evidence string (or digest hex) to commit to.
    pub secret: String,
    /// 32-byte random salt encoded as 64 hex characters.
    pub salt_hex: String,
    /// Optional receipt ID to associate the commitment with for audit lookup.
    #[serde(default)]
    pub receipt_id: Option<String>,
}

/// Request body for `POST /v1/records/verify-commitment`.
#[derive(Debug, Deserialize)]
pub struct VerifySaltedCommitmentRequest {
    /// Previously issued salted commitment.
    pub commitment: SaltedCommitment,
    /// Secret evidence string to verify against the commitment.
    pub secret: String,
}

/// `POST /v1/records/salted-commitment`: computes `SHA-256(salt || secret)`,
/// persists it in the tenant's SQLite sidecar store, and returns the
/// serialized [`SaltedCommitment`].
pub async fn create_commitment(
    State(state): State<AppState>,
    Extension(context): Extension<AuthContext>,
    Json(req): Json<CreateSaltedCommitmentRequest>,
) -> Response {
    let salt_bytes = match decode_hex(req.salt_hex.trim()) {
        Ok(bytes) => bytes,
        Err(err) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": "invalid_salt_hex", "detail": err.to_string() })),
            )
                .into_response();
        }
    };
    let Ok(salt): Result<[u8; 32], _> = salt_bytes.try_into() else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "invalid_salt_length", "detail": "salt must be 32 bytes (64 hex chars)" })),
        )
            .into_response();
    };

    let commitment = SaltedCommitment::new(salt, req.secret.as_bytes());

    let state_dir = match hub::try_default_state_dir() {
        Ok(dir) => dir,
        Err(err) => {
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({ "error": "state_dir_unavailable", "detail": err.to_string() })),
            )
                .into_response();
        }
    };
    let scope = match TenantScope::for_tenant(&state_dir, &context.tenant_id) {
        Ok(scope) => scope,
        Err(err) => {
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({ "error": "tenant_scope_unavailable", "detail": err.to_string() })),
            )
                .into_response();
        }
    };
    let receipt_id = req
        .receipt_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    if let Some(rid) = receipt_id {
        let receipts = match crate::bundle::read_receipts(scope.log_path()) {
            Ok(receipts) => receipts,
            Err(err) => {
                return (
                    StatusCode::SERVICE_UNAVAILABLE,
                    Json(json!({ "error": "receipt_log_unavailable", "detail": err.to_string() })),
                )
                    .into_response();
            }
        };
        if !receipts.iter().any(|r| r.payload_sha256 == rid) {
            return (
                StatusCode::NOT_FOUND,
                Json(json!({ "error": "receipt_not_found", "detail": format!("unknown receipt_id '{rid}'") })),
            )
                .into_response();
        }
    }
    #[cfg(feature = "postgres")]
    let persist_res = if let Some(pool) = &state.pg_pool {
        match crate::ha::pg_payload_store::PostgresPayloadStore::open(pool.clone(), &scope) {
            Ok(pg_store) => pg_store.store_salted_commitment(&commitment, receipt_id),
            Err(err) => Err(err),
        }
    } else {
        match shared(&scope) {
            Ok(store) => store.store_salted_commitment(&commitment, receipt_id),
            Err(err) => Err(err),
        }
    };
    #[cfg(not(feature = "postgres"))]
    let persist_res = {
        let _ = state;
        match shared(&scope) {
            Ok(store) => store.store_salted_commitment(&commitment, receipt_id),
            Err(err) => Err(err),
        }
    };
    if let Err(err) = persist_res {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": "commitment_persist_failed", "detail": err.to_string() })),
        )
            .into_response();
    }

    (StatusCode::OK, Json(commitment)).into_response()
}

/// Query parameters for `GET /v1/records/salted-commitments`.
#[derive(Debug, Default, Deserialize)]
pub struct ListSaltedCommitmentsQuery {
    /// Optional receipt ID filter.
    #[serde(default)]
    pub receipt_id: Option<String>,
    /// Maximum number of rows to return (default 50, max 200).
    #[serde(default)]
    pub limit: Option<usize>,
}

/// `GET /v1/records/salted-commitments`: lists persisted salted commitments
/// for the caller's tenant, newest first.
pub async fn list_commitments(
    State(state): State<AppState>,
    Extension(context): Extension<AuthContext>,
    Query(query): Query<ListSaltedCommitmentsQuery>,
) -> Response {
    let state_dir = match hub::try_default_state_dir() {
        Ok(dir) => dir,
        Err(err) => {
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({ "error": "state_dir_unavailable", "detail": err.to_string() })),
            )
                .into_response();
        }
    };
    let scope = match TenantScope::for_tenant(&state_dir, &context.tenant_id) {
        Ok(scope) => scope,
        Err(err) => {
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({ "error": "tenant_scope_unavailable", "detail": err.to_string() })),
            )
                .into_response();
        }
    };
    let filter = query
        .receipt_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let limit = query.limit.unwrap_or(50);
    #[cfg(feature = "postgres")]
    let list_res = if let Some(pool) = &state.pg_pool {
        match crate::ha::pg_payload_store::PostgresPayloadStore::open(pool.clone(), &scope) {
            Ok(pg_store) => pg_store.list_salted_commitments(filter, limit),
            Err(err) => Err(err),
        }
    } else {
        match shared(&scope) {
            Ok(store) => store.list_salted_commitments(filter, limit),
            Err(err) => Err(err),
        }
    };
    #[cfg(not(feature = "postgres"))]
    let list_res = {
        let _ = state;
        match shared(&scope) {
            Ok(store) => store.list_salted_commitments(filter, limit),
            Err(err) => Err(err),
        }
    };
    match list_res {
        Ok(commitments) => (
            StatusCode::OK,
            Json(json!({
                "count": commitments.len(),
                "commitments": commitments,
            })),
        )
            .into_response(),
        Err(err) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": "commitment_list_failed", "detail": err.to_string() })),
        )
            .into_response(),
    }
}

/// `POST /v1/records/verify-commitment`: verifies in constant time that
/// `secret` opens the supplied [`SaltedCommitment`].
pub async fn verify_commitment(Json(req): Json<VerifySaltedCommitmentRequest>) -> Response {
    let verified = req.commitment.verify(req.secret.as_bytes());
    (StatusCode::OK, Json(json!({ "verified": verified }))).into_response()
}
