// Suite I1..I24 (las que pertenecen a nx-effects + contratos de puertos con modelos).
// [H] No ejecutada en la sesión de origen. Gate: cargo test -p nx-effects.
use nx_effects::{constraint::*, contract::*, ports::*, *};
use nx_effects::capability::*;
use nx_effects::executor::*;
use nx_effects::journal::*;
use nx_effects::mandate::Mandate;
use proptest::prelude::*;
use serde_json::json;
use std::collections::BTreeMap;

// ---------- Dobles de prueba (TEST-ONLY; jamás en producción) ----------
#[derive(Debug)] struct FakeSig; // "firma" = sha256(key||msg). SOLO modelo.
impl SigVerifier for FakeSig {
    fn verify(&self, key: &str, msg: &[u8], sig: &str) -> bool {
        sha256_hex(&[key.as_bytes(), msg].concat()) == sig
    }
}
pub fn sign(key: &str, msg: &[u8]) -> String { sha256_hex(&[key.as_bytes(), msg].concat()) }

#[derive(Debug)] struct Trust { tenant: String }
impl TrustStore for Trust {
    fn root_key(&self, iss: &str) -> Option<String> { (iss == "iss-test").then(|| "K-ROOT".into()) }
    fn mandate_key(&self, o: &str) -> Option<String> { (o == "alice").then(|| "K-ALICE".into()) }
    fn tenant(&self) -> &str { &self.tenant }
}

/// Sealer modelo: Merkle RFC 9162 (leaf=H(0x00||d), node=H(0x01||l||r)) + cadena.
#[derive(Debug, Default)] pub struct ModelSealer { leaves: Vec<String>, corrupt: bool }
impl ReceiptSealer for ModelSealer {
    fn seal(&mut self, ev: &serde_json::Value) -> Result<ReceiptRef, SealError> {
        if self.corrupt { return Err(SealError::CorruptLog); }
        let leaf = sha256_hex(&[&[0u8][..], &serde_json::to_vec(ev).unwrap()].concat());
        self.leaves.push(leaf.clone());
        Ok(ReceiptRef { receipt_id: format!("r{}", self.leaves.len()),
            leaf_hash: leaf, tree_size: self.leaves.len() as u64 })
    }
    fn head(&self) -> (u64, Option<String>) {
        (self.leaves.len() as u64, self.leaves.last().cloned())
    }
}
/// Decode a lowercase hex string into raw bytes (test helper; input is always
/// produced by sha256_hex, so it is guaranteed to be valid hex).
pub fn hex_decode(h: &str) -> Vec<u8> {
    h.as_bytes().chunks(2)
        .map(|p| (p[0] as char).to_digit(16).unwrap() * 16 + (p[1] as char).to_digit(16).unwrap())
        .map(|v| v as u8)
        .collect()
}

pub fn merkle_root(leaves: &[String]) -> String {
    if leaves.is_empty() { return sha256_hex(b""); }
    let mut lvl: Vec<String> = leaves.to_vec();
    while lvl.len() > 1 {
        let mut next = vec![];
        for ch in lvl.chunks(2) {
            next.push(if ch.len() == 2 {
                // Decode hex to raw bytes before hashing: hashing the ASCII hex text
                // would misinterpret odd-length hex strings (e.g. "a1b2...").
                let l = hex_decode(&ch[0]);
                let r = hex_decode(&ch[1]);
                sha256_hex(&[&[1u8][..], &l, &r].concat())
            } else { ch[0].clone() });
        }
        lvl = next;
    }
    lvl[0].clone()
}

