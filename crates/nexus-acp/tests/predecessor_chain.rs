// SPDX-License-Identifier: Apache-2.0
//! Predecessor-link validation at the receipt loader and restore boundaries.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};

use ed25519_dalek::{Signer as _, SigningKey};
use nexus_acp::merkle::{leaf_hash, merkle_root};
use nexus_acp::{
    build_v1_1, compute_kid, sign_with_spi, validate_restore_predecessors, Checkpoint, DecidedBy,
    Decision, PredecessorRef, ReceiptBuildInput, ReceiptError, ReceiptSigner, ReceiptStore,
    SignError, SignedReceipt, TurnCounters, Verdict, GENESIS_PREV_HASH,
};
use serde_json::{json, Value};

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

fn receipt(
    signer: &TestSigner,
    session: &str,
    seq: u64,
    prev_hash: &str,
    predecessor: Option<&PredecessorRef>,
) -> SignedReceipt {
    let params = json!({
        "sessionId": session,
        "toolCall": { "toolCallId": format!("tc-{seq}"), "kind": "read" }
    });
    let verdict = Verdict {
        decision: Decision::Allow,
        option_id: None,
        rule_id: "K3.allow_kind",
    };
    let mut body = build_v1_1(&ReceiptBuildInput {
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
    if let Some(predecessor) = predecessor {
        body["predecessorRef"] = predecessor.to_value();
    }
    sign_with_spi(signer, body).expect("signing succeeds")
}

fn chain(signer: &TestSigner, session: &str, len: u64) -> Vec<SignedReceipt> {
    let mut out: Vec<SignedReceipt> = Vec::new();
    for seq in 0..len {
        let prev = out.last().map_or_else(
            || GENESIS_PREV_HASH.to_owned(),
            |item| item.payload_sha256.clone(),
        );
        out.push(receipt(signer, session, seq, &prev, None));
    }
    out
}

fn scratch(label: &str) -> std::path::PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "nexus-pred-{label}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::SeqCst)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn recovery_derives_predecessor_refs_from_terminal_chain_state() {
    let dir = scratch("derive");
    let store = ReceiptStore::new(dir.join("r.jsonl"));
    let signer = TestSigner::new(3);
    let s1 = chain(&signer, "s1", 3);
    let s2 = chain(&signer, "s2", 1);
    for item in [&s1[0], &s2[0], &s1[1], &s1[2]] {
        store.append(item).unwrap();
    }

    let recovery = store.recover_chains().unwrap();
    assert_eq!(
        recovery.chains.get("s1"),
        Some(&(3, s1[2].payload_sha256.clone()))
    );
    assert_eq!(
        recovery.chains.get("s2"),
        Some(&(1, s2[0].payload_sha256.clone()))
    );
    assert_eq!(
        recovery.predecessors.get("s1"),
        Some(&PredecessorRef {
            session_id: "s1".to_owned(),
            last_seq: 2,
            terminal_hash: s1[2].payload_sha256.clone(),
        })
    );
    assert_eq!(
        recovery.predecessors.get("s2"),
        Some(&PredecessorRef {
            session_id: "s2".to_owned(),
            last_seq: 0,
            terminal_hash: s2[0].payload_sha256.clone(),
        })
    );
    assert!(validate_restore_predecessors(&recovery.chains, &recovery.predecessors).is_ok());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn restore_validation_rejects_missing_and_mismatched_predecessor_refs() {
    let mut recovered = BTreeMap::new();
    recovered.insert("s1".to_owned(), (3u64, "terminal".to_owned()));

    let correct = PredecessorRef {
        session_id: "s1".to_owned(),
        last_seq: 2,
        terminal_hash: "terminal".to_owned(),
    };
    let presented = BTreeMap::from([("s1".to_owned(), correct.clone())]);
    assert!(validate_restore_predecessors(&recovered, &presented).is_ok());

    // Missing reference on a session with prior chain state.
    let err = validate_restore_predecessors(&recovered, &BTreeMap::new()).unwrap_err();
    assert!(matches!(&err, ReceiptError::ChainFork(reason) if reason.contains("missing")));
    assert!(err.to_string().contains("chain bifurcation"));

    // Mismatched lastSeq.
    let mut wrong_seq = correct.clone();
    wrong_seq.last_seq = 1;
    let err =
        validate_restore_predecessors(&recovered, &BTreeMap::from([("s1".to_owned(), wrong_seq)]))
            .unwrap_err();
    assert!(matches!(err, ReceiptError::ChainFork(_)));

    // Mismatched terminalHash.
    let mut wrong_hash = correct;
    wrong_hash.terminal_hash = "other".to_owned();
    let err =
        validate_restore_predecessors(&recovered, &BTreeMap::from([("s1".to_owned(), wrong_hash)]))
            .unwrap_err();
    assert!(matches!(err, ReceiptError::ChainFork(_)));

    // A reference for a session with no recovered chain is also a fork.
    let stray = PredecessorRef {
        session_id: "ghost".to_owned(),
        last_seq: 0,
        terminal_hash: "x".to_owned(),
    };
    let mut with_stray = BTreeMap::from([("s1".to_owned(), stray.clone())]);
    with_stray.insert("ghost".to_owned(), stray);
    assert!(matches!(
        validate_restore_predecessors(&recovered, &with_stray),
        Err(ReceiptError::ChainFork(_))
    ));
}

#[test]
fn loader_rejects_a_presented_predecessor_ref_that_disagrees_with_the_chain() {
    let dir = scratch("bad-ref");
    let store = ReceiptStore::new(dir.join("r.jsonl"));
    let signer = TestSigner::new(4);
    let first = chain(&signer, "s1", 1);
    store.append(&first[0]).unwrap();

    // A continuation that claims a predecessor different from the actual terminal state.
    let forged = PredecessorRef {
        session_id: "s1".to_owned(),
        last_seq: 9,
        terminal_hash: "deadbeef".to_owned(),
    };
    let second = receipt(&signer, "s1", 1, &first[0].payload_sha256, Some(&forged));
    store.append(&second).unwrap();

    let err = store.recover_chains().unwrap_err();
    assert!(
        matches!(&err, ReceiptError::ChainFork(reason) if reason.contains("predecessorRef")),
        "{err}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn loader_accepts_a_presented_predecessor_ref_that_matches_the_chain() {
    let dir = scratch("good-ref");
    let store = ReceiptStore::new(dir.join("r.jsonl"));
    let signer = TestSigner::new(5);
    let first = chain(&signer, "s1", 1);
    store.append(&first[0]).unwrap();

    let honest = PredecessorRef {
        session_id: "s1".to_owned(),
        last_seq: 0,
        terminal_hash: first[0].payload_sha256.clone(),
    };
    let second = receipt(&signer, "s1", 1, &first[0].payload_sha256, Some(&honest));
    store.append(&second).unwrap();

    let recovery = store.recover_chains().unwrap();
    assert_eq!(recovery.skipped_lines, Vec::<usize>::new());
    assert_eq!(recovery.chains.get("s1"), Some(&(2, second.payload_sha256)));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn loader_rejects_a_seq_regression_as_a_fork() {
    let dir = scratch("seq-regress");
    let store = ReceiptStore::new(dir.join("r.jsonl"));
    let signer = TestSigner::new(6);
    let first = chain(&signer, "s1", 2);
    store.append(&first[0]).unwrap();
    store.append(&first[1]).unwrap();

    // prevHash is correct for the chain position, but seq silently restarts at 0.
    let regressed = receipt(&signer, "s1", 0, &first[1].payload_sha256, None);
    store.append(&regressed).unwrap();

    let err = store.recover_chains().unwrap_err();
    assert!(
        matches!(&err, ReceiptError::ChainFork(reason) if reason.contains("seq")),
        "{err}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn predecessor_ref_wire_shape_is_stable_and_parses_from_a_receipt() {
    let reference = PredecessorRef {
        session_id: "s-1".to_owned(),
        last_seq: 7,
        terminal_hash: "abc".to_owned(),
    };
    let value: Value =
        serde_json::from_str(r#"{"sessionId":"s-1","lastSeq":7,"terminalHash":"abc"}"#).unwrap();
    assert_eq!(reference.to_value(), value);
    assert_eq!(
        PredecessorRef::from_receipt(&json!({ "predecessorRef": value })),
        Some(reference)
    );
    assert_eq!(PredecessorRef::from_receipt(&json!({})), None);
}

fn log_root(store: &ReceiptStore) -> [u8; 32] {
    let raw = std::fs::read_to_string(store.path()).unwrap();
    let leaves: Vec<[u8; 32]> = raw
        .lines()
        .map(|line| {
            let value: Value = serde_json::from_str(line).unwrap();
            leaf_hash(&value).unwrap()
        })
        .collect();
    merkle_root(&leaves)
}

#[test]
fn loader_rejects_a_rewritten_log_against_an_anchored_checkpoint() {
    let dir = scratch("anchored-rewrite");
    let store = ReceiptStore::new(dir.join("r.jsonl"));
    let signer = TestSigner::new(7);
    let original = chain(&signer, "s1", 3);
    for item in &original {
        store.append(item).unwrap();
    }
    let anchored = Checkpoint {
        tree_size: 3,
        root: log_root(&store),
    };

    // The honest log matches its anchor, and extending it still matches: the
    // anchor commits to a prefix, not to the whole file.
    store
        .recover_chains_anchored(&anchored)
        .expect("the honest log matches its anchor");
    let fourth = receipt(&signer, "s1", 3, &original[2].payload_sha256, None);
    store.append(&fourth).unwrap();
    store
        .recover_chains_anchored(&anchored)
        .expect("an extension keeps the anchored prefix");

    // Truncating below the anchored size is a fork.
    let raw = std::fs::read_to_string(store.path()).unwrap();
    let lines: Vec<&str> = raw.lines().collect();
    std::fs::write(store.path(), lines[..2].join("\n") + "\n").unwrap();
    let err = store.recover_chains_anchored(&anchored).unwrap_err();
    assert!(
        matches!(&err, ReceiptError::ChainFork(reason) if reason.contains("truncation")),
        "{err}"
    );

    // A full rewrite: same session and shape, re-signed by another key, still
    // internally coherent - only the anchored checkpoint can tell.
    std::fs::remove_file(store.path()).unwrap();
    let attacker = TestSigner::new(8);
    for item in chain(&attacker, "s1", 3) {
        store.append(&item).unwrap();
    }
    store
        .recover_chains()
        .expect("the rewritten log is self-consistent");
    let err = store.recover_chains_anchored(&anchored).unwrap_err();
    assert!(
        matches!(&err, ReceiptError::ChainFork(reason) if reason.contains("rewritten")),
        "{err}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
