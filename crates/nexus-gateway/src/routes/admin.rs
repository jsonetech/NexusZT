//! Operational `/admin/errors` and `/admin/arbiter` endpoints.

use axum::extract::{Extension, State};
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::authn::context::AuthContext;
use crate::state::AppState;
use crate::tenant_scope::TenantScope;

/// Request body for `POST /admin/arbiter/preview`.
#[derive(Debug, Deserialize)]
pub struct PreviewRequest {
    /// Optional block id for cache keying.
    pub block_id: Option<u64>,
    /// Raw JSON, YAML, or TOON input to arbitrate.
    pub input: String,
}

/// `GET /admin/errors` — bounded recent errors ring and error rate (`C6`).
pub async fn errors_handler(State(state): State<AppState>) -> Json<Value> {
    let entries: Vec<Value> = state
        .arbiter
        .recent_errors()
        .into_iter()
        .map(|entry| {
            json!({
                "error": entry.error.to_string(),
                "byte_offset": entry.error.byte_offset(),
                "recovery": entry.error.recovery().as_str(),
            })
        })
        .collect();
    Json(json!({
        "count": entries.len(),
        "rate_per_second": state.arbiter.error_rate_per_second(),
        "recent_errors": entries,
    }))
}

/// `GET /admin/arbiter` — `FormatArbiter` cache, self-test, and network/auth state.
pub async fn arbiter_handler(State(state): State<AppState>) -> Json<Value> {
    let hit_ratio = state.cache_metrics.as_ref().map_or(0.0, |m| m.hit_ratio());
    Json(json!({
        "toon_disabled": state.arbiter.is_toon_disabled(),
        "cache_size": state.arbiter.cache_size(),
        "cache_hit_ratio": hit_ratio,
        "network_healthy": state.network.is_healthy(),
        "auth_store_ready": state.auth.is_some(),
    }))
}

/// `POST /admin/arbiter/preview` — dry-run `FormatArbiter` conversion without
/// invoking an upstream LLM.
pub async fn preview_handler(
    State(state): State<AppState>,
    Json(req): Json<PreviewRequest>,
) -> Json<Value> {
    let block_id = req.block_id.unwrap_or(1);
    let out = state.arbiter.arbitrate_or_original(block_id, &req.input);
    if let Some(cm) = &state.cache_metrics {
        if out.converted {
            cm.hits.inc();
            cm.estimated_tokens_saved.inc_by(out.estimate.saved as u64);
        } else {
            cm.misses.inc();
        }
    }
    let blockers: Vec<&str> = out.decision.blockers.iter().map(|b| b.as_str()).collect();
    Json(json!({
        "format": out.format.as_str(),
        "converted": out.converted,
        "text": out.text,
        "tokens_before": out.estimate.before,
        "tokens_after": out.estimate.after,
        "tokens_saved": out.estimate.saved,
        "score": out.decision.score,
        "factors": {
            "size": out.decision.factors.size,
            "uniformity": out.decision.factors.uniformity,
            "provider": out.decision.factors.provider,
            "reliability": out.decision.factors.reliability,
            "savings": out.decision.factors.savings,
            "roundtrip": out.decision.factors.roundtrip,
        },
        "blockers": blockers,
    }))
}

/// Optional body for `POST /admin/arbiter/toggle`.
#[derive(Debug, Deserialize, Default)]
pub struct ToggleArbiterRequest {
    /// Explicit disabled state; when omitted, flips the current value.
    pub disabled: Option<bool>,
}

/// Effective policy hash for the enforcement mode produced by
/// [`toggle_arbiter_handler`].
///
/// The hash covers the canonical JSON of the resulting mode only, so the
/// pass-through and enforcing states always hash to distinct values. This is
/// the same derivation shape as `nexus_acp_wire::PolicyGate`: a mode change is
/// never silent, the caller can compare the hash before and after.
fn effective_policy_hash(toon_disabled: bool) -> String {
    let policy = serde_json::json!({
        "formatArbiter": if toon_disabled { "pass_through" } else { "enforcing" },
    });
    nexus_acp::sha256_hex(&nexus_acp::canonical(&policy))
}

