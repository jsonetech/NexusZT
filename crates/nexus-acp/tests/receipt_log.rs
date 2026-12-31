// SPDX-License-Identifier: Apache-2.0
//! The receipt log on disk: chain recovery across restarts, torn writes, tampering, and
//! the difference between "internally consistent" and "signed by our key".

use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use ed25519_dalek::{Signer as _, SigningKey};
use nexus_acp::{
    build_v1_1, compute_kid, is_signed_by, sign_with_spi, verify_receipt_strict,
    verify_receipt_trusted, DecidedBy, Decision, ReceiptBuildInput, ReceiptError, ReceiptSigner,
    ReceiptStore, SignError, SignedReceipt, TurnCounters, Verdict, GENESIS_PREV_HASH,
};
use serde_json::json;

struct TestSigner {
    key: SigningKey,
    kid: String,
}

impl TestSigner {
    fn new(seed: u8) -> Self {
        let key = SigningKey::from_bytes(&[seed; 32]);
        let kid = compute_kid(&key.verifying_key().to_bytes());
        Self { key, kid }
    }
}

impl ReceiptSigner for TestSigner {
    fn kid(&self) -> String {
        self.kid.clone()
    }
    fn public_key_bytes(&self) -> [u8; 32] {
        self.key.verifying_key().to_bytes()
    }
    fn sign(&self, payload: &[u8]) -> Result<Vec<u8>, SignError> {
        Ok(self.key.sign(payload).to_bytes().to_vec())
    }
}

fn receipt(signer: &TestSigner, session: &str, seq: u64, prev_hash: &str) -> SignedReceipt {
    let params = json!({
        "sessionId": session,
        "toolCall": { "toolCallId": format!("tc-{seq}"), "kind": "read" }
    });
    let verdict = Verdict {
        decision: Decision::Allow,
        option_id: None,
        rule_id: "K3.allow_kind",
    };
    let body = build_v1_1(&ReceiptBuildInput {
        params: &params,
        verdict: &verdict,
        policy_hash: "aa",
        counters: &TurnCounters::default(),
        ts: "2026-12-12T00:00:00Z",
        kid: &signer.kid(),
        seq,
        prev_hash,
        decided_by: DecidedBy::Policy,
        final_outcome: json!({ "outcome": "selected" }),
        breaker_open: false,
        redaction: "root-relative",
    });
    sign_with_spi(signer, body).expect("signing succeeds")
}

/// `len` receipts of one session, each chained to the previous one.
fn chain(signer: &TestSigner, session: &str, len: u64) -> Vec<SignedReceipt> {
    let mut out: Vec<SignedReceipt> = Vec::new();
    for seq in 0..len {
        let prev = out.last().map_or_else(
            || GENESIS_PREV_HASH.to_owned(),
            |r| r.payload_sha256.clone(),
        );
        out.push(receipt(signer, session, seq, &prev));
    }
    out
}

fn scratch(label: &str) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "nexus-acp-{label}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::SeqCst)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

/// Appends bytes exactly as given, the way a crash in the middle of a write would.
fn append_raw(path: &Path, bytes: &[u8]) {
    OpenOptions::new()
        .append(true)
        .open(path)
        .expect("open for append")
        .write_all(bytes)
        .expect("append");
}

