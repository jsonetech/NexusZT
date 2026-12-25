//! `POST /v1/anchor` - force checkpoint anchoring to the configured RFC 3161 TSA.

use axum::extract::{Extension, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use nexus_acp::encode_hex;
use nexus_acp::hub;
use nexus_acp::merkle::{leaf_hash_bytes, merkle_root};
use nexus_acp::spi::Checkpoint;
use serde_json::json;

use crate::authn::context::AuthContext;
use crate::bundle::{leaf_canonical, read_receipts};
use crate::tenant_scope::TenantScope;
use crate::AppState;

/// Forces publication of the caller tenant's current checkpoint to the
/// configured RFC 3161 TSA anchor.
///
/// Fails closed:
/// - `503` when no TSA anchor is configured or the receipt store is unavailable.
/// - `404` when the tenant log has no receipts to checkpoint.
/// - `502` when the TSA rejects the request or token verification fails.
pub async fn post_anchor(
    State(state): State<AppState>,
    context: Option<Extension<AuthContext>>,
) -> Response {
    let Some(tsa_anchor) = state.tsa_anchor.clone() else {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": "tsa_not_configured" })),
        )
            .into_response();
    };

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
    let tenant_id = context.map(|Extension(ctx)| ctx.tenant_id);
    let scope = match TenantScope::from_optional(&state_dir, tenant_id.as_deref()) {
        Ok(scope) => scope,
        Err(err) => {
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({ "error": "tenant_scope_unavailable", "detail": err.to_string() })),
            )
                .into_response();
        }
    };

    let receipts = match read_receipts(scope.log_path()) {
        Ok(receipts) => receipts,
        Err(err) => {
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({ "error": "receipt_log_unavailable", "detail": err.to_string() })),
            )
                .into_response();
        }
    };
    if receipts.is_empty() {
        return (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "empty_receipt_log" })),
        )
            .into_response();
    }

    let mut leaves = Vec::with_capacity(receipts.len());
    for receipt in &receipts {
        match leaf_canonical(receipt) {
            Ok(bytes) => leaves.push(leaf_hash_bytes(&bytes)),
            Err(err) => {
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "error": "leaf_hash_failed", "detail": err.to_string() })),
                )
                    .into_response();
            }
        }
    }
    let checkpoint = Checkpoint {
        tree_size: leaves.len() as u64,
        root: merkle_root(&leaves),
    };

    let result = tokio::task::spawn_blocking(move || tsa_anchor.publish(&checkpoint)).await;
    match result {
        Ok(Ok(receipt)) => {
            if receipt.checkpoint != checkpoint {
                crate::anchor::record_anchor_pending();
                return (
                    StatusCode::BAD_GATEWAY,
                    Json(json!({ "error": "checkpoint_mismatch" })),
                )
                    .into_response();
            }
            (
                StatusCode::OK,
                Json(json!({
                    "tree_size": receipt.checkpoint.tree_size,
                    "root_hex": encode_hex(&receipt.checkpoint.root),
                    "tsa_token_hex": encode_hex(&receipt.token),
                    "verified": true,
                })),
            )
                .into_response()
        }
        Ok(Err(err)) => {
            crate::anchor::record_anchor_pending();
            (
                StatusCode::BAD_GATEWAY,
                Json(json!({ "error": "tsa_anchor_failed", "detail": err.to_string() })),
            )
                .into_response()
        }
        Err(err) => {
            crate::anchor::record_anchor_pending();
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": "anchor_task_failed", "detail": err.to_string() })),
            )
                .into_response()
        }
    }
}
