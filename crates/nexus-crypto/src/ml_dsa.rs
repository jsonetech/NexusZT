//! ML-DSA-65 signatures (FIPS 204) for the post-quantum half of checkpoint
//! double-signing.
//!
//! The migration signs every checkpoint twice - Ed25519 and ML-DSA-65 - so a
//! verifier can demand either algorithm through `VerifyPolicy`. Size is the
//! reason this is a migration and not a replacement: an ML-DSA-65 signature is
//! about 3.3 KB against Ed25519's 64 bytes (52x), roughly 1.8 GB/year at one
//! checkpoint every 60 seconds. Rotation: add the new algorithm as a slot,
//! raise `min_signatures` once every verifier trusts it, then drop the old slot
//! from `trusted_algs` - never delete a slot in the same release that adds it.

use aws_lc_rs::digest;
use aws_lc_rs::signature::{
    KeyPair as _, PqdsaKeyPair, UnparsedPublicKey, ML_DSA_65, ML_DSA_65_SIGNING,
};

use crate::CryptoError;

/// Upper bound on an ML-DSA-65 signature (FIPS 204: 3309 bytes), rounded up.
const ML_DSA_65_SIGNATURE_MAX: usize = 4096;

/// ML-DSA-65 signer for checkpoints.
pub struct MlDsaSigner {
    key_pair: PqdsaKeyPair,
}

impl MlDsaSigner {
    /// Generate a fresh ML-DSA-65 key pair.
    pub fn generate() -> Result<Self, CryptoError> {
        let key_pair = PqdsaKeyPair::generate(&ML_DSA_65_SIGNING)
            .map_err(|_| CryptoError::KeyGenerationFailed)?;
        Ok(Self { key_pair })
    }

    /// Rebuild the signer from a 32-byte seed (deterministic).
    pub fn from_seed(seed: &[u8; 32]) -> Result<Self, CryptoError> {
        let key_pair = PqdsaKeyPair::from_seed(&ML_DSA_65_SIGNING, seed)
            .map_err(|error| CryptoError::KeyRejected(error.to_string()))?;
        Ok(Self { key_pair })
    }

    /// Raw public key bytes (1952 bytes for ML-DSA-65).
    #[must_use]
    pub fn public_key_bytes(&self) -> Vec<u8> {
        self.key_pair.public_key().as_ref().to_vec()
    }

    /// SHA-256 of the public key: the `key_id` of a signature slot.
    #[must_use]
    pub fn key_id(&self) -> [u8; 32] {
        let digest = digest::digest(&digest::SHA256, self.key_pair.public_key().as_ref());
        let mut key_id = [0u8; 32];
        key_id.copy_from_slice(digest.as_ref());
        key_id
    }

    /// Sign `message`, returning the ML-DSA-65 signature bytes.
    pub fn sign(&self, message: &[u8]) -> Result<Vec<u8>, CryptoError> {
        let mut signature = vec![0u8; ML_DSA_65_SIGNATURE_MAX];
        let len = self
            .key_pair
            .sign(message, &mut signature)
            .map_err(|_| CryptoError::SigningFailed)?;
        signature.truncate(len);
        Ok(signature)
    }
}

impl core::fmt::Debug for MlDsaSigner {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_struct("MlDsaSigner")
            .finish_non_exhaustive()
    }
}

/// Verify an ML-DSA-65 signature over `message`.
pub fn verify_ml_dsa_65(
    public_key: &[u8],
    message: &[u8],
    signature: &[u8],
) -> Result<(), CryptoError> {
    UnparsedPublicKey::new(&ML_DSA_65, public_key)
        .verify(message, signature)
        .map_err(|_| CryptoError::VerificationFailed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sign_then_verify_roundtrip() {
        let signer = MlDsaSigner::from_seed(&[7u8; 32]).expect("seed");
        let signature = signer.sign(b"checkpoint").expect("sign");
        verify_ml_dsa_65(&signer.public_key_bytes(), b"checkpoint", &signature).expect("verify");
    }

    #[test]
    fn verify_rejects_tampered_message() {
        let signer = MlDsaSigner::from_seed(&[7u8; 32]).expect("seed");
        let signature = signer.sign(b"checkpoint").expect("sign");
        assert!(verify_ml_dsa_65(&signer.public_key_bytes(), b"checkpoinT", &signature).is_err());
    }

    #[test]
    fn verify_rejects_wrong_key() {
        let signer = MlDsaSigner::from_seed(&[7u8; 32]).expect("seed");
        let other = MlDsaSigner::generate().expect("generate");
        let signature = signer.sign(b"checkpoint").expect("sign");
        assert!(verify_ml_dsa_65(&other.public_key_bytes(), b"checkpoint", &signature).is_err());
    }

    #[test]
    fn from_seed_is_deterministic() {
        let first = MlDsaSigner::from_seed(&[9u8; 32]).expect("seed");
        let second = MlDsaSigner::from_seed(&[9u8; 32]).expect("seed");
        assert_eq!(first.public_key_bytes(), second.public_key_bytes());
        assert_eq!(first.key_id(), second.key_id());
    }
}
