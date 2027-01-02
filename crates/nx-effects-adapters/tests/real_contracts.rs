//! Real-wiring contract tests (`--features real-wiring`).
//! Gate: cargo test -p nx-effects-adapters --features real-wiring --locked
#![cfg(feature = "real-wiring")]

use aws_lc_rs::signature::{
    EcdsaKeyPair, Ed25519KeyPair, KeyPair as _, ECDSA_P256_SHA256_ASN1_SIGNING,
};
use nx_assurance::quorum::{share_message, QuorumShare};
use nx_effects::contract::run_quorum_contract;
use nx_effects::ports::{ReceiptSealer, SealError, SigVerifier, SystemClock};
use nx_effects_adapters::assurance::{AssuranceBridge, AssuranceVerdict};
use nx_effects_adapters::signer::{encode_double_signature, SignerTrust};
use nx_effects_adapters::wiring::acp_wiring::RealAcp;
use nx_effects_adapters::wiring::assurance_wiring;
use nx_effects_adapters::wiring::mandate_wiring::{
    FileCredentialRegistry, RealAssertionCrypto, RealMandateSigner, COSE_ALG_EDDSA, COSE_ALG_ES256,
};
use nx_effects_adapters::wiring::signer_wiring::{trust_from_anchor_json, RealCrypto};
use nx_mandate::ports::{AssertionCrypto, CredentialRegistry, MandateSigner};
use nx_mandate::webauthn::AnchoredCredential;
use serde_json::json;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static TEST_COUNTER: AtomicU64 = AtomicU64::new(0);

