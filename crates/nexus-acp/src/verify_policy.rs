//! Crypto-agility policy for verifying signed checkpoints (F1 of SEC-DEV-SPEC00 §5).
//!
//! This module is pure: no I/O, no clock, and no dependency beyond the crate's
//! existing ones. A host parses [`VerifyPolicy`] from its own configuration
//! (TOML in `nexus-gateway`), verifies one checkpoint with [`verify_with_mode`],
//! records the verdict through its `ReceiptSink`, and decides what to do with
//! it. `Observe` never changes the outcome: it accepts and records what
//! `Enforce` would have decided, so the shadow canary and the real policy can be
//! compared field by field.

use std::fmt::Write as _;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::receipt::canonical_strict;
use crate::spi::Checkpoint;

/// The signature algorithms a checkpoint may carry.
///
/// The enum is closed on purpose: a code this version does not know is a typed
/// reject ([`UnknownAlgorithm`]), never a guess or a silent accept.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AlgorithmId {
    /// Ed25519 (the v1 checkpoint default).
    Ed25519,
    /// ML-DSA-44 (FIPS 204, category 2).
    MlDsa44,
    /// ML-DSA-65 (FIPS 204, category 3).
    MlDsa65,
    /// ML-DSA-87 (FIPS 204, category 5).
    MlDsa87,
}

impl AlgorithmId {
    /// Stable wire code of the algorithm.
    #[must_use]
    pub const fn code(self) -> u32 {
        match self {
            Self::Ed25519 => 0,
            Self::MlDsa44 => 1,
            Self::MlDsa65 => 2,
            Self::MlDsa87 => 3,
        }
    }

    /// Decode a wire code; an unknown code is a typed reject.
    pub fn from_code(code: u32) -> Result<Self, UnknownAlgorithm> {
        match code {
            0 => Ok(Self::Ed25519),
            1 => Ok(Self::MlDsa44),
            2 => Ok(Self::MlDsa65),
            3 => Ok(Self::MlDsa87),
            other => Err(UnknownAlgorithm(other)),
        }
    }
}

/// A signature algorithm code this version does not know.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnknownAlgorithm(pub u32);

impl core::fmt::Display for UnknownAlgorithm {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(formatter, "unknown signature algorithm code {}", self.0)
    }
}

/// One signature over a checkpoint root.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignatureSlot {
    /// Wire code of the signature algorithm (see [`AlgorithmId`]).
    pub alg: u32,
    /// SHA-256 of the signer's public key.
    pub key_id: [u8; 32],
    /// Unix seconds at which the signature was made.
    pub signed_at: u64,
    /// The signature bytes.
    pub bytes: Vec<u8>,
}

impl SignatureSlot {
    /// The algorithm, when this version knows its code.
    pub fn algorithm(&self) -> Result<AlgorithmId, UnknownAlgorithm> {
        AlgorithmId::from_code(self.alg)
    }
}

/// A checkpoint with one signature slot per algorithm (the v2 shape).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckpointV2 {
    /// Number of leaves the tree had when the root was computed.
    pub tree_size: u64,
    /// Merkle root at that size.
    pub root: [u8; 32],
    /// Signatures over the root.
    pub signatures: Vec<SignatureSlot>,
}

/// Domain separator mixed into every checkpoint signature.
pub const CHECKPOINT_SIGNING_DOMAIN: &[u8] = b"nexus-acp/checkpoint/v2\0";

impl CheckpointV2 {
    /// The bytes every signature slot signs: the domain, the tree size and the root.
    #[must_use]
    pub fn signing_message(&self) -> Vec<u8> {
        let mut message = Vec::with_capacity(CHECKPOINT_SIGNING_DOMAIN.len() + 8 + 32);
        message.extend_from_slice(CHECKPOINT_SIGNING_DOMAIN);
        message.extend_from_slice(&self.tree_size.to_be_bytes());
        message.extend_from_slice(&self.root);
        message
    }

    /// Lift a v1 [`Checkpoint`] into the v2 shape, keeping its Ed25519 slot.
    #[must_use]
    pub fn from_v1(checkpoint: &Checkpoint, ed25519: SignatureSlot) -> Self {
        Self {
            tree_size: checkpoint.tree_size,
            root: checkpoint.root,
            signatures: vec![ed25519],
        }
    }
}

