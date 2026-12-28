//! The self-audit loop (Fase 4, F4-4): an agent queries and verifies its own
//! receipts offline.
//!
//! [`SelfAuditor`] fetches the agent's sealed receipt envelopes through the
//! [`ReceiptArchivePort`] and verifies three independent facts with the pure
//! `nexus-verify` library — no gateway, no network, no clock:
//!
//! 1. **Signature**: every envelope is a strictly valid Evidence-Plane receipt
//!    (kinds `8..=13`) via [`nexus_verify::audit_agent_receipt_envelope`].
//! 2. **Chain**: consecutive receipts link by `prevHash == previous
//!    payloadSha256`; a sequence gap is reported honestly, never guessed.
//! 3. **Checkpoint quorum** (optional): when the host supplies the D2
//!    checkpoint note and witness directory, [`SelfAuditor::audit_with_checkpoint`]
//!    runs [`nexus_verify::verify_receipt_self_audit`], including the
//!    anchored-root binding.
//!
//! Merkle inclusion (RFC 9162) of an individual leaf needs the inclusion
//! proof from the anchoring service; [`audit_inclusion_proof`] verifies one
//! when the host supplies it.

use std::sync::Arc;

use nexus_verify::{
    audit_agent_receipt_envelope, verify_receipt_self_audit, CheckpointNote, SelfAuditInput,
    SelfAuditVerdict, WitnessDirectory,
};
use serde_json::Value;

use crate::interceptor::{InterceptorError, ReceiptArchivePort};

/// One receipt that failed the self-audit, with the reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelfAuditFailureItem {
    /// `payload_sha256` of the failed envelope (its receipt id), or a marker
    /// when the envelope could not even be read.
    pub receipt_id: String,
    /// Why the audit failed (typed label plus detail).
    pub error: String,
}

/// Result of auditing the agent's recent receipts.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SelfAuditReport {
    /// How many envelopes were fetched and checked.
    pub checked: usize,
    /// How many envelopes passed the signature check.
    pub valid: usize,
    /// Chain links verified (`prevHash` matched the previous `payloadSha256`).
    pub chain_links_verified: usize,
    /// Sequence gaps in the fetched window: links that could not be verified
    /// because the previous receipt was not fetched. Never counted as valid.
    pub chain_gaps: usize,
    /// Broken chain links: the previous receipt was present but `prevHash`
    /// did not match.
    pub chain_breaks: Vec<SelfAuditFailureItem>,
    /// Envelopes that failed the signature/kind/retention checks.
    pub failures: Vec<SelfAuditFailureItem>,
}

impl SelfAuditReport {
    /// `true` when every checked envelope verified and no chain break was
    /// found. Gaps alone do not fail the report (the window may simply start
    /// mid-chain), but they are reported.
    #[must_use]
    pub const fn is_clean(&self) -> bool {
        self.checked == self.valid && self.chain_breaks.is_empty()
    }
}

/// The D2 checkpoint evidence an agent audits against (F4-1/F4-4).
pub struct CheckpointAudit {
    /// The D2 checkpoint note text (`CheckpointNote::from_note_text` parses
    /// it).
    pub note_text: String,
    /// The witness directory supplying the cosigners' public keys.
    pub directory: WitnessDirectory,
    /// Minimum distinct-operator quorum (normally
    /// [`nexus_verify::DEFAULT_QUORUM`]).
    pub min_quorum: usize,
    /// The root the agent's chain was anchored to, as obtained from the
    /// anchoring service; the note must commit to it.
    pub anchored_root: Option<[u8; 32]>,
}

/// Audits the agent's own receipts offline.
pub struct SelfAuditor {
    archive: Arc<dyn ReceiptArchivePort>,
}

impl SelfAuditor {
    /// Builds an auditor over `archive`.
    #[must_use]
    pub fn new(archive: Arc<dyn ReceiptArchivePort>) -> Self {
        Self { archive }
    }

    /// Fetches the agent's recent receipts and verifies signatures and chain
    /// links.
    ///
    /// # Errors
    ///
    /// Returns [`InterceptorError`] when the archive port itself fails;
    /// audit failures are reported in the [`SelfAuditReport`], not raised.
    pub async fn audit_recent(
        &self,
        tenant_id: &str,
        agent_id: &str,
        limit: usize,
    ) -> Result<SelfAuditReport, InterceptorError> {
        let envelopes = self
            .archive
            .recent_receipts(tenant_id, agent_id, limit)
            .await?;
        Ok(audit_envelopes(&envelopes))
    }