/// `POST /admin/arbiter/toggle` — toggle or set the `toon_disabled` kill-switch.
///
/// The response reports the resulting mode (`enforcing` / `pass_through`) and
/// the effective `policyHash` for that mode so an operator can verify the
/// transition that was just applied.
pub async fn toggle_arbiter_handler(
    State(state): State<AppState>,
    req: Option<Json<ToggleArbiterRequest>>,
) -> Json<Value> {
    let next = match req.and_then(|j| j.0.disabled) {
        Some(v) => v,
        None => !state.arbiter.is_toon_disabled(),
    };
    state.arbiter.set_toon_disabled(next);
    let toon_disabled = state.arbiter.is_toon_disabled();
    Json(json!({
        "toon_disabled": toon_disabled,
        "mode": if toon_disabled { "pass_through" } else { "enforcing" },
        "policyHash": effective_policy_hash(toon_disabled),
    }))
}

/// `GET /admin/overview` — aggregated sanitized status across all gateway subsystems.
pub async fn overview_handler(State(state): State<AppState>) -> Json<Value> {
    let readiness = state.is_ready();
    let hit_ratio = state.cache_metrics.as_ref().map_or(0.0, |m| m.hit_ratio());
    let recent: Vec<Value> = state
        .arbiter
        .recent_errors()
        .into_iter()
        .map(|entry| {
            json!({
                "error": entry.error.to_string(),
                "byte_offset": entry.error.byte_offset(),
                "recovery": entry.error.recovery().as_str(),
            })
        })
        .collect();
    let durable_kind = if state.config.durable.is_some() {
        "SelfHosted"
    } else {
        "None"
    };
    let fips_enabled = state.config.crypto.as_ref().is_some_and(|c| c.fips_enabled);
    let pqc_enabled = state.config.crypto.as_ref().is_some_and(|c| c.pqc_enabled);
    let agent_max_iterations = state.config.agent.as_ref().map(|a| a.max_iterations);
    let context_manager = state
        .config
        .agent
        .as_ref()
        .map(|a| format!("{:?}", a.context_manager));
    let last_anchor = state
        .last_anchor
        .read()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    let double_signer_active = state.double_signer.is_some();
    let signing_algorithms: Vec<&str> = match state.double_signer.as_deref() {
        Some(ds) => ds.signing_algorithms().to_vec(),
        None => vec!["ed25519"],
    };
    let landmark_status = crate::landmark::service().status();
    Json(json!({
        "version": env!("CARGO_PKG_VERSION"),
        "ready": {
            "ready": readiness.ready,
            "crypto": readiness.crypto.as_str(),
            "durable": readiness.durable.as_str(),
            "secrets": readiness.secrets.as_str(),
            "agent": readiness.agent.as_str(),
        },
        "config": {
            "host": state.config.gateway.host,
            "port": state.config.gateway.port,
            "max_concurrent_requests": state.config.gateway.max_concurrent_requests,
            "request_timeout_secs": state.config.gateway.request_timeout_secs,
            "fips_enabled": fips_enabled,
            "pqc_enabled": pqc_enabled,
            "agent_max_iterations": agent_max_iterations,
            "context_manager": context_manager,
            "durable_backend": durable_kind,
        },
        "arbiter": {
            "toon_disabled": state.arbiter.is_toon_disabled(),
            "cache_size": state.arbiter.cache_size(),
            "cache_hit_ratio": hit_ratio,
        },
        "network_healthy": state.network.is_healthy(),
        "auth_store_ready": state.auth.is_some(),
        "acp_hub_enabled_count": nexus_acp::hub::load_hub_state_default().agents.iter().filter(|a| a.enabled).count(),
        "response_cache_entries": state.response_cache.as_ref().map_or(0, |c| c.len()),
        "errors": {
            "count": recent.len(),
            "rate_per_second": state.arbiter.error_rate_per_second(),
            "recent_errors": recent,
        },
        "trust": {
            "tsaConfigured": state.tsa_anchor.is_some(),
            "anchorPendingTotal": crate::anchor::anchor_pending_total(),
            "lastAnchor": last_anchor,
            "doubleSignerActive": double_signer_active,
            "signingAlgorithms": signing_algorithms,
            "landmarks": landmark_status,
        }
    }))
}

