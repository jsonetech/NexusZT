// SPDX-License-Identifier: Apache-2.0
//! Tenant personalization routes (Fase 2).
//!
//! Owner-only, [`Plane::Tenant`] routes for creating, inspecting and rotating
//! tenants. See [`crate::policy::ROUTE_POLICIES`] for the role matrix; the
//! [`crate::policy::guard`] middleware enforces Owner-only access before any
//! handler runs.
//!
//! ```text
//! POST   /v1/tenants                              create a tenant
//! GET    /v1/tenants                              list tenants
//! GET    /v1/tenants/{id}                         get tenant info
//! POST   /v1/tenants/{id}/rotate-data-key         rotate a tenant's data key
//! ```

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use nexus_acp::{encode_hex, hub};
use nexus_acp_nexus::signing_key::SIGNING_KEY_FILE;
use nexus_crypto::Ed25519ReceiptSigner;
use serde::Deserialize;
use serde_json::json;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path as StdPath;

use crate::payload_store::PayloadStore;
use crate::state::AppState;
use crate::tenant_scope::{TenantScope, PAYLOAD_DATA_KEY_FILE, TENANTS_DIR};

use super::authn::{bad_request, conflict};

/// `POST /v1/tenants` request body.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateTenantRequest {
    /// Tenant id, validated like [`crate::tenant_scope::is_safe_component`].
    pub tenant_id: String,
}

/// `POST /v1/tenants/{id}/rotate-data-key` request body.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RotateDataKeyRequest {
    /// Whether to confirm replacing an existing data key.
    #[serde(default)]
    pub confirm: bool,
}

/// `POST /v1/tenants` - create a new tenant with its own directory, Ed25519
/// signing key, ChaCha20-Poly1305 data key and a default `policy.toml`.
pub async fn create_tenant(
    State(_state): State<AppState>,
    Json(req): Json<CreateTenantRequest>,
) -> Response {
    if !crate::tenant_scope::is_safe_component(&req.tenant_id) {
        return bad_request(&format!("invalid tenant id: {:?}", req.tenant_id));
    }
    let state_dir = match hub::try_default_state_dir() {
        Ok(dir) => dir,
        Err(err) => {
            return service_unavailable(&format!("state directory unavailable: {err}"));
        }
    };
    let tenant_dir = state_dir.join(TENANTS_DIR).join(&req.tenant_id);
    if tenant_dir.exists() {
        return conflict(&format!("tenant {} already exists", req.tenant_id));
    }
    if let Err(err) = fs::create_dir_all(&tenant_dir) {
        return server_error(&format!("cannot create tenant directory: {err}"));
    }
    // Ed25519 receipt signing key, published exclusively (never replaces).
    let signing_key_path = tenant_dir.join(SIGNING_KEY_FILE);
    let (seed, _signer) = match Ed25519ReceiptSigner::generate_with_seed() {
        Ok(pair) => pair,
        Err(err) => {
            return server_error(&format!("cannot generate signing key: {err}"));
        }
    };
    let seed_hex = encode_hex(&seed);
    if let Err(err) = write_exclusive(&signing_key_path, format!("{seed_hex}\n").as_bytes()) {
        return server_error(&format!("cannot write signing key: {err}"));
    }
    // ChaCha20-Poly1305 payload data key + encrypted payload sidecar. The key
    // is created on first use by `PayloadStore::open`.
    let scope = match TenantScope::for_tenant(&state_dir, &req.tenant_id) {
        Ok(scope) => scope,
        Err(err) => {
            return bad_request(&format!("invalid tenant id: {err}"));
        }
    };
    if PayloadStore::open(&scope).is_err() {
        return server_error("cannot open payload store");
    }
    // Default policy.toml for the new tenant.
    let policy_path = tenant_dir.join("policy.toml");
    if let Err(err) = fs::write(&policy_path, default_policy(&req.tenant_id)) {
        return server_error(&format!("cannot write default policy: {err}"));
    }
    (
        StatusCode::CREATED,
        Json(json!({ "tenant_id": req.tenant_id })),
    )
        .into_response()
}

/// `GET /v1/tenants` - list every tenant id under `<state_dir>/tenants/`.
pub async fn list_tenants(State(_state): State<AppState>) -> Response {
    let state_dir = match hub::try_default_state_dir() {
        Ok(dir) => dir,
        Err(err) => {
            return service_unavailable(&format!("state directory unavailable: {err}"));
        }
    };
    let tenants_dir = state_dir.join(TENANTS_DIR);
    let mut ids = Vec::new();
    if let Ok(entries) = fs::read_dir(&tenants_dir) {
        for entry in entries.flatten() {
            if entry.path().is_dir() {
                if let Some(name) = entry.file_name().to_str() {
                    ids.push(name.to_owned());
                }
            }
        }
    }
    ids.sort();
    (StatusCode::OK, Json(json!({ "tenants": ids }))).into_response()
}

