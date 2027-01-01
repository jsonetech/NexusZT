// SPDX-License-Identifier: Apache-2.0
//! HTTP endpoints for the clean-room AI-Infra-Guard scanner backed by
//! MIT-licensed YAML rules (`crates/nexus-ai-infra-guard/data/`).
//!
//! - `GET  /api/ai-guard/rules` — loaded rule inventory (fingerprints + vulns)
//! - `POST /api/ai-guard/scan`  — evaluate caller-supplied HTTP snapshots
//!   offline against the indexed rule registry (zero blind SSRF risk).

use std::sync::OnceLock;

use axum::extract::Extension;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use nexus_ai_infra_guard::{load_default_rules, scan_snapshot, HttpResponseSnapshot, RuleRegistry};
use serde::Deserialize;
use serde_json::json;

use crate::authn::context::AuthContext;

fn default_registry() -> Result<&'static RuleRegistry, String> {
    static REG: OnceLock<Result<RuleRegistry, String>> = OnceLock::new();
    match REG.get_or_init(|| load_default_rules().map_err(|e| e.to_string())) {
        Ok(reg) => Ok(reg),
        Err(msg) => Err(msg.clone()),
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScanRequest {
    pub snapshots: Vec<HttpResponseSnapshot>,
}

/// `GET /api/ai-guard/rules`: return counts and metadata for loaded MIT rules.
pub async fn list_rules(Extension(_ctx): Extension<AuthContext>) -> Response {
    let reg = match default_registry() {
        Ok(r) => r,
        Err(msg) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": "rules_unavailable", "detail": msg })),
            )
                .into_response();
        }
    };
    let fingerprints: Vec<_> = reg
        .fingerprints
        .iter()
        .map(|f| {
            json!({
                "name": f.info.name,
                "productKey": f.info.product_key(),
                "severity": f.info.severity,
                "sha256": f.sha256,
            })
        })
        .collect();
    Json(json!({
        "fingerprintCount": reg.fingerprints.len(),
        "vulnCount": reg.vulns.len(),
        "fingerprints": fingerprints,
    }))
    .into_response()
}

/// `POST /api/ai-guard/scan`: match captured HTTP snapshots against all rules.
pub async fn scan_snapshots(
    Extension(_ctx): Extension<AuthContext>,
    Json(req): Json<ScanRequest>,
) -> Response {
    if req.snapshots.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "empty_snapshots", "detail": "snapshots must be non-empty" })),
        )
            .into_response();
    }
    let reg = match default_registry() {
        Ok(r) => r,
        Err(msg) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": "rules_unavailable", "detail": msg })),
            )
                .into_response();
        }
    };
    let report = scan_snapshot(reg, &req.snapshots);
    Json(json!({
        "serviceCount": report.services.len(),
        "findingCount": report.findings.len(),
        "services": report.services,
        "findings": report.findings,
    }))
    .into_response()
}
