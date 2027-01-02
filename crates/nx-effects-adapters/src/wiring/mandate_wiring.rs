//! WIRE-8..10 — implemented against `aws-lc-rs`, `nx-signer-service`, and
//! `nexus-crypto::ml_dsa`.
//!
//!  WIRE-8  WebAuthn assertion verification for COSE_Key ES256 (-7, P-256) and
//!          EdDSA (-8, Ed25519) using ONLY `aws-lc-rs` (no `p256` or `ring`).
//!          Minimal total CBOR map decoder: any malformed input yields `false`.
//!  WIRE-9  Real DoubleSigner composition: Ed25519 via `nx-signer-service`
//!          (`SignerService::sign_for_peer`) + ML-DSA-65 via
//!          `nexus_crypto::ml_dsa::MlDsaSigner`, encoded as canonical envelope
//!          v2 (`0x02 || ed25519(64) || mldsa65(3309)` base64).
//!  WIRE-10 File-backed `CredentialRegistry` with monotonic `sign_count`
//!          persistence. `CredentialRegistry` exposes NO public-key injection
//!          method; registration goes through `register_attested` on the
//!          registration path only.

use crate::signer::encode_double_signature;
use aws_lc_rs::signature::{UnparsedPublicKey, ECDSA_P256_SHA256_ASN1, ED25519};
use nexus_crypto::ml_dsa::MlDsaSigner;
use nx_assurance::spi::KeyId;
use nx_crypto_ct::SecretKeyBytes;
use nx_mandate::ports::{AssertionCrypto, CredentialRegistry, MandateSigner, SignError};
use nx_mandate::webauthn::AnchoredCredential;
use nx_mandate::{Code, Denial};
use nx_signer_service::{
    setup_acl, LocalEnvelopeBackend, PeerPrincipal, SignerBackend, SignerService,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// COSE algorithm identifier for ES256 (ECDSA w/ SHA-256 on P-256).
pub const COSE_ALG_ES256: i64 = -7;
/// COSE algorithm identifier for EdDSA (Ed25519).
pub const COSE_ALG_EDDSA: i64 = -8;

/// WebAuthn assertion crypto verifier backed solely by `aws-lc-rs`.
#[derive(Debug, Default)]
pub struct RealAssertionCrypto;

impl AssertionCrypto for RealAssertionCrypto {
    fn verify(&self, alg: i64, cose_pk: &[u8], signed: &[u8], sig: &[u8]) -> bool {
        match alg {
            COSE_ALG_ES256 => {
                let Some(sec1) = decode_cose_p256_sec1(cose_pk) else {
                    return false;
                };
                UnparsedPublicKey::new(&ECDSA_P256_SHA256_ASN1, sec1)
                    .verify(signed, sig)
                    .is_ok()
            }
            COSE_ALG_EDDSA => {
                let Some(pk) = decode_cose_ed25519(cose_pk) else {
                    return false;
                };
                UnparsedPublicKey::new(&ED25519, pk)
                    .verify(signed, sig)
                    .is_ok()
            }
            _ => false,
        }
    }
}

/// Decodes a minimal CBOR map representing a COSE_Key for P-256 (`kty=2, crv=1`)
/// into an uncompressed SEC1 point (`0x04 || x(32) || y(32)`).
fn decode_cose_p256_sec1(cose: &[u8]) -> Option<[u8; 65]> {
    let entries = decode_cbor_map_int_keys(cose)?;
    let kty = entries.get(&1)?.as_int()?;
    let crv = entries.get(&-1)?.as_int()?;
    if kty != 2 || crv != 1 {
        return None;
    }
    let x = entries.get(&-2)?.as_bytes()?;
    let y = entries.get(&-3)?.as_bytes()?;
    if x.len() != 32 || y.len() != 32 {
        return None;
    }
    let mut out = [0u8; 65];
    out[0] = 0x04;
    out[1..33].copy_from_slice(x);
    out[33..65].copy_from_slice(y);
    Some(out)
}

/// Decodes a minimal CBOR map representing a COSE_Key for Ed25519
/// (`kty=1, crv=6`) into raw 32-byte public key bytes.
fn decode_cose_ed25519(cose: &[u8]) -> Option<[u8; 32]> {
    let entries = decode_cbor_map_int_keys(cose)?;
    let kty = entries.get(&1)?.as_int()?;
    let crv = entries.get(&-1)?.as_int()?;
    if kty != 1 || crv != 6 {
        return None;
    }
    let x = entries.get(&-2)?.as_bytes()?;
    <[u8; 32]>::try_from(x).ok()
}

enum CborVal<'a> {
    Int(i64),
    Bytes(&'a [u8]),
    Skip,
}

impl<'a> CborVal<'a> {
    fn as_int(&self) -> Option<i64> {
        match *self {
            Self::Int(v) => Some(v),
            _ => None,
        }
    }
    fn as_bytes(&self) -> Option<&'a [u8]> {
        match *self {
            Self::Bytes(b) => Some(b),
            _ => None,
        }
    }
}