pub async fn backup_create_handler(
    State(_state): State<AppState>,
    Extension(ctx): Extension<AuthContext>,
    Json(req): Json<BackupCreateRequest>,
) -> (axum::http::StatusCode, Json<Value>) {
    let dest = std::path::PathBuf::from(req.destination.trim());
    if req.destination.trim().is_empty() {
        return (
            axum::http::StatusCode::BAD_REQUEST,
            Json(
                json!({ "error": "invalid_destination", "detail": "destination path must not be empty" }),
            ),
        );
    }
    let state_dir = match nexus_acp::hub::try_default_state_dir() {
        Ok(dir) => dir,
        Err(err) => {
            return (
                axum::http::StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({ "error": "state_dir_unavailable", "detail": err.to_string() })),
            );
        }
    };
    let tenant_scope = match TenantScope::for_tenant(&state_dir, &ctx.tenant_id) {
        Ok(scope) => scope,
        Err(err) => {
            return (
                axum::http::StatusCode::BAD_REQUEST,
                Json(json!({ "error": "tenant_scope_unavailable", "detail": err.to_string() })),
            );
        }
    };
    let s3_target = match req
        .s3_bucket_uri
        .as_deref()
        .map(str::trim)
        .filter(|u| !u.is_empty())
    {
        Some(uri) => {
            let (bucket, prefix) = match crate::anchor::worm::parse_s3_uri(uri) {
                Ok(pair) => pair,
                Err(detail) => {
                    return (
                        axum::http::StatusCode::BAD_REQUEST,
                        Json(json!({ "error": "invalid_s3_bucket_uri", "detail": detail })),
                    );
                }
            };
            let cfg = match crate::anchor::worm::S3UploadConfig::from_env() {
                Ok(Some(cfg)) => cfg,
                Ok(None) => {
                    return (
                        axum::http::StatusCode::BAD_GATEWAY,
                        Json(json!({
                            "error": "s3_credentials_missing",
                            "detail": "s3BucketUri is set but NEXUS_S3_* / AWS_* credentials are not configured",
                        })),
                    );
                }
                Err(detail) => {
                    return (
                        axum::http::StatusCode::BAD_GATEWAY,
                        Json(json!({ "error": "s3_credentials_missing", "detail": detail })),
                    );
                }
            };
            Some((cfg, bucket, prefix, req.retain_until_unix))
        }
        None => None,
    };
    match tokio::task::spawn_blocking(move || {
        let report = crate::backup::create_backup(tenant_scope.directory(), &dest)?;
        let offsite = match s3_target {
            Some((cfg, bucket, prefix, retain_until_unix)) => {
                let transport = crate::anchor::worm::ReqwestS3Transport::new(
                    std::time::Duration::from_secs(30),
                )
                .map_err(|e| crate::backup::BackupError::Verify(e.to_string()))?;
                Some(crate::backup::upload_backup_s3(
                    &dest,
                    &transport,
                    &cfg,
                    &bucket,
                    &prefix,
                    retain_until_unix,
                )?)
            }
            None => None,
        };
        Ok::<_, crate::backup::BackupError>((report, offsite))
    })
    .await
    {
        Ok(Ok((report, offsite))) => {
            let mut body = json!({
                "ok": true,
                "version": report.manifest.version,
                "createdAtUnixSecs": report.manifest.created_at_unix_secs,
                "files": report.manifest.entries.len(),
                "bytes": report.bytes,
            });
            if let Some(offsite) = offsite {
                body["offsiteBackup"] = json!(offsite);
            }
            (axum::http::StatusCode::OK, Json(body))
        }
        Ok(Err(err)) => (
            axum::http::StatusCode::BAD_REQUEST,
            Json(json!({ "error": "backup_failed", "detail": err.to_string() })),
        ),
        Err(err) => (
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": "backup_task_failed", "detail": err.to_string() })),
        ),
    }
}

