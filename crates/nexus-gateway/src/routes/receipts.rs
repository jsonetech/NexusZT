//! `POST /v1/acp/receipt` - seal an attestation into the ACP receipt log.
//!
//! This is the NexusZT side of the SAZN trust-layer handoff: an authenticated
//! caller (a tenant session, or the static operator token in legacy mode)
//! declares a closed receipt kind and a payload, and the gateway validates it
//! canonically, signs it with the caller tenant's Ed25519 key and appends it
//! durably to that tenant's hash chain (see [`TenantScope`] for the layout).
//!
//! Three properties are deliberate:
//!
//! 1. **Only integers and strings.** The payload goes through
//!    `canonical_strict`, which rejects floats (`FloatForbidden`): a request
//!    with a float is a 400, never a rounded value.
//! 2. **A closed kind registry.** An unknown `kind_code` is a typed 400
//!    ([`UnknownKind`]), never a guess.
//! 3. **Fail closed.** If the receipt cannot be written, the answer is 503 -
//!    never a 200 without a seal (`AuditFailureMode::Block`).
//!
//! The payload itself is never written to the log in clear: the receipt
//! carries an HMAC commitment and the payload is kept, if at all, in the
//! tenant's encrypted sidecar (see [`crate::payload_store`]).
//!
//! The sealed receipt proves authorship, date and position in the log. It
//! does not prove that the attested fact is true: the caller asserts it.

use std::fmt;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use axum::body::Bytes;
use axum::extract::{Extension, State};
use axum::http::StatusCode;
use axum::Json;
use nexus_acp::hub;
use nexus_acp::policy::Decision;
use nexus_acp::receipt::{compliance_verify, ReceiptKind, UnknownKind};
use nexus_acp::spi::ReceiptSigner as _;
use nexus_acp::spi::TurnCounters;
use nexus_acp::{
    build_v1_2, canonical_strict, is_signed_by, sign_with_spi, verify_receipt_strict, DecidedBy,
    DecisionRef, ReceiptBuildInput, ReceiptStore, ReceiptV12BuildInput, SignedReceipt, Verdict,
};
use nexus_acp_nexus::signing_key;
use nexus_acp_nexus::CryptoReceiptSigner;
use serde::de::{self, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::{json, Map, Value};

use crate::authn::context::AuthContext;
use crate::payload_store::{fresh_salt, payload_commitment, shared};
use crate::receipt_ledger::{seal_serialized, SealPosition};
use crate::tenant_scope::TenantScope;
use crate::AppState;

/// The session every attestation is chained under, inside one tenant's log.
/// The chain namespace is per log: the same session id in two logs names two
/// independent chains.
pub(crate) const ATTESTATION_SESSION: &str = "attestations";

/// Request body of `POST /v1/acp/receipt`.
#[derive(Debug, Deserialize)]
pub struct ReceiptRequest {
    /// Wire code of a [`ReceiptKind`] (see `ReceiptKind::code`).
    pub kind_code: u32,
    /// The attested payload: only integers and strings.
    pub payload: Value,
    /// Optional idempotency key: a retry with the same key and payload returns
    /// the first response instead of sealing a second receipt.
    #[serde(default)]
    pub idempotency_key: Option<String>,
}

/// Why an attestation was not sealed.
#[derive(Debug)]
pub enum AppendError {
    /// The kind code is not registered in this build.
    UnknownKind(UnknownKind),
    /// The kind exists but has a dedicated constructor, not this endpoint.
    NotAttestable(ReceiptKind),
    /// The payload is not canonical (floats, duplicate keys, ...).
    PayloadNotCanonical(String),
    /// The signing key could not be loaded or created.
    Signer(String),
    /// The existing chain could not be recovered; appending would risk it.
    Chain(String),
    /// The receipt could not be signed or written.
    Append(String),
    /// The idempotency key is empty, too long, or not printable ASCII.
    InvalidIdempotencyKey(String),
    /// The idempotency key was already used for a different request.
    IdempotencyConflict,
    /// The seal ledger already holds this sequence: a fork was refused.
    DuplicateSequence {
        /// The sequence that was already sealed.
        seq: u64,
        /// What the database reported.
        detail: String,
    },
    /// The seal ledger (the serialized writer's sidecar) failed.
    Ledger(String),
    /// The tenant scope could not be resolved (an unsafe tenant id).
    Tenant(String),
    /// The encrypted payload sidecar failed.
    Payload(String),
}

impl std::fmt::Display for AppendError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownKind(kind) => write!(formatter, "{kind}"),
            Self::NotAttestable(kind) => write!(
                formatter,
                "receipt kind {kind:?} is emitted by its own flow, not by this endpoint"
            ),
            Self::PayloadNotCanonical(detail) => {
                write!(formatter, "the payload is not canonical: {detail}")
            }
            Self::Signer(detail) => write!(formatter, "the signing key is unavailable: {detail}"),
            Self::Chain(detail) => write!(formatter, "the receipt chain is unreadable: {detail}"),
            Self::Append(detail) => write!(formatter, "the receipt was not sealed: {detail}"),
            Self::InvalidIdempotencyKey(detail) => {
                write!(formatter, "invalid idempotency key: {detail}")
            }
            Self::IdempotencyConflict => write!(
                formatter,
                "the idempotency key was already used for a different request"
            ),
            Self::DuplicateSequence { seq, detail } => write!(
                formatter,
                "the seal ledger already holds sequence {seq} for this log ({detail}); \
                 refusing to write a forked receipt"
            ),
            Self::Ledger(detail) => write!(formatter, "the seal ledger is unavailable: {detail}"),
            Self::Tenant(detail) => write!(formatter, "the tenant scope is unavailable: {detail}"),
            Self::Payload(detail) => {
                write!(formatter, "the payload sidecar is unavailable: {detail}")
            }
        }
    }
}

