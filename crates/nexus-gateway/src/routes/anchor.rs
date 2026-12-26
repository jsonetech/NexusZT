//! `POST /v1/anchor` and `GET /v1/anchor/status` - force checkpoint anchoring
//! to the configured RFC 3161 TSA and inspect the most recent outcome.

use std::time::{SystemTime, UNIX_EPOCH};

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
use crate::state::AnchorStatusSnapshot;
use crate::tenant_scope::TenantScope;
use crate::AppState;

fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn store_snapshot(state: &AppState, snapshot: AnchorStatusSnapshot) {
    #[cfg(feature = "postgres")]
    if let Some(pool) = &state.pg_pool {
        let store = crate::ha::pg_ops_store::PostgresOpsStore::new(pool.clone());
        if let Err(err) = store.save_anchor_status(&snapshot) {
            tracing::warn!(error = %err, "failed to persist anchor status snapshot to postgres");
        }
        let mut slot = state
            .last_anchor
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        *slot = Some(snapshot);
        return;
    }
    if let Ok(dir) = hub::try_default_state_dir() {
        match crate::ops_store::OpsStore::open(&crate::ops_store::ops_store_path(&dir)) {
            Ok(store) => {
                if let Err(err) = store.save_anchor_status(&snapshot) {
                    tracing::warn!(error = %err, "failed to persist anchor status snapshot");
                }
            }
            Err(err) => tracing::warn!(error = %err, "failed to open ops store for anchor status"),
        }
    }
    let mut slot = state
        .last_anchor
        .write()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    *slot = Some(snapshot);
}

/// `GET /v1/anchor/status` - returns TSA configuration state, pending failure
/// counter, and the most recent `POST /v1/anchor` outcome.
pub async fn anchor_status(State(state): State<AppState>) -> Json<Value> {
    let last_anchor = state
        .last_anchor
        .read()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    Json(json!({
        "tsaConfigured": state.tsa_anchor.is_some(),
        "anchorPendingTotal": crate::anchor::anchor_pending_total(),
        "lastAnchor": last_anchor,
    }))
}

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
    let attempted_at = now_unix_secs();

    let result = tokio::task::spawn_blocking(move || tsa_anchor.publish(&checkpoint)).await;
    match result {
        Ok(Ok(receipt)) => {
            if receipt.checkpoint != checkpoint {
                crate::anchor::record_anchor_pending();
                store_snapshot(
                    &state,
                    AnchorStatusSnapshot {
                        ok: false,
                        anchored_at: attempted_at,
                        tree_size: Some(checkpoint.tree_size),
                        root_hex: Some(encode_hex(&checkpoint.root)),
                        tsa_token_hex: None,
                        error: Some("checkpoint_mismatch".to_owned()),
                    },
                );
                return (
                    StatusCode::BAD_GATEWAY,
                    Json(json!({ "error": "checkpoint_mismatch" })),
                )
                    .into_response();
            }
            let root_hex = encode_hex(&receipt.checkpoint.root);
            let tsa_token_hex = encode_hex(&receipt.token);
            store_snapshot(
                &state,
                AnchorStatusSnapshot {
                    ok: true,
                    anchored_at: attempted_at,
                    tree_size: Some(receipt.checkpoint.tree_size),
                    root_hex: Some(root_hex.clone()),
                    tsa_token_hex: Some(tsa_token_hex.clone()),
                    error: None,
                },
            );
            (
                StatusCode::OK,
                Json(json!({
                    "tree_size": receipt.checkpoint.tree_size,
                    "root_hex": root_hex,
                    "tsa_token_hex": tsa_token_hex,
                    "anchored_at": attempted_at,
                    "verified": true,
                })),
            )
                .into_response()
        }
        Ok(Err(err)) => {
            let detail = err.to_string();
            crate::anchor::record_anchor_pending();
            store_snapshot(
                &state,
                AnchorStatusSnapshot {
                    ok: false,
                    anchored_at: attempted_at,
                    tree_size: Some(checkpoint.tree_size),
                    root_hex: Some(encode_hex(&checkpoint.root)),
                    tsa_token_hex: None,
                    error: Some(detail.clone()),
                },
            );
            (
                StatusCode::BAD_GATEWAY,
                Json(json!({ "error": "tsa_anchor_failed", "detail": detail })),
            )
                .into_response()
        }
        Err(err) => {
            let detail = err.to_string();
            crate::anchor::record_anchor_pending();
            store_snapshot(
                &state,
                AnchorStatusSnapshot {
                    ok: false,
                    anchored_at: attempted_at,
                    tree_size: Some(checkpoint.tree_size),
                    root_hex: Some(encode_hex(&checkpoint.root)),
                    tsa_token_hex: None,
                    error: Some(detail.clone()),
                },
            );
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": "anchor_task_failed", "detail": detail })),
            )
                .into_response()
        }
    }
}

use serde_json::Value;