fn temp_dir(label: &str) -> PathBuf {
    let n = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "nx-real-wiring-{}-{}-{}",
        label,
        std::process::id(),
        n
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn encode_cose_bytes(out: &mut Vec<u8>, bytes: &[u8]) {
    assert!(bytes.len() <= 255);
    if bytes.len() <= 23 {
        out.push(0x40 | (bytes.len() as u8));
    } else {
        out.push(0x58);
        out.push(bytes.len() as u8);
    }
    out.extend_from_slice(bytes);
}

fn encode_cose_ed25519(pk: &[u8]) -> Vec<u8> {
    // {1: 1 (OKP), -1: 6 (Ed25519), -2: x}
    let mut out = vec![0xa3, 0x01, 0x01, 0x20, 0x06, 0x21];
    encode_cose_bytes(&mut out, pk);
    out
}

fn encode_cose_p256(x: &[u8], y: &[u8]) -> Vec<u8> {
    // {1: 2 (EC2), -1: 1 (P-256), -2: x, -3: y}
    let mut out = vec![0xa4, 0x01, 0x02, 0x20, 0x01, 0x21];
    encode_cose_bytes(&mut out, x);
    out.push(0x22);
    encode_cose_bytes(&mut out, y);
    out
}

#[test]
fn real_acp_seals_monotonic_and_persists_with_corrupt_latch() {
    let dir = temp_dir("acp");
    let log_path = dir.join("receipts.jsonl");

    // Seal two events via RealAcp + AcpSealer.
    let mut sealer = nx_effects_adapters::acp::AcpSealer::new(
        Box::new(RealAcp::open(&log_path).expect("open real acp")),
        "tenant-1",
    );
    let a = sealer.seal(&json!({"kind":"probe","n":1})).expect("seal 1");
    let b = sealer.seal(&json!({"kind":"probe","n":2})).expect("seal 2");
    assert_eq!(a.tree_size, 1);
    assert_eq!(b.tree_size, 2);
    assert_eq!(sealer.head().0, 2);
    assert_eq!(sealer.head().1.as_deref(), Some(b.leaf_hash.as_str()));

    // Reopen from disk: tree_size and last leaf must match persisted state.
    let reopened = RealAcp::open(&log_path).expect("reopen real acp");
    assert_eq!(
        nx_effects_adapters::acp::AcpLog::head(&reopened).tree_size,
        2
    );
    assert_eq!(
        nx_effects_adapters::acp::AcpLog::head(&reopened).last_leaf_hex,
        Some(b.leaf_hash.clone())
    );

    // Corrupt complete JSON line fails closed with AcpError::Corrupt.
    std::fs::write(&log_path, "{not valid json\n").expect("write corrupt log");
    let err = RealAcp::open(&log_path).expect_err("corrupt log must fail closed");
    assert!(matches!(err, nx_effects_adapters::acp::AcpError::Corrupt));

    // Float payload violates canonical_strict => CorruptLog + permanent latch.
    let mut sealer2 = nx_effects_adapters::acp::AcpSealer::new(
        Box::new(RealAcp::open(dir.join("clean.jsonl")).expect("open clean")),
        "tenant-1",
    );
    assert!(matches!(
        sealer2.seal(&json!({"bad": 1.5})),
        Err(SealError::CorruptLog)
    ));
    assert!(matches!(
        sealer2.seal(&json!({"ok": 1})),
        Err(SealError::Durable(_))
    ));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn real_signer_double_verify_and_mandate_signer_roundtrip() {
    let signer = RealMandateSigner::from_local_seeds(
        [0x11u8; 32],
        [0x22u8; 32],
        "signer-svc",
        "mandate-api",
        "K1",
    )
    .expect("construct RealMandateSigner");

    let msg = b"canonical mandate payload";
    let env = signer.sign_envelope(msg).expect("sign envelope v2");

    let ed_pk = signer.ed25519_public_key().expect("ed25519 pk");
    let pq_pk = signer.mldsa65_public_key();
    assert_eq!(ed_pk.len(), 32);
    assert_eq!(pq_pk.len(), 1952);

    let anchor_json = json!({
        "tenant": "t1",
        "keys": [{
            "key_id": "K1",
            "ed25519_pk_hex": hex_encode(&ed_pk),
            "mldsa65_pk_hex": hex_encode(&pq_pk),
            "not_before_ms": null,
            "not_after_ms": null
        }],
        "iss_root": {"iss-1": "K1"},
        "originator_key": {"alice": "K1"}
    })
    .to_string();

    let trust: SignerTrust = trust_from_anchor_json(&anchor_json).expect("load trust anchor");
    assert!(trust.verify("K1", msg, &env));
    assert!(!trust.verify("K1", b"tampered payload", &env));
    assert!(!trust.verify("UNKNOWN", msg, &env));
    assert!(!trust.verify("K1", msg, "not-valid-b64!!!"));

    // Direct RealCrypto totality checks on malformed input.
    let crypto = RealCrypto;
    let ed_arr: [u8; 32] = ed_pk.try_into().unwrap();
    assert!(!nx_effects_adapters::signer::CryptoVerify::ed25519(
        &crypto, &ed_arr, msg, b"short"
    ));
    assert!(!nx_effects_adapters::signer::CryptoVerify::mldsa65(
        &crypto, &pq_pk, msg, b"short"
    ));
    assert!(!nx_effects_adapters::signer::CryptoVerify::mldsa65(
        &crypto,
        b"wrong-pk-len",
        msg,
        &[0u8; 3309]
    ));

    // Reject mismatched envelope lengths.
    assert!(encode_double_signature(&[0u8; 63], &[0u8; 3309]).is_err());
    assert!(encode_double_signature(&[0u8; 64], &[0u8; 3308]).is_err());

    // SystemClock sanity (re-exported usage check).
    let _ = SystemClock;
}

#[test]
fn real_assurance_passes_contract_and_ed25519_quorum() {
    let bridge = AssuranceBridge(assurance_wiring::upstream());
    run_quorum_contract(bridge.decide_fn());

    // Direct verification via real nx_assurance::quorum::Ed25519Quorum.
    use ed25519_dalek::{Signer as _, SigningKey};
    let payload = b"quorum-test-payload";
    let mk_share = |seed: u8, index: u32| -> QuorumShare {
        let sk = SigningKey::from_bytes(&[seed; 32]);
        let signer_id = sk.verifying_key().to_bytes();
        let msg = share_message(index, &signer_id, payload);
        QuorumShare {
            index,
            signer_id,
            signature: sk.sign(&msg).to_bytes().to_vec(),
        }
    };
    let s1 = mk_share(1, 0);
    let s2 = mk_share(2, 1);
    assert_eq!(
        assurance_wiring::verify_ed25519_quorum(&[s1.clone(), s2.clone()], payload, 2),
        AssuranceVerdict::Ok
    );
    assert_eq!(
        assurance_wiring::verify_ed25519_quorum(&[s1.clone()], payload, 2),
        AssuranceVerdict::Quorum
    );
    assert_eq!(
        assurance_wiring::verify_ed25519_quorum(&[s1.clone(), mk_share(3, 0)], payload, 2),
        AssuranceVerdict::Policy
    );
    let mut bad = s2;
    bad.signature[0] ^= 0xff;
    assert_eq!(
        assurance_wiring::verify_ed25519_quorum(&[s1, bad], payload, 2),
        AssuranceVerdict::Crypto
    );
}

#[test]
fn real_cose_assertion_crypto_es256_and_eddsa() {
    let verifier = RealAssertionCrypto;
    let msg = b"authData||sha256(clientDataJSON)";

    // EdDSA (-8) via aws-lc-rs.
    let rng = aws_lc_rs::rand::SystemRandom::new();
    let ed_pkcs8 = Ed25519KeyPair::generate_pkcs8(&rng).expect("ed25519 pkcs8");
    let ed_kp = Ed25519KeyPair::from_pkcs8(ed_pkcs8.as_ref()).expect("ed25519 kp");
    let ed_cose = encode_cose_ed25519(ed_kp.public_key().as_ref());
    let ed_sig = ed_kp.sign(msg);
    assert!(verifier.verify(COSE_ALG_EDDSA, &ed_cose, msg, ed_sig.as_ref()));
    assert!(!verifier.verify(COSE_ALG_EDDSA, &ed_cose, b"other", ed_sig.as_ref()));
    assert!(!verifier.verify(COSE_ALG_EDDSA, b"bad-cbor", msg, ed_sig.as_ref()));

    // ES256 (-7) via aws-lc-rs.
    let p256_pkcs8 =
        EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_ASN1_SIGNING, &rng).expect("p256 pkcs8");
    let p256_kp = EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_ASN1_SIGNING, p256_pkcs8.as_ref())
        .expect("p256 kp");
    let pub_bytes = p256_kp.public_key().as_ref();
    assert_eq!(pub_bytes.len(), 65);
    assert_eq!(pub_bytes[0], 0x04);
    let p256_cose = encode_cose_p256(&pub_bytes[1..33], &pub_bytes[33..65]);
    let p256_sig = p256_kp.sign(&rng, msg).expect("p256 sign");
    assert!(verifier.verify(COSE_ALG_ES256, &p256_cose, msg, p256_sig.as_ref()));
    assert!(!verifier.verify(COSE_ALG_ES256, &p256_cose, b"other", p256_sig.as_ref()));

    // Unknown algorithm and malformed inputs always fail closed.
    assert!(!verifier.verify(-257, &p256_cose, msg, p256_sig.as_ref()));
    assert!(!verifier.verify(COSE_ALG_ES256, &ed_cose, msg, ed_sig.as_ref()));
}

#[test]
fn real_file_credential_registry_persists_monotonic_sign_count() {
    let dir = temp_dir("creds");
    let path = dir.join("credentials.json");
    let cred_id = b"cred-1".to_vec();

    let mut reg = FileCredentialRegistry::open(&path).expect("open registry");
    reg.register_attested(AnchoredCredential {
        credential_id: cred_id.clone(),
        originator: "alice".to_string(),
        alg: COSE_ALG_EDDSA,
        cose_pk: vec![0x01; 16],
        sign_count: 1,
        uv_required: true,
    })
    .expect("register credential");
    assert!(reg.get(&cred_id).is_some());

    // Advance monotonically and reject regression.
    reg.advance_sign_count(&cred_id, 5).expect("advance to 5");
    assert!(reg.advance_sign_count(&cred_id, 5).is_err());
    assert!(reg.advance_sign_count(&cred_id, 3).is_err());

    // Reopen and verify persistence.
    let reopened = FileCredentialRegistry::open(&path).expect("reopen registry");
    assert_eq!(reopened.get(&cred_id).unwrap().sign_count, 5);

    let _ = std::fs::remove_dir_all(&dir);
}
