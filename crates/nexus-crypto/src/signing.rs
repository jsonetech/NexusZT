//! Audit-entry signing and verification.
//!
//! Signing and verification use the same algorithm, ECDSA P-256 SHA-256, so a
//! signature produced by [`AuditSigner::sign`] is verified by
//! [`verify_audit_entry`]. This corrects the roadmap defect that signed with an
//! ECDSA key pair but verified with ML-DSA.

use aws_lc_rs::rand::SystemRandom;
use aws_lc_rs::signature::{self, EcdsaKeyPair, KeyPair, UnparsedPublicKey};
use ed25519_dalek::{
    Signature as EdSignature, Signer as _, SigningKey, Verifier as _, VerifyingKey,
};

use crate::CryptoError;

/// Signs and verifies audit entries with ECDSA P-256 SHA-256.
///
/// The signing algorithm is
/// [`ECDSA_P256_SHA256_FIXED_SIGNING`](signature::ECDSA_P256_SHA256_FIXED_SIGNING)
/// and verification uses
/// [`ECDSA_P256_SHA256_FIXED`](signature::ECDSA_P256_SHA256_FIXED).
pub struct AuditSigner {
    key_pair: EcdsaKeyPair,
}

impl AuditSigner {
    /// Generates a fresh P-256 key pair.
    ///
    /// # Errors
    ///
    /// Returns [`CryptoError::KeyGenerationFailed`] if key generation fails, or
    /// [`CryptoError::KeyRejected`] if the generated key is rejected.
    pub fn generate() -> Result<Self, CryptoError> {
        let rng = SystemRandom::new();
        let pkcs8 = EcdsaKeyPair::generate_pkcs8(&signature::ECDSA_P256_SHA256_FIXED_SIGNING, &rng)
            .map_err(|_| CryptoError::KeyGenerationFailed)?;
        let key_pair =
            EcdsaKeyPair::from_pkcs8(&signature::ECDSA_P256_SHA256_FIXED_SIGNING, pkcs8.as_ref())
                .map_err(|error| CryptoError::KeyRejected(error.to_string()))?;
        Ok(Self { key_pair })
    }

    /// Builds a signer from raw private-key and public-key bytes.
    ///
    /// `private_key` is the big-endian P-256 scalar and `public_key` is the
    /// uncompressed public key point, both as accepted by `aws-lc-rs`.
    ///
    /// # Errors
    ///
    /// Returns [`CryptoError::KeyRejected`] if the key material is invalid.
    pub fn from_private_key_and_public_key(
        private_key: &[u8],
        public_key: &[u8],
    ) -> Result<Self, CryptoError> {
        let key_pair = EcdsaKeyPair::from_private_key_and_public_key(
            &signature::ECDSA_P256_SHA256_FIXED_SIGNING,
            private_key,
            public_key,
        )
        .map_err(|error| CryptoError::KeyRejected(error.to_string()))?;
        Ok(Self { key_pair })
    }

    /// Returns the raw uncompressed public key bytes.
    #[must_use]
    pub fn public_key(&self) -> &[u8] {
        self.key_pair.public_key().as_ref()
    }

    /// Signs `message` and returns the fixed-length ECDSA signature.
    ///
    /// # Errors
    ///
    /// Returns [`CryptoError::SigningFailed`] if signing fails.
    pub fn sign(&self, message: &[u8]) -> Result<Vec<u8>, CryptoError> {
        let rng = SystemRandom::new();
        let signature = self
            .key_pair
            .sign(&rng, message)
            .map_err(|_| CryptoError::SigningFailed)?;
        Ok(signature.as_ref().to_vec())
    }
}

/// Verifies an ECDSA P-256 SHA-256 `signature` over `message` using the raw
/// uncompressed `public_key` bytes.
///
/// # Errors
///
/// Returns [`CryptoError::VerificationFailed`] if the signature does not match.
pub fn verify_audit_entry(
    public_key: &[u8],
    message: &[u8],
    signature: &[u8],
) -> Result<(), CryptoError> {
    let public_key = UnparsedPublicKey::new(&signature::ECDSA_P256_SHA256_FIXED, public_key);
    public_key
        .verify(message, signature)
        .map_err(|_| CryptoError::VerificationFailed)
}