/// RFC 3339 UTC timestamp for `secs` seconds since the Unix epoch.
fn rfc3339_from_unix(secs: u64) -> String {
    // Civil-from-days (Howard Hinnant's algorithm), proleptic Gregorian.
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rem / 3_600,
        (rem % 3_600) / 60,
        rem % 60
    )
}

fn now_rfc3339() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or(0);
    rfc3339_from_unix(secs)
}

/// Seal one attestation into the legacy/default receipt log under `state_dir`.
///
/// The pre-tenant entry point: it seals into the legacy scope of
/// [`TenantScope`], which is the log the ACP proxy writes and the one
/// `hub::receipt_log_path` names. Tenant callers use
/// [`append_attestation_for_tenant`].
///
/// Returns the public facts of the sealed line: the receipt hash, its leaf
/// index and tree size, the signature and the previous hash it chained to.
///
/// # Errors
///
/// Never returns `Ok` without a durable write; see [`AppendError`].
pub fn append_attestation(
    state_dir: &Path,
    kind_code: u32,
    payload: &Value,
) -> Result<Value, AppendError> {
    append_attestation_with_idempotency(state_dir, kind_code, payload, None)
}

/// Like [`append_attestation`], with an optional idempotency key: sealing the
/// same request twice with the same key returns the first response and does
/// not append a second receipt.
///
/// The key identifies a logical record: it is matched against the kind code
/// and the canonical payload. A key reused for a different request is refused
/// ([`AppendError::IdempotencyConflict`]) instead of sealing a second record.
///
/// # Errors
///
/// Same as [`append_attestation`], plus [`AppendError::InvalidIdempotencyKey`]
/// and [`AppendError::IdempotencyConflict`].
pub fn append_attestation_with_idempotency(
    state_dir: &Path,
    kind_code: u32,
    payload: &Value,
    idempotency_key: Option<&str>,
) -> Result<Value, AppendError> {
    append_attestation_scoped(
        &TenantScope::legacy(state_dir),
        kind_code,
        payload,
        idempotency_key,
        None,
    )
}

/// Seal one attestation into the log of `tenant_id` (the legacy scope when it
/// is `None`), under that tenant's signing key.
///
/// # Errors
///
/// Same as [`append_attestation_with_idempotency`], plus
/// [`AppendError::Tenant`] for a tenant id that is not a safe path component.
pub fn append_attestation_for_tenant(
    state_dir: &Path,
    tenant_id: Option<&str>,
    kind_code: u32,
    payload: &Value,
    idempotency_key: Option<&str>,
) -> Result<Value, AppendError> {
    append_attestation_for_tenant_with_double_signer(
        state_dir,
        tenant_id,
        kind_code,
        payload,
        idempotency_key,
        None,
    )
}

/// Same as [`append_attestation_for_tenant`], optionally attaching an
/// ML-DSA-65 signature slot when `double_signer` is configured.
pub(crate) fn append_attestation_for_tenant_with_double_signer(
    state_dir: &Path,
    tenant_id: Option<&str>,
    kind_code: u32,
    payload: &Value,
    idempotency_key: Option<&str>,
    double_signer: Option<&crate::anchor::double_signer::DoubleSigner>,
) -> Result<Value, AppendError> {
    let scope = TenantScope::from_optional(state_dir, tenant_id)
        .map_err(|error| AppendError::Tenant(error.to_string()))?;
    append_attestation_scoped_with_double_signer(
        &scope,
        kind_code,
        payload,
        idempotency_key,
        None,
        double_signer,
    )
}

/// Seal one attestation into `scope`'s log: validate, commit to the payload,
/// sign with the scope's key and append through the serialized writer.
///
/// The payload never reaches the JSONL in clear. The receipt carries
/// `HMAC-SHA-256(salt, canonical payload)`, and the payload (with its salt) is
/// sealed in the scope's encrypted sidecar in the same serialized section, so
/// a receipt is never reported as sealed without its payload being retained.
///
/// `decision_ref` cites another receipt of the same chain (the v1.2
/// `decisionRef` field): the correction flow uses it to point at the receipt it
/// corrects. It is `None` for an ordinary attestation.
pub(crate) fn append_attestation_scoped(
    scope: &TenantScope,
    kind_code: u32,
    payload: &Value,
    idempotency_key: Option<&str>,
    decision_ref: Option<&DecisionRef>,
) -> Result<Value, AppendError> {
    append_attestation_scoped_with_double_signer(
        scope,
        kind_code,
        payload,
        idempotency_key,
        decision_ref,
        None,
    )
}

pub(crate) fn append_attestation_scoped_with_double_signer(
    scope: &TenantScope,
    kind_code: u32,
    payload: &Value,
    idempotency_key: Option<&str>,
    decision_ref: Option<&DecisionRef>,
    double_signer: Option<&crate::anchor::double_signer::DoubleSigner>,
) -> Result<Value, AppendError> {
    let kind = ReceiptKind::from_code(kind_code).map_err(AppendError::UnknownKind)?;
    match kind {
        ReceiptKind::Decision
        | ReceiptKind::AuditGap
        | ReceiptKind::VerifiedCook
        | ReceiptKind::DomainAttestation
        | ReceiptKind::InventoryEntry
        | ReceiptKind::ProtocolEvent
        | ReceiptKind::HumanOversight
        | ReceiptKind::TestReport
        | ReceiptKind::ChangeEnvelope
        | ReceiptKind::RetentionSeal => {}
        other => return Err(AppendError::NotAttestable(other)),
    }
    // Compliance validation: reject kinds not trusted for any configured regulation.
    // Compliance maps are checked at the gateway level when available; the
    // default (empty) map set means all attested kinds are accepted.
    // Rejects floats and duplicate keys before anything is signed.
    let canonical = canonical_strict(payload)
        .map_err(|error| AppendError::PayloadNotCanonical(error.to_string()))?;
    let idempotency_key = normalize_idempotency_key(idempotency_key)?;
    let request_hash = attestation_request_hash(kind_code, &canonical);

    let signer = signing_key::load_or_create_signer(scope.directory())
        .map(CryptoReceiptSigner::new)
        .map_err(|error| AppendError::Signer(error.to_string()))?;
    let payloads = shared(scope).map_err(|error| AppendError::Payload(error.to_string()))?;
    // One salt per record: it lives only in the encrypted sidecar, so erasing
    // the payload makes the commitment unverifiable against a guess.
    let salt = fresh_salt();
    let commitment = payload_commitment(&salt, &canonical);

    let outcome = seal_serialized(
        scope.log_path(),
        ATTESTATION_SESSION,
        idempotency_key.as_deref(),
        &request_hash,
        |position| {
            let (signed, response) = build_attestation(
                &signer,
                kind,
                kind_code,
                &commitment,
                position,
                decision_ref,
                double_signer,
            )?;
            // Inside the serialized section: if the payload cannot be
            // retained, the seal fails before the receipt is appended.
            payloads
                .store(&signed.payload_sha256, &salt, &canonical)
                .map_err(|error| AppendError::Payload(error.to_string()))?;
            Ok((signed, response))
        },
    )?;
    if outcome.replayed {
        tracing::debug!(
            idempotency_key = idempotency_key.as_deref().unwrap_or(""),
            "returned the stored response of an earlier seal"
        );
    } else if let Some(tree_size) = outcome.response.get("treeSize").and_then(Value::as_u64) {
        crate::counter_reporter::notify_sealed(&signer, tree_size);
    }
    Ok(outcome.response)
}