fn read_cbor_arg(buf: &[u8], pos: &mut usize, addl: u8) -> Option<u64> {
    match addl {
        0..=23 => Some(u64::from(addl)),
        24 => {
            let b = *buf.get(*pos)?;
            *pos += 1;
            Some(u64::from(b))
        }
        25 => {
            let s = buf.get(*pos..*pos + 2)?;
            *pos += 2;
            Some(u64::from(u16::from_be_bytes([s[0], s[1]])))
        }
        26 => {
            let s = buf.get(*pos..*pos + 4)?;
            *pos += 4;
            Some(u64::from(u32::from_be_bytes([s[0], s[1], s[2], s[3]])))
        }
        27 => {
            let s = buf.get(*pos..*pos + 8)?;
            *pos += 8;
            Some(u64::from_be_bytes(s.try_into().ok()?))
        }
        _ => None,
    }
}

fn read_cbor_val<'a>(buf: &'a [u8], pos: &mut usize) -> Option<CborVal<'a>> {
    let head = *buf.get(*pos)?;
    *pos += 1;
    let major = head >> 5;
    let addl = head & 0x1f;
    let arg = read_cbor_arg(buf, pos, addl)?;
    match major {
        0 => Some(CborVal::Int(i64::try_from(arg).ok()?)),
        1 => {
            let v = i64::try_from(arg).ok()?;
            Some(CborVal::Int((-1i64).checked_sub(v)?))
        }
        2 => {
            let len = usize::try_from(arg).ok()?;
            let slice = buf.get(*pos..*pos + len)?;
            *pos += len;
            Some(CborVal::Bytes(slice))
        }
        3 => {
            let len = usize::try_from(arg).ok()?;
            let _ = buf.get(*pos..*pos + len)?;
            *pos += len;
            Some(CborVal::Skip)
        }
        _ => None,
    }
}

/// Parses a definite-length CBOR map with integer keys (rejecting trailing
/// bytes and duplicate keys). Total: returns `None` on any malformed input.
fn decode_cbor_map_int_keys(buf: &[u8]) -> Option<HashMap<i64, CborVal<'_>>> {
    let mut pos = 0usize;
    let head = *buf.get(pos)?;
    pos += 1;
    if (head >> 5) != 5 {
        return None;
    }
    let count = usize::try_from(read_cbor_arg(buf, &mut pos, head & 0x1f)?).ok()?;
    let mut map = HashMap::with_capacity(count.min(16));
    for _ in 0..count {
        let key = read_cbor_val(buf, &mut pos)?.as_int()?;
        let val = read_cbor_val(buf, &mut pos)?;
        if map.insert(key, val).is_some() {
            return None;
        }
    }
    if pos != buf.len() {
        return None;
    }
    Some(map)
}

/// Real DoubleSigner wrapping `nx-signer-service` (Ed25519) and
/// `nexus-crypto::ml_dsa::MlDsaSigner` (FIPS 204 ML-DSA-65).
pub struct RealMandateSigner {
    key_id_label: String,
    ed_service: SignerService,
    ed_key_id: KeyId,
    peer: PeerPrincipal,
    pq_signer: MlDsaSigner,
}

impl fmt::Debug for RealMandateSigner {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RealMandateSigner")
            .field("key_id_label", &self.key_id_label)
            .field("peer", &self.peer)
            .finish_non_exhaustive()
    }
}

impl RealMandateSigner {
    /// Constructs a `RealMandateSigner` from an existing `SignerService` and
    /// `MlDsaSigner`.
    #[must_use]
    pub fn new(
        key_id_label: impl Into<String>,
        ed_service: SignerService,
        ed_key_id: KeyId,
        peer: PeerPrincipal,
        pq_signer: MlDsaSigner,
    ) -> Self {
        Self {
            key_id_label: key_id_label.into(),
            ed_service,
            ed_key_id,
            peer,
            pq_signer,
        }
    }