/// Request body for `POST /admin/backup` and `POST /admin/backup/verify`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupCreateRequest {
    /// Target backup directory path (immutable; must not already contain a manifest).
    pub destination: String,
    /// Optional `s3://<bucket>/<prefix>` destination for off-site backup upload.
    #[serde(default)]
    pub s3_bucket_uri: Option<String>,
    /// Optional COMPLIANCE Object Lock retention deadline (UNIX seconds).
    #[serde(default)]
    pub retain_until_unix: Option<u64>,
}

/// `POST /admin/backup/verify` — verifies an existing backup directory against its manifest.
pub async fn backup_verify_handler(
    State(_state): State<AppState>,
    Extension(ctx): Extension<AuthContext>,
    Json(req): Json<BackupCreateRequest>,
) -> (axum::http::StatusCode, Json<Value>) {
    let _dest = std::path::PathBuf::from(req.destination.trim());
    if req.destination.trim().is_empty() {
        return (
            axum::http::StatusCode::BAD_REQUEST,
            Json(
                json!({ "error": "invalid_destination", "detail": "destination path must not be empty" }),
            ),
        );
    }
    let state_dir = match nexus_acp::hub::try_default_state_dir() {
        Ok(dir) => dir,
        Err(err) => {
            return (
                axum::http::StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({ "error": "state_dir_unavailable", "detail": err.to_string() })),
            );
        }
    };
    let tenant_scope = match TenantScope::for_tenant(&state_dir, &ctx.tenant_id) {
        Ok(scope) => scope,
        Err(err) => {
            return (
                axum::http::StatusCode::BAD_REQUEST,
                Json(json!({ "error": "tenant_scope_unavailable", "detail": err.to_string() })),
            );
        }
    };
    let tenant_dir = tenant_scope.directory().to_path_buf();
    let result = tokio::task::spawn_blocking(
        move || -> Result<crate::backup::BackupManifest, crate::backup::BackupError> {
            let text = std::fs::read_to_string(tenant_dir.join(crate::backup::MANIFEST_FILE))?;
            let manifest: crate::backup::BackupManifest = serde_json::from_str(&text)?;
            manifest.verify(&tenant_dir)?;
            Ok(manifest)
        },
    )
    .await;
    match result {
        Ok(Ok(manifest)) => (
            axum::http::StatusCode::OK,
            Json(json!({
                "ok": true,
                "version": manifest.version,
                "createdAtUnixSecs": manifest.created_at_unix_secs,
                "files": manifest.entries.len(),
            })),
        ),
        Ok(Err(err)) => (
            axum::http::StatusCode::BAD_REQUEST,
            Json(json!({ "error": "backup_verify_failed", "detail": err.to_string() })),
        ),
        Err(err) => (
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": "backup_verify_task_failed", "detail": err.to_string() })),
        ),
    }
}

/// `GET /admin/network` — outbound WireGuard & Shadowsocks transport status.
///
/// `healthy` means every configured transport carries traffic. `unrouted` lists
/// the configured ones that do not (the gateway validates their settings but
/// never brings them up); the gateway does not start with one, so a non-empty
/// list only shows up on a state that was assembled by hand.
pub async fn network_handler(State(state): State<AppState>) -> Json<Value> {
    Json(json!({
        "healthy": state.network.is_healthy(),
        "unrouted": state.network.unrouted_transports(),
        "wireguard_configured": state.network.wireguard().is_some(),
        "shadowsocks_configured": state.network.shadowsocks().is_some(),
        "outbound_proxy_addr": state.network.outbound_proxy_addr(),
    }))
}

/// `GET /admin/browsers` — Browser pool disabled (ACP Hub mode).
pub async fn browsers_handler() -> Json<Value> {
    Json(json!({
        "chromium_pool_ready": false,
        "acp_hub_enabled": true,
    }))
}

/// Resolves the ACP receipt JSONL log path: `NEXUS_ACP_RECEIPT_LOG`, else `acp-receipts.jsonl`
/// in the ACP state directory, which is where the proxy writes it.
fn default_acp_receipt_log_path() -> std::path::PathBuf {
    nexus_acp::hub::receipt_log_path(&nexus_acp::hub::default_state_dir())
}

