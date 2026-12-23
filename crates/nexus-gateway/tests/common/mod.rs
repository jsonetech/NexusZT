//! Shared helpers of the gateway integration tests.

use std::path::{Path, PathBuf};

use nexus_acp::policy::Decision;
use nexus_acp::spi::ReceiptSigner as _;
use nexus_acp::{
    build_v1_2, sign_with_spi, DecidedBy, ReceiptBuildInput, ReceiptKind, ReceiptStore,
    ReceiptV12BuildInput, TurnCounters, Verdict, GENESIS_PREV_HASH,
};
use nexus_acp_nexus::{signing_key, CryptoReceiptSigner};

/// Writes `count` real signed receipts into `dir/acp-receipts.jsonl` (a fresh
/// tenant key in `dir`), returning the log path.
pub fn real_log(dir: &Path, count: usize) -> PathBuf {
    std::fs::create_dir_all(dir).expect("scratch dir");
    let signer = CryptoReceiptSigner::new(
        signing_key::load_or_create_signer(dir).expect("the test signing key"),
    );
    let log = dir.join("acp-receipts.jsonl");
    let store = ReceiptStore::new(&log);
    let mut previous = GENESIS_PREV_HASH.to_owned();
    for sequence in 0..count as u64 {
        let kid = signer.kid();
        let params = serde_json::json!({
            "sessionId": "attestations",
            "toolCall": { "toolCallId": format!("t-{sequence}"), "kind": "attestation" },
        });
        let verdict = Verdict {
            decision: Decision::Allow,
            option_id: None,
            rule_id: "V0.sealed_attestation",
        };
        let receipt = build_v1_2(&ReceiptV12BuildInput {
            base: ReceiptBuildInput {
                params: &params,
                verdict: &verdict,
                policy_hash: "attestation",
                counters: &TurnCounters::default(),
                ts: "2026-12-22T00:00:00Z",
                kid: &kid,
                seq: sequence,
                prev_hash: &previous,
                decided_by: DecidedBy::Protocol,
                final_outcome: serde_json::json!({ "kindCode": ReceiptKind::DomainAttestation.code() }),
                breaker_open: false,
                redaction: "hash-only",
            },
            kind: ReceiptKind::DomainAttestation,
            decision_ref: None,
            posture_ref: None,
            gap: None,
        });
        let signed = sign_with_spi(&signer, receipt).expect("sign");
        previous = signed.payload_sha256.clone();
        store.append(&signed).expect("append");
    }
    log
}