/// How the host acts on a verdict.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VerifyMode {
    /// Shadow canary: accept everything, record what `Enforce` would decide.
    Observe,
    /// Apply the decision.
    Enforce,
}

impl VerifyMode {
    /// Stable label for metrics and cache keys.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Observe => "observe",
            Self::Enforce => "enforce",
        }
    }
}

/// What the verifier decided.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VerifyDecision {
    /// The checkpoint satisfies the policy.
    Accept,
    /// The checkpoint does not satisfy the policy.
    Reject,
}

/// What `Enforce` would have decided, carried by an `Observe` verdict.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShadowVerdict {
    /// The decision `Enforce` would have made.
    pub decision: VerifyDecision,
    /// The rule that produced it.
    pub rule_id: &'static str,
}

/// The result of verifying one checkpoint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VerifyVerdict {
    /// The decision to apply.
    pub decision: VerifyDecision,
    /// The rule that produced the applied decision.
    pub rule_id: &'static str,
    /// In `Observe`: what `Enforce` would have decided. `None` in `Enforce`.
    pub shadow: Option<ShadowVerdict>,
}

/// The policy a host applies when accepting a checkpoint.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerifyPolicy {
    /// Version of the policy document; it is carried into cache keys.
    pub version: u32,
    /// Algorithms the host trusts for a checkpoint signature.
    pub trusted_algs: Vec<AlgorithmId>,
    /// How many trusted signatures a checkpoint needs.
    pub min_signatures: usize,
}

impl VerifyPolicy {
    /// SHA-256 over the canonical JSON form of the policy.
    ///
    /// `canonical_strict` keeps rejecting floats and duplicate keys here too.
    pub fn policy_hash(&self) -> Result<[u8; 32], VerifyKeyError> {
        let value = serde_json::to_value(self)?;
        let canonical = canonical_strict(&value)
            .map_err(|error| VerifyKeyError::Canonical(error.to_string()))?;
        Ok(Sha256::digest(canonical).into())
    }

    /// Cache key for one verify outcome.
    ///
    /// The `vk:` namespace cannot collide with the tool-call keys of
    /// `verdict_cache_key`, and the mode is part of the key so an `Observe`
    /// result is never served to `Enforce`.
    pub fn verify_cache_key(
        &self,
        mode: VerifyMode,
        root: &[u8; 32],
        tree_size: u64,
        signatures_hash: &[u8; 32],
    ) -> Result<String, VerifyKeyError> {
        let policy_hash = self.policy_hash()?;
        let mut key = String::with_capacity(4 + 32 + 32 + 8 + 32);
        write!(
            &mut key,
            "vk:{}:{}:{}:{}:{}",
            self.version,
            mode.as_str(),
            hex(&policy_hash),
            tree_size,
            hex(root),
        )
        .expect("writing to a String cannot fail");
        write!(&mut key, ":{}", hex(signatures_hash)).expect("writing to a String cannot fail");
        Ok(key)
    }
}

/// Failure to compute a verify cache key.
#[derive(Debug, thiserror::Error)]
pub enum VerifyKeyError {
    /// The policy could not be serialized as JSON data.
    #[error("cannot serialize the verify policy: {0}")]
    Serialize(#[from] serde_json::Error),
    /// The policy could not be canonicalized.
    #[error("cannot canonicalize the verify policy: {0}")]
    Canonical(String),
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        write!(&mut out, "{byte:02x}").expect("writing to a String cannot fail");
    }
    out
}

/// Verify one signed checkpoint under `policy`, in the given mode.
///
/// Pure and allocation-free: the caller owns recording and acting.
#[must_use]
pub fn verify_with_mode(
    signed: &CheckpointV2,
    policy: &VerifyPolicy,
    mode: VerifyMode,
) -> VerifyVerdict {
    let (decision, rule_id) = verify_enforced(signed, policy);
    match mode {
        VerifyMode::Enforce => VerifyVerdict {
            decision,
            rule_id,
            shadow: None,
        },
        VerifyMode::Observe => VerifyVerdict {
            decision: VerifyDecision::Accept,
            rule_id: "V1.observe_accept",
            shadow: Some(ShadowVerdict { decision, rule_id }),
        },
    }
}

