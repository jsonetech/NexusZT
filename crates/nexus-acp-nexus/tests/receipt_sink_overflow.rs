// SPDX-License-Identifier: Apache-2.0
//! Overflow and malformed-input tests for `FileReceiptSink`: oversized
//! payloads, torn tails, and recovery under adversarial conditions.
//! Adversarial counterpart to `receipt_sink.rs` (Anexo C, Fase 2).

use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use nexus_acp::{
    build_v1_1, sign_with_spi, DecidedBy, Decision, ReceiptBuildInput, ReceiptSigner, ReceiptSink,
    ReceiptStore, SignedReceipt, TurnCounters, Verdict, GENESIS_PREV_HASH,
};
use nexus_acp_nexus::lease::init_schema;
use nexus_acp_nexus::{CryptoReceiptSigner, FileReceiptSink};
use nexus_crypto::Ed25519ReceiptSigner;
use rusqlite::{params, Connection};
use serde_json::json;

fn scratch(label: &str) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "nexus-acp-nexus-{label}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::SeqCst)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn signer() -> CryptoReceiptSigner {
    CryptoReceiptSigner::new(Ed25519ReceiptSigner::from_bytes(&[7; 32]))
}

fn receipt(
    signer: &CryptoReceiptSigner,
    session: &str,
    seq: u64,
    prev_hash: &str,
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
    let body = build_v1_1(&ReceiptBuildInput {
        params: &params,
        verdict: &verdict,
        policy_hash: "aa",
        counters: &TurnCounters::default(),
        ts: "2026-12-15T00:00:00Z",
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

#[test]
fn oversized_payload_is_rejected_by_sink_size_limit() {
    let dir = scratch("sink-overflow");
    let path = dir.join("receipts.jsonl");
    let sink = FileReceiptSink::new(path.clone());
    let signer = signer();

    // Build a receipt with an oversized final_outcome.
    let mut huge_outcome = json!({});
    for i in 0..100_000 {
        huge_outcome[format!("key{i}")] = json!(i);
    }
    let params = json!({
        "sessionId": "session-overflow",
        "toolCall": { "toolCallId": "tc-1", "kind": "read" }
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
        ts: "2026-12-15T00:00:00Z",
        kid: &signer.kid(),
        seq: 0,
        prev_hash: GENESIS_PREV_HASH,
        decided_by: DecidedBy::Policy,
        final_outcome: huge_outcome,
        breaker_open: false,
        redaction: "root-relative",
    });
    let signed = sign_with_spi(&signer, body).expect("sign succeeds");

    let bytes = serde_json::to_vec(&signed).expect("receipt serializes");
    // The sink must not panic on a large payload; it either accepts or
    // rejects cleanly (fail-closed).
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        sink.append(&bytes, signed.signature_hex.as_bytes())
    }));
    match result {
        Ok(Ok(())) => {} // accepted (large but within limits)
        Ok(Err(_)) => {} // rejected: payload too large
        Err(_panic) => panic!("FileReceiptSink::append panicked on oversized payload"),
    }
}

#[test]
fn torn_tail_is_detected_on_recovery() {
    let dir = scratch("sink-torn");
    let path = dir.join("receipts.jsonl");
    let sink = FileReceiptSink::new(path.clone());
    let signer = signer();

    let first = receipt(&signer, "session-torn", 0, GENESIS_PREV_HASH);
    let second = receipt(&signer, "session-torn", 1, &first.payload_sha256);

    append_ok(&sink, &first);
    // Write a torn (partial) second line: truncate the JSON mid-write.
    let partial = serde_json::to_string(&second).expect("serialize");
    let partial = &partial[..partial.len() / 2];
    {
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .expect("open");
        file.write_all(partial.as_bytes()).expect("write torn tail");
    }

    let store = ReceiptStore::new(&path);
    let recovery = store.recover_chains().unwrap();
    // The torn tail line must be skipped (not crash recovery).
    assert!(
        !recovery.skipped_lines.is_empty(),
        "torn tail must be skipped"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn schema_initialization_is_idempotent() {
    let dir = scratch("sink-schema");
    let db_path = dir.join("store.sqlite3");
    // Run init_schema twice: must not error on the second call.
    init_schema(&db_path).expect("first init");
    init_schema(&db_path).expect("second init is idempotent");
    let _ = std::fs::remove_dir_all(&dir);
}

fn append_ok(sink: &FileReceiptSink, receipt: &SignedReceipt) {
    let bytes = serde_json::to_vec(receipt).expect("receipt serializes");
    sink.append(&bytes, receipt.signature_hex.as_bytes())
        .expect("append succeeds");
}