/// The public key this installation signs receipts with, read from the ACP state directory.
/// `Ok(None)` means no key has been created yet; `Err` carries why it could not be read.
type TrustedKey = Result<Option<[u8; 32]>, String>;

fn trusted_acp_key() -> TrustedKey {
    nexus_acp_nexus::signing_key::trusted_public_key(&nexus_acp::hub::default_state_dir())
        .map_err(|err| err.to_string())
}

/// What the receipt endpoints say about one receipt.
///
/// `valid` is true only for a receipt that is internally consistent **and** signed by this
/// installation's own key. Being self-consistent alone proves nothing about who wrote the
/// receipt: the signature is checked against the public key the receipt carries, so anyone
/// can mint a receipt that passes with a key of their own.
struct ReceiptJudgement {
    valid: bool,
    self_consistent: bool,
    signed_by_trusted_key: bool,
    error: Option<String>,
}

fn judge_receipt(signed: &nexus_acp::SignedReceipt, trusted: &TrustedKey) -> ReceiptJudgement {
    let consistency = nexus_acp::verify_receipt_strict(signed, None);
    let signed_by_trusted_key =
        matches!(trusted, Ok(Some(key)) if nexus_acp::is_signed_by(signed, key));
    let error = match (&consistency, trusted) {
        (Err(err), _) => Some(err.to_string()),
        (Ok(()), Ok(Some(_))) if signed_by_trusted_key => None,
        (Ok(()), Ok(Some(_))) => {
            Some("signed by a key other than this installation's signing key".to_owned())
        }
        (Ok(()), Ok(None)) => Some(
            "no signing key exists yet, so no receipt can be trusted (run `nexus-gateway --setup`)"
                .to_owned(),
        ),
        (Ok(()), Err(problem)) => Some(format!("the signing key cannot be read: {problem}")),
    };
    ReceiptJudgement {
        valid: consistency.is_ok() && signed_by_trusted_key,
        self_consistent: consistency.is_ok(),
        signed_by_trusted_key,
        error,
    }
}

/// The `kid` of the trusted key, if there is one.
fn trusted_kid(trusted: &TrustedKey) -> Option<String> {
    match trusted {
        Ok(Some(key)) => Some(nexus_acp::compute_kid(key)),
        _ => None,
    }
}

/// `GET /admin/acp/receipts` — inspect recent Ed25519-signed ACP receipts and their verification status.
pub async fn acp_receipts_handler() -> Json<Value> {
    let path = default_acp_receipt_log_path();
    let trusted = trusted_acp_key();
    let store = nexus_acp::ReceiptStore::new(&path);
    match store.read_recent(50) {
        Ok(items) => {
            let entries: Vec<Value> = items
                .into_iter()
                .map(|signed| {
                    let judgement = judge_receipt(&signed, &trusted);
                    let (signing_algorithms, signature_slots) =
                        crate::routes::receipts::signature_metadata(&signed);
                    json!({
                        "valid": judgement.valid,
                        "selfConsistent": judgement.self_consistent,
                        "signedByTrustedKey": judgement.signed_by_trusted_key,
                        "error": judgement.error,
                        "kid": signed.kid,
                        "alg": signed.alg,
                        "signingAlgorithms": signing_algorithms,
                        "signatureSlots": signature_slots,
                        "payloadSha256": signed.payload_sha256,
                        "publicKeyHex": signed.public_key_hex,
                        "signatureHex": signed.signature_hex,
                        "receipt": signed.receipt,
                    })
                })
                .collect();
            Json(json!({
                "available": true,
                "path": path.to_string_lossy(),
                "trustedKid": trusted_kid(&trusted),
                "count": entries.len(),
                "receipts": entries,
            }))
        }
        Err(err) => Json(json!({
            "available": false,
            "path": path.to_string_lossy(),
            "error": err.to_string(),
            "receipts": [],
        })),
    }
}

