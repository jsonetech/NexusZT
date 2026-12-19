//! Merkle Tree Certificates: leaves and landmarks (F4 of SEC-DEV-SPEC00 §5).
//!
//! Implements the relying-party side of Merkle Tree Certificates
//! (draft-ietf-plants-merkle-tree-certs, the live revision the spec pins): a
//! landmark is a signed tree head the client already trusts, so a newer head
//! is verified with an inclusion or consistency proof instead of a fresh
//! certificate chain per receipt. The Merkle machinery comes from
//! [`crate::merkle`]; this module adds the landmark lifecycle on top.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::merkle::{leaf_hash_bytes, verify_consistency, verify_inclusion};
use crate::spi::Checkpoint;
use crate::verify_policy::{
    verify_with_mode, CheckpointV2, SignatureSlot, VerifyDecision, VerifyMode, VerifyPolicy,
};

/// A signed tree head a relying party already trusts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Landmark {
    /// Tree size the landmark commits to.
    pub tree_size: u64,
    /// Merkle root at that size.
    pub root: [u8; 32],
    /// Unix seconds at which the landmark was fetched.
    pub fetched_at: u64,
    /// Signatures over the tree head.
    pub signatures: Vec<SignatureSlot>,
}

impl Landmark {
    /// The checkpoint this landmark commits to.
    #[must_use]
    pub fn checkpoint(&self) -> Checkpoint {
        Checkpoint {
            tree_size: self.tree_size,
            root: self.root,
        }
    }

    /// Whether the landmark is at most `max_age` seconds old at `now`.
    #[must_use]
    pub fn is_fresh(&self, now: u64, max_age: u64) -> bool {
        now.saturating_sub(self.fetched_at) <= max_age
    }

    fn as_checkpoint_v2(&self) -> CheckpointV2 {
        CheckpointV2 {
            tree_size: self.tree_size,
            root: self.root,
            signatures: self.signatures.clone(),
        }
    }
}

/// In-memory landmarks, one per tree size, newest wins.
#[derive(Clone, Debug, Default)]
pub struct LandmarkStore {
    landmarks: BTreeMap<u64, Landmark>,
}

impl LandmarkStore {
    /// An empty store.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Record `landmark`, replacing any landmark with the same tree size.
    pub fn insert(&mut self, landmark: Landmark) {
        self.landmarks.insert(landmark.tree_size, landmark);
    }

    /// The newest landmark.
    #[must_use]
    pub fn latest(&self) -> Option<&Landmark> {
        self.landmarks.values().next_back()
    }

    /// The landmark at exactly `tree_size`.
    #[must_use]
    pub fn get(&self, tree_size: u64) -> Option<&Landmark> {
        self.landmarks.get(&tree_size)
    }

    /// Number of stored landmarks.
    #[must_use]
    pub fn len(&self) -> usize {
        self.landmarks.len()
    }

    /// Whether the store is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.landmarks.is_empty()
    }
}

/// Why a landmark or a proof was refused.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum LandmarkError {
    /// The landmark signatures do not satisfy the policy.
    #[error("the landmark signature is not trusted: {0}")]
    Untrusted(&'static str),
    /// The landmark is older than the freshness window.
    #[error("the landmark is older than the freshness window")]
    Stale,
    /// The leaf is not included in the landmark.
    #[error("the leaf is not included in the landmark")]
    NotIncluded,
    /// The newer tree head does not extend the landmark.
    #[error("the newer tree head does not extend the landmark")]
    NotConsistent,
}

/// Check that `landmark`'s signatures satisfy `policy` (for example ML-DSA-65).
pub fn verify_landmark(landmark: &Landmark, policy: &VerifyPolicy) -> Result<(), LandmarkError> {
    let verdict = verify_with_mode(&landmark.as_checkpoint_v2(), policy, VerifyMode::Enforce);
    if verdict.decision == VerifyDecision::Accept {
        Ok(())
    } else {
        Err(LandmarkError::Untrusted(verdict.rule_id))
    }
}

/// Verify that `leaf` at `index` is included in `landmark` with `proof`.
pub fn verify_leaf_in_landmark(
    leaf: &[u8],
    index: u64,
    proof: &[[u8; 32]],
    landmark: &Landmark,
) -> Result<(), LandmarkError> {
    if verify_inclusion(
        &leaf_hash_bytes(leaf),
        index,
        landmark.tree_size,
        proof,
        &landmark.root,
    ) {
        Ok(())
    } else {
        Err(LandmarkError::NotIncluded)
    }
}