/// Builds and signs the receipt for the reserved chain position, returning it
/// with the public response of the seal.
///
/// `commitment` is the HMAC of the canonical payload: the receipt records it
/// instead of the payload, for every kind, so `redaction: "hash-only"` is
/// truthful even for an `AuditGap`, whose declaration is payload too (the
/// details stay readable through the encrypted sidecar).
fn build_attestation(
    signer: &CryptoReceiptSigner,
    kind: ReceiptKind,
    kind_code: u32,
    commitment: &str,
    position: &SealPosition<'_>,
    decision_ref: Option<&DecisionRef>,
    double_signer: Option<&crate::anchor::double_signer::DoubleSigner>,
) -> Result<(SignedReceipt, Value), AppendError> {
    let ts = now_rfc3339();
    let kid = signer.kid();
    let params = json!({
        "sessionId": ATTESTATION_SESSION,
        "toolCall": { "toolCallId": format!("attestation-{}", position.seq), "kind": "attestation" },
    });
    let verdict = Verdict {
        decision: Decision::Allow,
        option_id: None,
        rule_id: "V0.sealed_attestation",
    };
    let receipt = build_v1_2(&ReceiptV12BuildInput {
        base: ReceiptBuildInput {
            params: &params,
            verdict: &verdict,
            policy_hash: "attestation",
            counters: &TurnCounters::default(),
            ts: &ts,
            kid: &kid,
            seq: position.seq,
            prev_hash: position.prev_hash,
            decided_by: DecidedBy::Protocol,
            final_outcome: json!({
                "attestationCommitment": commitment,
                "commitmentAlg": "HMAC-SHA-256",
                "kindCode": kind_code,
            }),
            breaker_open: false,
            redaction: "hash-only",
        },
        kind,
        decision_ref,
        posture_ref: None,
        // An audit gap declares a discontinuity; what it lost is payload too,
        // so it is only committed here and stays in the encrypted sidecar.
        gap: (kind == ReceiptKind::AuditGap).then(|| {
            json!({
                "attestationCommitment": commitment,
                "commitmentAlg": "HMAC-SHA-256",
            })
        }),
    });
    let mut signed =
        sign_with_spi(signer, receipt).map_err(|error| AppendError::Append(error.to_string()))?;
    let signing_algorithms: Vec<&str> = if let Some(ds) = double_signer {
        let digest_bytes = nexus_acp::receipt::decode_hex(&signed.payload_sha256)
            .map_err(|error| AppendError::Append(error.to_string()))?;
        let digest: [u8; 32] = digest_bytes
            .try_into()
            .map_err(|_| AppendError::Append("payload_sha256 is not 32 bytes".to_owned()))?;
        let now_unix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        let slots = ds
            .sign_digest(&digest, now_unix)
            .map_err(|error| AppendError::Signer(format!("double signer failed: {error}")))?;
        signed.signature_slots = Some(slots);
        ds.signing_algorithms().to_vec()
    } else {
        vec!["ed25519"]
    };
    let tree_size = position.line_count + 1;
    let response = json!({
        "receiptId": signed.payload_sha256,
        "leafIndex": position.line_count,
        "treeSize": tree_size,
        "signature": signed.signature_hex,
        "signingAlgorithms": signing_algorithms,
        "prevHash": position.prev_hash,
        "kid": signed.kid,
        "kind": kind.code(),
        "commitment": commitment,
        "proves": "authorship, date and position in the log, not the truth of the attested fact",
    });
    Ok((signed, response))
}

/// Maximum length of an idempotency key.
const MAX_IDEMPOTENCY_KEY_LEN: usize = 128;

/// Accepts an absent key, or a short printable-ASCII token; refuses anything
/// else before it reaches the ledger.
fn normalize_idempotency_key(key: Option<&str>) -> Result<Option<String>, AppendError> {
    let Some(key) = key else { return Ok(None) };
    if key.is_empty()
        || key.len() > MAX_IDEMPOTENCY_KEY_LEN
        || !key.chars().all(|c| c.is_ascii_graphic())
    {
        return Err(AppendError::InvalidIdempotencyKey(format!(
            "the key must be 1..={MAX_IDEMPOTENCY_KEY_LEN} printable ASCII characters"
        )));
    }
    Ok(Some(key.to_owned()))
}