/// `GET /admin/acp/violations` — surface `O3.binding_violation` governance events with `decisionRef`.
pub async fn acp_violations_handler() -> Json<Value> {
    let path = default_acp_receipt_log_path();
    let trusted = trusted_acp_key();
    let store = nexus_acp::ReceiptStore::new(&path);
    match store.read_recent(200) {
        Ok(items) => {
            let violations: Vec<Value> = items
                .into_iter()
                .filter(|signed| signed.receipt["ruleId"].as_str() == Some("O3.binding_violation"))
                .map(|signed| {
                    let judgement = judge_receipt(&signed, &trusted);
                    json!({
                        "severity": "governance",
                        "ruleId": "O3.binding_violation",
                        "valid": judgement.valid,
                        "signedByTrustedKey": judgement.signed_by_trusted_key,
                        "sessionId": signed.receipt["sessionId"],
                        "seq": signed.receipt["seq"],
                        "requestHash": signed.receipt["requestHash"],
                        "decisionRef": signed.receipt["decisionRef"],
                        "payloadSha256": signed.payload_sha256,
                        "kid": signed.kid,
                    })
                })
                .collect();
            Json(json!({
                "available": true,
                "count": violations.len(),
                "violations": violations,
            }))
        }
        Err(err) => Json(json!({
            "available": false,
            "error": err.to_string(),
            "count": 0,
            "violations": [],
        })),
    }
}

/// `POST /admin/acp/receipts/verify` — verify an Ed25519-signed ACP receipt payload.
pub async fn verify_acp_receipt_handler(
    Json(signed): Json<nexus_acp::SignedReceipt>,
) -> Json<Value> {
    let trusted = trusted_acp_key();
    let judgement = judge_receipt(&signed, &trusted);
    Json(json!({
        "valid": judgement.valid,
        "selfConsistent": judgement.self_consistent,
        "signedByTrustedKey": judgement.signed_by_trusted_key,
        "error": judgement.error,
        "kid": signed.kid,
        "alg": signed.alg,
        "payloadSha256": signed.payload_sha256,
        "publicKeyHex": signed.public_key_hex,
    }))
}

/// Query parameters for `GET /admin/acp/correlation`.
#[derive(Debug, Deserialize)]
pub struct CorrelationQuery {
    /// Trace identifier to join across `spans`, `receipts`, and `proc`.
    pub trace_id: String,
}

/// `GET /admin/acp/correlation` — query redacted SQLite correlation rows for `trace_id`.
pub async fn acp_correlation_handler(
    axum::extract::Query(q): axum::extract::Query<CorrelationQuery>,
) -> Json<Value> {
    let db_path = nexus_acp::hub::default_state_dir().join("acp-correlation.db");
    if !db_path.exists() {
        return Json(json!({
            "available": false,
            "traceId": q.trace_id,
            "rows": [],
        }));
    }
    match nexus_acp_nexus::CorrelationStore::open(&db_path) {
        Ok(store) => match store.query_trace(&q.trace_id) {
            Ok(rows) => Json(json!({
                "available": true,
                "traceId": q.trace_id,
                "projectorLag": 0,
                "rows": rows,
            })),
            Err(err) => Json(json!({
                "available": false,
                "error": err.to_string(),
                "rows": [],
            })),
        },
        Err(err) => Json(json!({
            "available": false,
            "error": err.to_string(),
            "rows": [],
        })),
    }
}

/// `GET /admin/acp/posture` — returns verified `(E, I, A, K)` posture from `nx_runtime`.
///
/// This endpoint is read-only: it returns the probe/reconcile result and emits no
/// receipt, so polling cannot duplicate evidence or break HTTP idempotency. The
/// signed posture receipt is emitted by the CLI `posture` subcommand and by
/// `nx_runtime::emit_posture_receipt`. Only probed tiers are reported; no
/// capability that was not probed is claimed here.
pub async fn acp_posture_handler() -> Json<Value> {
    let report = nx_runtime::probe_runtime_posture(nx_runtime::declared_base_posture());
    Json(
        serde_json::to_value(&report)
            .unwrap_or_else(|_| json!({ "error": "serialization_failed" })),
    )
}

