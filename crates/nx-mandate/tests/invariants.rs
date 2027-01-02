// crates/nx-mandate/tests/invariants.rs  [H] gate: cargo test -p nx-mandate
use nx_mandate::{ceremony::Store, challenge, policy::Policy, webauthn::*, *};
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
    let c = st
        .create(
            "cer-1".into(),
            "mnd-1",
            "o-alice",
            b"canon",
            &p.rp_id,
            1_000_000,
            60_000,
            12,
            true,
            None,
            [7u8; 16],
        )
        .unwrap();
    // M15: alta consecuencia, decisión inmediata ⇒ deny y challenge consumido
    assert!(st
        .take(&c.ceremony_id, 1_000_100, p.min_decision_ms_high)
        .is_err());
    // M2: segundo intento sobre el mismo challenge ⇒ ConflictState
    assert!(st
        .take(&c.ceremony_id, 1_020_000, p.min_decision_ms_high)
        .is_err());
    // M3: expiración
    let c2 = st
        .create(
            "cer-2".into(),
            "mnd-2",
            "o-bob",
            b"canon2",
            &p.rp_id,
            2_000_000,
            1_000,
            12,
            false,
            None,
            [8u8; 16],
        )
        .unwrap();
    assert!(st.take(&c2.ceremony_id, 2_002_000, 0).is_err());
}

#[test]
fn m13_attention_budget_never_auto_approves() {
    let mut st = Store::default();
    let p = Policy::default();
    for i in 0..p.ceremonies_per_hour_per_originator {
        st.create(
            format!("c{i}"),
            "m",
            "o-alice",
            b"x",
            &p.rp_id,
            1_000_000,
            60_000,
            p.ceremonies_per_hour_per_originator,
            false,
            None,
            [i as u8; 16],
        )
        .unwrap();
    }
    assert!(st
        .create(
            "overflow".into(),
            "m",
            "o-alice",
            b"x",
            &p.rp_id,
            1_000_000,
            60_000,
            p.ceremonies_per_hour_per_originator,
            false,
            None,
            [9u8; 16]
        )
        .is_err());
}

