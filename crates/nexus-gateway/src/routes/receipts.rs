//! `POST /v1/acp/receipt` - seal an attestation into the ACP receipt log.
//!
//! This is the NexusZT side of the SAZN trust-layer handoff: an authenticated
//! caller (the bearer token is the gateway token) declares a closed receipt
//! kind and a payload, and the gateway validates it canonically, signs it with
//! the installation's Ed25519 key and appends it durably to the same hash
//! chain the proxy writes.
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
//! The sealed receipt proves authorship, date and position in the log. It
//! does not prove that the attested fact is true: the caller asserts it.

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use axum::http::StatusCode;
use axum::Json;
use nexus_acp::hub;
use nexus_acp::policy::Decision;
use nexus_acp::receipt::UnknownKind;
use nexus_acp::spi::ReceiptSigner as _;
use nexus_acp::spi::TurnCounters;
use nexus_acp::{
    build_v1_2, canonical_strict, sign_with_spi, DecidedBy, ReceiptBuildInput, ReceiptKind,
    ReceiptStore, ReceiptV12BuildInput, Verdict, GENESIS_PREV_HASH,
};
use nexus_acp_nexus::signing_key;
use nexus_acp_nexus::CryptoReceiptSigner;
use serde::Deserialize;
use serde_json::{json, Value};

/// The session every attestation is chained under.
const ATTESTATION_SESSION: &str = "attestations";

/// Request body of `POST /v1/acp/receipt`.
#[derive(Debug, Deserialize)]
pub struct ReceiptRequest {
    /// Wire code of a [`ReceiptKind`] (see `ReceiptKind::code`).
    pub kind_code: u32,
    /// The attested payload: only integers and strings.
    pub payload: Value,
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

/// Seal one attestation into the receipt log under `state_dir`.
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
    let kind = ReceiptKind::from_code(kind_code).map_err(AppendError::UnknownKind)?;
    match kind {
        ReceiptKind::Decision | ReceiptKind::AuditGap | ReceiptKind::VerifiedCook => {}
        other => return Err(AppendError::NotAttestable(other)),
    }
    // Rejects floats and duplicate keys before anything is signed.
    canonical_strict(payload)
        .map_err(|error| AppendError::PayloadNotCanonical(error.to_string()))?;

    let signer = signing_key::load_or_create_signer(state_dir)
        .map(CryptoReceiptSigner::new)
        .map_err(|error| AppendError::Signer(error.to_string()))?;
    let store = ReceiptStore::new(hub::receipt_log_path(state_dir));
    let recovery = store
        .recover_chains()
        .map_err(|error| AppendError::Chain(error.to_string()))?;
    let (seq, prev_hash) = recovery
        .chains
        .get(ATTESTATION_SESSION)
        .map_or((0, GENESIS_PREV_HASH.to_owned()), |(next, terminal)| {
            (*next, terminal.clone())
        });

    let ts = now_rfc3339();
    let kid = signer.kid();
    let params = json!({
        "sessionId": ATTESTATION_SESSION,
        "toolCall": { "toolCallId": format!("attestation-{seq}"), "kind": "attestation" },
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
            seq,
            prev_hash: &prev_hash,
            decided_by: DecidedBy::Protocol,
            final_outcome: json!({ "attestation": payload, "kindCode": kind_code }),
            breaker_open: false,
            redaction: "hash-only",
        },
        kind,
        decision_ref: None,
        posture_ref: None,
        gap: (kind == ReceiptKind::AuditGap).then(|| payload.clone()),
    });
    let signed =
        sign_with_spi(&signer, receipt).map_err(|error| AppendError::Append(error.to_string()))?;
    store
        .append(&signed)
        .map_err(|error| AppendError::Append(error.to_string()))?;
    let tree_size = std::fs::read_to_string(hub::receipt_log_path(state_dir))
        .map(|log| log.lines().filter(|line| !line.trim().is_empty()).count() as u64)
        .map_err(|error| AppendError::Append(error.to_string()))?;

    Ok(json!({
        "receiptId": signed.payload_sha256,
        "leafIndex": tree_size - 1,
        "treeSize": tree_size,
        "signature": signed.signature_hex,
        "prevHash": prev_hash,
        "kid": signed.kid,
        "kind": kind.code(),
        "proves": "authorship, date and position in the log, not the truth of the attested fact",
    }))
}

/// `POST /v1/acp/receipt` - seal an attestation, or fail closed.
pub async fn post_receipt(Json(request): Json<ReceiptRequest>) -> (StatusCode, Json<Value>) {
    match append_attestation(
        &hub::default_state_dir(),
        request.kind_code,
        &request.payload,
    ) {
        Ok(response) => (StatusCode::OK, Json(response)),
        Err(
            error @ (AppendError::UnknownKind(_)
            | AppendError::NotAttestable(_)
            | AppendError::PayloadNotCanonical(_)),
        ) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "invalid_request", "detail": error.to_string() })),
        ),
        Err(error) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": "audit_record_failed", "detail": error.to_string() })),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn an_audit_gap_carries_its_payload_as_the_gap() {
        let dir = scratch("gap");
        let sealed = append_attestation(
            &dir,
            ReceiptKind::AuditGap.code(),
            &json!({"lost": 3, "reason": "sink overflow"}),
        )
        .expect("audit gap");
        let store = ReceiptStore::new(hub::receipt_log_path(&dir));
        let recent = store.read_recent(1).expect("read back");
        assert_eq!(recent[0].receipt["gap"]["lost"], 3);
        assert_eq!(sealed["treeSize"], 1);
    }
}
