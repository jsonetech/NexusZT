//! Double-signing of checkpoints: Ed25519 plus ML-DSA-65.
//!
//! Each checkpoint is signed once per algorithm and both slots travel
//! together in a [`CheckpointV2`]. A verifier's `VerifyPolicy` decides how
//! many of them it trusts, which is what makes the post-quantum migration a
//! policy change instead of a flag day.

use anyhow::{anyhow, bail, Result};
use nexus_acp::spi::Checkpoint;
use nexus_acp::verify_policy::{AlgorithmId, CheckpointV2, SignatureSlot};
use nexus_crypto::ml_dsa::{verify_ml_dsa_65, MlDsaSigner};
use nexus_crypto::{verify_ed25519_receipt, Ed25519ReceiptSigner};
use sha2::{Digest, Sha256};

/// Signs one checkpoint with every algorithm in the current migration set.
pub struct DoubleSigner {
    ed25519: Ed25519ReceiptSigner,
    ml_dsa: MlDsaSigner,
}

impl DoubleSigner {
    /// Build the signer from persisted key material.
    #[must_use]
    pub fn new(ed25519: Ed25519ReceiptSigner, ml_dsa: MlDsaSigner) -> Self {
        Self { ed25519, ml_dsa }
    }

    /// Sign `checkpoint` once per algorithm, stamping each slot with `signed_at`.
    pub fn sign(&self, checkpoint: &Checkpoint, signed_at: u64) -> Result<CheckpointV2> {
        let unsigned = CheckpointV2 {
            tree_size: checkpoint.tree_size,
            root: checkpoint.root,
            signatures: Vec::new(),
        };
        let message = unsigned.signing_message();
        let ed25519_key_id: [u8; 32] = Sha256::digest(self.ed25519.public_key_bytes()).into();
        Ok(CheckpointV2 {
            tree_size: checkpoint.tree_size,
            root: checkpoint.root,
            signatures: vec![
                SignatureSlot {
                    alg: AlgorithmId::Ed25519.code(),
                    key_id: ed25519_key_id,
                    signed_at,
                    bytes: self.ed25519.sign(&message).to_vec(),
                },
                SignatureSlot {
                    alg: AlgorithmId::MlDsa65.code(),
                    key_id: self.ml_dsa.key_id(),
                    signed_at,
                    bytes: self.ml_dsa.sign(&message)?,
                },
            ],
        })
    }

    /// Sign a 32-byte digest once per algorithm (Ed25519 + ML-DSA-65),
    /// returning the signature slots to attach to a receipt.
    pub fn sign_digest(&self, digest: &[u8; 32], signed_at: u64) -> Result<Vec<SignatureSlot>> {
        let ed25519_key_id: [u8; 32] = Sha256::digest(self.ed25519.public_key_bytes()).into();
        Ok(vec![
            SignatureSlot {
                alg: AlgorithmId::Ed25519.code(),
                key_id: ed25519_key_id,
                signed_at,
                bytes: self.ed25519.sign(digest).to_vec(),
            },
            SignatureSlot {
                alg: AlgorithmId::MlDsa65.code(),
                key_id: self.ml_dsa.key_id(),
                signed_at,
                bytes: self.ml_dsa.sign(digest)?,
            },
        ])
    }

    /// Algorithms actively produced by this double signer.
    #[must_use]
    pub const fn signing_algorithms(&self) -> &'static [&'static str] {
        &["ed25519", "ml-dsa-65"]
    }

    /// SHA-256 key identifier of the ML-DSA-65 signing key.
    #[must_use]
    pub fn ml_dsa_key_id(&self) -> [u8; 32] {
        self.ml_dsa.key_id()
    }

    /// Raw ML-DSA-65 public key bytes.
    #[must_use]
    pub fn ml_dsa_public_key_bytes(&self) -> Vec<u8> {
        self.ml_dsa.public_key_bytes()
    }

    /// SHA-256 key identifier of the Ed25519 signing key.
    #[must_use]
    pub fn ed25519_key_id(&self) -> [u8; 32] {
        Sha256::digest(self.ed25519.public_key_bytes()).into()
    }

    /// Raw Ed25519 public key bytes.
    #[must_use]
    pub fn ed25519_public_key_bytes(&self) -> [u8; 32] {
        self.ed25519.public_key_bytes()
    }

    /// Check that every slot of `signed` verifies against this signer's keys.
    pub fn verify(&self, signed: &CheckpointV2) -> Result<()> {
        let message = signed.signing_message();
        let ed25519 = slot(signed, AlgorithmId::Ed25519)?;
        let ed25519_key = self.ed25519.public_key_bytes();
        let ed25519_signature: [u8; 64] = ed25519
            .bytes
            .as_slice()
            .try_into()
            .map_err(|_| anyhow!("the Ed25519 slot does not hold 64 bytes"))?;
        verify_ed25519_receipt(&ed25519_key, &message, &ed25519_signature)
            .map_err(|error| anyhow!("the Ed25519 slot does not verify: {error}"))?;

        let ml_dsa = slot(signed, AlgorithmId::MlDsa65)?;
        verify_ml_dsa_65(&self.ml_dsa.public_key_bytes(), &message, &ml_dsa.bytes)
            .map_err(|error| anyhow!("the ML-DSA-65 slot does not verify: {error}"))?;
        Ok(())
    }
}