#[derive(Debug, Default)] pub struct MemTarget {
    pub effects: std::collections::HashMap<String, String>,
    pub exec_count: u64, pub fail_next: bool, pub lose_after_exec: bool, pub idem: bool,
}
impl EffectTarget for MemTarget {
    fn supports_idempotency(&self) -> bool { self.idem }
    fn lookup(&self, k: &str) -> Option<String> { self.effects.get(k).cloned() }
    fn execute(&mut self, k: &str, _: &serde_json::Value) -> Result<String, TargetError> {
        if let Some(r) = self.effects.get(k) { return Ok(r.clone()); } // dedup del destino
        if self.fail_next { self.fail_next = false; return Err(TargetError::Unavailable); }
        self.exec_count += 1;
        let r = format!("ext-{k}");
        self.effects.insert(k.into(), r.clone());
        if self.lose_after_exec { self.lose_after_exec = false; return Err(TargetError::TransportLost); }
        Ok(r)
    }
}
#[derive(Debug)] struct FixedClock(u64);
impl Clock for FixedClock { fn now_ms(&self) -> u64 { self.0 } }

pub const NOW: u64 = 1_800_000_000_000;

pub fn leaf(mandate_id: &str, tools: Vec<String>, cons: BTreeMap<String, Constraint>) -> Capability {
    let mut c = Capability {
        iss: "iss-test".into(), jti: "j1".into(), iat: NOW / 1000 - 10, exp: NOW / 1000 + 300,
        del_depth: 0, del_max_depth: 3, par_hash: None, mandate_id: mandate_id.into(),
        tools, argument_constraints: cons, budget_units: 100,
        blast_radius: BlastRadius { max_records: 10, max_external_calls: 5 },
        effect_class: EffectClass::Reversible, sig: String::new(),
    };
    c.sig = sign("K-ROOT", &c.canonical_bytes()); c
}
pub fn mandate(id: &str) -> Mandate {
    let mut m = Mandate {
        mandate_id: id.into(), originator: "alice".into(), outcome_hash: "h".into(),
        tools_allowed: vec!["invoice.draft".into()], tools_forbidden: vec!["payment.execute".into()],
        budget_units: 10, blast_radius: BlastRadius { max_records: 10, max_external_calls: 5 },
        deadline_ms: NOW + 3_600_000, irreversible_preapproved: false, sig: String::new(),
    };
    m.sig = sign("K-ALICE", &m.canonical_bytes()); m
}

#[derive(Debug)]
pub struct DummyRegistry;
impl MandateRegistry for DummyRegistry {
    fn status(&self, _mandate_id: &str) -> MandateStatus { MandateStatus::Active }
}

pub fn executor(dir: &tempfile::TempDir, target: MemTarget) -> Executor {
    let j = FileJournal::open(&dir.path().join("j.jsonl")).unwrap();
    Executor::open(Box::new(FixedClock(NOW)), Box::new(Trust { tenant: "t1".into() }),
        Box::new(FakeSig), Box::new(ModelSealer::default()), Box::new(target),
        SharedJournal::new(j), Box::new(DummyRegistry)).unwrap()
}
pub fn req(idem: &str) -> EffectRequest {
    EffectRequest {
        idem_key: Some(idem.into()), tenant: "t1".into(),
        chain: vec![leaf("m1", vec!["invoice.draft".into()], BTreeMap::new())],
        mandate: mandate("m1"), tool: "invoice.draft".into(), args: BTreeMap::new(),
        effect: json!({"op": "draft", "n": 1}), dry_run: false, fence: 1,
    }
}