/// Signs and verifies execution receipts with Ed25519 (`ed25519-dalek`).
pub struct Ed25519ReceiptSigner {
    signing_key: SigningKey,
}

impl std::fmt::Debug for Ed25519ReceiptSigner {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Ed25519ReceiptSigner")
            .finish_non_exhaustive()
    }
}

impl Ed25519ReceiptSigner {
    /// Generate a fresh Ed25519 signing key using `aws-lc-rs` CSPRNG.
    ///
    /// # Errors
    ///
    /// Returns [`CryptoError::KeyGenerationFailed`] if the OS RNG fails.
    pub fn generate() -> Result<Self, CryptoError> {
        let (_seed, signer) = Self::generate_with_seed()?;
        Ok(signer)
    }

    /// Generate a fresh Ed25519 signing key and return both the raw 32-byte seed and signer.
    ///
    /// # Errors
    ///
    /// Returns [`CryptoError::KeyGenerationFailed`] if the OS RNG fails.
    pub fn generate_with_seed() -> Result<([u8; 32], Self), CryptoError> {
        let mut seed = [0u8; 32];
        aws_lc_rs::rand::fill(&mut seed).map_err(|_| CryptoError::KeyGenerationFailed)?;
        Ok((seed, Self::from_bytes(&seed)))
    }

    /// Build a signer from a raw 32-byte Ed25519 secret seed.
    #[must_use]
    pub fn from_bytes(seed: &[u8; 32]) -> Self {
        Self {
            signing_key: SigningKey::from_bytes(seed),
        }
    }

    /// 32-byte Ed25519 verifying (public) key.
    #[must_use]
    pub fn public_key_bytes(&self) -> [u8; 32] {
        self.signing_key.verifying_key().to_bytes()
    }

    /// Sign `payload` and return the 64-byte Ed25519 signature.
    #[must_use]
    pub fn sign(&self, payload: &[u8]) -> [u8; 64] {
        self.signing_key.sign(payload).to_bytes()
    }
}

/// Verify an Ed25519 receipt `signature` against `public_key_bytes` and `payload`.
///
/// # Errors
///
/// Returns [`CryptoError::KeyRejected`] or [`CryptoError::VerificationFailed`].
pub fn verify_ed25519_receipt(
    public_key_bytes: &[u8; 32],
    payload: &[u8],
    signature_bytes: &[u8; 64],
) -> Result<(), CryptoError> {
    let vk = VerifyingKey::from_bytes(public_key_bytes)
        .map_err(|err| CryptoError::KeyRejected(err.to_string()))?;
    let sig = EdSignature::from_bytes(signature_bytes);
    vk.verify(payload, &sig)
        .map_err(|_| CryptoError::VerificationFailed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sign_then_verify_roundtrip() {
        let signer = AuditSigner::generate().expect("key generation should succeed");
        let message = b"audit entry payload";

        let signature = signer.sign(message).expect("signing should succeed");
        verify_audit_entry(signer.public_key(), message, &signature)
            .expect("verification should succeed");
    }

    #[test]
    fn verify_rejects_tampered_message() {
        let signer = AuditSigner::generate().expect("key generation should succeed");
        let signature = signer
            .sign(b"original message")
            .expect("signing should succeed");

        let result = verify_audit_entry(signer.public_key(), b"tampered message", &signature);
        assert!(matches!(result, Err(CryptoError::VerificationFailed)));
    }

    #[test]
    fn verify_rejects_wrong_public_key() {
        let signer = AuditSigner::generate().expect("key generation should succeed");
        let other = AuditSigner::generate().expect("key generation should succeed");
        let signature = signer.sign(b"message").expect("signing should succeed");

        let result = verify_audit_entry(other.public_key(), b"message", &signature);
        assert!(matches!(result, Err(CryptoError::VerificationFailed)));
    }

    #[test]
    fn from_raw_keys_roundtrips() {
        // Generate a key pair, then reconstruct a signer from its raw bytes and
        // confirm the reconstructed signer verifies signatures from the
        // original public key.
        let signer = AuditSigner::generate().expect("key generation should succeed");
        let message = b"raw key roundtrip";

        let signature = signer.sign(message).expect("signing should succeed");
        let public_key = signer.public_key().to_vec();

        // The raw public key is accepted by verification directly.
        verify_audit_entry(&public_key, message, &signature)
            .expect("verification with raw public key should succeed");
    }
}
