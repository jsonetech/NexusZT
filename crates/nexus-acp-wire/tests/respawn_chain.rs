// SPDX-License-Identifier: Apache-2.0
//! Respawn/restore chain linkage: the first receipt after a restart must carry a
//! signed predecessor reference built from the recovered chain state.

use std::collections::BTreeMap;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use ed25519_dalek::{Signer as _, SigningKey};
use nexus_acp::{
    compute_kid, verify_receipt_strict, BudgetState, BudgetView, Policy, PredecessorRef,
    ReceiptError, ReceiptSigner, ReceiptSink, ReceiptStore, Scope, SignError, SinkError,
};
use nexus_acp_wire::{PolicyGate, StaticPolicySource, SystemClock};
use serde_json::{json, Value};

struct MemBudget(BudgetState);
impl BudgetView for MemBudget {
    async fn snapshot(&self, _scope: Scope<'_>) -> BudgetState {
        self.0
    }
}

struct MemSigner(SigningKey, String);
impl MemSigner {
    fn new() -> Self {
        let key = SigningKey::from_bytes(&[23u8; 32]);
        let kid = compute_kid(&key.verifying_key().to_bytes());
        Self(key, kid)
    }
}
impl ReceiptSigner for MemSigner {
    fn kid(&self) -> String {
        self.1.clone()
    }
    fn public_key_bytes(&self) -> [u8; 32] {
        self.0.verifying_key().to_bytes()
    }
    fn sign(&self, payload: &[u8]) -> Result<Vec<u8>, SignError> {
        Ok(self.0.sign(payload).to_bytes().to_vec())
    }
}

struct DiskSink(PathBuf);
impl ReceiptSink for DiskSink {
    fn append(&self, receipt_json: &[u8], _sig: &[u8]) -> Result<(), SinkError> {
        if let Some(parent) = self.0.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.0)
            .map_err(|err| SinkError(err.to_string()))?;
        file.write_all(receipt_json)
            .and_then(|()| file.write_all(b"\n"))
            .map_err(|err| SinkError(err.to_string()))
    }
}

struct CountingSink {
    items: Mutex<Vec<Vec<u8>>>,
}
impl ReceiptSink for CountingSink {
    fn append(&self, receipt_json: &[u8], _sig: &[u8]) -> Result<(), SinkError> {
        self.items.lock().unwrap().push(receipt_json.to_vec());
        Ok(())
    }
}

fn scratch(label: &str) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "nexus-respawn-{label}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::SeqCst)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn gate_with_sink<K: ReceiptSink + 'static>(
    sink: Arc<K>,
) -> PolicyGate<MemBudget, SystemClock, StaticPolicySource, MemSigner, K> {
    PolicyGate::try_new(
        "t-respawn",
        Arc::new(MemBudget(BudgetState::Available {
            ceiling_units: 100,
            spent_units: 0,
        })),
        Arc::new(SystemClock),
        Arc::new(StaticPolicySource::new(Policy::with_roots(vec![
            "/repo".to_owned()
        ]))),
        Arc::new(MemSigner::new()),
        sink,
    )
    .expect("KAT passes")
}

fn request(session: &str, call: &str) -> Value {
    json!({
        "sessionId": session,
        "toolCall": {
            "toolCallId": call,
            "kind": "edit",
            "locations": [{ "path": "/repo/main.rs" }]
        },
        "options": [{ "optionId": "allow-once", "name": "Allow", "kind": "allow_once" }]
    })
}

