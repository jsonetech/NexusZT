// crates/nx-mandate/tests/invariants.rs  [H] gate: cargo test -p nx-mandate
use nx_mandate::{challenge, ceremony::Store, policy::Policy, webauthn::*, *};
use proptest::prelude::*;

proptest! {
    // M1 · binding: cualquier cambio en el mandato ⇒ challenge distinto.
    #[test]
    fn m1_challenge_binds_mandate(a in prop::collection::vec(any::<u8>(),0..512),
                                  b in prop::collection::vec(any::<u8>(),0..512),
                                  n in any::<[u8;16]>(), e in any::<u64>()) {
        prop_assume!(a != b);
        prop_assert_ne!(challenge::derive("rp", &n, e, &a),
                        challenge::derive("rp", &n, e, &b));
    }
    // M7 · BS sin BE es imposible ⇒ FORMAT(4).
    #[test]
    fn m7_bs_requires_be(flags in any::<u8>(), sc in any::<u32>()) {
        let mut b = vec![0u8;37]; b[32]=flags; b[33..37].copy_from_slice(&sc.to_be_bytes());
        let r = parse_auth_data(&b);
        if flags & BS != 0 && flags & BE == 0 { prop_assert!(r.is_err()); }
        else { prop_assert!(r.is_ok()); }
    }
    // I7 análogo · b64url canónico.
    #[test]
    fn b64url_canonical(s in "[A-Za-z0-9_-]{0,40}={0,2}") {
        if let Ok(raw) = challenge::b64url_canonical(&s) {
            prop_assert_eq!(challenge::b64url(&raw), s);
        }
    }
}

#[test]
fn m2_m3_m15_ceremony_single_use_expiry_and_pacing() {
    let mut st = Store::default();
    let p = Policy::default();
    let c = st.create("cer-1".into(), "mnd-1", "o-alice", b"canon",
        &p.rp_id, 1_000_000, 60_000, 12, true, None, [7u8;16]).unwrap();
    // M15: alta consecuencia, decisión inmediata ⇒ deny y challenge consumido
    assert!(st.take(&c.ceremony_id, 1_000_100, p.min_decision_ms_high).is_err());
    // M2: segundo intento sobre el mismo challenge ⇒ ConflictState
    assert!(st.take(&c.ceremony_id, 1_020_000, p.min_decision_ms_high).is_err());
    // M3: expiración
    let c2 = st.create("cer-2".into(), "mnd-2", "o-bob", b"canon2",
        &p.rp_id, 2_000_000, 1_000, 12, false, None, [8u8;16]).unwrap();
    assert!(st.take(&c2.ceremony_id, 2_002_000, 0).is_err());
}

#[test]
fn m13_attention_budget_never_auto_approves() {
    let mut st = Store::default(); let p = Policy::default();
    for i in 0..p.ceremonies_per_hour_per_originator {
        st.create(format!("c{i}"), "m", "o-alice", b"x", &p.rp_id,
                  1_000_000, 60_000, p.ceremonies_per_hour_per_originator,
                  false, None, [i as u8;16]).unwrap();
    }
    assert!(st.create("overflow".into(), "m", "o-alice", b"x", &p.rp_id,
        1_000_000, 60_000, p.ceremonies_per_hour_per_originator, false, None, [9u8;16]).is_err());
}

#[test]
fn m12_irreversible_requires_two_humans() {
    let p = Policy::default(); let now = 1_000_000;
    let mut m = fixture_mandate(now); m.irreversible_preapproved = true;
    assert!(policy::validate(&m, now, &p, None).is_err());
    assert!(policy::validate(&m, now, &p, Some(1)).is_err());
    assert!(policy::validate(&m, now, &p, Some(2)).is_ok());
}

#[test]
fn gap1_registry_unknown_is_not_active() {
    use nx_effects::ports::{MandateRegistry, MandateStatus};
    let r = nx_mandate::registry::LogMandateRegistry::default();
    assert_eq!(r.status("mnd-x"), MandateStatus::Unknown); // ⇒ A0 DENY
}

#[test]
fn m14_registry_replay_created_then_revoked() {
    use nx_effects::ports::{MandateRegistry, MandateStatus};
    let mut r = nx_mandate::registry::LogMandateRegistry::default();
    let a = serde_json::json!({"mandate_id":"m1"});
    r.replay([("mandate_created", &a)]);
    assert_eq!(r.status("m1"), MandateStatus::Active);
    r.replay([("mandate_revoked", &a)]);
    assert_eq!(r.status("m1"), MandateStatus::Revoked);
}

// [DEV-3C-5] Staging shipped `todo!()` here, which panics at runtime and turns
// m12 red — a broken fixture is not a valid gate. Filled with a minimal VALID
// mandate per policy.rs validate() rules; m12 still asserts its own semantics
// (quorum 0/1 deny, 2 ok). No assertion weakened, no ignore added.
fn fixture_mandate(now: u64) -> nx_effects::mandate::Mandate {
    nx_effects::mandate::Mandate {
        mandate_id: "mnd-fixture".into(),
        originator: "o-alice".into(),
        outcome_hash: "a".repeat(64),
        tools_allowed: vec!["read".into()],
        tools_forbidden: vec![],
        budget_units: 100,
        blast_radius: nx_effects::capability::BlastRadius {
            max_records: 10,
            max_external_calls: 1,
        },
        deadline_ms: now + 60_000,
        irreversible_preapproved: false,
        sig: String::new(),
    }
}
