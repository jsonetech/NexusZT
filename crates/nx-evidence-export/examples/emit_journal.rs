//! Emits a deterministic synthetic A0 journal for the E2E-09 pipeline.
//! Payloads are ASCII with sorted keys so Rust `serde_json::to_vec` and Go
//! `json.Encoder.SetEscapeHTML(false)` canonicalization match byte-for-byte
//! (R2). Usage: cargo run -p nx-evidence-export --example emit_journal -- <path>

use nx_evidence_export::{journal::Entry, merkle};
use serde_json::json;
use std::path::Path;

fn main() {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "audit/journal.jsonl".into());
    let events = [
        (
            "mandate_authorized",
            json!({"mandate_id":"mnd-synth-1","originator":"alice","ts":1800000000}),
        ),
        (
            "mandate_created",
            json!({"mandate_id":"mnd-synth-1","status":"active","ts":1800000000}),
        ),
        (
            "policy_decision",
            json!({"exit":0,"mandate_id":"mnd-synth-1","tool":"invoice.draft"}),
        ),
        (
            "effect_intent",
            json!({"idem_key":"idem-synth-1","tool":"invoice.draft"}),
        ),
        (
            "effect_committed",
            json!({"external_ref":"ext-idem-synth-1","idem_key":"idem-synth-1","replay":false}),
        ),
    ];
    let mut prev = String::new();
    let mut leaves = Vec::new();
    let mut lines = String::new();
    for (i, (kind, payload)) in events.iter().enumerate() {
        let e = Entry {
            seq: i as u64 + 1,
            ts: 1_800_000_000_000,
            fence: 1,
            kind: (*kind).into(),
            payload: payload.clone(),
            prev_hash: prev.clone(),
            hash: String::new(),
        }
        .compute_hash();
        let bytes = serde_json::to_vec(&e.payload).unwrap();
        leaves.push(merkle::leaf_hash(&bytes));
        lines.push_str(&serde_json::to_string(&e).unwrap());
        lines.push('\n');
        prev = e.hash;
    }
    let path = Path::new(&out);
    std::fs::create_dir_all(path.parent().unwrap_or(Path::new("."))).unwrap();
    std::fs::write(path, lines).unwrap();
    println!(
        "JOURNAL OK: {} entries, RFC 9162 root={}",
        events.len(),
        merkle::hex(&merkle::mth(&leaves))
    );
}