/// `GET /v1/tenants/{id}` - return tenant info: directory, policy and key
/// files. Answers 404 for an unknown tenant.
pub async fn get_tenant(State(_state): State<AppState>, Path(id): Path<String>) -> Response {
    if !crate::tenant_scope::is_safe_component(&id) {
        return bad_request(&format!("invalid tenant id: {:?}", id));
    }
    let state_dir = match hub::try_default_state_dir() {
        Ok(dir) => dir,
        Err(err) => {
            return service_unavailable(&format!("state directory unavailable: {err}"));
        }
    };
    let tenant_dir = state_dir.join(TENANTS_DIR).join(&id);
    if !tenant_dir.is_dir() {
        return not_found(&format!("tenant {id} not found"));
    }
    let policy_loaded = tenant_dir.join("policy.toml").is_file();
    let key_files_exist = tenant_dir.join(SIGNING_KEY_FILE).is_file()
        && tenant_dir.join(PAYLOAD_DATA_KEY_FILE).is_file();
    (
        StatusCode::OK,
        Json(json!({
            "tenant_id": id,
            "directory_exists": true,
            "policy_loaded": policy_loaded,
            "key_files_exist": key_files_exist,
        })),
    )
        .into_response()
}

/// `POST /v1/tenants/{id}/rotate-data-key` - rotate the tenant's payload data
/// key. The previous key file is preserved as `.<old_dek_id>.prev` so existing
/// ciphertexts remain decryptable. Answers 404 for an unknown tenant and 409
/// when a key exists but rotation is not confirmed.
pub async fn rotate_data_key(
    State(_state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<RotateDataKeyRequest>,
) -> Response {
    if !crate::tenant_scope::is_safe_component(&id) {
        return bad_request(&format!("invalid tenant id: {:?}", id));
    }
    let state_dir = match hub::try_default_state_dir() {
        Ok(dir) => dir,
        Err(err) => {
            return service_unavailable(&format!("state directory unavailable: {err}"));
        }
    };
    let tenant_dir = state_dir.join(TENANTS_DIR).join(&id);
    if !tenant_dir.is_dir() {
        return not_found(&format!("tenant {id} not found"));
    }
    let dek_id = match PayloadStore::rotate_data_key(&tenant_dir, req.confirm) {
        Ok(dek_id) => dek_id,
        Err(err) => {
            return conflict(&format!("cannot rotate data key: {err}"));
        }
    };
    (StatusCode::OK, Json(json!({ "dek_id": dek_id }))).into_response()
}

/// Writes `contents` to `path` exclusively, failing if the file already
/// exists. The file is owner-readable/writable on Unix.
fn write_exclusive(path: &StdPath, contents: &[u8]) -> std::io::Result<()> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path)?;
    file.write_all(contents)?;
    file.sync_all()
}

/// 500 with a detail message.
fn server_error(detail: &str) -> Response {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(json!({ "error": "internal", "detail": detail })),
    )
        .into_response()
}

/// 404 with a detail message.
fn not_found(detail: &str) -> Response {
    (
        StatusCode::NOT_FOUND,
        Json(json!({ "error": "not_found", "detail": detail })),
    )
        .into_response()
}

/// 503 when the state directory cannot be located.
fn service_unavailable(detail: &str) -> Response {
    (
        StatusCode::SERVICE_UNAVAILABLE,
        Json(json!({ "error": "unavailable", "detail": detail })),
    )
        .into_response()
}

/// Default `policy.toml` for a newly created tenant. The Owner role may act at
/// every non-prohibited risk tier on the standard actions; `prohibited` is
/// always blocked by the engine regardless of policy.
fn default_policy(tenant_id: &str) -> String {
    format!(
        r#"version = 1
tenant_id = "{tenant_id}"

[roles.owner]
allowed_actions = ["trade", "diagnose", "browse", "click"]
risk_tiers = ["minimal", "limited_art_50", "high_risk_annex_i", "high_risk_annex_iii"]
requires_human_oversight = false

[actions.trade]
receipt_kind = 9
requires_tsa = true
requires_double_signer = true
max_amount_bps = 5000
human_oversight_threshold_bps = 3000

[actions.diagnose]
receipt_kind = 9
requires_tsa = false
requires_double_signer = false

[actions.browse]
receipt_kind = 8
requires_tsa = false
requires_double_signer = false

[actions.click]
receipt_kind = 8
requires_tsa = false
requires_double_signer = false
"#
    )
}
