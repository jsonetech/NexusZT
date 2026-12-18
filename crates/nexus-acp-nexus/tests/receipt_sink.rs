// SPDX-License-Identifier: Apache-2.0
//! `FileReceiptSink`: one receipt per line, durable, and robust against a torn tail.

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

fn append_receipt(
    sink: &FileReceiptSink,
    receipt: &SignedReceipt,
) -> Result<(), nexus_acp::SinkError> {
    let bytes = serde_json::to_vec(receipt).expect("receipt serializes");
    sink.append(&bytes, receipt.signature_hex.as_bytes())
}

fn lease_path(receipt_path: &std::path::Path) -> PathBuf {
    let mut path = receipt_path.as_os_str().to_owned();
    path.push(".leases.sqlite3");
    PathBuf::from(path)
}

#[test]
fn every_receipt_is_one_line_and_missing_directories_are_created() {
    let dir = scratch("sink");
    let path = dir.join("deep").join("receipts.jsonl");
    let sink = FileReceiptSink::new(path.clone());
    let signer = signer();
    let first = receipt(&signer, "session-lines", 0, GENESIS_PREV_HASH);
    let second = receipt(&signer, "session-lines", 1, &first.payload_sha256);

    append_receipt(&sink, &first).unwrap();
    append_receipt(&sink, &second).unwrap();

    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        format!(
            "{}\n{}\n",
            serde_json::to_string(&first).unwrap(),
            serde_json::to_string(&second).unwrap()
        )
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn valid_signed_receipt_is_reloadable_and_recoverable() {
    let dir = scratch("sink-valid");
    let path = dir.join("receipts.jsonl");
    let sink = FileReceiptSink::new(path.clone());
    let signed = receipt(&signer(), "session-valid", 0, GENESIS_PREV_HASH);

    append_receipt(&sink, &signed).unwrap();

    let store = ReceiptStore::new(&path);
    assert_eq!(store.read_recent(1).unwrap(), vec![signed.clone()]);
    let recovery = store.recover_chains().unwrap();
    assert!(recovery.skipped_lines.is_empty());
    assert_eq!(
        recovery.chains.get("session-valid"),
        Some(&(1, signed.payload_sha256))
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn same_valid_holder_appends_multiple_receipts_in_sequence() {
    let dir = scratch("sink-repeat");
    let path = dir.join("receipts.jsonl");
    let sink = FileReceiptSink::new(path.clone());
    let signer = signer();
    let first = receipt(&signer, "session-repeat", 0, GENESIS_PREV_HASH);
    let second = receipt(&signer, "session-repeat", 1, &first.payload_sha256);

    append_receipt(&sink, &first).unwrap();
    append_receipt(&sink, &second).unwrap();

    let recovery = ReceiptStore::new(&path).recover_chains().unwrap();
    assert!(recovery.skipped_lines.is_empty());
    assert_eq!(
        recovery.chains.get("session-repeat"),
        Some(&(2, second.payload_sha256))
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_torn_tail_does_not_swallow_the_next_receipt() {
    let dir = scratch("sink-torn");
    let path = dir.join("receipts.jsonl");
    let sink = FileReceiptSink::new(path.clone());
    let signer = signer();
    let first = receipt(&signer, "session-torn", 0, GENESIS_PREV_HASH);
    let third = receipt(&signer, "session-torn", 1, &first.payload_sha256);
    let first_line = serde_json::to_string(&first).unwrap();
    let third_line = serde_json::to_string(&third).unwrap();

    append_receipt(&sink, &first).unwrap();

    // The process died in the middle of writing the next receipt.
    OpenOptions::new()
        .append(true)
        .open(&path)
        .unwrap()
        .write_all(br#"{"n":"#)
        .unwrap();
    append_receipt(&sink, &third).unwrap();

    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        format!("{first_line}\n{{\"n\":\n{third_line}\n"),
        "the fragment stays on its own line and the new receipt starts a fresh one"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_path_that_cannot_be_written_is_a_sink_error() {
    let dir = scratch("sink-error");
    let path = dir.join("receipts.jsonl");
    // A directory where the log file should be.
    std::fs::create_dir_all(&path).unwrap();
    let signed = receipt(&signer(), "session-error", 0, GENESIS_PREV_HASH);

    let err = append_receipt(&FileReceiptSink::new(path), &signed)
        .expect_err("a directory is not a log file");
    assert!(
        err.0.contains("durable append failed"),
        "unexpected error: {err}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_failed_file_write_does_not_advance_the_lease_ledger() {
    let dir = scratch("sink-write-fail");
    let path = dir.join("receipts.jsonl");
    // A directory where the log file should be.
    std::fs::create_dir_all(&path).unwrap();
    let signed = receipt(&signer(), "session-write-fail", 4, GENESIS_PREV_HASH);

    append_receipt(&FileReceiptSink::new(path.clone()), &signed)
        .expect_err("a directory is not a log file");

    let lease_conn = Connection::open(lease_path(&path)).unwrap();
    let last_seq: i64 = lease_conn
        .query_row(
            "SELECT last_seq FROM session_chains WHERE session_id = ?1",
            params!["session-write-fail"],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(
        last_seq, 0,
        "a failed write must not advance the fence ledger"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn stale_writer_is_rejected_before_append_after_takeover() {
    let dir = scratch("sink-stale-writer");
    let path = dir.join("receipts.jsonl");
    let signer = signer();
    let writer_a = FileReceiptSink::new(path.clone());
    let first = receipt(&signer, "session-a", 0, GENESIS_PREV_HASH);
    append_receipt(&writer_a, &first).unwrap();

    let lease_conn = Connection::open(lease_path(&path)).unwrap();
    init_schema(&lease_conn).unwrap();
    lease_conn
        .execute(
            "UPDATE session_chains SET lease_until_ms = 0 WHERE session_id = ?1",
            params!["session-a"],
        )
        .unwrap();

    let writer_b = FileReceiptSink::new(path.clone());
    let second = receipt(&signer, "session-a", 1, &first.payload_sha256);
    append_receipt(&writer_b, &second).unwrap();
    let bytes_before_ghost = std::fs::read(&path).unwrap();
    let lines_before_ghost = bytes_before_ghost
        .iter()
        .filter(|&&byte| byte == b'\n')
        .count();

    let ghost = receipt(&signer, "session-a", 2, &second.payload_sha256);
    let err = append_receipt(&writer_a, &ghost)
        .expect_err("stale writer must be rejected by production fencing");
    assert!(err.0.contains("lease"), "unexpected error: {err}");
    let bytes_after_ghost = std::fs::read(&path).unwrap();
    assert_eq!(bytes_after_ghost, bytes_before_ghost);
    assert_eq!(
        bytes_after_ghost
            .iter()
            .filter(|&&byte| byte == b'\n')
            .count(),
        lines_before_ghost
    );
    let _ = std::fs::remove_dir_all(&dir);
}
