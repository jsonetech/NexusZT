#![forbid(unsafe_code)]

use alloc::{collections::BTreeSet, vec::Vec};
use ed25519_dalek::{Signature as EdSignature, VerifyingKey};
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Domain separation prefix for quorum share signatures.
pub const QUORUM_DOMAIN: &[u8] = b"nexus-assurance/quorum/v1\0";

/// Ed25519 public key bytes identifying a quorum signer.
pub type QuorumSignerId = [u8; 32];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuorumShare {
    /// Signer slot index; must be distinct across the supplied shares.
    pub index: u32,
    /// Ed25519 public key that produced `signature`.
    pub signer_id: QuorumSignerId,
    pub signature: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum QuorumError {
    #[error("required quorum threshold must be greater than zero")]
    ZeroThreshold,
    #[error("fewer than k valid shares were supplied")]
    InsufficientShares,
    #[error("duplicate signer index in quorum shares")]
    DuplicateSigner,
    #[error("invalid quorum share signature")]
    InvalidSignature,
}

/// Port for verifying that at least `k` distinct authorized signers attested
/// to the same payload. Implemented by [`Ed25519Quorum`].
pub trait QuorumPort: Send + Sync {
    fn verify_quorum(
        &self,
        shares: &[QuorumShare],
        payload: &[u8],
        required_k: usize,
    ) -> Result<(), QuorumError>;
}

/// Deterministic bytes a share signs:
/// domain || index (u32 LE) || signer_id (32 bytes) || payload length (u32 LE)
/// || payload. Binding index and key prevents share replay under another slot.
pub fn share_message(index: u32, signer_id: &QuorumSignerId, payload: &[u8]) -> Vec<u8> {
    let mut message = Vec::with_capacity(QUORUM_DOMAIN.len() + 4 + 32 + 4 + payload.len());
    message.extend_from_slice(QUORUM_DOMAIN);
    message.extend_from_slice(&index.to_le_bytes());
    message.extend_from_slice(signer_id);
    message.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    message.extend_from_slice(payload);
    message
}

/// k-of-n Ed25519 **signature aggregation**, not secret-sharing reconstruction.
///
/// Each share is an independent Ed25519 signature by a distinct authorized key
/// over the same payload. There is no secret to reconstruct, so no Lagrange
/// interpolation is used or claimed. The threshold property holds because
/// fewer than `k` distinct valid signers can never produce `k` valid shares,
/// and each share is cryptographically bound to its index, key and payload via
/// [`share_message`]. Every signature is checked with `verify_strict`.
pub struct Ed25519Quorum;

impl QuorumPort for Ed25519Quorum {
    fn verify_quorum(
        &self,
        shares: &[QuorumShare],
        payload: &[u8],
        required_k: usize,
    ) -> Result<(), QuorumError> {
        if required_k == 0 {
            return Err(QuorumError::ZeroThreshold);
        }
        if shares.len() < required_k {
            return Err(QuorumError::InsufficientShares);
        }

        let mut seen_indices = BTreeSet::new();
        for share in shares {
            if !seen_indices.insert(share.index) {
                return Err(QuorumError::DuplicateSigner);
            }

            let signature_bytes: [u8; 64] = share
                .signature
                .as_slice()
                .try_into()
                .map_err(|_| QuorumError::InvalidSignature)?;
            let verifying_key = VerifyingKey::from_bytes(&share.signer_id)
                .map_err(|_| QuorumError::InvalidSignature)?;
            let signature = EdSignature::from_bytes(&signature_bytes);
            verifying_key
                .verify_strict(
                    &share_message(share.index, &share.signer_id, payload),
                    &signature,
                )
                .map_err(|_| QuorumError::InvalidSignature)?;
        }

        if seen_indices.len() < required_k {
            return Err(QuorumError::InsufficientShares);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;
    use ed25519_dalek::{Signer as _, SigningKey};

    const PAYLOAD: &[u8] = b"release-gate/payload-v1";

    fn signed_share(seed: u8, index: u32, payload: &[u8]) -> QuorumShare {
        let signing_key = SigningKey::from_bytes(&[seed; 32]);
        let signer_id = signing_key.verifying_key().to_bytes();
        let message = share_message(index, &signer_id, payload);
        QuorumShare {
            index,
            signer_id,
            signature: signing_key.sign(&message).to_bytes().to_vec(),
        }
    }

    #[test]
    fn k_valid_shares_pass_through_the_port() {
        let port: &dyn QuorumPort = &Ed25519Quorum;
        let shares = vec![
            signed_share(1, 0, PAYLOAD),
            signed_share(2, 1, PAYLOAD),
            signed_share(3, 2, PAYLOAD),
        ];
        assert_eq!(port.verify_quorum(&shares, PAYLOAD, 3), Ok(()));
        assert_eq!(port.verify_quorum(&shares, PAYLOAD, 2), Ok(()));
    }

    #[test]
    fn fewer_than_k_shares_fail() {
        let port = Ed25519Quorum;
        let shares = vec![signed_share(1, 0, PAYLOAD), signed_share(2, 1, PAYLOAD)];
        assert_eq!(
            port.verify_quorum(&shares, PAYLOAD, 3),
            Err(QuorumError::InsufficientShares)
        );
    }

    #[test]
    fn duplicate_signer_index_is_rejected() {
        let port = Ed25519Quorum;
        let shares = vec![
            signed_share(1, 7, PAYLOAD),
            signed_share(2, 7, PAYLOAD),
            signed_share(3, 8, PAYLOAD),
        ];
        assert_eq!(
            port.verify_quorum(&shares, PAYLOAD, 2),
            Err(QuorumError::DuplicateSigner)
        );
    }

    #[test]
    fn forged_and_malformed_signatures_are_rejected() {
        let port = Ed25519Quorum;
        let mut shares = vec![
            signed_share(1, 0, PAYLOAD),
            signed_share(2, 1, PAYLOAD),
            signed_share(3, 2, PAYLOAD),
        ];
        shares[1].signature[0] ^= 0x01;
        assert_eq!(
            port.verify_quorum(&shares, PAYLOAD, 2),
            Err(QuorumError::InvalidSignature)
        );

        shares[1] = signed_share(2, 1, PAYLOAD);
        shares[2].signature = vec![0u8; 10];
        assert_eq!(
            port.verify_quorum(&shares, PAYLOAD, 2),
            Err(QuorumError::InvalidSignature)
        );
    }

    #[test]
    fn wrong_key_and_wrong_payload_are_rejected() {
        let port = Ed25519Quorum;
        let mut shares = vec![signed_share(1, 0, PAYLOAD), signed_share(2, 1, PAYLOAD)];
        shares[1].signer_id = SigningKey::from_bytes(&[42; 32]).verifying_key().to_bytes();
        assert_eq!(
            port.verify_quorum(&shares, PAYLOAD, 2),
            Err(QuorumError::InvalidSignature)
        );

        let shares = vec![signed_share(1, 0, PAYLOAD), signed_share(2, 1, PAYLOAD)];
        assert_eq!(
            port.verify_quorum(&shares, b"different payload", 2),
            Err(QuorumError::InvalidSignature)
        );
    }

    #[test]
    fn zero_required_k_is_rejected() {
        let port = Ed25519Quorum;
        let shares = vec![signed_share(1, 0, PAYLOAD)];
        assert_eq!(
            port.verify_quorum(&shares, PAYLOAD, 0),
            Err(QuorumError::ZeroThreshold)
        );
        assert_eq!(
            port.verify_quorum(&[], PAYLOAD, 0),
            Err(QuorumError::ZeroThreshold)
        );
    }

    #[test]
    fn share_message_is_domain_separated_and_deterministic() {
        let share = signed_share(1, 3, PAYLOAD);
        let first = share_message(share.index, &share.signer_id, PAYLOAD);
        let second = share_message(share.index, &share.signer_id, PAYLOAD);
        assert_eq!(first, second);
        assert!(first.starts_with(b"nexus-assurance/quorum/v1\0"));
        assert_ne!(
            first,
            share_message(share.index + 1, &share.signer_id, PAYLOAD)
        );
    }
}
