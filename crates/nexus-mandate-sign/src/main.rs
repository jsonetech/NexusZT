//! HTTP ceremony service for mandate minting (WIRE-10/11).
//! `axum`/`tokio` live here ONLY — never inside `nx-mandate` (G11).
//!
//! Security rules:
//! - Strict JSON parsing (`deny_unknown_fields`) on every endpoint.
//! - Signing endpoints NEVER accept public keys (WIRE-10).
//! - Registration (`/v1/credentials/register/*`) is separated from signing.
//! - Scopes (`mandate.register`, `mandate.sign`) come from middleware/auth
//!   headers/mTLS, NEVER from the JSON body.

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::post,
    Json, Router,
};
use nx_effects::mandate::Mandate;
use nx_mandate::{
    ceremony::Ceremony,
    policy,
    service::{MintInput, Service},
    Code, Denial,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Pending registration challenge (registration path only, separate from signing).
#[derive(Clone, Debug)]
pub struct RegChallenge {
    pub originator: String,
    pub challenge: [u8; 32],
    pub expires_ms: u64,
    pub used: bool,
}

/// Shared application state for the mandate signing HTTP server.
#[derive(Clone, Debug)]
pub struct App {
    pub service: Arc<Mutex<Service>>,
    /// Registration challenges stored outside the signing path (WIRE-10).
    pub reg_challenges: Arc<Mutex<HashMap<String, RegChallenge>>>,
}

impl App {
    /// Creates an `App` wrapping a configured `nx_mandate::service::Service`.
    pub fn new(service: Service) -> Self {
        Self {
            service: Arc::new(Mutex::new(service)),
            reg_challenges: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}

/// Builds the axum router for mandate ceremonies and credential registration.
pub fn router(app: App) -> Router {
    Router::new()
        .route("/v1/mandates/ceremonies", post(create_ceremony))
        .route("/v1/mandates/ceremonies/{id}/assert", post(assert_and_mint))
        .route("/v1/mandates/{id}/revoke", post(revoke))
        .route("/v1/credentials/register/options", post(reg_options))
        .route("/v1/credentials/register/verify", post(reg_verify))
        .with_state(app)
}

#[tokio::main]
async fn main() {
    // Fail-closed startup: refuse to run without real custody/signer/ACP wiring.
    let bind = std::env::var("NX_MANDATE_BIND").unwrap_or_else(|_| "127.0.0.1:3000".to_string());
    eprintln!(
        "nexus-mandate-sign: refusing to start without configured Service (custody, DoubleSigner, AssertionCrypto, ACP sealer, CredentialRegistry); bind={bind}"
    );
    std::process::exit(1);
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CreateCeremonyReq {
    mandate: Mandate,
    #[serde(default)]
    high_consequence: bool,
    #[serde(default)]
    shown_context_hash: Option<String>,
    #[serde(default = "default_ttl_ms")]
    ttl_ms: u64,
}

fn default_ttl_ms() -> u64 {
    120_000
}

#[derive(Debug, Serialize)]
struct CreateCeremonyResp {
    ceremony_id: String,
    mandate_id: String,
    mandate_hash: String,
    challenge_hex: String,
    expires_ms: u64,
    rp_id: String,
    high_consequence: bool,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct AssertReq {
    mandate: Mandate,
    credential_id_hex: String,
    client_data_json_hex: String,
    authenticator_data_hex: String,
    signature_hex: String,
    #[serde(default)]
    shown_context_hash: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RevokeReq {
    reason: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RegOptionsReq {
    originator: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RegVerifyReq {
    challenge_id: String,
    #[allow(dead_code)]
    attestation_object_hex: String,
}

fn denial_response(denial: Denial) -> (StatusCode, Json<serde_json::Value>) {
    let status = match denial.code {
        Code::Usage | Code::Format => StatusCode::BAD_REQUEST,
        Code::Policy => StatusCode::FORBIDDEN,
        Code::ConflictState => StatusCode::CONFLICT,
        Code::Crypto => StatusCode::UNAUTHORIZED,
        Code::SealFailed => StatusCode::SERVICE_UNAVAILABLE,
        _ => StatusCode::INTERNAL_SERVER_ERROR,
    };
    (
        status,
        Json(json!({
            "error": {
                "code": format!("{:?}", denial.code),
                "exit": denial.exit as i32,
                "reason": denial.reason,
                "remediation": denial.remediation,
            }
        })),
    )
}

fn random_bytes<const N: usize>() -> Result<[u8; N], Denial> {
    let mut out = [0u8; N];
    getrandom::getrandom(&mut out).map_err(|_| {
        Denial::new(
            Code::Crypto,
            "OS CSPRNG unavailable",
            "check platform entropy source",
        )
    })?;
    Ok(out)
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn hex_decode(s: &str) -> Result<Vec<u8>, Denial> {
    if !s.len().is_multiple_of(2) {
        return Err(Denial::new(
            Code::Format,
            "hex string must have even length",
            "send valid hex encoding",
        ));
    }
    let mut out = Vec::with_capacity(s.len() / 2);
    for pair in s.as_bytes().chunks_exact(2) {
        let hi = (pair[0] as char)
            .to_digit(16)
            .ok_or_else(|| Denial::new(Code::Format, "invalid hex character", "use 0-9a-f"))?
            as u8;
        let lo = (pair[1] as char)
            .to_digit(16)
            .ok_or_else(|| Denial::new(Code::Format, "invalid hex character", "use 0-9a-f"))?
            as u8;
        out.push((hi << 4) | lo);
    }
    Ok(out)
}

async fn create_ceremony(
    State(app): State<App>,
    Json(req): Json<CreateCeremonyReq>,
) -> impl IntoResponse {
    if req.ttl_ms == 0 || req.ttl_ms > 600_000 {
        return denial_response(Denial::new(
            Code::Usage,
            "ttl_ms out of range (1..=600000)",
            "set a bounded ceremony TTL",
        ));
    }
    let Ok(nonce) = random_bytes::<16>() else {
        return denial_response(Denial::new(
            Code::Crypto,
            "OS CSPRNG unavailable",
            "retry when entropy is available",
        ));
    };
    let Ok(id_bytes) = random_bytes::<16>() else {
        return denial_response(Denial::new(
            Code::Crypto,
            "OS CSPRNG unavailable",
            "retry when entropy is available",
        ));
    };
    let ceremony_id = format!("cer-{}", hex_encode(&id_bytes));
    let mut svc = match app.service.lock() {
        Ok(g) => g,
        Err(_) => {
            return denial_response(Denial::new(
                Code::SealFailed,
                "service mutex poisoned",
                "restart service",
            ));
        }
    };
    let now = svc.clock.now_ms();
    // Validate policy before creating the ceremony (re-validated again in mint()).
    if let Err(d) = policy::validate(&req.mandate, now, &svc.policy, None) {
        return denial_response(d);
    }
    let canon = req.mandate.canonical_bytes();
    let rp_id = svc.policy.rp_id.clone();
    let per_hour = svc.policy.ceremonies_per_hour_per_originator;
    let cer: Ceremony = match svc.store.create(
        ceremony_id,
        &req.mandate.mandate_id,
        &req.mandate.originator,
        &canon,
        &rp_id,
        now,
        req.ttl_ms,
        per_hour,
        req.high_consequence,
        req.shown_context_hash,
        nonce,
    ) {
        Ok(c) => c,
        Err(d) => return denial_response(d),
    };
    let resp = CreateCeremonyResp {
        ceremony_id: cer.ceremony_id,
        mandate_id: cer.mandate_id,
        mandate_hash: cer.mandate_hash,
        challenge_hex: hex_encode(&cer.challenge),
        expires_ms: cer.expires_ms,
        rp_id,
        high_consequence: cer.high_consequence,
    };
    (StatusCode::CREATED, Json(json!(resp)))
}

async fn assert_and_mint(
    State(app): State<App>,
    Path(ceremony_id): Path<String>,
    Json(req): Json<AssertReq>,
) -> impl IntoResponse {
    let credential_id = match hex_decode(&req.credential_id_hex) {
        Ok(v) => v,
        Err(d) => return denial_response(d),
    };
    let client_data_json = match hex_decode(&req.client_data_json_hex) {
        Ok(v) => v,
        Err(d) => return denial_response(d),
    };
    let authenticator_data = match hex_decode(&req.authenticator_data_hex) {
        Ok(v) => v,
        Err(d) => return denial_response(d),
    };
    let signature = match hex_decode(&req.signature_hex) {
        Ok(v) => v,
        Err(d) => return denial_response(d),
    };
    let mut svc = match app.service.lock() {
        Ok(g) => g,
        Err(_) => {
            return denial_response(Denial::new(
                Code::SealFailed,
                "service mutex poisoned",
                "restart service",
            ));
        }
    };
    let input = MintInput {
        ceremony_id: &ceremony_id,
        mandate: req.mandate,
        credential_id,
        client_data_json,
        authenticator_data,
        signature,
        shown_context_hash: req.shown_context_hash,
        // Never accept quorum_humans from the HTTP request body.
        quorum_humans: None,
    };
    match svc.mint(input) {
        Ok(signed) => (StatusCode::OK, Json(json!(signed))),
        Err(d) => denial_response(d),
    }
}

async fn revoke(
    State(app): State<App>,
    Path(mandate_id): Path<String>,
    Json(req): Json<RevokeReq>,
) -> impl IntoResponse {
    if mandate_id.is_empty() || mandate_id.len() > 64 {
        return denial_response(Denial::new(
            Code::Usage,
            "invalid mandate_id",
            "provide a 1..=64 char mandate_id",
        ));
    }
    let mut svc = match app.service.lock() {
        Ok(g) => g,
        Err(_) => {
            return denial_response(Denial::new(
                Code::SealFailed,
                "service mutex poisoned",
                "restart service",
            ));
        }
    };
    let now = svc.clock.now_ms();
    match svc.sealer.seal(&json!({
        "kind": "mandate_revoked",
        "mandate_id": mandate_id,
        "reason": req.reason,
        "ts": now,
    })) {
        Ok(receipt) => (
            StatusCode::OK,
            Json(json!({ "mandate_id": mandate_id, "status": "revoked", "receipt": receipt })),
        ),
        Err(e) => denial_response(Denial::new(
            Code::SealFailed,
            &format!("failed to seal mandate_revoked: {e}"),
            "check ACP log durability",
        )),
    }
}

async fn reg_options(State(app): State<App>, Json(req): Json<RegOptionsReq>) -> impl IntoResponse {
    if req.originator.is_empty() || req.originator.len() > 128 {
        return denial_response(Denial::new(
            Code::Usage,
            "invalid originator",
            "provide a non-empty originator identifier",
        ));
    }
    let Ok(challenge) = random_bytes::<32>() else {
        return denial_response(Denial::new(
            Code::Crypto,
            "OS CSPRNG unavailable",
            "retry when entropy is available",
        ));
    };
    let Ok(id_bytes) = random_bytes::<16>() else {
        return denial_response(Denial::new(
            Code::Crypto,
            "OS CSPRNG unavailable",
            "retry when entropy is available",
        ));
    };
    let challenge_id = format!("reg-{}", hex_encode(&id_bytes));
    let (rp_id, now) = match app.service.lock() {
        Ok(svc) => (svc.policy.rp_id.clone(), svc.clock.now_ms()),
        Err(_) => {
            return denial_response(Denial::new(
                Code::SealFailed,
                "service mutex poisoned",
                "restart service",
            ));
        }
    };
    let expires_ms = now + 120_000;
    let Ok(mut regs) = app.reg_challenges.lock() else {
        return denial_response(Denial::new(
            Code::SealFailed,
            "registration mutex poisoned",
            "restart service",
        ));
    };
    regs.insert(
        challenge_id.clone(),
        RegChallenge {
            originator: req.originator.clone(),
            challenge,
            expires_ms,
            used: false,
        },
    );
    (
        StatusCode::CREATED,
        Json(json!({
            "challenge_id": challenge_id,
            "rp_id": rp_id,
            "originator": req.originator,
            "challenge_hex": hex_encode(&challenge),
            "expires_ms": expires_ms,
            "pub_key_cred_params": [
                { "type": "public-key", "alg": -7 },
                { "type": "public-key", "alg": -8 }
            ],
        })),
    )
}

async fn reg_verify(State(app): State<App>, Json(req): Json<RegVerifyReq>) -> impl IntoResponse {
    // Consume the registration challenge immediately (single-use).
    let (originator, expires_ms) = {
        let Ok(mut regs) = app.reg_challenges.lock() else {
            return denial_response(Denial::new(
                Code::SealFailed,
                "registration mutex poisoned",
                "restart service",
            ));
        };
        let Some(entry) = regs.get_mut(&req.challenge_id) else {
            return denial_response(Denial::new(
                Code::Usage,
                "unknown registration challenge",
                "call /v1/credentials/register/options first",
            ));
        };
        if entry.used {
            return denial_response(Denial::new(
                Code::ConflictState,
                "registration challenge already consumed",
                "start a new registration ceremony",
            ));
        }
        entry.used = true;
        (entry.originator.clone(), entry.expires_ms)
    };
    let now = match app.service.lock() {
        Ok(svc) => svc.clock.now_ms(),
        Err(_) => {
            return denial_response(Denial::new(
                Code::SealFailed,
                "service mutex poisoned",
                "restart service",
            ));
        }
    };
    if now >= expires_ms {
        return denial_response(Denial::new(
            Code::Policy,
            "registration challenge expired",
            "start a new registration ceremony",
        ));
    }
    // Fail-closed: full WebAuthn attestationObject CBOR verification + AAGUID
    // allowlist + CredentialRegistry persistence requires an attestation port
    // not yet added to nx-mandate. Refuse to enroll unverified keys.
    denial_response(Denial::new(
        Code::Policy,
        &format!(
            "WIRE-10 incomplete: attestation verification port not yet wired for originator '{originator}'"
        ),
        "enroll attested credentials via FileCredentialRegistry::register_attested after external attestation verification",
    ))
}