#[test]
fn m12_irreversible_requires_two_humans() {
    let p = Policy::default();
    let now = 1_000_000;
    let mut m = fixture_mandate(now);
    m.irreversible_preapproved = true;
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

fn cbor_bytes(out: &mut Vec<u8>, bytes: &[u8]) {
    if bytes.len() <= 23 {
        out.push(0x40 | (bytes.len() as u8));
    } else if bytes.len() <= 255 {
        out.push(0x58);
        out.push(bytes.len() as u8);
    } else {
        out.push(0x59);
        out.extend_from_slice(&(bytes.len() as u16).to_be_bytes());
    }
    out.extend_from_slice(bytes);
}

fn cbor_text(out: &mut Vec<u8>, s: &str) {
    let b = s.as_bytes();
    assert!(b.len() <= 23);
    out.push(0x60 | (b.len() as u8));
    out.extend_from_slice(b);
}

fn build_reg_attestation(
    fmt: &str,
    rp_id: &str,
    flags: u8,
    aaguid: [u8; 16],
    cred_id: &[u8],
    self_sig: Option<&[u8]>,
) -> (Vec<u8>, Vec<u8>) {
    use sha2::{Digest, Sha256};
    let mut auth_data = Vec::new();
    let rp_hash: [u8; 32] = Sha256::digest(rp_id.as_bytes()).into();
    auth_data.extend_from_slice(&rp_hash);
    auth_data.push(flags);
    auth_data.extend_from_slice(&1u32.to_be_bytes());
    auth_data.extend_from_slice(&aaguid);
    auth_data.extend_from_slice(&(cred_id.len() as u16).to_be_bytes());
    auth_data.extend_from_slice(cred_id);
    // Minimal COSE_Key: {1: 1 (OKP), 3: -8 (EdDSA), -1: 6 (Ed25519), -2: 32 zero bytes}
    auth_data.extend_from_slice(&[0xa4, 0x01, 0x01, 0x03, 0x27, 0x20, 0x06, 0x21]);
    cbor_bytes(&mut auth_data, &[0xaa; 32]);

    let mut att = vec![0xa3];
    cbor_text(&mut att, "fmt");
    cbor_text(&mut att, fmt);
    cbor_text(&mut att, "attStmt");
    if let Some(sig) = self_sig {
        att.push(0xa1);
        cbor_text(&mut att, "sig");
        cbor_bytes(&mut att, sig);
    } else {
        att.push(0xa0);
    }
    cbor_text(&mut att, "authData");
    cbor_bytes(&mut att, &auth_data);
    (att, auth_data)
}

#[derive(Debug)]
struct TestAssertionCrypto(bool);
impl nx_mandate::ports::AssertionCrypto for TestAssertionCrypto {
    fn verify(&self, _alg: i64, _cose_pk: &[u8], _signed: &[u8], _sig: &[u8]) -> bool {
        self.0
    }
}

#[test]
fn wire10_registration_none_and_packed_fail_closed() {
    let ch = [0x42u8; 32];
    let cd = serde_json::to_vec(&serde_json::json!({
        "type": "webauthn.create",
        "challenge": challenge::b64url(&ch),
        "origin": "https://localhost"
    }))
    .unwrap();
    let aaguid = [0x01u8; 16];
    let (att_none, _) =
        build_reg_attestation("none", "localhost", UP | UV | AT, aaguid, b"cid1", None);
    let inp = attestation::RegistrationInput {
        originator: "o-alice",
        client_data_json: &cd,
        attestation_object: &att_none,
        expected_challenge: &ch,
    };
    let origins = vec!["https://localhost".to_string()];
    let ok_crypto = TestAssertionCrypto(true);
    let bad_crypto = TestAssertionCrypto(false);

    // Default enterprise policy rejects fmt=none.
    let ctx_strict = attestation::RegistrationCtx {
        rp_id: "localhost",
        allowed_origins: &origins,
        require_uv: true,
        allow_none_attestation: false,
        aaguid_allowlist: &[],
        crypto: &ok_crypto,
    };
    assert!(attestation::verify_registration(&inp, &ctx_strict).is_err());

    // Explicit opt-in accepts fmt=none and extracts alg=-8 + cred_id.
    let ctx_allow = attestation::RegistrationCtx {
        allow_none_attestation: true,
        ..ctx_strict
    };
    let reg = attestation::verify_registration(&inp, &ctx_allow).expect("none opt-in ok");
    assert_eq!(reg.credential.alg, -8);
    assert_eq!(reg.credential.credential_id, b"cid1");
    assert_eq!(reg.aaguid, aaguid);

    // AAGUID allowlist rejects non-matching authenticator.
    let other_aaguid = [[0x99u8; 16]];
    let ctx_aaguid = attestation::RegistrationCtx {
        aaguid_allowlist: &other_aaguid,
        ..ctx_allow
    };
    assert!(attestation::verify_registration(&inp, &ctx_aaguid).is_err());

    // Trailing bytes in attestationObject are rejected.
    let mut trailing = att_none.clone();
    trailing.push(0x00);
    let inp_trailing = attestation::RegistrationInput {
        attestation_object: &trailing,
        ..inp
    };
    assert!(attestation::verify_registration(&inp_trailing, &ctx_allow).is_err());

    // Packed self-attestation requires valid signature via AssertionCrypto port.
    let (att_packed, _) = build_reg_attestation(
        "packed",
        "localhost",
        UP | UV | AT,
        aaguid,
        b"cid2",
        Some(b"sig"),
    );
    let inp_packed = attestation::RegistrationInput {
        attestation_object: &att_packed,
        ..inp
    };
    assert!(attestation::verify_registration(&inp_packed, &ctx_strict).is_ok());
    let ctx_bad_sig = attestation::RegistrationCtx {
        crypto: &bad_crypto,
        ..ctx_strict
    };
    assert!(attestation::verify_registration(&inp_packed, &ctx_bad_sig).is_err());
}