/// Fingerprint of the logical request behind an idempotency key: the kind code
/// plus the canonical payload, so a retry of the same record matches and a
/// different record under the same key does not.
///
/// It is a local idempotency fingerprint kept in the seal ledger, not a
/// commitment: the permanent receipt carries the salted HMAC instead.
fn attestation_request_hash(kind_code: u32, canonical_payload: &[u8]) -> String {
    let mut material = Vec::with_capacity(4 + canonical_payload.len());
    material.extend_from_slice(&kind_code.to_be_bytes());
    material.extend_from_slice(canonical_payload);
    nexus_acp::sha256_hex(&material)
}

/// A JSON value that refuses duplicate object keys at any nesting level.
///
/// `serde_json::Value` keeps the last of two equal keys, so a body like
/// `{"a":1,"a":2}` would be signed as `{"a":2}`: the caller could not tell what
/// was sealed. This wrapper walks the document with serde_json's own
/// deserializer and fails on the second occurrence of a key, before anything
/// is signed.
struct StrictValue(Value);

impl<'de> Deserialize<'de> for StrictValue {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(StrictVisitor)
    }
}

struct StrictVisitor;

impl<'de> Visitor<'de> for StrictVisitor {
    type Value = StrictValue;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a JSON document without duplicate object keys")
    }

    fn visit_bool<E: de::Error>(self, value: bool) -> Result<Self::Value, E> {
        Ok(StrictValue(Value::Bool(value)))
    }

    fn visit_i64<E: de::Error>(self, value: i64) -> Result<Self::Value, E> {
        Ok(StrictValue(Value::from(value)))
    }

    fn visit_u64<E: de::Error>(self, value: u64) -> Result<Self::Value, E> {
        Ok(StrictValue(Value::from(value)))
    }

    fn visit_f64<E: de::Error>(self, value: f64) -> Result<Self::Value, E> {
        Ok(StrictValue(Value::from(value)))
    }

    fn visit_str<E: de::Error>(self, value: &str) -> Result<Self::Value, E> {
        Ok(StrictValue(Value::from(value)))
    }

    fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
        Ok(StrictValue(Value::Null))
    }

    fn visit_none<E: de::Error>(self) -> Result<Self::Value, E> {
        Ok(StrictValue(Value::Null))
    }

    fn visit_some<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        StrictValue::deserialize(deserializer)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut access: A) -> Result<Self::Value, A::Error> {
        let mut items = Vec::new();
        while let Some(item) = access.next_element::<StrictValue>()? {
            items.push(item.0);
        }
        Ok(StrictValue(Value::Array(items)))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut access: A) -> Result<Self::Value, A::Error> {
        let mut map = Map::new();
        while let Some(key) = access.next_key::<String>()? {
            if map.contains_key(&key) {
                return Err(de::Error::custom(format!("duplicate key: {key:?}")));
            }
            let value: StrictValue = access.next_value()?;
            map.insert(key, value.0);
        }
        Ok(StrictValue(Value::Object(map)))
    }
}

/// Parses the raw request body: valid UTF-8 JSON, no trailing data, and no
/// duplicate object key at any level.
fn parse_receipt_request(body: &[u8]) -> Result<ReceiptRequest, String> {
    parse_strict_body(body)
}

/// Parses a raw request body as strict JSON: valid UTF-8, no trailing data and
/// no duplicate object key at any level, then the typed shape.
pub(crate) fn parse_strict_body<T: serde::de::DeserializeOwned>(body: &[u8]) -> Result<T, String> {
    let text = std::str::from_utf8(body).map_err(|_| "the body is not UTF-8".to_owned())?;
    let mut deserializer = serde_json::Deserializer::from_str(text);
    let strict = StrictValue::deserialize(&mut deserializer).map_err(|error| error.to_string())?;
    deserializer.end().map_err(|error| error.to_string())?;
    serde_json::from_value::<T>(strict.0).map_err(|error| error.to_string())
}

/// The HTTP answer for a failed attestation append, shared by every sealing
/// route so the same failure reads the same everywhere.
pub(crate) fn append_error_response(error: AppendError) -> (StatusCode, Json<Value>) {
    match error {
        error @ (AppendError::UnknownKind(_)
        | AppendError::NotAttestable(_)
        | AppendError::PayloadNotCanonical(_)
        | AppendError::InvalidIdempotencyKey(_)) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "invalid_request", "detail": error.to_string() })),
        ),
        error @ AppendError::IdempotencyConflict => (
            StatusCode::CONFLICT,
            Json(json!({ "error": "idempotency_conflict", "detail": error.to_string() })),
        ),
        error => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": "audit_record_failed", "detail": error.to_string() })),
        ),
    }
}

/// `POST /v1/acp/receipt` - seal an attestation, or fail closed.
///
/// The body is read as raw bytes instead of through [`axum::Json`], so a
/// duplicate key is refused before signing ([`parse_receipt_request`]).
///
/// The log and the signing key are the session tenant's; a request carrying
/// only the static operator token (no session) seals into the legacy/default
/// scope, exactly where the pre-tenant log lives.
pub async fn post_receipt(
    State(state): State<AppState>,
    session: Option<Extension<AuthContext>>,
    body: Bytes,
) -> (StatusCode, Json<Value>) {
    let request = match parse_receipt_request(&body) {
        Ok(request) => request,
        Err(detail) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": "invalid_request", "detail": detail })),
            )
        }
    };
    let tenant = session
        .as_ref()
        .map(|Extension(context)| context.tenant_id.as_str());
    // Compliance validation: reject kinds not trusted for any configured regulation.
    let kind = match ReceiptKind::from_code(request.kind_code) {
        Ok(kind) => kind,
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({
                    "error": "invalid_kind",
                    "detail": format!("unknown kind code {}", request.kind_code),
                })),
            );
        }
    };
    if !state.compliance_maps.is_empty() && compliance_verify(kind, &state.compliance_maps).is_err()
    {
        return (
            StatusCode::FORBIDDEN,
            Json(json!({ "error": "kind_not_trusted_for_compliance" })),
        );
    }
    match append_attestation_for_tenant_with_double_signer(
        &hub::default_state_dir(),
        tenant,
        request.kind_code,
        &request.payload,
        request.idempotency_key.as_deref(),
        state.double_signer.as_deref(),
    ) {
        Ok(response) => (StatusCode::OK, Json(response)),
        Err(error) => append_error_response(error),
    }
}