#[test]
fn recovery_continues_every_session_from_its_last_receipt() {
    let dir = scratch("recover");
    let store = ReceiptStore::new(dir.join("r.jsonl"));
    let signer = TestSigner::new(1);
    let s1 = chain(&signer, "s1", 3);
    let s2 = chain(&signer, "s2", 1);
    for receipt in [&s1[0], &s2[0], &s1[1], &s1[2]] {
        store.append(receipt).unwrap();
    }

    let recovery = store.recover_chains().unwrap();
    assert!(recovery.skipped_lines.is_empty());
    assert_eq!(
        recovery.chains.get("s1"),
        Some(&(3, s1[2].payload_sha256.clone()))
    );
    assert_eq!(
        recovery.chains.get("s2"),
        Some(&(1, s2[0].payload_sha256.clone()))
    );
    assert_eq!(store.load_last_chains().unwrap(), recovery.chains);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn read_recent_returns_the_newest_receipts_first_up_to_the_limit() {
    let dir = scratch("recent");
    let store = ReceiptStore::new(dir.join("r.jsonl"));
    for receipt in chain(&TestSigner::new(1), "s1", 5) {
        store.append(&receipt).unwrap();
    }

    let seqs = |limit: usize| -> Vec<u64> {
        store
            .read_recent(limit)
            .unwrap()
            .iter()
            .map(|r| r.receipt["seq"].as_u64().unwrap())
            .collect()
    };
    assert_eq!(seqs(3), vec![4, 3, 2]);
    assert_eq!(seqs(100), vec![4, 3, 2, 1, 0]);
    assert!(seqs(0).is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_missing_log_recovers_nothing() {
    let store = ReceiptStore::new(scratch("missing").join("none.jsonl"));
    let recovery = store.recover_chains().unwrap();
    assert!(recovery.chains.is_empty());
    assert!(recovery.skipped_lines.is_empty());
    assert!(store.read_recent(10).unwrap().is_empty());
}

#[test]
fn a_torn_line_is_set_aside_before_the_next_receipt_and_reported_at_the_end() {
    let dir = scratch("torn");
    let path = dir.join("r.jsonl");
    let store = ReceiptStore::new(&path);
    let receipts = chain(&TestSigner::new(1), "s1", 2);

    store.append(&receipts[0]).unwrap();
    // A crash in the middle of the next write leaves a fragment without a newline...
    append_raw(&path, br#"{"receipt":{"v":"1.1","sessionId":"s1""#);
    // ...and the next append moves it out of the log before writing.
    store.append(&receipts[1]).unwrap();
    let kept = std::fs::read_to_string(dir.join("r.jsonl.torn")).unwrap();
    assert!(kept.starts_with("{\"receipt\""), "{kept}");
    // A fragment still at the end of the log is skipped and reported.
    append_raw(&path, b"{\"receipt\"");

    let recovery = store.recover_chains().unwrap();
    assert_eq!(recovery.skipped_lines, vec![3]);
    assert_eq!(
        recovery.chains.get("s1"),
        Some(&(2, receipts[1].payload_sha256.clone()))
    );
    assert_eq!(store.read_recent(10).unwrap().len(), 2);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_write_torn_inside_a_multibyte_character_is_a_torn_line_and_not_an_io_error() {
    let dir = scratch("utf8");
    let path = dir.join("r.jsonl");
    let store = ReceiptStore::new(&path);
    let receipts = chain(&TestSigner::new(1), "s1", 2);

    store.append(&receipts[0]).unwrap();
    // "é" is 0xC3 0xA9; the process died after the first byte.
    append_raw(&path, b"{\"note\":\"caf\xC3");
    store.append(&receipts[1]).unwrap();

    let recovery = store
        .recover_chains()
        .expect("a torn line is not corruption");
    assert!(recovery.skipped_lines.is_empty());
    assert!(std::fs::read(dir.join("r.jsonl.torn"))
        .unwrap()
        .starts_with(b"{\"note\":\"caf\xC3"));
    assert_eq!(
        recovery.chains.get("s1"),
        Some(&(2, receipts[1].payload_sha256.clone()))
    );
    assert_eq!(store.read_recent(10).unwrap().len(), 2);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_deleted_receipt_is_an_error_even_at_the_end_of_the_log() {
    let dir = scratch("deleted");
    let store = ReceiptStore::new(dir.join("r.jsonl"));
    let receipts = chain(&TestSigner::new(1), "s1", 3);
    store.append(&receipts[0]).unwrap();
    store.append(&receipts[2]).unwrap(); // receipts[1] is gone

    let err = store
        .recover_chains()
        .expect_err("a broken chain must not be continued");
    assert!(
        matches!(&err, ReceiptError::VerificationFailed(reason) if reason.contains("prevHash")),
        "{err}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_tampered_receipt_is_an_error() {
    let dir = scratch("tampered");
    let store = ReceiptStore::new(dir.join("r.jsonl"));
    let mut receipts = chain(&TestSigner::new(1), "s1", 2);
    receipts[1].receipt["ruleId"] = json!("K9.tampered");
    store.append(&receipts[0]).unwrap();
    store.append(&receipts[1]).unwrap();

    assert!(matches!(
        store.recover_chains(),
        Err(ReceiptError::VerificationFailed(_))
    ));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn trusted_verification_only_accepts_the_trusted_key() {
    let ours = TestSigner::new(1);
    let attacker = TestSigner::new(9);
    let our_key = ours.public_key_bytes();

    let genuine = receipt(&ours, "s1", 0, GENESIS_PREV_HASH);
    assert!(is_signed_by(&genuine, &our_key));
    assert!(verify_receipt_trusted(&genuine, Some(GENESIS_PREV_HASH), &our_key).is_ok());

    // A forgery is perfectly well formed, so the self-consistency check accepts it...
    let forged = receipt(&attacker, "s1", 0, GENESIS_PREV_HASH);
    assert!(verify_receipt_strict(&forged, Some(GENESIS_PREV_HASH)).is_ok());
    // ...but it was not signed by us.
    assert!(!is_signed_by(&forged, &our_key));
    assert!(matches!(
        verify_receipt_trusted(&forged, Some(GENESIS_PREV_HASH), &our_key),
        Err(ReceiptError::VerificationFailed(_))
    ));

    // Pasting our public key into the forgery does not help: the signature and the key id
    // no longer match it.
    let mut relabelled = forged.clone();
    relabelled.public_key_hex = genuine.public_key_hex.clone();
    assert!(is_signed_by(&relabelled, &our_key));
    assert!(verify_receipt_trusted(&relabelled, Some(GENESIS_PREV_HASH), &our_key).is_err());
}

#[test]
fn a_receipt_with_an_unreadable_public_key_is_not_signed_by_anyone_we_trust() {
    let ours = TestSigner::new(1);
    let mut broken = receipt(&ours, "s1", 0, GENESIS_PREV_HASH);
    broken.public_key_hex = "not hex".to_owned();
    assert!(!is_signed_by(&broken, &ours.public_key_bytes()));
}