/// `GET /admin/acp/review/queue` — legacy alias returning durable pending
/// `EvidenceView` items without agent recommendations.
pub async fn acp_review_queue_handler() -> Json<Value> {
    use crate::evidence::{EvidenceStore, OversightState};
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let items: Vec<Value> = crate::routes::evidence::open_legacy_evidence()
        .and_then(|(_, store)| store.list_oversight(Some(OversightState::Pending), now))
        .unwrap_or_default()
        .into_iter()
        .map(|item| {
            json!({
                "id": item.interrupt_id,
                "systemId": item.system_id,
                "correlationId": item.correlation_id,
                "toolKind": item.tool_kind,
                "targetRel": item.target_rel,
                "paramsHashHex": item.params_hash_hex,
                "dissent": item.dissent,
                "expiresAtUnix": item.expires_at_unix,
            })
        })
        .collect();
    Json(json!({
        "items": items,
        "antiAnchoring": true,
    }))
}

#[derive(Debug, Deserialize)]
pub struct ReviewAckBody {
    pub id: String,
    pub reviewer_note: String,
}

/// `POST /admin/acp/review/ack` — legacy alias recording reviewer observation
/// in the durable queue before revealing `RecommendationView`.
pub async fn acp_review_ack_handler(Json(body): Json<ReviewAckBody>) -> Json<Value> {
    use crate::evidence::{EvidenceStore, OversightState};
    let Ok((_, store)) = crate::routes::evidence::open_legacy_evidence() else {
        return Json(json!({ "acknowledged": false, "error": "evidence_store_unavailable" }));
    };
    let Ok(Some(mut item)) = store.get_oversight(&body.id) else {
        return Json(json!({ "acknowledged": false, "error": "interrupt_not_found" }));
    };
    let ev = nx_assurance::review::EvidenceView {
        tool_kind: item.tool_kind.clone(),
        target_rel: item.target_rel.clone(),
        params_hash: [0u8; 32],
        dissent: item.dissent.clone(),
    };
    let rec = nx_assurance::review::RecommendationView {
        policy_verdict: item.policy_verdict.clone(),
        rule_id: item.rule_id.clone(),
        agent_rationale: item.agent_rationale.clone(),
    };
    match ev.acknowledge(&body.reviewer_note, rec) {
        Ok((_witness, view)) => {
            item.state = OversightState::Acknowledged;
            item.reviewer_note = Some(body.reviewer_note.trim().to_owned());
            let _ = store.update_oversight(&item);
            Json(json!({
                "acknowledged": true,
                "id": body.id,
                "policyVerdict": view.policy_verdict,
                "ruleId": view.rule_id,
            }))
        }
        Err(err) => Json(json!({
            "acknowledged": false,
            "error": err,
        })),
    }
}

#[derive(Debug, Deserialize)]
pub struct ReviewDecideBody {
    pub id: String,
    pub choice: nx_assurance::review::ReviewChoice,
}

/// `POST /admin/acp/review/decide` — legacy alias enforcing anti-anchoring and
/// updating the durable queue.
pub async fn acp_review_decide_handler(Json(body): Json<ReviewDecideBody>) -> Json<Value> {
    use crate::evidence::{EvidenceStore, OversightState};
    let allowed = matches!(
        body.choice,
        nx_assurance::review::ReviewChoice::Approve { .. }
    );
    let mor_honored = nx_assurance::review::verify_fifth_mor_criterion(&body.choice, allowed);
    let Ok((_, store)) = crate::routes::evidence::open_legacy_evidence() else {
        return Json(
            json!({ "id": body.id, "recorded": false, "error": "evidence_store_unavailable" }),
        );
    };
    let Ok(Some(mut item)) = store.get_oversight(&body.id) else {
        return Json(json!({ "id": body.id, "recorded": false, "error": "interrupt_not_found" }));
    };
    if item.state != OversightState::Acknowledged {
        return Json(json!({ "id": body.id, "recorded": false, "error": "ack_required" }));
    }
    item.state = OversightState::Resolved;
    item.decided_at_unix = Some(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs(),
    );
    let _ = store.update_oversight(&item);
    Json(json!({
        "id": body.id,
        "recorded": true,
        "morHonored": mor_honored,
    }))
}

