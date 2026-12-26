//! Signing backends for the K2 isolated custody service.
//!
//! No backend ever exposes raw private key bytes after construction, and no
//! backend ever synthesizes placeholder or zero-padded keys.

use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};
use nexus_crypto::Ed25519ReceiptSigner;
use nx_assurance::spi::{CustodyError, KeyId, Signature};
use nx_crypto_ct::SecretKeyBytes;
use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

/// Versioned envelope prefix matching `nexus-acp-nexus::signing_key`.
pub const ENCRYPTED_ENVELOPE_PREFIX: &str = "NXKEY1:";
/// Associated-data domain separator bound into every `NXKEY1:` envelope.
const ENVELOPE_AAD_PREFIX: &[u8] = b"nexus-acp/signing-key/v1\0";
const ENVELOPE_NONCE_LEN: usize = 12;

/// Hex-encode bytes to lowercase ASCII without extra dependencies.
pub(crate) fn encode_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

/// Strictly decode lowercase or uppercase hex into raw bytes.
pub(crate) fn decode_hex(input: &str) -> Result<Vec<u8>, CustodyError> {
    let bytes = input.as_bytes();
    if !bytes.len().is_multiple_of(2) {
        return Err(CustodyError::Failed {
            reason: "hex string must have even length",
        });
    }
    let nibble = |b: u8| -> Result<u8, CustodyError> {
        match b {
            b'0'..=b'9' => Ok(b - b'0'),
            b'a'..=b'f' => Ok(b - b'a' + 10),
            b'A'..=b'F' => Ok(b - b'A' + 10),
            _ => Err(CustodyError::Failed {
                reason: "invalid hex character",
            }),
        }
    };
    let mut out = Vec::with_capacity(bytes.len() / 2);
    for pair in bytes.as_chunks::<2>().0 {
        out.push((nibble(pair[0])? << 4) | nibble(pair[1])?);
    }
    Ok(out)
}

/// Derives the canonical 8-byte `KeyId` from a 32-byte Ed25519 public key:
/// `SHA-256(public_key)[0..8]`.
#[must_use]
pub fn derive_key_id(public_key: &[u8]) -> KeyId {
    let digest = Sha256::digest(public_key);
    let mut id = [0u8; 8];
    id.copy_from_slice(&digest[..8]);
    KeyId(id)
}

/// Pluggable cryptographic signing backend for [`crate::SignerService`].
///
/// Implementations keep private key material encapsulated (in zeroized memory,
/// a Vault/OpenBao Transit engine, or a hardware module) and never expose a
/// key-export method.
pub trait SignerBackend: Send + Sync {
    /// Stable algorithm label (e.g. `"ed25519"`).
    fn algorithm(&self) -> &'static str;

    /// Canonical 8-byte key identifier.
    fn key_id(&self) -> KeyId;

    /// Public verifying key bytes corresponding to `key_id()`.
    fn public_key(&self) -> Result<Vec<u8>, CustodyError>;

    /// Signs `message` and returns the raw signature bytes.
    fn sign(&self, message: &[u8]) -> Result<Signature, CustodyError>;
}

/// Local Ed25519 signer encapsulated behind an `NXKEY1:` ChaCha20-Poly1305
/// envelope at rest.
pub struct LocalEnvelopeBackend {
    key_id: KeyId,
    public_key: [u8; 32],
    signer: Ed25519ReceiptSigner,
}

impl LocalEnvelopeBackend {
    /// Constructs a backend from a caller-provided zeroizing 32-byte Ed25519 seed.
    ///
    /// `seed` is consumed and zeroized on drop after constructing the signer.
    #[must_use]
    pub fn from_secret_seed(seed: SecretKeyBytes) -> Self {
        let signer = Ed25519ReceiptSigner::from_bytes(seed.as_bytes());
        let public_key = signer.public_key_bytes();
        let key_id = derive_key_id(&public_key);
        drop(seed);
        Self {
            key_id,
            public_key,
            signer,
        }
    }

    /// Generates a fresh Ed25519 key pair using the OS CSPRNG and returns both
    /// the encapsulated backend and its `NXKEY1:` encrypted envelope.
    pub fn generate_sealed(
        aad_label: &str,
        master_key: &[u8; 32],
    ) -> Result<(Self, String), CustodyError> {
        let mut raw_seed = Zeroizing::new([0u8; 32]);
        getrandom::fill(raw_seed.as_mut_slice()).map_err(|_| CustodyError::Failed {
            reason: "OS CSPRNG failed during key generation",
        })?;
        let envelope = Self::seal_envelope(aad_label, &raw_seed, master_key)?;
        let backend = Self::from_secret_seed(SecretKeyBytes::from_array(*raw_seed));
        Ok((backend, envelope))
    }