/// `GET /v1/acp/receipts` - the caller's own receipt log, newest first.
///
/// The log is resolved from the session's tenant and from nothing the request
/// can name: there is no tenant parameter, so one tenant cannot ask for
/// another's log. The payloads are not in the log (only their commitments
/// are), so this read cannot disclose one.
/// Derives normalized signing algorithm labels and compact signature slot
/// metadata from a [`SignedReceipt`] for list/audit HTTP responses.
pub(crate) fn signature_metadata(signed: &SignedReceipt) -> (Vec<&'static str>, Vec<Value>) {
    let Some(slots) = signed.signature_slots.as_deref() else {
        return (vec!["ed25519"], Vec::new());
    };
    if slots.is_empty() {
        return (vec!["ed25519"], Vec::new());
    }
    let mut algs = Vec::with_capacity(slots.len());
    let mut meta = Vec::with_capacity(slots.len());
    for slot in slots {
        let label = match slot.algorithm() {
            Ok(nexus_acp::verify_policy::AlgorithmId::Ed25519) => "ed25519",
            Ok(nexus_acp::verify_policy::AlgorithmId::MlDsa44) => "ml-dsa-44",
            Ok(nexus_acp::verify_policy::AlgorithmId::MlDsa65) => "ml-dsa-65",
            Ok(nexus_acp::verify_policy::AlgorithmId::MlDsa87) => "ml-dsa-87",
            Err(_) => "unknown",
        };
        if !algs.contains(&label) {
            algs.push(label);
        }
        meta.push(json!({
            "alg": label,
            "algCode": slot.alg,
            "keyId": nexus_acp::encode_hex(&slot.key_id),
            "signedAt": slot.signed_at,
            "byteLen": slot.bytes.len(),
        }));
    }
    (algs, meta)
}

pub async fn list_receipts(
    Extension(context): Extension<AuthContext>,
) -> (StatusCode, Json<Value>) {
    let state_dir = hub::default_state_dir();
    let scope = match TenantScope::for_tenant(&state_dir, &context.tenant_id) {
        Ok(scope) => scope,
        Err(error) => {
            return (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({ "error": "tenant_scope_unavailable", "detail": error.to_string() })),
            )
        }
    };
    let trusted: Result<Option<[u8; 32]>, String> =
        signing_key::trusted_public_key(scope.directory()).map_err(|error| error.to_string());
    match ReceiptStore::new(scope.log_path()).read_recent(50) {
        Ok(items) => {
            let entries: Vec<Value> = items
                .into_iter()
                .map(|signed| {
                    let consistency = verify_receipt_strict(&signed, None);
                    let signed_by_trusted =
                        matches!(&trusted, Ok(Some(key)) if is_signed_by(&signed, key));
                    let error = match (&consistency, &trusted) {
                        (Err(err), _) => Some(err.to_string()),
                        (Ok(()), Ok(Some(_))) if signed_by_trusted => None,
                        (Ok(()), Ok(Some(_))) => {
                            Some("signed by a key other than this tenant's signing key".to_owned())
                        }
                        (Ok(()), Ok(None)) => {
                            Some("no signing key exists yet for this tenant".to_owned())
                        }
                        (Ok(()), Err(problem)) => {
                            Some(format!("the signing key cannot be read: {problem}"))
                        }
                    };
                    let (signing_algorithms, signature_slots) = signature_metadata(&signed);
                    json!({
                        "valid": consistency.is_ok() && signed_by_trusted,
                        "selfConsistent": consistency.is_ok(),
                        "signedByTrustedKey": signed_by_trusted,
                        "error": error,
                        "kid": signed.kid,
                        "alg": signed.alg,
                        "signingAlgorithms": signing_algorithms,
                        "signatureSlots": signature_slots,
                        "payloadSha256": signed.payload_sha256,
                        "receipt": signed.receipt,
                    })
                })
                .collect();
            (
                StatusCode::OK,
                Json(json!({
                    "tenant": context.tenant_id,
                    "scope": "tenant",
                    "count": entries.len(),
                    "receipts": entries,
                })),
            )
        }
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": "receipt_log_unreadable", "detail": error.to_string() })),
        ),
    }
}

#[cfg(test)]
mod tests {
    use nexus_acp::{ReceiptStore, GENESIS_PREV_HASH};

    use super::*;
    use crate::payload_store::PayloadStore;