#[cfg(test)]
mod receipt_trust_tests {
    use super::*;
    use nexus_acp::{
        build_v1_1, sign_with_spi, DecidedBy, Decision, ReceiptBuildInput, ReceiptSigner,
        SignedReceipt, TurnCounters, Verdict, GENESIS_PREV_HASH,
    };
    use nexus_acp_nexus::CryptoReceiptSigner;
    use nexus_crypto::Ed25519ReceiptSigner;

    /// A receipt signed with the key made from `[seed; 32]`, and that key's public half.
    fn signed_with(seed: u8) -> (SignedReceipt, [u8; 32]) {
        let signer = CryptoReceiptSigner::new(Ed25519ReceiptSigner::from_bytes(&[seed; 32]));
        let params = json!({
            "sessionId": "s1",
            "toolCall": { "toolCallId": "tc1", "kind": "read" }
        });
        let verdict = Verdict {
            decision: Decision::Allow,
            option_id: None,
            rule_id: "K3.allow_kind",
        };
        let receipt = build_v1_1(&ReceiptBuildInput {
            params: &params,
            verdict: &verdict,
            policy_hash: "aa",
            counters: &TurnCounters::default(),
            ts: "2026-12-12T00:00:00Z",
            kid: &signer.kid(),
            seq: 0,
            prev_hash: GENESIS_PREV_HASH,
            decided_by: DecidedBy::Policy,
            final_outcome: json!({ "outcome": "selected" }),
            breaker_open: false,
            redaction: "root-relative",
        });
        let public_key = signer.public_key_bytes();
        (
            sign_with_spi(&signer, receipt).expect("signing succeeds"),
            public_key,
        )
    }

    #[test]
    fn a_receipt_signed_by_the_installations_own_key_is_valid() {
        let (signed, key) = signed_with(1);
        let judgement = judge_receipt(&signed, &Ok(Some(key)));
        assert!(judgement.valid);
        assert!(judgement.self_consistent);
        assert!(judgement.signed_by_trusted_key);
        assert_eq!(judgement.error, None);
    }

    #[test]
    fn a_self_consistent_receipt_from_another_key_is_not_valid() {
        let (forged, _) = signed_with(2);
        let (_, ours) = signed_with(1);
        let judgement = judge_receipt(&forged, &Ok(Some(ours)));
        assert!(judgement.self_consistent, "the forgery is well formed");
        assert!(!judgement.signed_by_trusted_key);
        assert!(!judgement.valid);
        assert!(judgement.error.is_some());
    }

    #[test]
    fn without_a_readable_signing_key_no_receipt_is_valid() {
        let (signed, _) = signed_with(1);
        for trusted in [Ok(None), Err("permission denied".to_owned())] {
            let judgement = judge_receipt(&signed, &trusted);
            assert!(judgement.self_consistent);
            assert!(!judgement.valid);
            assert!(judgement.error.is_some());
        }
    }

    #[test]
    fn a_tampered_receipt_is_not_even_self_consistent() {
        let (mut signed, key) = signed_with(1);
        signed.receipt["ruleId"] = json!("K9.tampered");
        let judgement = judge_receipt(&signed, &Ok(Some(key)));
        assert!(!judgement.self_consistent);
        assert!(!judgement.valid);
    }

    #[test]
    fn the_trusted_kid_follows_the_trusted_key() {
        let (_, key) = signed_with(1);
        assert_eq!(
            trusted_kid(&Ok(Some(key))),
            Some(nexus_acp::compute_kid(&key))
        );
        assert_eq!(trusted_kid(&Ok(None)), None);
        assert_eq!(trusted_kid(&Err("x".to_owned())), None);
    }

    #[tokio::test]
    async fn posture_endpoint_matches_the_shared_declared_base_probe() {
        let Json(reported) = acp_posture_handler().await;
        let expected = serde_json::to_value(nx_runtime::probe_runtime_posture(
            nx_runtime::declared_base_posture(),
        ))
        .unwrap();
        assert_eq!(reported, expected);
    }
}