    /// Verifies one receipt envelope against a D2 checkpoint note and the
    /// anchored-root binding.
    ///
    /// # Errors
    ///
    /// Returns `Err(detail)` when the note text cannot be parsed.
    pub fn audit_with_checkpoint(
        receipt: &Value,
        checkpoint: &CheckpointAudit,
    ) -> Result<SelfAuditVerdict, String> {
        let note = CheckpointNote::from_note_text(&checkpoint.note_text)
            .map_err(|err| format!("checkpoint note is malformed: {err}"))?;
        Ok(verify_receipt_self_audit(&SelfAuditInput {
            receipt,
            note: &note,
            directory: &checkpoint.directory,
            min_quorum: checkpoint.min_quorum,
            log_vkey: None,
            mldsa: None,
            anchored_root: checkpoint.anchored_root,
        }))
    }
}

/// Verifies a batch of sealed receipt envelopes: signatures plus chain links.
///
/// The envelopes are examined as fetched (the archive contract is newest
/// first); the chain check walks them in sequence order.
#[must_use]
pub fn audit_envelopes(envelopes: &[Value]) -> SelfAuditReport {
    let mut report = SelfAuditReport {
        checked: envelopes.len(),
        ..SelfAuditReport::default()
    };
    for envelope in envelopes {
        match audit_agent_receipt_envelope(envelope) {
            Ok(_) => report.valid += 1,
            Err(failure) => report.failures.push(SelfAuditFailureItem {
                receipt_id: envelope_id(envelope),
                error: format!("{}: envelope rejected", failure.as_str()),
            }),
        }
    }
    // Chain check in sequence order: `seq` ascending, consecutive links only.
    let mut ordered: Vec<&Value> = envelopes.iter().collect();
    ordered.sort_by_key(|envelope| envelope_seq(envelope));
    for window in ordered.windows(2) {
        let (previous, current) = (window[0], window[1]);
        let Some(previous_seq) = envelope_seq_u64(previous) else {
            continue;
        };
        let Some(current_seq) = envelope_seq_u64(current) else {
            continue;
        };
        if current_seq != previous_seq + 1 {
            report.chain_gaps += 1;
            continue;
        }
        let expected = previous
            .get("payloadSha256")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        // `prevHash` and `seq` live inside the envelope's `receipt` payload;
        // `payloadSha256` is an envelope-level field.
        let actual = current
            .get("receipt")
            .and_then(|receipt| receipt.get("prevHash"))
            .and_then(Value::as_str)
            .unwrap_or_default();
        if actual == expected && !expected.is_empty() {
            report.chain_links_verified += 1;
        } else {
            report.chain_breaks.push(SelfAuditFailureItem {
                receipt_id: envelope_id(current),
                error: format!(
                    "prevHash {} does not chain to payloadSha256 {} at seq {current_seq}",
                    shorten(actual),
                    shorten(&expected)
                ),
            });
        }
    }
    report
}

/// Verifies one RFC 9162 Merkle inclusion proof over a receipt leaf.
///
/// `leaf` is the SHA-256 leaf hash of the receipt line, `proof` the
/// inclusion path, and `root` the checkpoint root the log published. Returns
/// `true` only when the proof verifies against the root.
#[must_use]
pub fn audit_inclusion_proof(
    leaf: &[u8; 32],
    sequence: u64,
    tree_size: u64,
    proof: &[[u8; 32]],
    root: &[u8; 32],
) -> bool {
    nexus_acp::merkle::verify_inclusion(leaf, sequence, tree_size, proof, root)
}

fn envelope_id(envelope: &Value) -> String {
    envelope
        .get("payloadSha256")
        .and_then(Value::as_str)
        .unwrap_or("<unreadable>")
        .to_owned()
}

fn envelope_seq(envelope: &Value) -> u64 {
    envelope_seq_u64(envelope).unwrap_or(u64::MAX)
}

fn envelope_seq_u64(envelope: &Value) -> Option<u64> {
    envelope
        .get("receipt")
        .and_then(|receipt| receipt.get("seq"))
        .and_then(Value::as_u64)
}

