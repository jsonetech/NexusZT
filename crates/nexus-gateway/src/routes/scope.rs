// SPDX-License-Identifier: Apache-2.0
//! HTTP endpoints for the clean-room ScopeSentry orchestration crate
//! (`nexus-scope-scan`).
//!
//! - `GET  /api/scope/status`   — supported scan stages & scanner adapters
//! - `POST /api/scope/validate` — fail-closed domain allowlist check + SHA-256 asset digest
//! - `POST /api/scope/prepare`  — shell-free CLI argv preview (never executes a binary)

use axum::extract::Extension;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use nexus_scope_scan::{
    AdapterCommand, AssetRecord, CliAdapterPolicy, ExternalScanner, ScanStage, ScopeScanError,
    TargetScope,
};
use serde::Deserialize;
use serde_json::json;

use crate::authn::context::AuthContext;

const ALL_STAGES: &[ScanStage] = &[
    ScanStage::SubdomainScan,
    ScanStage::PortScan,
    ScanStage::PortFingerprint,
    ScanStage::AssetMapping,
    ScanStage::DirScan,
    ScanStage::WebCrawler,
    ScanStage::UrlScan,
    ScanStage::PassiveScan,
    ScanStage::VulnerabilityScan,
];

const ALL_SCANNERS: &[ExternalScanner] = &[
    ExternalScanner::Nuclei,
    ExternalScanner::Subfinder,
    ExternalScanner::Httpx,
    ExternalScanner::Fingerprintx,
];

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ValidateRequest {
    pub allowed_domains: Vec<String>,
    pub target: String,
    #[serde(default)]
    pub port: Option<u16>,
    #[serde(default)]
    pub stage: Option<ScanStage>,
    #[serde(default)]
    pub service: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrepareRequest {
    pub allowed_domains: Vec<String>,
    #[serde(default)]
    pub enabled_scanners: Vec<ExternalScanner>,
    pub scanner: ExternalScanner,
    pub target: String,
}

/// `GET /api/scope/status`: return supported stages and adapter inventory.
pub async fn status(Extension(_ctx): Extension<AuthContext>) -> Response {
    let scanners: Vec<_> = ALL_SCANNERS
        .iter()
        .map(|s| {
            json!({
                "id": s,
                "binary": s.binary_name(),
                "defaultEnabled": false,
            })
        })
        .collect();
    Json(json!({
        "stages": ALL_STAGES,
        "scanners": scanners,
        "shellExecution": false,
    }))
    .into_response()
}

/// `POST /api/scope/validate`: validate a target host against an explicit domain allowlist.
pub async fn validate_target(
    Extension(_ctx): Extension<AuthContext>,
    Json(req): Json<ValidateRequest>,
) -> Response {
    let scope = TargetScope {
        allowed_domains: req.allowed_domains,
    };
    let host = match scope.validate(&req.target) {
        Ok(h) => h,
        Err(err) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": "invalid_target", "detail": err.to_string() })),
            )
                .into_response();
        }
    };
    let stage = req.stage.unwrap_or(ScanStage::AssetMapping);
    let asset = AssetRecord::new(host, req.port, stage, req.service);
    Json(json!({
        "valid": true,
        "asset": asset,
    }))
    .into_response()
}

/// `POST /api/scope/prepare`: build a shell-free argv command preview without executing it.
pub async fn prepare_adapter(
    Extension(_ctx): Extension<AuthContext>,
    Json(req): Json<PrepareRequest>,
) -> Response {
    let policy = CliAdapterPolicy {
        enabled_scanners: req.enabled_scanners,
    };
    let scope = TargetScope {
        allowed_domains: req.allowed_domains,
    };
    match AdapterCommand::build(&policy, &scope, req.scanner, &req.target) {
        Ok(cmd) => Json(json!({
            "prepared": true,
            "executed": false,
            "command": cmd,
        }))
        .into_response(),
        Err(ScopeScanError::AdapterDisabled(name)) => (
            StatusCode::FORBIDDEN,
            Json(json!({ "error": "adapter_disabled", "detail": format!("adapter disabled: {name}") })),
        )
            .into_response(),
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "invalid_request", "detail": err.to_string() })),
        )
            .into_response(),
    }
}