    /// Constructs a `RealMandateSigner` from raw 32-byte Ed25519 and ML-DSA-65
    /// seeds, enforcing principal separation (`service_principal != peer_id`).
    pub fn from_local_seeds(
        ed_seed: [u8; 32],
        pq_seed: [u8; 32],
        service_principal: &str,
        peer_id: &str,
        key_id_label: impl Into<String>,
    ) -> Result<Self, SignError> {
        let backend = Arc::new(LocalEnvelopeBackend::from_secret_seed(
            SecretKeyBytes::from_array(ed_seed),
        ));
        let ed_key_id = backend.key_id();
        let ed_service = setup_acl(service_principal, &[peer_id.to_string()], backend)
            .map_err(|e| SignError::Other(e.to_string()))?;
        let pq_signer =
            MlDsaSigner::from_seed(&pq_seed).map_err(|e| SignError::Other(e.to_string()))?;
        Ok(Self::new(
            key_id_label,
            ed_service,
            ed_key_id,
            PeerPrincipal {
                id: peer_id.to_string(),
            },
            pq_signer,
        ))
    }

    /// Returns the raw 32-byte Ed25519 public key.
    pub fn ed25519_public_key(&self) -> Result<Vec<u8>, SignError> {
        self.ed_service
            .public_key()
            .map_err(|e| SignError::Other(e.to_string()))
    }

    /// Returns the raw 1952-byte ML-DSA-65 public key.
    #[must_use]
    pub fn mldsa65_public_key(&self) -> Vec<u8> {
        self.pq_signer.public_key_bytes()
    }
}

impl MandateSigner for RealMandateSigner {
    fn key_id(&self) -> &str {
        &self.key_id_label
    }