/// Verify that `newer` extends `older` using a consistency proof.
pub fn verify_landmark_consistency(
    older: &Landmark,
    newer: &Landmark,
    proof: &[[u8; 32]],
) -> Result<(), LandmarkError> {
    if verify_consistency(
        older.tree_size,
        &older.root,
        newer.tree_size,
        &newer.root,
        proof,
    ) {
        Ok(())
    } else {
        Err(LandmarkError::NotConsistent)
    }
}

/// Refuse a landmark older than `max_age` seconds at `now`.
pub fn require_fresh(landmark: &Landmark, now: u64, max_age: u64) -> Result<(), LandmarkError> {
    if landmark.is_fresh(now, max_age) {
        Ok(())
    } else {
        Err(LandmarkError::Stale)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::merkle::{consistency_proof, inclusion_proof, merkle_root};
    use crate::verify_policy::AlgorithmId;

    fn corpus() -> Vec<[u8; 32]> {
        [
            &b""[..],
            &[0x00],
            &[0x10],
            b"2021",
            b"3031",
            b"40414243",
            b"5051525354555657",
            b"606162636465666768696a6b6c6d6e6f",
        ]
        .into_iter()
        .map(leaf_hash_bytes)
        .collect()
    }

    fn slot(algorithm: AlgorithmId) -> SignatureSlot {
        SignatureSlot {
            alg: algorithm.code(),
            key_id: [1u8; 32],
            signed_at: 1_767_225_600,
            bytes: vec![2u8; 8],
        }
    }

    fn landmark(tree_size: u64, root: [u8; 32], algorithm: AlgorithmId) -> Landmark {
        Landmark {
            tree_size,
            root,
            fetched_at: 1_767_225_600,
            signatures: vec![slot(algorithm)],
        }
    }

    #[test]
    fn a_leaf_is_included_in_a_landmark() {
        let leaves = corpus();
        let root = merkle_root(&leaves[..5]);
        let landmark = landmark(5, root, AlgorithmId::MlDsa65);
        let proof = inclusion_proof(&leaves[..5], 2).expect("proof");
        verify_leaf_in_landmark(
            &[0x10],
            2,
            &proof,
            &landmark,
        )
        .expect("leaf 2 is included");
        assert_eq!(
            verify_leaf_in_landmark(&[0x10], 3, &proof, &landmark),
            Err(LandmarkError::NotIncluded)
        );
    }

    #[test]
    fn a_newer_landmark_extends_an_older_one() {
        let leaves = corpus();
        let older = landmark(5, merkle_root(&leaves[..5]), AlgorithmId::MlDsa65);
        let newer = landmark(8, merkle_root(&leaves), AlgorithmId::MlDsa65);
        let proof = consistency_proof(&leaves, 5, 8).expect("proof");
        verify_landmark_consistency(&older, &newer, &proof).expect("consistent");
        let rewritten = landmark(8, [0xde; 32], AlgorithmId::MlDsa65);
        assert_eq!(
            verify_landmark_consistency(&older, &rewritten, &proof),
            Err(LandmarkError::NotConsistent)
        );
    }

    #[test]
    fn landmark_signatures_follow_the_policy() {
        let leaves = corpus();
        let landmark = landmark(5, merkle_root(&leaves[..5]), AlgorithmId::MlDsa65);
        let pq = VerifyPolicy {
            version: 1,
            trusted_algs: vec![AlgorithmId::MlDsa65],
            min_signatures: 1,
        };
        verify_landmark(&landmark, &pq).expect("ML-DSA-65 is trusted");
        let classical = VerifyPolicy {
            version: 1,
            trusted_algs: vec![AlgorithmId::Ed25519],
            min_signatures: 1,
        };
        assert_eq!(
            verify_landmark(&landmark, &classical),
            Err(LandmarkError::Untrusted("V1.no_trusted_algorithm"))
        );
    }

    #[test]
    fn freshness_and_the_store() {
        let leaves = corpus();
        let old = landmark(5, merkle_root(&leaves[..5]), AlgorithmId::Ed25519);
        let mut store = LandmarkStore::new();
        assert!(store.is_empty());
        store.insert(old.clone());
        store.insert(landmark(8, merkle_root(&leaves), AlgorithmId::Ed25519));
        assert_eq!(store.len(), 2);
        assert_eq!(store.latest().expect("latest").tree_size, 8);
        assert_eq!(store.get(5), Some(&old));
        require_fresh(&old, old.fetched_at + 60, 120).expect("fresh");
        assert_eq!(
            require_fresh(&old, old.fetched_at + 121, 120),
            Err(LandmarkError::Stale)
        );
    }
}