fn slot(signed: &CheckpointV2, algorithm: AlgorithmId) -> Result<&SignatureSlot> {
    signed
        .signatures
        .iter()
        .find(|slot| slot.alg == algorithm.code())
        .ok_or_else(|| anyhow!("the checkpoint has no {} slot", algorithm_name(algorithm)))
}

fn algorithm_name(algorithm: AlgorithmId) -> &'static str {
    match algorithm {
        AlgorithmId::Ed25519 => "Ed25519",
        AlgorithmId::MlDsa44 => "ML-DSA-44",
        AlgorithmId::MlDsa65 => "ML-DSA-65",
        AlgorithmId::MlDsa87 => "ML-DSA-87",
    }
}

/// Verify a double-signed checkpoint under a policy that trusts both algorithms.
pub fn verify_checkpoint_policy(
    signed: &CheckpointV2,
    policy: &nexus_acp::verify_policy::VerifyPolicy,
) -> Result<()> {
    let verdict = nexus_acp::verify_policy::verify_with_mode(
        signed,
        policy,
        nexus_acp::verify_policy::VerifyMode::Enforce,
    );
    if verdict.decision != nexus_acp::verify_policy::VerifyDecision::Accept {
        bail!(
            "the checkpoint is rejected by the policy: {}",
            verdict.rule_id
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use nexus_acp::verify_policy::{verify_with_mode, VerifyDecision, VerifyMode, VerifyPolicy};

    fn signer() -> DoubleSigner {
        DoubleSigner::new(
            Ed25519ReceiptSigner::from_bytes(&[3u8; 32]),
            MlDsaSigner::from_seed(&[4u8; 32]).expect("ml-dsa key"),
        )
    }

    fn checkpoint() -> Checkpoint {
        Checkpoint {
            tree_size: 3,
            root: [0xde; 32],
        }
    }

    #[test]
    fn signs_one_slot_per_algorithm_and_both_verify() {
        let signer = signer();
        let signed = signer.sign(&checkpoint(), 1_767_225_600).expect("sign");
        assert_eq!(signed.signatures.len(), 2);
        assert!(signed
            .signatures
            .iter()
            .any(|slot| slot.alg == AlgorithmId::Ed25519.code()));
        assert!(signed
            .signatures
            .iter()
            .any(|slot| slot.alg == AlgorithmId::MlDsa65.code()));
        signer.verify(&signed).expect("both slots verify");
    }

    #[test]
    fn a_policy_trusting_both_algorithms_accepts_the_checkpoint() {
        let signer = signer();
        let signed = signer.sign(&checkpoint(), 1_767_225_600).expect("sign");
        let policy = VerifyPolicy {
            version: 1,
            trusted_algs: vec![AlgorithmId::Ed25519, AlgorithmId::MlDsa65],
            min_signatures: 2,
        };
        let verdict = verify_with_mode(&signed, &policy, VerifyMode::Enforce);
        assert_eq!(
            verdict.decision,
            VerifyDecision::Accept,
            "{}",
            verdict.rule_id
        );
        verify_checkpoint_policy(&signed, &policy).expect("policy accepts");
    }

    #[test]
    fn a_tampered_root_breaks_both_slots() {
        let signer = signer();
        let mut signed = signer.sign(&checkpoint(), 1_767_225_600).expect("sign");
        signed.root = [0x01; 32];
        assert!(signer.verify(&signed).is_err());
    }
}
