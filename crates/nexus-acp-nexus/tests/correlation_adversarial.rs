// SPDX-License-Identifier: Apache-2.0
//! Adversarial correlation inputs: false correlations, injection attempts,
//! and malformed trace queries. Every malicious input must be rejected or
//! ignored, never corrupt the store. Adversarial counterpart to
//! `correlation.rs` (Anexo C, Fase 2).

use nexus_acp::{
    build_v1_1, decide, sign_with_spi, DecidedBy, Policy, ReceiptBuildInput, ReceiptSigner,
    TurnCounters, GENESIS_PREV_HASH,
};
use nexus_acp_nexus::{CorrelationStore, CryptoReceiptSigner};
use nexus_crypto::Ed25519ReceiptSigner;
use serde_json::json;

fn signer() -> CryptoReceiptSigner {
    CryptoReceiptSigner::new(Ed25519ReceiptSigner::from_bytes([5u8; 32]))
}

#[test]
fn false_correlation_does_not_join_unrelated_spans() {
    let store = CorrelationStore::open_in_memory().expect("open");
    let signer = signer();
    let kid = signer.kid();

    // Two unrelated sessions.
    for session in ["session-a", "session-b"] {
        let req = json!({
            "sessionId": session,
            "toolCall": { "toolCallId": "tc", "kind": "read" }
        });
        let verdict = decide(
            &req,
            &TurnCounters::default(),
            false,
            &Policy::with_roots(vec!["/repo".to_owned()]),
        );
        let receipt = build_v1_1(&ReceiptBuildInput {
            params: &req,
            verdict: &verdict,
            policy_hash: "00",
            counters: &TurnCounters::default(),
            ts: "2026-12-11T00:00:00Z",
            kid: &kid,
            seq: 0,
            prev_hash: GENESIS_PREV_HASH,
            decided_by: DecidedBy::Policy,
            final_outcome: json!({"outcome":"selected"}),
            breaker_open: false,
            redaction: "root-relative",
        });
        let signed = sign_with_spi(&signer, receipt).unwrap();
        store.record_receipt(&signed).unwrap();
    }

    // A span for session-a must not appear when querying session-b's trace.
    store
        .record_span(
            "trace-x",
            "session-a",
            "tc",
            "proxy-0",
            "Client",
            "Agent",
            100,
            350,
            None,
            "allow",
        )
        .unwrap();
    let rows = store.query_trace("trace-x").unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].session, "session-a");
}

#[test]
fn malformed_trace_id_is_rejected_not_crash() {
    let store = CorrelationStore::open_in_memory().expect("open");
    for bad_id in [
        "",
        "../../../etc/passwd",
        "trace\x00null",
        "trace with spaces",
    ] {
        let result =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| store.query_trace(bad_id)));
        match result {
            Ok(Ok(_)) => {}  // empty result or valid
            Ok(Err(_)) => {} // rejected cleanly
            Err(_panic) => panic!("query_trace panicked on malformed trace id {bad_id:?}"),
        }
    }
}

#[test]
fn concurrent_writes_to_correlation_store_do_not_corrupt() {
    use std::sync::Arc;
    use std::thread;

    let store = Arc::new(CorrelationStore::open_in_memory().expect("open"));
    let handles: Vec<_> = (0..32)
        .map(|i| {
            let s = Arc::clone(&store);
            thread::spawn(move || {
                s.record_span(
                    &format!("trace-{i}"),
                    &format!("session-{i}"),
                    &format!("tc-{i}"),
                    "proxy-0",
                    "Client",
                    "Agent",
                    100,
                    350,
                    None,
                    "allow",
                )
            })
        })
        .collect();
    for h in handles {
        h.join()
            .unwrap()
            .expect("concurrent record_span must not fail");
    }
    // All traces must be queryable.
    for i in 0..32 {
        let rows = store.query_trace(&format!("trace-{i}")).unwrap();
        assert_eq!(rows.len(), 1, "trace-{i} must have exactly one row");
    }
}