    /// Encrypts a 32-byte Ed25519 seed into an `NXKEY1:` ChaCha20-Poly1305
    /// envelope bound to `aad_label`.
    pub fn seal_envelope(
        aad_label: &str,
        seed: &[u8; 32],
        master_key: &[u8; 32],
    ) -> Result<String, CustodyError> {
        let cipher = ChaCha20Poly1305::new(&Key::from(*master_key));
        let mut nonce_bytes = [0u8; ENVELOPE_NONCE_LEN];
        getrandom::fill(&mut nonce_bytes).map_err(|_| CustodyError::Failed {
            reason: "OS CSPRNG failed generating envelope nonce",
        })?;
        let aad = envelope_aad(aad_label);
        let ct = cipher
            .encrypt(
                &Nonce::from(nonce_bytes),
                Payload {
                    msg: seed,
                    aad: &aad,
                },
            )
            .map_err(|_| CustodyError::Failed {
                reason: "envelope AEAD encryption failed",
            })?;
        Ok(format!(
            "{ENCRYPTED_ENVELOPE_PREFIX}{}:{}\n",
            encode_hex(&nonce_bytes),
            encode_hex(&ct)
        ))
    }

    /// Decrypts an `NXKEY1:` ChaCha20-Poly1305 envelope into a ready signer.
    pub fn open_envelope(
        aad_label: &str,
        raw: &str,
        master_key: &[u8; 32],
    ) -> Result<Self, CustodyError> {
        let body =
            raw.trim()
                .strip_prefix(ENCRYPTED_ENVELOPE_PREFIX)
                .ok_or(CustodyError::Failed {
                    reason: "missing NXKEY1 envelope prefix",
                })?;
        let (nonce_hex, ct_hex) = body.split_once(':').ok_or(CustodyError::Failed {
            reason: "malformed NXKEY1 envelope body",
        })?;
        let nonce_vec = decode_hex(nonce_hex)?;
        let nonce_bytes: [u8; ENVELOPE_NONCE_LEN] =
            nonce_vec.try_into().map_err(|_| CustodyError::Failed {
                reason: "NXKEY1 nonce must be 12 bytes",
            })?;
        let ct = decode_hex(ct_hex)?;
        let cipher = ChaCha20Poly1305::new(&Key::from(*master_key));
        let aad = envelope_aad(aad_label);
        let plaintext = Zeroizing::new(
            cipher
                .decrypt(
                    &Nonce::from(nonce_bytes),
                    Payload {
                        msg: &ct,
                        aad: &aad,
                    },
                )
                .map_err(|_| CustodyError::Failed {
                    reason: "failed to decrypt NXKEY1 envelope (wrong key or tampered AAD)",
                })?,
        );
        let seed: [u8; 32] = plaintext
            .as_slice()
            .try_into()
            .map_err(|_| CustodyError::Failed {
                reason: "decrypted NXKEY1 seed must be 32 bytes",
            })?;
        Ok(Self::from_secret_seed(SecretKeyBytes::from_array(seed)))
    }
}

fn envelope_aad(label: &str) -> Vec<u8> {
    let mut aad = Vec::with_capacity(ENVELOPE_AAD_PREFIX.len() + label.len());
    aad.extend_from_slice(ENVELOPE_AAD_PREFIX);
    aad.extend_from_slice(label.as_bytes());
    aad
}

impl SignerBackend for LocalEnvelopeBackend {
    fn algorithm(&self) -> &'static str {
        "ed25519"
    }

    fn key_id(&self) -> KeyId {
        self.key_id
    }

    fn public_key(&self) -> Result<Vec<u8>, CustodyError> {
        Ok(self.public_key.to_vec())
    }

    fn sign(&self, message: &[u8]) -> Result<Signature, CustodyError> {
        Ok(Signature(self.signer.sign(message).to_vec()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nexus_crypto::verify_ed25519_receipt;

    #[test]
    fn envelope_roundtrip_signs_and_verifies_ed25519() {
        let master = [0x42u8; 32];
        let (backend, sealed) =
            LocalEnvelopeBackend::generate_sealed("acp-signing-key.hex", &master).unwrap();
        assert!(sealed.starts_with(ENCRYPTED_ENVELOPE_PREFIX));

        let reopened =
            LocalEnvelopeBackend::open_envelope("acp-signing-key.hex", &sealed, &master).unwrap();
        assert_eq!(backend.key_id(), reopened.key_id());
        assert_eq!(
            backend.public_key().unwrap(),
            reopened.public_key().unwrap()
        );

        let sig = reopened.sign(b"canonical receipt bytes").unwrap();
        let pubkey: [u8; 32] = reopened.public_key().unwrap().try_into().unwrap();
        let sig_arr: [u8; 64] = sig.0.try_into().unwrap();
        verify_ed25519_receipt(&pubkey, b"canonical receipt bytes", &sig_arr).unwrap();
    }

    #[test]
    fn envelope_rejects_wrong_master_key_or_aad() {
        let master = [0x11u8; 32];
        let (_, sealed) =
            LocalEnvelopeBackend::generate_sealed("tenant-a-key.hex", &master).unwrap();
        assert!(
            LocalEnvelopeBackend::open_envelope("tenant-a-key.hex", &sealed, &[0x22u8; 32])
                .is_err()
        );
        assert!(LocalEnvelopeBackend::open_envelope("tenant-b-key.hex", &sealed, &master).is_err());
    }
}
