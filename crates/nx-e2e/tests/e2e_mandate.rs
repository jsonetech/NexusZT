//! E2E-01..E2E-08 with test-only doubles: O -> mint -> A0 -> export structure.
//! C2: this test NEVER claims `verify-d2` exit 0 or production wiring.
//! Gate: cargo test -p nx-e2e --test e2e_mandate --locked

use nx_e2e::*;
use nx_evidence_export::{
    bundle, merkle,
    note::{NoteLayout, SigLine},
    ExportError,
};
use serde_json::json;
use std::collections::{BTreeMap, HashMap};

/// Mint double reproducing the ordering of the real mandate service.
/// When WIRE-8..11 land, `e2e_real` uses the real service instead.
fn mint_double(j: &SharedJournal, sealer: &mut RfcSealer, m: &Mandate) -> (ReceiptRef, ReceiptRef) {
    let canon = m.canonical_bytes();
    let h = sha256_hex(&canon);
    let a = sealer
        .seal(
            &json!({"kind":"mandate_authorized","mandate_id":m.mandate_id,
            "mandate_hash":h,"originator":m.originator,"ts":NOW}),
        )
        .unwrap();
    j.append(
        NOW,
        1,
        "mandate_authorized",
        json!({"mandate_id":m.mandate_id,"mandate_hash":h}),
    )
    .unwrap();
    let c = sealer
        .seal(&json!({"kind":"mandate_created","mandate_id":m.mandate_id,
            "mandate_hash":h,"sig_hash":sha256_hex(m.sig.as_bytes()),"ts":NOW}))
        .unwrap();
    j.append(
        NOW,
        1,
        "mandate_created",
        json!({"mandate_id":m.mandate_id,"mandate_hash":h}),
    )
    .unwrap();
    (a, c)
}

/// Projects the journal into the A0 mandate registry (GAP-1: Unknown => DENY).
fn registry_from(j: &SharedJournal) -> FakeRegistry {
    let snap = j.snapshot();
    let mut map = HashMap::new();
    for e in &snap {
        if let Some(id) = e.payload.get("mandate_id").and_then(|v| v.as_str()) {
            let st = match e.kind.as_str() {
                "mandate_created" => MandateStatus::Active,
                "mandate_revoked" => MandateStatus::Revoked,
                _ => continue,
            };
            map.insert(id.to_string(), st);
        }
    }
    FakeRegistry(map)
}

#[test]
fn e2e_01_to_05_full_cycle_custody_chain() {
    let dir = tempfile::tempdir().unwrap();
    let j = SharedJournal::new(FileJournal::open(&dir.path().join("journal.jsonl")).unwrap());
    let mut sealer = RfcSealer::default();
    let m = mandate("mnd-e2e-1");

    // O -> mint
    let (auth_r, created_r) = mint_double(&j, &mut sealer, &m);
    assert!(
        created_r.tree_size > auth_r.tree_size,
        "E2E-01 pre-commit before created"
    );

    // A0 with journal-projected registry (GAP-1)
    let reg = registry_from(&j);
    assert_eq!(
        reg.status("mnd-e2e-1"),
        MandateStatus::Active,
        "E2E-02 Active"
    );
    let mut ex = open_executor(
        dir.path(),
        reg,
        MemTarget {
            idem: true,
            ..Default::default()
        },
    );

    // A0 -> policy_decision -> effect_intent -> effect_committed
    let out = ex.execute(effect_req("idem-e2e-1", m.clone(), capability("mnd-e2e-1")));
    let committed = match out {
        Outcome::Committed {
            receipt,
            external_ref,
            replay,
        } => {
            assert!(!replay);
            assert_eq!(external_ref, "ext-idem-e2e-1");
            receipt
        }
        other => panic!("E2E-03 expected Committed, got {other:?}"),
    };
    assert!(
        committed.tree_size > created_r.tree_size,
        "E2E-03 monotonicity O -> A0"
    );

    // E2E-04 field-by-field custody chain
    let snap = ex.journal.snapshot();
    let kinds: Vec<&str> = snap.iter().map(|e| e.kind.as_str()).collect();
    assert!(kinds.contains(&"mandate_authorized"));
    assert!(kinds.contains(&"mandate_created"));
    assert!(kinds.contains(&"policy_decision"));
    assert!(kinds.contains(&"effect_intent"));
    assert!(kinds.contains(&"effect_committed"));
    let mh = sha256_hex(&m.canonical_bytes());
    for e in &snap {
        if let Some(h) = e.payload.get("mandate_hash").and_then(|v| v.as_str()) {
            assert_eq!(h, mh, "E2E-04 mandate_hash binding");
        }
    }
    for (i, e) in snap.iter().enumerate() {
        assert_eq!(e.seq, i as u64 + 1);
        assert_eq!(
            e.prev_hash,
            if i == 0 {
                String::new()
            } else {
                snap[i - 1].hash.clone()
            }
        );
    }

    // E2E-05 idempotency: replay, single external effect
    let again = ex.execute(effect_req("idem-e2e-1", m, capability("mnd-e2e-1")));
    assert!(
        matches!(again, Outcome::Committed { replay: true, .. }),
        "E2E-05 replay"
    );
}