    fn scratch(label: &str) -> std::path::PathBuf {
        let dir =
            std::env::temp_dir().join(format!("nexus-attestation-{label}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create scratch dir");
        dir
    }

    #[test]
    fn rfc3339_matches_known_instants() {
        assert_eq!(rfc3339_from_unix(0), "1970-01-01T00:00:00Z");
        assert_eq!(rfc3339_from_unix(1_767_225_600), "2026-01-01T00:00:00Z");
        assert_eq!(rfc3339_from_unix(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(rfc3339_from_unix(4_102_444_800), "2100-01-01T00:00:00Z");
    }

    #[test]
    fn a_duplicate_key_is_refused_at_any_level() {
        for body in [
            r#"{"kind_code":6,"kind_code":6,"payload":{}}"#,
            r#"{"kind_code":6,"payload":{"a":1,"a":2}}"#,
            r#"{"kind_code":6,"payload":{"a":[{"b":1,"b":2}]}}"#,
        ] {
            let error = parse_receipt_request(body.as_bytes()).expect_err(body);
            assert!(error.contains("duplicate key"), "{body}: {error}");
        }
        let parsed =
            parse_receipt_request(br#"{"kind_code":6,"payload":{"a":1,"b":[true,null,"x"]}}"#)
                .expect("a body without duplicates parses");
        assert_eq!(parsed.kind_code, 6);
        assert_eq!(parsed.payload, json!({"a": 1, "b": [true, null, "x"]}));
    }

    #[test]
    fn malformed_trailing_or_misshaped_json_is_refused() {
        for body in ["", "{", r#"{"kind_code":6,"payload":{}} trailing"#] {
            assert!(parse_receipt_request(body.as_bytes()).is_err(), "{body:?}");
        }
        // Missing fields are a shape error, not a panic.
        assert!(parse_receipt_request(br#"{"payload":{}}"#).is_err());
        assert!(parse_receipt_request(br#"{"kind_code":"six","payload":{}}"#).is_err());
        // Not UTF-8.
        assert!(parse_receipt_request(&[0xff, 0xfe]).is_err());
    }

    #[test]
    fn an_attestation_is_sealed_and_chained() {
        let dir = scratch("chain");
        let first = append_attestation(&dir, ReceiptKind::Decision.code(), &json!({"cooks": 2}))
            .expect("first attestation");
        assert_eq!(first["treeSize"], 1);
        assert_eq!(first["leafIndex"], 0);
        assert_eq!(first["prevHash"], GENESIS_PREV_HASH);

        let second = append_attestation(&dir, ReceiptKind::Decision.code(), &json!({"cooks": 3}))
            .expect("second attestation");
        assert_eq!(second["treeSize"], 2);
        assert_eq!(second["prevHash"], first["receiptId"]);
        assert_eq!(
            second["prevHash"].as_str(),
            Some(first["receiptId"].as_str().unwrap_or(""))
        );

        let store = ReceiptStore::new(hub::receipt_log_path(&dir));
        let recovery = store.recover_chains().expect("the log still recovers");
        let (next, terminal) = recovery.chains.get(ATTESTATION_SESSION).expect("chain");
        assert_eq!(*next, 2);
        assert_eq!(Some(terminal.as_str()), second["receiptId"].as_str());
    }

    #[test]
    fn the_same_idempotency_key_seals_one_receipt() {
        let dir = scratch("idempotent");
        let payload = json!({"cooks": 2});
        let key = Some("seal-1");
        let first =
            append_attestation_with_idempotency(&dir, ReceiptKind::Decision.code(), &payload, key)
                .expect("first seal");
        let second =
            append_attestation_with_idempotency(&dir, ReceiptKind::Decision.code(), &payload, key)
                .expect("replay");
        assert_eq!(first, second, "a replay returns the original response");
        let store = ReceiptStore::new(hub::receipt_log_path(&dir));
        assert_eq!(
            store.read_recent(10).expect("read back").len(),
            1,
            "the replay must not append a second receipt"
        );
    }

    #[test]
    fn a_reused_key_with_a_different_payload_is_refused() {
        let dir = scratch("idempotent-conflict");
        let key = Some("seal-1");
        append_attestation_with_idempotency(
            &dir,
            ReceiptKind::Decision.code(),
            &json!({"cooks": 2}),
            key,
        )
        .expect("first seal");
        let err = append_attestation_with_idempotency(
            &dir,
            ReceiptKind::Decision.code(),
            &json!({"cooks": 3}),
            key,
        )
        .expect_err("a different record under the same key");
        assert!(
            matches!(err, AppendError::IdempotencyConflict),
            "unexpected: {err}"
        );
        let store = ReceiptStore::new(hub::receipt_log_path(&dir));
        assert_eq!(store.read_recent(10).expect("read back").len(), 1);
    }

    #[test]
    fn malformed_idempotency_keys_are_refused() {
        let dir = scratch("idempotent-key");
        let too_long = "x".repeat(MAX_IDEMPOTENCY_KEY_LEN + 1);
        for key in ["", "with space", too_long.as_str()] {
            let err = append_attestation_with_idempotency(
                &dir,
                ReceiptKind::Decision.code(),
                &json!({}),
                Some(key),
            )
            .expect_err(key);
            assert!(
                matches!(err, AppendError::InvalidIdempotencyKey(_)),
                "{key:?}: {err}"
            );
        }
    }

    #[test]
    fn an_unknown_kind_is_refused() {
        let dir = scratch("unknown");
        assert!(matches!(
            append_attestation(&dir, 99, &json!({})),
            Err(AppendError::UnknownKind(UnknownKind(99)))
        ));
    }

    #[test]
    fn a_float_payload_is_refused() {
        let dir = scratch("float");
        assert!(matches!(
            append_attestation(&dir, ReceiptKind::Decision.code(), &json!({"rating": 4.2})),
            Err(AppendError::PayloadNotCanonical(_))
        ));
    }

    #[test]
    fn kinds_with_their_own_flow_are_refused() {
        let dir = scratch("posture");
        assert!(matches!(
            append_attestation(&dir, ReceiptKind::Posture.code(), &json!({})),
            Err(AppendError::NotAttestable(ReceiptKind::Posture))
        ));
    }

    #[test]
    fn a_domain_attestation_is_sealed_with_its_kind() {
        let dir = scratch("domain-attestation");
        let sealed = append_attestation(
            &dir,
            ReceiptKind::DomainAttestation.code(),
            &json!({"milli_celsius": 4, "sensor_id": "probe-1"}),
        )
        .expect("a domain attestation seals");
        assert_eq!(sealed["kind"], ReceiptKind::DomainAttestation.code());
        assert_eq!(sealed["treeSize"], 1);

        let store = ReceiptStore::new(hub::receipt_log_path(&dir));
        let recent = store.read_recent(1).expect("read back");
        assert_eq!(recent[0].receipt["kind"], "domain_attestation");
        assert_eq!(recent[0].receipt["finalOutcome"]["kindCode"], 7);
        let recovery = store.recover_chains().expect("the chain recovers");
        let (next, _) = recovery.chains.get(ATTESTATION_SESSION).expect("chain");
        assert_eq!(*next, 1);
    }

    /// A canonical payload for `schema`: every required field carries a value
    /// of its declared type (integers, strings, booleans or the first enum
    /// value - never a float).
    fn canonical_payload_for(schema: &crate::profile::schema::PayloadSchema) -> Value {
        use crate::profile::schema::FieldType;

        let mut payload = Map::new();
        for field in schema.fields.iter().filter(|field| field.required) {
            let value = match field.field_type {
                FieldType::Int => json!(1),
                FieldType::String => json!("sample"),
                FieldType::Bool => json!(true),
                FieldType::Enum => {
                    let first = field
                        .values
                        .as_ref()
                        .and_then(|values| values.first())
                        .expect("an enum field has values");
                    json!(first)
                }
            };
            payload.insert(field.name.clone(), value);
        }
        Value::Object(payload)
    }

    #[test]
    fn the_haccp_profile_schemas_seal_end_to_end() {
        let dir = scratch("haccp-profile");
        let catalog =
            crate::profile::loader::ProfileCatalog::load().expect("the shipped profiles load");
        let haccp = catalog.get("haccp").expect("the haccp profile ships");
        assert_eq!(
            haccp.payload_schemas.len(),
            3,
            "the HACCP v1 profile declares three payload schemas"
        );

        for schema in &haccp.payload_schemas {
            assert_eq!(
                ReceiptKind::from_code(schema.kind_code),
                Ok(ReceiptKind::DomainAttestation),
                "{} must seal as a domain attestation",
                schema.id
            );
            let payload = canonical_payload_for(schema);
            append_attestation(&dir, schema.kind_code, &payload)
                .unwrap_or_else(|error| panic!("{} did not seal: {error}", schema.id));
        }

        let store = ReceiptStore::new(hub::receipt_log_path(&dir));
        let recent = store.read_recent(10).expect("read back");
        assert_eq!(recent.len(), 3, "one receipt per HACCP schema");
        for signed in &recent {
            assert_eq!(signed.receipt["kind"], "domain_attestation");
        }
        let recovery = store.recover_chains().expect("the chain recovers");
        let (next, _) = recovery.chains.get(ATTESTATION_SESSION).expect("chain");
        assert_eq!(*next, 3);
    }

    #[test]
    fn an_audit_gap_commits_to_its_declaration_and_keeps_it_encrypted() {
        let dir = scratch("gap");
        let payload = json!({"lost": 3, "reason": "sink overflow"});
        let sealed =
            append_attestation(&dir, ReceiptKind::AuditGap.code(), &payload).expect("audit gap");
        assert_eq!(sealed["treeSize"], 1);

        let store = ReceiptStore::new(hub::receipt_log_path(&dir));
        let recent = store.read_recent(1).expect("read back");
        let receipt = &recent[0].receipt;
        assert_eq!(receipt["kind"], "audit_gap");
        assert!(
            receipt["gap"]["lost"].is_null(),
            "the declaration is not in clear: {}",
            receipt["gap"]
        );
        let commitment = receipt["gap"]["attestationCommitment"]
            .as_str()
            .expect("the gap carries its commitment");
        assert_eq!(
            receipt["finalOutcome"]["attestationCommitment"].as_str(),
            Some(commitment)
        );

        // The declaration is readable with the tenant data key, and it matches.
        let scope = TenantScope::legacy(&dir);
        let retained = PayloadStore::open(&scope)
            .expect("sidecar")
            .read(&recent[0].payload_sha256)
            .expect("read")
            .expect("retained");
        assert_eq!(
            retained.canonical,
            canonical_strict(&payload).expect("canonical")
        );
        assert_eq!(
            payload_commitment(&retained.salt, &retained.canonical),
            commitment
        );
    }

    /// Every byte of every file below `dir` (log, ledgers, keys, sidecars and
    /// their WAL/SHM files).
    fn persisted_bytes(dir: &Path) -> Vec<u8> {
        let mut all = Vec::new();
        let mut stack = vec![dir.to_path_buf()];
        while let Some(next) = stack.pop() {
            let Ok(entries) = std::fs::read_dir(&next) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                } else if let Ok(mut bytes) = std::fs::read(&path) {
                    all.append(&mut bytes);
                }
            }
        }
        all
    }

    /// Byte-level search of `needle` in `haystack`.
    fn contains(haystack: &[u8], needle: &[u8]) -> bool {
        !needle.is_empty()
            && haystack
                .windows(needle.len())
                .any(|window| window == needle)
    }

    #[test]
    fn a_hash_only_receipt_stores_a_commitment_not_the_payload() {
        let dir = scratch("commitment");
        let scope = TenantScope::for_tenant(&dir, "acme").expect("scope");
        let payload = json!({"canary": "commitment-canary", "cooks": 2});
        let response = append_attestation_for_tenant(
            &dir,
            Some("acme"),
            ReceiptKind::Decision.code(),
            &payload,
            None,
        )
        .expect("seal");
        let receipt_id = response["receiptId"].as_str().expect("receipt id");

        let log = std::fs::read_to_string(scope.log_path()).expect("log");
        let signed: SignedReceipt =
            serde_json::from_str(log.lines().next().expect("one line")).expect("receipt");
        assert_eq!(signed.receipt["redaction"], "hash-only");
        assert!(
            signed.receipt["finalOutcome"]["attestation"].is_null(),
            "the payload must not be in the receipt: {}",
            signed.receipt["finalOutcome"]
        );
        let commitment = signed.receipt["finalOutcome"]["attestationCommitment"]
            .as_str()
            .expect("commitment");
        assert_eq!(
            signed.receipt["finalOutcome"]["commitmentAlg"],
            "HMAC-SHA-256"
        );
        assert_eq!(Some(commitment), response["commitment"].as_str());

        // The commitment opens with the salt kept, encrypted, in the sidecar.
        let store = PayloadStore::open(&scope).expect("sidecar");
        let retained = store.read(receipt_id).expect("read").expect("retained");
        let canonical = nexus_acp::canonical_strict(&payload).expect("canonical");
        assert_eq!(retained.canonical, canonical);
        assert_eq!(payload_commitment(&retained.salt, &canonical), commitment);
    }

    #[test]
    fn the_clear_payload_is_not_findable_in_the_persisted_store() {
        let dir = scratch("redaction-scan");
        let canary = "CANARY-clear-payload-9f3a8c";
        let payload = json!({"note": canary, "cooks": 2});
        // Both scopes: a tenant log and the legacy installation log.
        let tenant = append_attestation_for_tenant(
            &dir,
            Some("acme"),
            ReceiptKind::Decision.code(),
            &payload,
            Some("scan-1"),
        )
        .expect("tenant seal");
        append_attestation(&dir, ReceiptKind::Decision.code(), &payload).expect("legacy seal");

        let persisted = persisted_bytes(&dir);
        assert!(
            !contains(&persisted, canary.as_bytes()),
            "the clear payload was found in the persisted store"
        );
        // The scan is not vacuous: the receipt id is persisted and is found.
        let receipt_id = tenant["receiptId"].as_str().expect("receipt id");
        assert!(
            contains(&persisted, receipt_id.as_bytes()),
            "the scan does not even find the sealed receipt id"
        );
    }

    #[test]
    fn each_tenant_has_its_own_log_key_and_chain() {
        let dir = scratch("per-tenant");
        let alpha = append_attestation_for_tenant(
            &dir,
            Some("alpha"),
            ReceiptKind::Decision.code(),
            &json!({"who": "alpha"}),
            None,
        )
        .expect("alpha seal");
        let bravo = append_attestation_for_tenant(
            &dir,
            Some("bravo"),
            ReceiptKind::Decision.code(),
            &json!({"who": "bravo"}),
            None,
        )
        .expect("bravo seal");

        assert_eq!(alpha["treeSize"], 1);
        assert_eq!(bravo["treeSize"], 1);
        assert_eq!(alpha["prevHash"], GENESIS_PREV_HASH);
        assert_eq!(
            bravo["prevHash"], GENESIS_PREV_HASH,
            "bravo's chain does not continue alpha's"
        );
        assert_ne!(alpha["kid"], bravo["kid"], "one signing key per tenant");

        let log_alpha = std::fs::read_to_string(
            TenantScope::for_tenant(&dir, "alpha")
                .expect("scope")
                .log_path(),
        )
        .expect("alpha log");
        let log_bravo = std::fs::read_to_string(
            TenantScope::for_tenant(&dir, "bravo")
                .expect("scope")
                .log_path(),
        )
        .expect("bravo log");
        let alpha_id = alpha["receiptId"].as_str().expect("id");
        assert!(log_alpha.contains(alpha_id));
        assert!(
            !log_bravo.contains(alpha_id),
            "bravo's log holds alpha's receipt"
        );
    }

    #[test]
    fn the_installation_level_data_stays_the_legacy_scope() {
        let dir = scratch("legacy-scope");
        let legacy_key_before = signing_key::load_or_create_signer(&dir)
            .expect("legacy key")
            .public_key_bytes();

        let legacy = append_attestation(&dir, ReceiptKind::Decision.code(), &json!({"n": 1}))
            .expect("legacy seal");
        let legacy_log = hub::receipt_log_path(&dir);
        assert!(legacy_log.exists(), "the legacy log keeps its old path");
        assert_eq!(legacy["treeSize"], 1);

        let tenant = append_attestation_for_tenant(
            &dir,
            Some("acme"),
            ReceiptKind::Decision.code(),
            &json!({"n": 2}),
            None,
        )
        .expect("tenant seal");
        assert_eq!(tenant["prevHash"], GENESIS_PREV_HASH);

        let lines = std::fs::read_to_string(&legacy_log)
            .expect("legacy log")
            .lines()
            .filter(|line| !line.trim().is_empty())
            .count();
        assert_eq!(lines, 1, "the tenant seal did not grow the legacy log");
        assert_eq!(
            signing_key::trusted_public_key(&dir)
                .expect("legacy key")
                .expect("present"),
            legacy_key_before,
            "the installation key is unchanged"
        );
        let tenant_key = signing_key::trusted_public_key(
            TenantScope::for_tenant(&dir, "acme")
                .expect("scope")
                .directory(),
        )
        .expect("tenant key")
        .expect("created");
        assert_ne!(tenant_key, legacy_key_before);
    }

    #[tokio::test]
    async fn post_receipt_unknown_kind_returns_bad_request_without_panic() {
        let state = AppState::new(nexus_core::config::Config::default());
        let body = Bytes::from_static(br#"{"kind_code":99999,"payload":{}}"#);
        let (status, Json(json)) = post_receipt(State(state), None, body).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(json["error"], "invalid_kind");
    }

    #[test]
    fn append_attestation_with_double_signer_attaches_both_slots() {
        let dir = scratch("double-signer-receipt");
        let ed = nexus_crypto::Ed25519ReceiptSigner::from_bytes(&[7u8; 32]);
        let ml = nexus_crypto::ml_dsa::MlDsaSigner::from_seed(&[8u8; 32]).expect("ml-dsa signer");
        let ds = crate::anchor::double_signer::DoubleSigner::new(ed, ml);
        let response = append_attestation_for_tenant_with_double_signer(
            &dir,
            Some("pq-tenant"),
            ReceiptKind::Decision.code(),
            &json!({"ok": true}),
            None,
            Some(&ds),
        )
        .expect("dual-signed receipt");
        let scope = TenantScope::for_tenant(&dir, "pq-tenant").expect("scope");
        let stored = ReceiptStore::new(scope.log_path())
            .read_recent(1)
            .expect("read receipt");
        assert_eq!(stored.len(), 1);
        let (algs, slots) = signature_metadata(&stored[0]);
        assert!(algs.contains(&"ed25519"), "algs: {algs:?}");
        assert!(algs.contains(&"ml-dsa-65"), "algs: {algs:?}");
        assert_eq!(slots.len(), 2);
        assert_eq!(response["treeSize"], 1);
    }
}
