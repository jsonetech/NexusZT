//! HTTP ceremony service for mandate minting (WIRE-10/11).
//! `axum`/`tokio` live here ONLY — never inside `nx-mandate` (G11).
//!
//! This binary is the composition root: it wires `RealAcp`,
//! `RealAssertionCrypto`, `RealMandateSigner`, and `FileCredentialRegistry`
//! from `nx-effects-adapters --features real-wiring` while keeping `nx-mandate`
//! pure under gate G11.
//!
//! Security rules:
//! - Strict JSON parsing (`deny_unknown_fields`) on every endpoint.
//! - Signing endpoints NEVER accept public keys (WIRE-10).
//! - Registration (`/v1/credentials/register/*`) is separated from signing.
//! - Fail-closed startup: exits 1 if any required env var or seed file is absent.

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::post,
    Json, Router,
};
use nx_effects::mandate::Mandate;
use nx_effects::ports::SystemClock;
use nx_effects_adapters::acp::AcpSealer;
use nx_effects_adapters::wiring::acp_wiring::RealAcp;
use nx_effects_adapters::wiring::mandate_wiring::{
    FileCredentialRegistry, RealAssertionCrypto, RealMandateSigner,
};
use nx_mandate::{
    attestation::{self, RegistrationCtx, RegistrationInput},
    ceremony::{Ceremony, Store},
    policy::{self, Policy},
    ports::CredentialRegistry,
    service::{MintInput, Service},
    webauthn::AnchoredCredential,
    Code, Denial,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

/// Pending registration challenge (registration path only, separate from signing).
#[derive(Clone, Debug)]
pub struct RegChallenge {
    pub originator: String,
    pub challenge: [u8; 32],
    pub expires_ms: u64,
    pub used: bool,
}

/// Shared registration configuration held outside the signing service.
#[derive(Clone, Debug)]
pub struct RegistrationConfig {
    pub allow_none_attestation: bool,
    pub aaguid_allowlist: Vec<[u8; 16]>,
}

impl Default for RegistrationConfig {
    fn default() -> Self {
        Self {
            allow_none_attestation: false,
            aaguid_allowlist: Vec::new(),
        }
    }
}

/// Handle to register newly attested credentials on the registration path.
/// The signing path only sees `Box<dyn CredentialRegistry>` (no key injection).
pub trait RegistrationSink: std::fmt::Debug + Send {
    fn register_with_receipt(
        &mut self,
        cred: AnchoredCredential,
        sealer: &mut dyn nx_effects::ports::ReceiptSealer,
        now_ms: u64,
    ) -> Result<nx_effects::ports::ReceiptRef, Denial>;
}

/// Wrapper keeping registration access separate from the signing `Service`.
#[derive(Debug)]
struct SharedFileRegistry(Arc<Mutex<FileCredentialRegistry>>);

impl CredentialRegistry for SharedFileRegistry {
    fn get(&self, credential_id: &[u8]) -> Option<AnchoredCredential> {
        self.0.lock().ok()?.get(credential_id)
    }

    fn advance_sign_count(&mut self, credential_id: &[u8], new_count: u32) -> Result<(), Denial> {
        self.0
            .lock()
            .map_err(|_| {
                Denial::new(
                    Code::SealFailed,
                    "credential registry mutex poisoned",
                    "restart service",
                )
            })?
            .advance_sign_count(credential_id, new_count)
    }
}

impl RegistrationSink for SharedFileRegistry {
    fn register_with_receipt(
        &mut self,
        cred: AnchoredCredential,
        sealer: &mut dyn nx_effects::ports::ReceiptSealer,
        now_ms: u64,
    ) -> Result<nx_effects::ports::ReceiptRef, Denial> {
        self.0
            .lock()
            .map_err(|_| {
                Denial::new(
                    Code::SealFailed,
                    "credential registry mutex poisoned",
                    "restart service",
                )
            })?
            .register_attested_with_receipt(cred, sealer, now_ms)
    }
}

/// Shared application state for the mandate signing HTTP server.
#[derive(Clone, Debug)]
pub struct App {
    pub service: Arc<Mutex<Service>>,
    /// Registration challenges stored outside the signing path (WIRE-10).
    pub reg_challenges: Arc<Mutex<HashMap<String, RegChallenge>>>,
    pub reg_config: RegistrationConfig,
    pub reg_sink: Option<Arc<Mutex<dyn RegistrationSink>>>,
}

impl App {
    /// Creates an `App` wrapping a configured `nx_mandate::service::Service`.
    pub fn new(service: Service) -> Self {
        Self {
            service: Arc::new(Mutex::new(service)),
            reg_challenges: Arc::new(Mutex::new(HashMap::new())),
            reg_config: RegistrationConfig::default(),
            reg_sink: None,
        }
    }

    /// Assembles a fail-closed production `App` from environment variables.
    ///
    /// Required env vars:
    /// - `NX_MANDATE_RP_ID`
    /// - `NX_MANDATE_ALLOWED_ORIGINS` (comma-separated)
    /// - `NX_MANDATE_ACP_LOG_PATH`
    /// - `NX_MANDATE_CREDS_PATH`
    /// - `NX_MANDATE_SIGNER_ED_SEED_FILE` (path to 32-byte raw or 64-char hex seed)
    /// - `NX_MANDATE_SIGNER_PQ_SEED_FILE` (path to 32-byte raw or 64-char hex seed)
    /// - `NX_MANDATE_KEY_ID`
    /// - `NX_MANDATE_TENANT`
    ///
    /// Optional env vars:
    /// - `NX_MANDATE_ALLOW_NONE_ATTESTATION` (`"true"` enables `fmt=none`; default `false`)
    /// - `NX_MANDATE_AAGUID_ALLOWLIST_HEX` (comma-separated 32-hex-char AAGUIDs)
    pub fn from_env() -> Result<Self, String> {
        let req = |k: &str| {
            std::env::var(k)
                .ok()
                .filter(|v| !v.trim().is_empty())
                .ok_or_else(|| format!("missing required env var {k}"))
        };
        let rp_id = req("NX_MANDATE_RP_ID")?;
        let allowed_origins: Vec<String> = req("NX_MANDATE_ALLOWED_ORIGINS")?
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        if allowed_origins.is_empty() {
            return Err("NX_MANDATE_ALLOWED_ORIGINS must contain at least one origin".into());
        }
        let acp_path = PathBuf::from(req("NX_MANDATE_ACP_LOG_PATH")?);
        let creds_path = PathBuf::from(req("NX_MANDATE_CREDS_PATH")?);
        let ed_seed = load_seed_32(&req("NX_MANDATE_SIGNER_ED_SEED_FILE")?)?;
        let pq_seed = load_seed_32(&req("NX_MANDATE_SIGNER_PQ_SEED_FILE")?)?;
        let key_id = req("NX_MANDATE_KEY_ID")?;
        let tenant = req("NX_MANDATE_TENANT")?;

        let allow_none_attestation = std::env::var("NX_MANDATE_ALLOW_NONE_ATTESTATION")
            .ok()
            .is_some_and(|v| v.eq_ignore_ascii_case("true"));
        let mut aaguid_allowlist = Vec::new();
        if let Ok(raw) = std::env::var("NX_MANDATE_AAGUID_ALLOWLIST_HEX") {
            for item in raw.split(',').map(str::trim).filter(|s| !s.is_empty()) {
                let bytes = hex_decode(item)
                    .map_err(|_| format!("invalid AAGUID hex in allowlist: len={}", item.len()))?;
                let arr: [u8; 16] = bytes
                    .try_into()
                    .map_err(|_| "each AAGUID allowlist entry must be 16 bytes (32 hex chars)")?;
                aaguid_allowlist.push(arr);
            }
        }

        let acp = RealAcp::open(&acp_path)
            .map_err(|e| format!("failed to open ACP log {}: {e}", acp_path.display()))?;
        let sealer = AcpSealer::new(Box::new(acp), tenant);
        let file_reg = Arc::new(Mutex::new(
            FileCredentialRegistry::open(&creds_path)
                .map_err(|d| format!("failed to open credential registry: {}", d.reason))?,
        ));
        let signer = RealMandateSigner::from_local_seeds(
            ed_seed,
            pq_seed,
            "nexus-mandate-signer-svc",
            "nexus-mandate-sign",
            key_id,
        )
        .map_err(|e| format!("failed to initialize RealMandateSigner: {e}"))?;

        let policy = Policy {
            rp_id,
            allowed_origins,
            ..Policy::default()
        };
        let service = Service {
            policy,
            store: Store::default(),
            creds: Box::new(SharedFileRegistry(file_reg.clone())),
            assertion_crypto: Box::new(RealAssertionCrypto),
            signer: Box::new(signer),
            sealer: Box::new(sealer),
            clock: Box::new(SystemClock),
        };
        Ok(Self {
            service: Arc::new(Mutex::new(service)),
            reg_challenges: Arc::new(Mutex::new(HashMap::new())),
            reg_config: RegistrationConfig {
                allow_none_attestation,
                aaguid_allowlist,
            },
            reg_sink: Some(Arc::new(Mutex::new(SharedFileRegistry(file_reg)))),
        })
    }
}

fn load_seed_32(path: &str) -> Result<[u8; 32], String> {
    let raw = std::fs::read(path).map_err(|e| format!("cannot read seed file '{path}': {e}"))?;
    if raw.len() == 32 {
        let mut out = [0u8; 32];
        out.copy_from_slice(&raw);
        return Ok(out);
    }
    let text = String::from_utf8(raw)
        .map_err(|_| format!("seed file '{path}' must be 32 raw bytes or 64 hex chars"))?;
    let trimmed = text.trim();
    let decoded =
        hex_decode(trimmed).map_err(|_| format!("seed file '{path}' hex decoding failed"))?;
    decoded
        .try_into()
        .map_err(|_| format!("seed file '{path}' must decode to exactly 32 bytes"))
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
    let bind = std::env::var("NX_MANDATE_BIND").unwrap_or_else(|_| "127.0.0.1:3000".to_string());
    let app = match App::from_env() {
        Ok(a) => a,
        Err(err) => {
            eprintln!("nexus-mandate-sign: fail-closed startup rejected: {err}");
            std::process::exit(1);
        }
    };
    let listener = match tokio::net::TcpListener::bind(&bind).await {
        Ok(l) => l,
        Err(err) => {
            eprintln!("nexus-mandate-sign: failed to bind {bind}: {err}");
            std::process::exit(1);
        }
    };
    eprintln!("nexus-mandate-sign: listening on {bind}");
    if let Err(err) = axum::serve(listener, router(app)).await {
        eprintln!("nexus-mandate-sign: server exited with error: {err}");
        std::process::exit(1);
    }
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
    client_data_json_hex: String,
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
    let (originator, expected_challenge, expires_ms) = {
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
        (entry.originator.clone(), entry.challenge, entry.expires_ms)
    };
    let client_data_json = match hex_decode(&req.client_data_json_hex) {
        Ok(v) => v,
        Err(d) => return denial_response(d),
    };
    let attestation_object = match hex_decode(&req.attestation_object_hex) {
        Ok(v) => v,
        Err(d) => return denial_response(d),
    };
    let Some(sink_arc) = app.reg_sink.as_ref() else {
        return denial_response(Denial::new(
            Code::Policy,
            "registration sink not configured",
            "initialize App via App::from_env()",
        ));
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
    let now = svc.clock.now_ms();
    if now >= expires_ms {
        return denial_response(Denial::new(
            Code::Policy,
            "registration challenge expired",
            "start a new registration ceremony",
        ));
    }

    let verified = match attestation::verify_registration(
        &RegistrationInput {
            originator: &originator,
            client_data_json: &client_data_json,
            attestation_object: &attestation_object,
            expected_challenge: &expected_challenge,
        },
        &RegistrationCtx {
            rp_id: &svc.policy.rp_id,
            allowed_origins: &svc.policy.allowed_origins,
            require_uv: svc.policy.require_uv,
            allow_none_attestation: app.reg_config.allow_none_attestation,
            aaguid_allowlist: &app.reg_config.aaguid_allowlist,
            crypto: svc.assertion_crypto.as_ref(),
        },
    ) {
        Ok(v) => v,
        Err(d) => return denial_response(d),
    };

    let cred_id_hex = hex_encode(&verified.credential.credential_id);
    let alg = verified.credential.alg;
    let aaguid_hex = hex_encode(&verified.aaguid);
    let mut sink = match sink_arc.lock() {
        Ok(g) => g,
        Err(_) => {
            return denial_response(Denial::new(
                Code::SealFailed,
                "registration sink mutex poisoned",
                "restart service",
            ));
        }
    };
    match sink.register_with_receipt(verified.credential, svc.sealer.as_mut(), now) {
        Ok(receipt) => (
            StatusCode::CREATED,
            Json(json!({
                "status": "registered",
                "originator": originator,
                "credential_id_hex": cred_id_hex,
                "alg": alg,
                "aaguid_hex": aaguid_hex,
                "fmt": verified.fmt,
                "receipt": receipt,
            })),
        ),
        Err(d) => denial_response(d),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use aws_lc_rs::signature::{Ed25519KeyPair, KeyPair as _};
    use axum::body::{to_bytes, Body};
    use axum::http::Request;
    use nx_effects::capability::BlastRadius;
    use nx_mandate::challenge;
    use nx_mandate::webauthn::{AT, UP, UV};
    use std::sync::atomic::{AtomicU64, Ordering};
    use tower::ServiceExt;

    static TEST_SEQ: AtomicU64 = AtomicU64::new(0);

    #[derive(Debug)]
    struct FixedClock(u64);
    impl nx_effects::ports::Clock for FixedClock {
        fn now_ms(&self) -> u64 {
            self.0
        }
    }

    fn cbor_bytes(out: &mut Vec<u8>, bytes: &[u8]) {
        if bytes.len() <= 23 {
            out.push(0x40 | (bytes.len() as u8));
        } else if bytes.len() <= 255 {
            out.push(0x58);
            out.push(bytes.len() as u8);
        } else {
            out.push(0x59);
            out.extend_from_slice(&(bytes.len() as u16).to_be_bytes());
        }
        out.extend_from_slice(bytes);
    }

    fn cbor_text(out: &mut Vec<u8>, s: &str) {
        let b = s.as_bytes();
        out.push(0x60 | (b.len() as u8));
        out.extend_from_slice(b);
    }

    fn build_app() -> (App, PathBuf) {
        let n = TEST_SEQ.fetch_add(1, Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("nx-mandate-sign-test-{}-{}", std::process::id(), n));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let acp = RealAcp::open(dir.join("acp.jsonl")).unwrap();
        let sealer = AcpSealer::new(Box::new(acp), "t1");
        let file_reg = Arc::new(Mutex::new(
            FileCredentialRegistry::open(dir.join("creds.json")).unwrap(),
        ));
        let signer = RealMandateSigner::from_local_seeds(
            [0x11u8; 32],
            [0x22u8; 32],
            "signer-svc",
            "mandate-sign",
            "K1",
        )
        .unwrap();
        let service = Service {
            policy: Policy {
                min_decision_ms_high: 0,
                ..Policy::default()
            },
            store: Store::default(),
            creds: Box::new(SharedFileRegistry(file_reg.clone())),
            assertion_crypto: Box::new(RealAssertionCrypto),
            signer: Box::new(signer),
            sealer: Box::new(sealer),
            clock: Box::new(FixedClock(1_800_000_000_000)),
        };
        let app = App {
            service: Arc::new(Mutex::new(service)),
            reg_challenges: Arc::new(Mutex::new(HashMap::new())),
            reg_config: RegistrationConfig::default(),
            reg_sink: Some(Arc::new(Mutex::new(SharedFileRegistry(file_reg)))),
        };
        (app, dir)
    }

    async fn post_json(
        app: &Router,
        uri: &str,
        body: serde_json::Value,
    ) -> (StatusCode, serde_json::Value) {
        let resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(uri)
                    .header("content-type", "application/json")
                    .body(Body::from(serde_json::to_vec(&body).unwrap()))
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = resp.status();
        let bytes = to_bytes(resp.into_body(), 1024 * 1024).await.unwrap();
        let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        (status, json)
    }

    #[tokio::test]
    async fn full_registration_ceremony_mint_and_revoke_flow() {
        let (app_state, dir) = build_app();
        let app = router(app_state);

        // 1 · Register Ed25519 authenticator via packed self-attestation.
        let (st, reg_opts) = post_json(
            &app,
            "/v1/credentials/register/options",
            json!({ "originator": "o-alice" }),
        )
        .await;
        assert_eq!(st, StatusCode::CREATED);
        let ch_id = reg_opts["challenge_id"].as_str().unwrap();
        let reg_ch: [u8; 32] = hex_decode(reg_opts["challenge_hex"].as_str().unwrap())
            .unwrap()
            .try_into()
            .unwrap();

        let rng = aws_lc_rs::rand::SystemRandom::new();
        let ed_pkcs8 = Ed25519KeyPair::generate_pkcs8(&rng).unwrap();
        let ed_kp = Ed25519KeyPair::from_pkcs8(ed_pkcs8.as_ref()).unwrap();

        let reg_cd = serde_json::to_vec(&json!({
            "type": "webauthn.create",
            "challenge": challenge::b64url(&reg_ch),
            "origin": "https://localhost"
        }))
        .unwrap();
        let mut auth_data = Vec::new();
        let rp_hash: [u8; 32] = {
            use aws_lc_rs::digest;
            digest::digest(&digest::SHA256, b"localhost")
                .as_ref()
                .try_into()
                .unwrap()
        };
        auth_data.extend_from_slice(&rp_hash);
        auth_data.push(UP | UV | AT);
        auth_data.extend_from_slice(&1u32.to_be_bytes());
        auth_data.extend_from_slice(&[0x07u8; 16]); // aaguid
        let cred_id = b"alice-cred-1";
        auth_data.extend_from_slice(&(cred_id.len() as u16).to_be_bytes());
        auth_data.extend_from_slice(cred_id);
        auth_data.extend_from_slice(&[0xa4, 0x01, 0x01, 0x03, 0x27, 0x20, 0x06, 0x21]);
        cbor_bytes(&mut auth_data, ed_kp.public_key().as_ref());

        let reg_cd_hash = aws_lc_rs::digest::digest(&aws_lc_rs::digest::SHA256, &reg_cd);
        let mut reg_signed = auth_data.clone();
        reg_signed.extend_from_slice(reg_cd_hash.as_ref());
        let reg_sig = ed_kp.sign(&reg_signed);

        let mut att = vec![0xa3];
        cbor_text(&mut att, "fmt");
        cbor_text(&mut att, "packed");
        cbor_text(&mut att, "attStmt");
        att.push(0xa1);
        cbor_text(&mut att, "sig");
        cbor_bytes(&mut att, reg_sig.as_ref());
        cbor_text(&mut att, "authData");
        cbor_bytes(&mut att, &auth_data);

        let (st, reg_done) = post_json(
            &app,
            "/v1/credentials/register/verify",
            json!({
                "challenge_id": ch_id,
                "client_data_json_hex": hex_encode(&reg_cd),
                "attestation_object_hex": hex_encode(&att),
            }),
        )
        .await;
        assert_eq!(st, StatusCode::CREATED, "reg_verify failed: {reg_done}");
        assert_eq!(reg_done["status"], "registered");
        assert!(reg_done["receipt"]["tree_size"].as_u64().unwrap() >= 1);

        // 2 · Create mandate ceremony.
        let mandate = Mandate {
            mandate_id: "mnd-http-1".into(),
            originator: "o-alice".into(),
            outcome_hash: "a".repeat(64),
            tools_allowed: vec!["invoice.draft".into()],
            tools_forbidden: vec![],
            budget_units: 100,
            blast_radius: BlastRadius {
                max_records: 10,
                max_external_calls: 1,
            },
            deadline_ms: 1_800_000_000_000 + 300_000,
            irreversible_preapproved: false,
            sig: String::new(),
        };
        let (st, cer) = post_json(
            &app,
            "/v1/mandates/ceremonies",
            json!({ "mandate": mandate }),
        )
        .await;
        assert_eq!(st, StatusCode::CREATED, "create_ceremony failed: {cer}");
        let cer_id = cer["ceremony_id"].as_str().unwrap();
        let cer_ch: [u8; 32] = hex_decode(cer["challenge_hex"].as_str().unwrap())
            .unwrap()
            .try_into()
            .unwrap();

        // 3 · Assert and mint with real WebAuthn EdDSA + real DoubleSigner.
        let assert_cd = serde_json::to_vec(&json!({
            "type": "webauthn.get",
            "challenge": challenge::b64url(&cer_ch),
            "origin": "https://localhost"
        }))
        .unwrap();
        let mut assert_ad = Vec::new();
        assert_ad.extend_from_slice(&rp_hash);
        assert_ad.push(UP | UV);
        assert_ad.extend_from_slice(&2u32.to_be_bytes());
        let assert_cd_hash = aws_lc_rs::digest::digest(&aws_lc_rs::digest::SHA256, &assert_cd);
        let mut assert_signed = assert_ad.clone();
        assert_signed.extend_from_slice(assert_cd_hash.as_ref());
        let assert_sig = ed_kp.sign(&assert_signed);

        let (st, minted) = post_json(
            &app,
            &format!("/v1/mandates/ceremonies/{cer_id}/assert"),
            json!({
                "mandate": mandate,
                "credential_id_hex": hex_encode(cred_id),
                "client_data_json_hex": hex_encode(&assert_cd),
                "authenticator_data_hex": hex_encode(&assert_ad),
                "signature_hex": hex_encode(assert_sig.as_ref()),
            }),
        )
        .await;
        assert_eq!(st, StatusCode::OK, "assert_and_mint failed: {minted}");
        assert_eq!(minted["signer_key_id"], "K1");
        assert!(
            minted["created_receipt"]["tree_size"].as_u64().unwrap()
                > minted["authorized_receipt"]["tree_size"].as_u64().unwrap()
        );

        // 4 · Revoke mandate.
        let (st, revoked) = post_json(
            &app,
            "/v1/mandates/mnd-http-1/revoke",
            json!({ "reason": "operator rotation" }),
        )
        .await;
        assert_eq!(st, StatusCode::OK, "revoke failed: {revoked}");
        assert_eq!(revoked["status"], "revoked");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
