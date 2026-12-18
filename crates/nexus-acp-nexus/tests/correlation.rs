// SPDX-License-Identifier: Apache-2.0
use nexus_acp::{
    build_v1_1, decide, sign_with_spi, DecidedBy, Policy, ReceiptBuildInput, ReceiptSigner,
    TurnCounters, GENESIS_PREV_HASH,
};
use nexus_acp_nexus::{CorrelationStore, CryptoReceiptSigner};
use nexus_crypto::Ed25519ReceiptSigner;
use serde_json::json;

#[test]
fn correlation_store_joins_spans_receipts_and_proc() {
    let store = CorrelationStore::open_in_memory().expect("open");
    let signer = CryptoReceiptSigner::new(Ed25519ReceiptSigner::from_bytes(&[5u8; 32]));
    let kid = signer.kid();

    let req = json!({
        "sessionId": "s-corr",
        "toolCall": { "toolCallId": "tc-corr", "kind": "edit", "locations": [{ "path": "/repo/a.rs" }] },
        "options": [{ "optionId": "allow-once", "name": "Allow", "kind": "allow_once" }]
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
        final_outcome: json!({"outcome":"selected","optionId":"allow-once"}),
        breaker_open: false,
        redaction: "root-relative",
    });
    let signed = sign_with_spi(&signer, receipt).unwrap();

    store.record_receipt(&signed).unwrap();
    store
        .record_span(
            "trace-1", "s-corr", "tc-corr", "proxy-0", "Client", "Agent", 100, 350, None, "allow",
        )
        .unwrap();
    store
        .record_proc("s-corr", 4096, 12, 32, 1, 50000, 90000, 0, 0, "clean")
        .unwrap();

    let rows = store.query_trace("trace-1").unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].hop, "proxy-0");
    assert_eq!(rows[0].dt_us, 250);
    assert_eq!(rows[0].rule_id.as_deref(), Some("K4.write_in_roots"));
    assert_eq!(rows[0].breaker_open, Some(false));
    assert_eq!(rows[0].sink_p99_ns, Some(90000));
    assert_eq!(rows[0].exit_reason.as_deref(), Some("clean"));
}