#[tokio::test]
async fn first_receipt_after_respawn_carries_recovered_predecessor_ref() {
    let dir = scratch("producer");
    let log_path = dir.join("receipts.jsonl");

    let gate1 = gate_with_sink(Arc::new(DiskSink(log_path.clone())));
    let (_, first) = gate1
        .evaluate_and_record("session/request_permission", &request("s-respawn", "tc-1"))
        .await;
    let first = first.expect("first receipt");
    assert_eq!(first.receipt["seq"], 0);

    // Production restore path: recover from the log, then restore the gate.
    let recovery = ReceiptStore::new(&log_path)
        .recover_chains()
        .expect("recover");
    let first_hash = first.payload_sha256.clone();
    assert_eq!(
        recovery.chains.get("s-respawn"),
        Some(&(1, first_hash.clone()))
    );

    let gate2 =
        gate_with_sink(Arc::new(DiskSink(log_path.clone()))).with_initial_chains(recovery.chains);
    let (_, second) = gate2
        .evaluate_and_record("session/request_permission", &request("s-respawn", "tc-2"))
        .await;
    let second = second.expect("second receipt");

    assert_eq!(second.receipt["seq"], 1);
    assert_eq!(second.receipt["prevHash"], first_hash);
    assert_eq!(
        second.receipt["predecessorRef"],
        json!({
            "sessionId": "s-respawn",
            "lastSeq": 0,
            "terminalHash": first_hash,
        })
    );
    assert!(verify_receipt_strict(&second, Some(&first_hash)).is_ok());

    // The production loader accepts the linked receipt and derives the new terminal state.
    let reloaded = ReceiptStore::new(&log_path)
        .recover_chains()
        .expect("reload");
    assert!(reloaded.skipped_lines.is_empty());
    assert_eq!(
        reloaded.chains.get("s-respawn"),
        Some(&(2, second.payload_sha256.clone()))
    );
    assert_eq!(
        reloaded.predecessors.get("s-respawn"),
        Some(&PredecessorRef {
            session_id: "s-respawn".to_owned(),
            last_seq: 1,
            terminal_hash: second.payload_sha256.clone(),
        })
    );

    // The predecessor link is consumed: later receipts chain only via prevHash.
    let (_, third) = gate2
        .evaluate_and_record("session/request_permission", &request("s-respawn", "tc-3"))
        .await;
    let third = third.expect("third receipt");
    assert_eq!(third.receipt["seq"], 2);
    assert_eq!(third.receipt["prevHash"], second.payload_sha256);
    assert!(third.receipt["predecessorRef"].is_null());

    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn respawn_without_predecessor_ref_is_rejected_and_writes_nothing() {
    let dir = scratch("missing-ref");
    let log_path = dir.join("receipts.jsonl");

    let gate1 = gate_with_sink(Arc::new(DiskSink(log_path.clone())));
    let (_, first) = gate1
        .evaluate_and_record("session/request_permission", &request("s-respawn", "tc-1"))
        .await;
    let first = first.expect("first receipt");

    let recovery = ReceiptStore::new(&log_path)
        .recover_chains()
        .expect("recover");
    assert_eq!(
        recovery.chains.get("s-respawn"),
        Some(&(1, first.payload_sha256.clone()))
    );

    let sink = Arc::new(CountingSink {
        items: Mutex::new(Vec::new()),
    });
    let gate = gate_with_sink(Arc::clone(&sink));

    // Present no predecessor reference for a session that has prior chain state.
    let result = gate.restore_with_predecessors(recovery.chains.clone(), BTreeMap::new());
    let err = result.err().expect("missing predecessor is rejected");
    assert!(
        matches!(&err, ReceiptError::ChainFork(reason) if reason.contains("missing")),
        "{err}"
    );
    assert!(
        sink.items.lock().unwrap().is_empty(),
        "no bytes were accepted"
    );

    // Disk state is unchanged: no silent reset to seq 0 happened.
    let unchanged = ReceiptStore::new(&log_path)
        .recover_chains()
        .expect("still valid");
    assert_eq!(unchanged.chains, recovery.chains);
    let _ = std::fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn respawn_with_mismatched_predecessor_ref_is_rejected_and_writes_nothing() {
    let dir = scratch("wrong-ref");
    let log_path = dir.join("receipts.jsonl");

    let gate1 = gate_with_sink(Arc::new(DiskSink(log_path.clone())));
    let (_, first) = gate1
        .evaluate_and_record("session/request_permission", &request("s-respawn", "tc-1"))
        .await;
    let first = first.expect("first receipt");

    let recovery = ReceiptStore::new(&log_path)
        .recover_chains()
        .expect("recover");
    let sink = Arc::new(CountingSink {
        items: Mutex::new(Vec::new()),
    });
    let gate = gate_with_sink(Arc::clone(&sink));

    let wrong = PredecessorRef {
        session_id: "s-respawn".to_owned(),
        last_seq: 99,
        terminal_hash: first.payload_sha256.clone(),
    };
    let err = gate
        .restore_with_predecessors(
            recovery.chains.clone(),
            BTreeMap::from([("s-respawn".to_owned(), wrong)]),
        )
        .err()
        .expect("mismatched predecessor is rejected");
    assert!(matches!(err, ReceiptError::ChainFork(_)), "{err}");
    assert!(
        sink.items.lock().unwrap().is_empty(),
        "no bytes were accepted"
    );

    let unchanged = ReceiptStore::new(&log_path)
        .recover_chains()
        .expect("still valid");
    assert_eq!(unchanged.chains, recovery.chains);
    let _ = std::fs::remove_dir_all(&dir);
}
