//! CHECKLIST WIRE-4..5 — implemented against the REAL product stack.
//!
//!  WIRE-4  Public-key export format of nx-signer-service: `LocalEnvelopeBackend`
//!          and the gateway `DoubleSigner` expose raw public keys — Ed25519 as
//!          32 bytes (`public_key_bytes()`), ML-DSA-65 as 1952 bytes
//!          (`MlDsaSigner::public_key_bytes()`). `trust_from_env()` reads an
//!          anchor file (JSON, see `AnchorFile`) and builds `AnchoredKey`s;
//!          `SignerTrust::new` fail-closes on bad lengths at startup.
//!  WIRE-5  The envelope v2 (`0x02 || ed25519(64) || mldsa65(3309)`, base64
//!          canonical) is the AAT/mandate double-signature format of this
//!          adapter family. Verification calls the REAL product verifiers —
//!          `nexus_crypto::verify_ed25519_receipt` and
//!          `nexus_crypto::ml_dsa::verify_ml_dsa_65` (aws-lc-rs). No new PQ
//!          stack (P7); total functions: malformed ⇒ false.
//!
//! Env contract for `trust_from_env()` (documented, not invented):
//!   NX_TRUST_ANCHORS   path to a JSON file:
//!     {"tenant":"t1",
//!      "keys":[{"key_id":"K1","ed25519_pk_hex":"...32B...","mldsa65_pk_hex":"...1952B...",
//!               "not_before_ms":null,"not_after_ms":null}],
//!      "iss_root":{"iss-example":"K1"},
//!      "originator_key":{"alice":"K1"}}
//!   NX_TRUST_CLOCK_MS  optional fixed clock (tests); absent ⇒ SystemClock.
use crate::signer::{AnchoredKey, CryptoVerify, SignerTrust};
use nx_effects::ports::SystemClock;

/// Real product crypto for the AAT/mandate double-signature verification.
/// Delegates 100% to the existing `nexus-crypto` primitives (aws-lc-rs for
/// ML-DSA-65, ed25519-dalek `verify_strict` for Ed25519). Total: malformed
/// input ⇒ `false`, never panic (the adapter additionally wraps in
/// `catch_unwind` as defense in depth).
#[derive(Debug, Default)]
pub struct RealCrypto;

impl CryptoVerify for RealCrypto {
    fn ed25519(&self, pk: &[u8; 32], msg: &[u8], sig: &[u8]) -> bool {
        let Ok(sig_arr) = <[u8; 64]>::try_from(sig) else {
            return false;
        };
        nexus_crypto::verify_ed25519_receipt(pk, msg, &sig_arr).is_ok()
    }
    fn mldsa65(&self, pk: &[u8], msg: &[u8], sig: &[u8]) -> bool {
        if pk.len() != crate::signer::MLDSA65_PK_LEN {
            return false;
        }
        nexus_crypto::ml_dsa::verify_ml_dsa_65(pk, msg, sig).is_ok()
    }
}

/// Anchor file shape consumed by `trust_from_env()` (WIRE-4 export format).
#[derive(Debug, serde::Deserialize)]
pub struct AnchorFile {
    pub tenant: String,
    pub keys: Vec<AnchorKey>,
    #[serde(default)]
    pub iss_root: std::collections::HashMap<String, String>,
    #[serde(default)]
    pub originator_key: std::collections::HashMap<String, String>,
}

#[derive(Debug, serde::Deserialize)]
pub struct AnchorKey {
    pub key_id: String,
    pub ed25519_pk_hex: String,
    pub mldsa65_pk_hex: String,
    #[serde(default)]
    pub not_before_ms: Option<u64>,
    #[serde(default)]
    pub not_after_ms: Option<u64>,
}

fn decode_hex32(s: &str) -> Option<[u8; 32]> {
    if s.len() != 64 {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, slot) in out.iter_mut().enumerate() {
        let hi = (s.as_bytes()[i * 2] as char).to_digit(16)? as u8;
        let lo = (s.as_bytes()[i * 2 + 1] as char).to_digit(16)? as u8;
        *slot = (hi << 4) | lo;
    }
    Some(out)
}

fn decode_hex(s: &str) -> Option<Vec<u8>> {
    if !s.len().is_multiple_of(2) {
        return None;
    }
    let mut out = Vec::with_capacity(s.len() / 2);
    for pair in s.as_bytes().chunks_exact(2) {
        let hi = (pair[0] as char).to_digit(16)? as u8;
        let lo = (pair[1] as char).to_digit(16)? as u8;
        out.push((hi << 4) | lo);
    }
    Some(out)
}

/// Fail-closed constructor from the anchor file described above.
/// Returns `Err(String)` with an actionable reason on any malformed input.
pub fn trust_from_anchor_file(path: &str) -> Result<SignerTrust, String> {
    let raw = std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read NX_TRUST_ANCHORS ({path}): {e}"))?;
    trust_from_anchor_json(&raw)
}

/// Same as `trust_from_anchor_file` but from an in-memory JSON document.
pub fn trust_from_anchor_json(raw: &str) -> Result<SignerTrust, String> {
    let doc: AnchorFile =
        serde_json::from_str(raw).map_err(|e| format!("malformed anchor file: {e}"))?;
    let mut keys = Vec::with_capacity(doc.keys.len());
    for k in &doc.keys {
        let ed = decode_hex32(&k.ed25519_pk_hex)
            .ok_or_else(|| format!("key {}: ed25519_pk_hex must be 64 hex chars", k.key_id))?;
        let pq = decode_hex(&k.mldsa65_pk_hex)
            .ok_or_else(|| format!("key {}: mldsa65_pk_hex must be hex", k.key_id))?;
        if pq.len() != crate::signer::MLDSA65_PK_LEN {
            return Err(format!(
                "key {}: mldsa65 pk length {} != {}",
                k.key_id,
                pq.len(),
                crate::signer::MLDSA65_PK_LEN
            ));
        }
        keys.push(AnchoredKey {
            key_id: k.key_id.clone(),
            ed25519_pk: ed,
            mldsa65_pk: pq,
            not_before_ms: k.not_before_ms,
            not_after_ms: k.not_after_ms,
        });
    }
    let clock: Box<dyn nx_effects::ports::Clock + Send + Sync> =
        match std::env::var("NX_TRUST_CLOCK_MS").ok().as_deref() {
            Some(ms) => {
                let fixed: u64 = ms.parse().map_err(|_| "NX_TRUST_CLOCK_MS not u64")?;
                Box::new(FixedClock(fixed))
            }
            None => Box::new(SystemClock),
        };
    SignerTrust::new(
        doc.tenant,
        keys,
        doc.iss_root,
        doc.originator_key,
        clock,
        Box::new(RealCrypto),
    )
    .map_err(|e| format!("anchor file rejected (fail-closed): {e}"))
}

/// Environment-driven constructor used by the real-contracts test.
/// WIRE-4: reads `NX_TRUST_ANCHORS`; fails closed if unset or malformed.
pub fn trust_from_env() -> SignerTrust {
    let path = std::env::var("NX_TRUST_ANCHORS")
        .unwrap_or_else(|_| panic!("NX_TRUST_ANCHORS must point to the anchor JSON file"));
    trust_from_anchor_file(&path).unwrap_or_else(|e| panic!("trust_from_env: {e}"))
}

#[derive(Debug)]
struct FixedClock(u64);
impl nx_effects::ports::Clock for FixedClock {
    fn now_ms(&self) -> u64 {
        self.0
    }
}