    fn sign_envelope(&self, msg: &[u8]) -> Result<String, SignError> {
        let ed_sig = self
            .ed_service
            .sign_for_peer(&self.peer, &self.ed_key_id, msg)
            .map_err(|e| SignError::Other(format!("ed25519 custody sign failed: {e}")))?;
        let pq_sig = self
            .pq_signer
            .sign(msg)
            .map_err(|e| SignError::Other(format!("mldsa65 sign failed: {e}")))?;
        encode_double_signature(&ed_sig.0, &pq_sig).map_err(|e| SignError::Other(e.to_string()))
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct PersistedCredential {
    credential_id_hex: String,
    originator: String,
    alg: i64,
    cose_pk_hex: String,
    sign_count: u32,
    uv_required: bool,
}

/// File-backed `CredentialRegistry` with atomic durable `sign_count` updates.
///
/// The `CredentialRegistry` trait exposes only `get` and `advance_sign_count`
/// (never key injection on the signing path). Registration uses the explicit
/// [`Self::register_attested`] method on the registration path only.
#[derive(Debug)]
pub struct FileCredentialRegistry {
    path: PathBuf,
    creds: HashMap<Vec<u8>, AnchoredCredential>,
}

impl FileCredentialRegistry {
    /// Opens or creates a persisted credential registry file.
    pub fn open(path: impl Into<PathBuf>) -> Result<Self, Denial> {
        let path = path.into();
        let mut creds = HashMap::new();
        if path.exists() {
            let raw = fs::read_to_string(&path).map_err(|e| {
                Denial::new(
                    Code::SealFailed,
                    &format!("cannot read credential registry: {e}"),
                    "verify file permissions",
                )
            })?;
            let items: Vec<PersistedCredential> = serde_json::from_str(&raw).map_err(|_| {
                Denial::new(
                    Code::Format,
                    "corrupt credential registry JSON",
                    "restore credential registry from backup",
                )
            })?;
            for item in items {
                let id = nexus_acp::decode_hex(&item.credential_id_hex).map_err(|_| {
                    Denial::new(
                        Code::Format,
                        "invalid credential_id_hex in registry",
                        "restore credential registry",
                    )
                })?;
                let pk = nexus_acp::decode_hex(&item.cose_pk_hex).map_err(|_| {
                    Denial::new(
                        Code::Format,
                        "invalid cose_pk_hex in registry",
                        "restore credential registry",
                    )
                })?;
                creds.insert(
                    id.clone(),
                    AnchoredCredential {
                        credential_id: id,
                        originator: item.originator,
                        alg: item.alg,
                        cose_pk: pk,
                        sign_count: item.sign_count,
                        uv_required: item.uv_required,
                    },
                );
            }
        }
        Ok(Self { path, creds })
    }

    /// Registers an attested credential (registration path only — never exposed
    /// on the signing API). Persists atomically before returning `Ok(())`.
    pub fn register_attested(&mut self, cred: AnchoredCredential) -> Result<(), Denial> {
        if self.creds.contains_key(&cred.credential_id) {
            return Err(Denial::new(
                Code::ConflictState,
                "credential already registered",
                "use a fresh credential id",
            ));
        }
        self.creds.insert(cred.credential_id.clone(), cred);
        self.persist()
    }

    /// Registers an attested credential and seals a `credential_registered`
    /// receipt before returning. If sealing fails, rolls back the registration.
    pub fn register_attested_with_receipt(
        &mut self,
        cred: AnchoredCredential,
        sealer: &mut dyn nx_effects::ports::ReceiptSealer,
        now_ms: u64,
    ) -> Result<nx_effects::ports::ReceiptRef, Denial> {
        let cred_id = cred.credential_id.clone();
        let originator = cred.originator.clone();
        let alg = cred.alg;
        self.register_attested(cred)?;
        let receipt = sealer
            .seal(&serde_json::json!({
                "kind": "credential_registered",
                "originator": originator,
                "credential_id_hash": nx_effects::sha256_hex(&cred_id),
                "alg": alg,
                "ts": now_ms,
            }))
            .map_err(|e| {
                self.creds.remove(&cred_id);
                let _ = self.persist();
                Denial::new(
                    Code::SealFailed,
                    &format!("failed to seal credential_registered: {e}"),
                    "check ACP log durability",
                )
            })?;
        Ok(receipt)
    }

    /// Path of the backing JSON file.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    fn persist(&self) -> Result<(), Denial> {
        if let Some(parent) = self.path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).map_err(|e| {
                    Denial::new(
                        Code::SealFailed,
                        &format!("cannot create registry directory: {e}"),
                        "check disk permissions",
                    )
                })?;
            }
        }
        let mut items: Vec<PersistedCredential> = self
            .creds
            .values()
            .map(|c| PersistedCredential {
                credential_id_hex: nexus_acp::encode_hex(&c.credential_id),
                originator: c.originator.clone(),
                alg: c.alg,
                cose_pk_hex: nexus_acp::encode_hex(&c.cose_pk),
                sign_count: c.sign_count,
                uv_required: c.uv_required,
            })
            .collect();
        items.sort_by(|a, b| a.credential_id_hex.cmp(&b.credential_id_hex));
        let encoded = serde_json::to_vec_pretty(&items).map_err(|e| {
            Denial::new(
                Code::SealFailed,
                &format!("failed to serialize credential registry: {e}"),
                "report internal error",
            )
        })?;
        let tmp = self.path.with_extension("json.tmp");
        let mut file = fs::File::create(&tmp).map_err(|e| {
            Denial::new(
                Code::SealFailed,
                &format!("failed to create temp registry file: {e}"),
                "check disk space",
            )
        })?;
        file.write_all(&encoded)
            .and_then(|()| file.sync_data())
            .map_err(|e| {
                Denial::new(
                    Code::SealFailed,
                    &format!("failed to sync temp registry file: {e}"),
                    "check disk health",
                )
            })?;
        drop(file);
        fs::rename(&tmp, &self.path).map_err(|e| {
            Denial::new(
                Code::SealFailed,
                &format!("failed to atomically replace registry: {e}"),
                "check filesystem permissions",
            )
        })?;
        Ok(())
    }
}

impl CredentialRegistry for FileCredentialRegistry {
    fn get(&self, credential_id: &[u8]) -> Option<AnchoredCredential> {
        self.creds.get(credential_id).cloned()
    }

    fn advance_sign_count(&mut self, credential_id: &[u8], new_count: u32) -> Result<(), Denial> {
        let Some(entry) = self.creds.get_mut(credential_id) else {
            return Err(Denial::new(
                Code::Policy,
                "credential not anchored",
                "register credential first",
            ));
        };
        if (new_count != 0 || entry.sign_count != 0) && new_count <= entry.sign_count {
            return Err(Denial::new(
                Code::Policy,
                "sign_count regression rejected",
                "revoke credential and investigate cloning",
            ));
        }
        let prev = entry.sign_count;
        entry.sign_count = new_count;
        if let Err(err) = self.persist() {
            if let Some(e) = self.creds.get_mut(credential_id) {
                e.sign_count = prev;
            }
            return Err(err);
        }
        Ok(())
    }
}