// ---------- I19: subsumción SOUND + Unknown fail-closed ----------
pub fn cons_strat() -> impl Strategy<Value = Constraint> {
    let leaf = prop_oneof![
        Just(Constraint::All),
        (-5i64..5).prop_map(|v| Constraint::Exact { value: Value::Int(v) }),
        (-5i64..5, -5i64..5).prop_map(|(a, b)| Constraint::Range {
            min: Some(a.min(b)), max: Some(a.max(b)) }),
        prop::collection::vec(-5i64..5, 1..4).prop_map(|v| Constraint::OneOf {
            values: v.into_iter().map(Value::Int).collect() }),
        prop::collection::vec(-5i64..5, 0..3).prop_map(|v| Constraint::NotOneOf {
            values: v.into_iter().map(Value::Int).collect() }),
        Just(Constraint::Unknown),
    ];
    leaf.prop_recursive(2, 8, 2, |inner|
        prop::collection::vec(inner, 1..3).prop_map(|of| Constraint::Any { of }))
}
proptest! {
    #[test]
    fn i19_subsumption_sound(p in cons_strat(), c in cons_strat(), a in -8i64..8) {
        if subsumes(&p, &c) {
            let arg = Arg::Scalar(Value::Int(a));
            prop_assert!(!allows(&c, &arg) || allows(&p, &arg),
                "ampliación de capacidad aceptada: p={p:?} c={c:?} a={a}");
        }
    }
    #[test]
    fn i19_unknown_never_allows(a in -8i64..8) {
        prop_assert!(!allows(&Constraint::Unknown, &Arg::Scalar(Value::Int(a))));
        prop_assert!(!subsumes(&Constraint::All, &Constraint::Unknown));
    }
    #[test]
    fn i7_b64_canonical(s in "[A-Za-z0-9+/]{0,40}={0,3}") {
        if let Ok(raw) = b64_canonical(&s) {
            use base64::Engine;
            prop_assert_eq!(base64::engine::general_purpose::STANDARD.encode(raw), s);
        }
    }
    #[test]
    fn i9_merkle_bitflip(leaves in prop::collection::vec("[a-z0-9]{8}", 2..64),
                         bit in 0u32..8) {
        let hs: Vec<String> = leaves.iter()
            .map(|l| sha256_hex(&[&[0u8][..], l.as_bytes()].concat())).collect();
        let root = merkle_root(&hs);
        // Corrupt the RAW digest, then hex-encode. Bit-flipping the ASCII hex text
        // instead can produce non-UTF8 bytes (e.g. 'a' ^ (1<<7) = 0xE1). Strategy
        // requires >=2 leaves: with a single leaf the model's odd-length level
        // promotes the leaf unchanged, so no corruption can move the root.
        let mut raw: [u8; 32] = hex_decode(&hs[0]).try_into().unwrap();
        raw[0] ^= 1u8 << bit;
        let mut bad = hs.clone();
        bad[0] = raw.iter().map(|b| format!("{b:02x}")).collect();
        prop_assert_ne!(merkle_root(&bad), root);
    }
}

// ---------- I1–I4, I14: contrato de quórum (modelo; el adaptador real debe pasar esto) ----------
#[test]
fn i1_i4_i14_quorum_contract() { run_quorum_contract(quorum_decide); }