fn shorten(hash: &str) -> String {
    hash.chars().take(12).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer as _, SigningKey};
    use nexus_acp::receipt::{
        build_v1_2, compute_kid, sign_with_spi, DecidedBy, ReceiptBuildInput, ReceiptKind,
        ReceiptV12BuildInput, GENESIS_PREV_HASH,
    };
    use nexus_acp::spi::{ReceiptSigner, SignError, TurnCounters};
    use nexus_verify::{
        CosignatureEvidence, NoteBody, SelfAuditFailure, WitnessKey, DEFAULT_QUORUM,
    };
    use serde_json::json;

    struct TestSigner(SigningKey);

    impl ReceiptSigner for TestSigner {
        fn kid(&self) -> String {
            compute_kid(&self.0.verifying_key().to_bytes())
        }
        fn public_key_bytes(&self) -> [u8; 32] {
            self.0.verifying_key().to_bytes()
        }
        fn sign(&self, payload: &[u8]) -> Result<Vec<u8>, SignError> {
            Ok(self.0.sign(payload).to_bytes().to_vec())
        }
    }

    /// Builds a sealed Evidence-Plane receipt envelope chained on `prev`.
    fn sealed_receipt(
        signer: &TestSigner,
        seq: u64,
        prev_hash: &str,
        kind: ReceiptKind,
        kind_code: u32,
    ) -> Value {
        let receipt = build_v1_2(&ReceiptV12BuildInput {
            base: ReceiptBuildInput {
                params: &json!({
                    "sessionId": "agent-session",
                    "toolCall": { "toolCallId": format!("call-{seq}"), "kind": "tool" },
                }),
                verdict: &nexus_acp::policy::Verdict {
                    decision: nexus_acp::policy::Decision::Allow,
                    option_id: None,
                    rule_id: "V0.agent_tool_call",
                },
                policy_hash: &"a".repeat(64),
                counters: &TurnCounters::default(),
                ts: "2026-12-28T00:00:00Z",
                kid: &signer.kid(),
                seq,
                prev_hash,
                decided_by: DecidedBy::Agent,
                final_outcome: json!({
                    "attestationCommitment": "b".repeat(64),
                    "commitmentAlg": "HMAC-SHA-256",
                    "kindCode": kind_code,
                }),
                breaker_open: false,
                redaction: "hash-only",
            },
            kind,
            decision_ref: None,
            posture_ref: None,
            gap: None,
        });
        serde_json::to_value(sign_with_spi(signer, receipt).expect("sign")).expect("json")
    }

    struct FakeArchive(Vec<Value>);

    #[async_trait::async_trait]
    impl ReceiptArchivePort for FakeArchive {
        async fn recent_receipts(
            &self,
            _tenant_id: &str,
            _agent_id: &str,
            limit: usize,
        ) -> Result<Vec<Value>, InterceptorError> {
            Ok(self.0.iter().take(limit).cloned().collect())
        }
    }

    #[tokio::test]
    async fn a_clean_chain_audits_green() {
        let signer = TestSigner(SigningKey::from_bytes(&[0x42; 32]));
        let first = sealed_receipt(&signer, 0, GENESIS_PREV_HASH, ReceiptKind::ProtocolEvent, 9);
        let second = sealed_receipt(
            &signer,
            1,
            first["payloadSha256"].as_str().expect("hash"),
            ReceiptKind::ProtocolEvent,
            9,
        );
        // Newest first, as the archive contract returns.
        let auditor = SelfAuditor::new(Arc::new(FakeArchive(vec![second.clone(), first.clone()])));
        let report = auditor
            .audit_recent("acme", "deployer", 10)
            .await
            .expect("audit");
        assert!(report.is_clean(), "{report:?}");
        assert_eq!(report.checked, 2);
        assert_eq!(report.valid, 2);
        assert_eq!(report.chain_links_verified, 1);
        assert_eq!(report.chain_gaps, 0);
    }

    #[tokio::test]
    async fn a_broken_chain_link_is_reported() {
        let signer = TestSigner(SigningKey::from_bytes(&[0x43; 32]));
        let first = sealed_receipt(&signer, 0, GENESIS_PREV_HASH, ReceiptKind::ProtocolEvent, 9);
        // Seal the second receipt chained to the wrong previous hash: its
        // envelope stays valid, but the link between the two must break.
        let second = sealed_receipt(&signer, 1, &"0".repeat(64), ReceiptKind::ProtocolEvent, 9);
        let report = audit_envelopes(&[second, first]);
        assert!(!report.is_clean());
        assert_eq!(report.chain_breaks.len(), 1);
        assert_eq!(report.valid, 2);
        assert_eq!(report.chain_links_verified, 0);
    }

    #[tokio::test]
    async fn a_sequence_gap_is_reported_honestly() {
        let signer = TestSigner(SigningKey::from_bytes(&[0x44; 32]));
        let first = sealed_receipt(&signer, 0, GENESIS_PREV_HASH, ReceiptKind::ProtocolEvent, 9);
        let third = sealed_receipt(
            &signer,
            2,
            first["payloadSha256"].as_str().expect("hash"),
            ReceiptKind::ProtocolEvent,
            9,
        );
        let report = audit_envelopes(&[third, first]);
        assert!(report.is_clean(), "a gap is not a break: {report:?}");
        assert_eq!(report.chain_gaps, 1);
        assert_eq!(report.chain_links_verified, 0);
    }

    #[tokio::test]
    async fn a_tampered_receipt_fails_the_signature_audit() {
        let signer = TestSigner(SigningKey::from_bytes(&[0x45; 32]));
        let mut receipt =
            sealed_receipt(&signer, 0, GENESIS_PREV_HASH, ReceiptKind::ProtocolEvent, 9);
        let signature = receipt["signatureHex"].as_str().expect("sig").to_owned();
        let mut chars: Vec<char> = signature.chars().collect();
        let last = chars.len() - 1;
        chars[last] = if chars[last] == '0' { '1' } else { '0' };
        receipt["signatureHex"] = json!(chars.into_iter().collect::<String>());
        let auditor = SelfAuditor::new(Arc::new(FakeArchive(vec![receipt])));
        let report = auditor
            .audit_recent("acme", "deployer", 10)
            .await
            .expect("audit");
        assert!(!report.is_clean());
        assert_eq!(report.valid, 0);
        assert_eq!(report.failures.len(), 1);
        assert!(report.failures[0].error.contains("invalid_signature"));
    }

    #[test]
    fn a_retention_seal_receipt_audits_with_its_commitment() {
        let signer = TestSigner(SigningKey::from_bytes(&[0x46; 32]));
        let receipt = sealed_receipt(
            &signer,
            0,
            GENESIS_PREV_HASH,
            ReceiptKind::RetentionSeal,
            13,
        );
        let verified = audit_agent_receipt_envelope(&receipt);
        assert!(verified.is_ok(), "{verified:?}");
        assert_eq!(verified.expect("code"), 13);
    }

    #[test]
    fn a_checkpoint_audit_verifies_quorum_and_root_binding() {
        use nexus_verify::CheckpointNote as Note;
        let signer = TestSigner(SigningKey::from_bytes(&[0x47; 32]));
        let receipt = sealed_receipt(&signer, 0, GENESIS_PREV_HASH, ReceiptKind::ProtocolEvent, 9);

        // Build a D2 note cosigned by two distinct operators.
        let keys: Vec<SigningKey> = (1..=2u8)
            .map(|byte| SigningKey::from_bytes(&[byte; 32]))
            .collect();
        let witnesses: Vec<WitnessKey> = keys
            .iter()
            .enumerate()
            .map(|(index, key)| {
                WitnessKey::new(
                    format!("w{}", index + 1),
                    format!("operator-{}", index + 1),
                    key.verifying_key().to_bytes(),
                )
            })
            .collect();
        let root = [0x42; 32];
        let body = NoteBody::new_opaque_from_log("tenant-a", 7, root).expect("body");
        let mut note = Note::unsigned(body.clone());
        for (index, key) in keys.iter().enumerate() {
            let timestamp = 1_700_000_000 + index as u64;
            note.cosignatures.push(CosignatureEvidence::ed25519(
                format!("w{}", index + 1),
                body.clone(),
                &key.verifying_key().to_bytes(),
                timestamp,
                key.sign(nexus_verify::cosignature_message(timestamp, &body).as_bytes())
                    .to_bytes(),
            ));
        }
        let note_text = note.to_note_text();

        let good = SelfAuditor::audit_with_checkpoint(
            &receipt,
            &CheckpointAudit {
                note_text: note_text.clone(),
                directory: WitnessDirectory {
                    witnesses: witnesses.clone(),
                },
                min_quorum: DEFAULT_QUORUM,
                anchored_root: Some(root),
            },
        )
        .expect("note parses");
        assert!(good.ok, "{:?}", good.detail);
        assert_eq!(good.receipt_kind, Some(9));

        // A different anchored root fails the binding.
        let bad = SelfAuditor::audit_with_checkpoint(
            &receipt,
            &CheckpointAudit {
                note_text,
                directory: WitnessDirectory { witnesses },
                min_quorum: DEFAULT_QUORUM,
                anchored_root: Some([0x99; 32]),
            },
        )
        .expect("note parses");
        assert!(!bad.ok);
        assert_eq!(bad.failure, Some(SelfAuditFailure::RootMismatch));
    }

    #[test]
    fn inclusion_proof_verification_delegates_to_rfc9162() {
        // A one-leaf tree: the root is the leaf hash itself.
        let leaf = [0xab; 32];
        assert!(audit_inclusion_proof(&leaf, 0, 1, &[], &leaf));
        assert!(!audit_inclusion_proof(&leaf, 0, 1, &[], &[0xcd; 32]));
    }

    #[test]
    fn an_unreadable_envelope_is_a_typed_failure() {
        let failure = audit_agent_receipt_envelope(&json!({}));
        assert!(failure.is_err());
        assert_eq!(
            failure.expect_err("malformed").as_str(),
            "malformed_receipt"
        );
    }
}