#[test]
fn e2e_06_revoked_mandate_denied_and_sealed() {
    let dir = tempfile::tempdir().unwrap();
    let j = SharedJournal::new(FileJournal::open(&dir.path().join("journal.jsonl")).unwrap());
    let mut sealer = RfcSealer::default();
    let m = mandate("mnd-rev");
    mint_double(&j, &mut sealer, &m);
    j.append(NOW, 1, "mandate_revoked", json!({"mandate_id":"mnd-rev"}))
        .unwrap();
    let mut ex = open_executor(
        dir.path(),
        registry_from(&j),
        MemTarget {
            idem: true,
            ..Default::default()
        },
    );
    let before = ex.journal.snapshot().len();
    match ex.execute(effect_req("idem-rev", m, capability("mnd-rev"))) {
        Outcome::Denied(d) => {
            assert_eq!(d.exit, 18);
            assert!(d.receipt_id.is_some(), "E2E-06 denial sealed");
            assert!(ex.journal.snapshot().len() > before);
        }
        _ => panic!("E2E-06 revoked mandate must never commit"),
    }
}

fn unverified_layout() -> NoteLayout {
    NoteLayout {
        verified: false,
        evidence: String::new(),
        seed_dir: None,
        sig_prefix: "— ".into(),
        key_hash_formula: "H1:name_nl_alg_pub".into(),
        key_hash_len: 4,
        timestamp_endian: "be".into(),
        timestamp_offset: 4,
        sig_offset: 12,
        origin_preimage: "P2:body_trim_final".into(),
        cosig_preimage: "C3:cosig_time_body_trim".into(),
        origin_alg: 1,
        cosig_ed_alg: 4,
        cosig_pq_alg: 6,
        origin_line_bytes: 68,
        cosig_ed_bytes: 76,
        cosig_pq_bytes: 2432,
        diagnostics: vec![],
    }
}

#[test]
fn e2e_07_export_refuses_without_probe() {
    let layout = unverified_layout();
    let body = nx_evidence_export::note::note_body("nexuszt/test", 1, &merkle::empty_root());
    let r = nx_evidence_export::note::assemble(&body, &[], &layout);
    assert!(
        matches!(r, Err(ExportError::LayoutUnprobed(_))),
        "E2E-07 without probe no bundle is emitted"
    );
    assert!(
        NoteLayout::load(std::path::Path::new("audit/nonexistent_d2_layout.json")).is_err(),
        "missing probe must fail closed"
    );
}

/// Fixture reproducing the layout calibrated by `tools/wi11/layout_oracle.go`
/// on the committed seed, with the real observed exit codes of the oracle and
/// `verify-d2` (R5: no hand-set `verified` without observed exit codes).
fn oracle_probe_layout() -> NoteLayout {
    let raw = r#"{
        "verified": true,
        "evidence": "oracle_exit=0 go_exit=0 seed=tools/wi11/seed ORACLE PASS origin_verify=OK cosig_verify=OK formula=H1:name_nl_alg_pub cosig_preimage=C3:cosig_time_body_trim",
        "seed_dir": "tools/wi11/seed",
        "sig_prefix": "— ",
        "key_hash_formula": "H1:name_nl_alg_pub",
        "key_hash_len": 4,
        "timestamp_endian": "be",
        "timestamp_offset": 4,
        "sig_offset": 12,
        "origin_preimage": "P2:body_trim_final",
        "cosig_preimage": "C3:cosig_time_body_trim",
        "origin_alg": 1,
        "cosig_ed_alg": 4,
        "cosig_pq_alg": 6,
        "origin_line_bytes": 68,
        "cosig_ed_bytes": 76,
        "cosig_pq_bytes": 2432,
        "diagnostics": []
    }"#;
    serde_json::from_str(raw).unwrap()
}

#[test]
fn e2e_09_verified_without_observed_exit_codes_is_rejected() {
    let mut fake = unverified_layout();
    fake.verified = true;
    fake.evidence = "hand-set verified without exit codes".into();
    assert!(
        matches!(fake.validate(), Err(ExportError::LayoutUnprobed(_))),
        "R5: verified=true without real observed exit codes must be rejected"
    );
}

#[test]
fn e2e_08_export_structural_and_b2_dedup() {
    // Structural layout reproduced from the WI-11 oracle probe; not production evidence.
    let layout = oracle_probe_layout();
    let dir = tempfile::tempdir().unwrap();
    let seed = dir.path().join("seed");
    std::fs::create_dir_all(seed.join("witness-keys")).unwrap();
    std::fs::write(seed.join("checkpoint.note"), "x").unwrap();
    std::fs::write(seed.join("policy.json"), "{}").unwrap();
    let schema = bundle::BundleSchema::learn(&seed).unwrap();

    let entries = vec![Entry {
        seq: 1,
        ts: NOW,
        fence: 1,
        kind: "mandate_created".into(),
        payload: json!({"mandate_id": "m"}),
        prev_hash: String::new(),
        hash: String::new(),
    }
    .compute_hash()];
    let mut ops = BTreeMap::new();
    ops.insert("w1".to_string(), "opA".to_string());
    ops.insert("w2".to_string(), "opA".to_string()); // same operator => B2 counts 1
    let sigs = vec![
        SigLine {
            name: "nexuszt/test".into(),
            payload: vec![0u8; 68],
        },
        SigLine {
            name: "w1".into(),
            payload: vec![0u8; 76],
        },
        SigLine {
            name: "w2".into(),
            payload: vec![0u8; 76],
        },
    ];
    let inp = bundle::ExportInput {
        entries: &entries,
        origin: "nexuszt/test",
        signatures: sigs,
        operators: ops,
        min_distinct_operators: 2,
        layout: &layout,
        schema: &schema,
        policy_bytes: b"{}".to_vec(),
        witness_keys: vec![("w1.pub".into(), vec![0u8; 32])],
        receipt: None,
    };
    let r = bundle::export(&inp, &dir.path().join("bundle"));
    assert!(
        matches!(
            r,
            Err(ExportError::Quorum {
                distinct: 1,
                required: 2
            })
        ),
        "E2E-08 B2 operator dedup blocks export"
    );
}