// ---------- I22, I15, AF-16, dry-run, exit-table ----------
#[test]
fn i22_valid_token_without_valid_mandate_denied() {
    let d = tempfile::tempdir().unwrap();
    let mut ex = executor(&d, MemTarget { idem: true, ..Default::default() });
    let mut r = req("k1");
    r.mandate.tools_forbidden.push("invoice.draft".into()); // mandato prohíbe el tool
    // Re-sign AFTER mutation: the mandate signature must cover the final bytes,
    // otherwise the executor rejects the stale sig with Crypto(10) before ever
    // reaching the Policy(18) tools_forbidden path this test asserts.
    r.mandate.sig = sign("K-ALICE", &r.mandate.canonical_bytes());
    match ex.execute(r) {
        Outcome::Denied(d) => { assert_eq!(d.exit, 18); assert!(d.receipt_id.is_some(),
            "toda denegación se sella"); }
        _ => panic!("token válido sin mandato válido jamás comprometido"),
    }
}
#[test]
fn i15_tenant_mismatch_denied_and_sealed() {
    let d = tempfile::tempdir().unwrap();
    let mut ex = executor(&d, MemTarget { idem: true, ..Default::default() });
    let mut r = req("k2"); r.tenant = "t2".into();
    match ex.execute(r) {
        Outcome::Denied(d) => { assert_eq!(d.exit, 18); assert!(d.receipt_id.is_some()); }
        _ => panic!("fuga cross-tenant"),
    }
}
#[test]
fn af16_irreversible_without_idempotency_requires_preapproval() {
    let d = tempfile::tempdir().unwrap();
    let mut ex = executor(&d, MemTarget { idem: false, ..Default::default() });
    let mut r = req("k3");
    r.chain[0].effect_class = EffectClass::Irreversible;
    r.chain[0].sig = sign("K-ROOT", &r.chain[0].canonical_bytes());
    assert!(matches!(ex.execute(r), Outcome::Denied(_)));
}
#[test]
fn dry_run_mutates_nothing() {
    let d = tempfile::tempdir().unwrap();
    let mut ex = executor(&d, MemTarget { idem: true, ..Default::default() });
    let mut r = req("k4"); r.dry_run = true;
    assert!(matches!(ex.execute(r), Outcome::DryRun { .. }));
    assert_eq!(ex.journal.snapshot().len(), 0);
    assert_eq!(ex.sealer.head().0, 0);
}
#[test]
fn exit_table_matches_zerotrust() {
    assert_eq!((Exit::Ok as u8, Exit::Usage as u8, Exit::Read as u8, Exit::Format as u8,
        Exit::Crypto as u8, Exit::Quorum as u8, Exit::Policy as u8), (0, 2, 3, 4, 10, 17, 18));
}
#[test]
fn idempotency_key_required() {
    let d = tempfile::tempdir().unwrap();
    let mut ex = executor(&d, MemTarget { idem: true, ..Default::default() });
    let mut r = req("x"); r.idem_key = None;
    match ex.execute(r) { Outcome::Denied(d) => assert_eq!(d.exit, 2), _ => panic!() }
}

// ---------- I10/I11/I12: journal ----------
#[test]
fn i10_i11_i12_journal_integrity() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("j.jsonl");
    { let mut j = FileJournal::open(&p).unwrap();
      for i in 0..50 { j.append(NOW + i, 1, "audit", json!({"i": i})).unwrap(); }
      let (n, _) = j.head(); assert_eq!(n, 50); }
    // I12: torn tail → prefijo válido conservado + señalizado
    let mut raw = std::fs::read(&p).unwrap();
    raw.extend_from_slice(b"{\"seq\":51,\"partial");
    std::fs::write(&p, &raw).unwrap();
    { let j = FileJournal::open(&p).unwrap();
      assert!(j.torn_tail_bytes > 0); assert_eq!(j.head().0, 50); }
    // I11: línea COMPLETA corrupta → apertura rechazada
    let mut raw = std::fs::read(&p).unwrap();
    let nl = raw.iter().position(|&b| b == b'\n').unwrap();
    raw[nl / 2] ^= 0x01;
    std::fs::write(&p, &raw).unwrap();
    assert!(matches!(FileJournal::open(&p), Err(journal::JournalError::Corrupt(_))));
}
#[test]
fn i13_stale_fence_rejected() {
    let d = tempfile::tempdir().unwrap();
    let mut j = FileJournal::open(&d.path().join("j.jsonl")).unwrap();
    j.append(NOW, 7, "audit", json!({})).unwrap();
    assert!(matches!(j.append(NOW, 6, "audit", json!({})),
        Err(journal::JournalError::StaleFence { .. })));
}

// ---------- I20 (nivel journal): AUDIT nunca se pierde ni reordena ----------
#[test]
fn i20_audit_order_and_completeness_across_reopen() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("j.jsonl");
    for round in 0..5 {
        let mut j = FileJournal::open(&p).unwrap();
        for i in 0..200 { j.append(NOW, 1, "audit", json!({"r": round, "i": i})).unwrap(); }
    }
    let j = FileJournal::open(&p).unwrap();
    for (k, e) in j.entries().iter().enumerate() {
        assert_eq!(e.seq, k as u64 + 1);
        assert_eq!(e.payload["r"], (k / 200) as u64);
        assert_eq!(e.payload["i"], (k % 200) as u64);
    }
}