fn verify_enforced(signed: &CheckpointV2, policy: &VerifyPolicy) -> (VerifyDecision, &'static str) {
    if signed
        .signatures
        .iter()
        .any(|slot| slot.algorithm().is_err())
    {
        return (VerifyDecision::Reject, "V1.unknown_algorithm");
    }
    let trusted = signed
        .signatures
        .iter()
        .filter(|slot| policy.trusted_algs.iter().any(|alg| alg.code() == slot.alg))
        .count();
    if policy.trusted_algs.is_empty() || trusted == 0 {
        return (VerifyDecision::Reject, "V1.no_trusted_algorithm");
    }
    if trusted < policy.min_signatures {
        return (VerifyDecision::Reject, "V1.insufficient_signatures");
    }
    (VerifyDecision::Accept, "V1.trusted_algorithm")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slot(algorithm: AlgorithmId, seed: u8) -> SignatureSlot {
        SignatureSlot {
            alg: algorithm.code(),
            key_id: [seed; 32],
            signed_at: 1_767_225_600,
            bytes: vec![seed; 8],
        }
    }

    fn checkpoint(slots: Vec<SignatureSlot>) -> CheckpointV2 {
        CheckpointV2 {
            tree_size: 3,
            root: [0xde; 32],
            signatures: slots,
        }
    }

    fn policy(trusted: Vec<AlgorithmId>, min: usize) -> VerifyPolicy {
        VerifyPolicy {
            version: 1,
            trusted_algs: trusted,
            min_signatures: min,
        }
    }

    #[test]
    fn observe_shadow_equals_enforce_decision() {
        let cases = [
            (
                checkpoint(vec![slot(AlgorithmId::Ed25519, 1)]),
                policy(vec![AlgorithmId::Ed25519], 1),
            ),
            (
                checkpoint(vec![slot(AlgorithmId::Ed25519, 1)]),
                policy(vec![AlgorithmId::MlDsa65], 1),
            ),
            (
                checkpoint(vec![slot(AlgorithmId::MlDsa65, 2)]),
                policy(vec![AlgorithmId::MlDsa65], 2),
            ),
            (
                checkpoint(vec![SignatureSlot {
                    alg: 99,
                    ..slot(AlgorithmId::Ed25519, 1)
                }]),
                policy(vec![AlgorithmId::Ed25519], 1),
            ),
        ];
        for (signed, policy) in cases {
            let enforced = verify_with_mode(&signed, &policy, VerifyMode::Enforce);
            let observed = verify_with_mode(&signed, &policy, VerifyMode::Observe);
            assert_eq!(observed.decision, VerifyDecision::Accept, "observe accepts");
            assert_eq!(observed.rule_id, "V1.observe_accept");
            let shadow = observed.shadow.expect("observe carries a shadow");
            assert_eq!(
                shadow.decision, enforced.decision,
                "the shadow must not lie"
            );
            assert_eq!(shadow.rule_id, enforced.rule_id);
        }
    }

    #[test]
    fn verify_policy_2035_rejects_ed25519_only_checkpoint() {
        // A policy from the post-quantum migration era no longer trusts Ed25519.
        let signed = checkpoint(vec![slot(AlgorithmId::Ed25519, 1)]);
        let policy = policy(vec![AlgorithmId::MlDsa65], 1);
        let verdict = verify_with_mode(&signed, &policy, VerifyMode::Enforce);
        assert_eq!(verdict.decision, VerifyDecision::Reject);
        assert_eq!(verdict.rule_id, "V1.no_trusted_algorithm");
    }

    #[test]
    fn trusted_fully_signed_checkpoint_is_accepted() {
        let signed = checkpoint(vec![
            slot(AlgorithmId::Ed25519, 1),
            slot(AlgorithmId::MlDsa65, 2),
        ]);
        let policy = policy(vec![AlgorithmId::Ed25519, AlgorithmId::MlDsa65], 2);
        let verdict = verify_with_mode(&signed, &policy, VerifyMode::Enforce);
        assert_eq!(verdict.decision, VerifyDecision::Accept);
        assert_eq!(verdict.rule_id, "V1.trusted_algorithm");
    }

    #[test]
    fn too_few_trusted_signatures_are_rejected() {
        let signed = checkpoint(vec![slot(AlgorithmId::Ed25519, 1)]);
        let policy = policy(vec![AlgorithmId::Ed25519], 2);
        let verdict = verify_with_mode(&signed, &policy, VerifyMode::Enforce);
        assert_eq!(verdict.decision, VerifyDecision::Reject);
        assert_eq!(verdict.rule_id, "V1.insufficient_signatures");
    }

    #[test]
    fn unknown_algorithm_codes_are_typed_rejects() {
        assert_eq!(AlgorithmId::from_code(0), Ok(AlgorithmId::Ed25519));
        assert!(AlgorithmId::from_code(42).is_err());
        let signed = checkpoint(vec![SignatureSlot {
            alg: 42,
            ..slot(AlgorithmId::Ed25519, 1)
        }]);
        let verdict = verify_with_mode(
            &signed,
            &policy(vec![AlgorithmId::Ed25519], 1),
            VerifyMode::Enforce,
        );
        assert_eq!(verdict.decision, VerifyDecision::Reject);
        assert_eq!(verdict.rule_id, "V1.unknown_algorithm");
    }

    #[test]
    fn policy_parses_from_data_and_hashes_canonically() {
        let policy: VerifyPolicy = serde_json::from_str(
            r#"{"version": 2, "trusted_algs": ["ed25519", "ml_dsa65"], "min_signatures": 2}"#,
        )
        .expect("policy from data");
        assert_eq!(policy.trusted_algs.len(), 2);
        assert_eq!(
            policy.policy_hash().expect("hash"),
            policy.policy_hash().expect("hash")
        );
    }

    #[test]
    fn cache_keys_separate_modes_policies_and_roots() {
        let policy = policy(vec![AlgorithmId::Ed25519], 1);
        let other = VerifyPolicy {
            version: 2,
            ..policy.clone()
        };
        let signatures = [7u8; 32];
        let root = [0xde; 32];
        let observe = policy
            .verify_cache_key(VerifyMode::Observe, &root, 3, &signatures)
            .expect("key");
        let enforce = policy
            .verify_cache_key(VerifyMode::Enforce, &root, 3, &signatures)
            .expect("key");
        assert!(observe.starts_with("vk:"));
        assert_ne!(observe, enforce, "modes never share a key");
        assert_ne!(
            enforce,
            other
                .verify_cache_key(VerifyMode::Enforce, &root, 3, &signatures)
                .expect("key"),
            "different policies never share a key"
        );
        assert_ne!(
            enforce,
            policy
                .verify_cache_key(VerifyMode::Enforce, &[1u8; 32], 3, &signatures)
                .expect("key"),
            "different roots never share a key"
        );
    }

    #[test]
    fn signing_message_covers_domain_tree_size_and_root() {
        let base = checkpoint(vec![slot(AlgorithmId::Ed25519, 1)]);
        let message = base.signing_message();
        assert!(message.starts_with(CHECKPOINT_SIGNING_DOMAIN));
        assert_eq!(
            &message[CHECKPOINT_SIGNING_DOMAIN.len()..][..8],
            &base.tree_size.to_be_bytes()
        );
        assert_eq!(&message[CHECKPOINT_SIGNING_DOMAIN.len() + 8..], &base.root);
        let mut other = base.clone();
        other.signatures.clear();
        assert_eq!(
            other.signing_message(),
            message,
            "signatures are not signed"
        );
        other.root = [1u8; 32];
        assert_ne!(other.signing_message(), message);
    }

    #[test]
    fn v1_checkpoints_lift_into_the_v2_shape() {
        let v1 = Checkpoint {
            tree_size: 5,
            root: [9u8; 32],
        };
        let lifted = CheckpointV2::from_v1(&v1, slot(AlgorithmId::Ed25519, 1));
        assert_eq!(lifted.tree_size, 5);
        assert_eq!(lifted.root, [9u8; 32]);
        assert_eq!(lifted.signatures.len(), 1);
    }
}
