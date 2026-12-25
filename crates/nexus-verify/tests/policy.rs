//! D0 acceptance: verifier-chosen trust levels and independent timestamp /
//! witness flags, checked through the library, the CLI and the saved fixtures.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use ed25519_dalek::{Signer as _, SigningKey};
use nexus_acp::merkle::{leaf_hash, merkle_root};
use nexus_acp::policy::Decision;
use nexus_acp::receipt::{
    build_v1_2, compute_kid, encode_hex, sha256_hex, sign_with_spi, DecidedBy, ReceiptBuildInput,
    ReceiptKind, ReceiptV12BuildInput,
};
use nexus_acp::spi::{ReceiptSigner, SignError, TurnCounters};
use nexus_acp::Verdict as AcpVerdict;
use nexus_verify::bundle::Bundle;
use nexus_verify::checkpoint_note::{cosignature_message, CosignatureEvidence, NoteBody};
use nexus_verify::exit;
use nexus_verify::policy::Policy;
use nexus_verify::verdict::{
    CheckStatus, VerdictLevel, VerifyCode, CHECK_KEY_DIRECTORY, CHECK_TSA_TOKEN,
};
use nexus_verify::verify::{verify_bundle_with_policy, verify_bundle_with_policy_and_cosignatures};
use serde_json::{json, Value};

const TRUSTED_ISSUER_SEED: u8 = 0x42;
const ATTACKER_ISSUER_SEED: u8 = 0x99;

/// The 38 conformance vectors, unchanged.
fn corpus() -> Vec<Value> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/vectors/conformance.json");
    let text = std::fs::read_to_string(&path).expect("read corpus");
    let value: Value = serde_json::from_str(&text).expect("corpus is JSON");
    value["vectors"].as_array().expect("vectors").clone()
}

fn valid_basic() -> Value {
    corpus()
        .into_iter()
        .find(|vector| vector["name"] == "valid_basic")
        .expect("valid_basic vector")["bundle"]
        .clone()
}

fn fixture(name: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/d0")
        .join(name);
    std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn hex(bytes: &[u8]) -> String {
    encode_hex(bytes)
}

fn trusted_issuer() -> (String, String) {
    let key = SigningKey::from_bytes(&[TRUSTED_ISSUER_SEED; 32]);
    let public = key.verifying_key().to_bytes();
    (compute_kid(&public), hex(&public))
}

fn policy_json(issuers: Vec<Value>, tsa_roots: Vec<String>, require: Value) -> Value {
    json!({
        "policyVersion": 1,
        "issuers": issuers,
        "tsaRoots": tsa_roots,
        "witnesses": [],
        "require": require,
    })
}

static NEXT_DIR: AtomicUsize = AtomicUsize::new(0);

fn scratch_dir() -> PathBuf {
    let id = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("nexus-verify-d0-{}-{id}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("scratch dir");
    dir
}

fn run_cli(bundle: &Value, policy: &Value, extra: &[&str]) -> (String, String, i32) {
    let dir = scratch_dir();
    let bundle_file = dir.join("bundle.json");
    let policy_file = dir.join("policy.json");
    std::fs::write(
        &bundle_file,
        serde_json::to_vec(bundle).expect("bundle json"),
    )
    .expect("write");
    std::fs::write(
        &policy_file,
        serde_json::to_vec(policy).expect("policy json"),
    )
    .expect("write");
    let mut command = Command::new(env!("CARGO_BIN_EXE_nexus-verify"));
    command.arg(&bundle_file).arg("--policy").arg(&policy_file);
    command.args(extra);
    let output = command.output().expect("CLI runs");
    (
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
        output.status.code().expect("exit code"),
    )
}

/// A real Ed25519 signer over a seed, matching the conformance corpus format.
struct SeedSigner(SigningKey);

impl ReceiptSigner for SeedSigner {
    fn kid(&self) -> String {
        compute_kid(&self.0.verifying_key().to_bytes())
    }
    fn public_key_bytes(&self) -> [u8; 32] {
        self.0.verifying_key().to_bytes()
    }
    fn sign(&self, payload: &[u8]) -> Result<Vec<u8>, SignError> {
        Ok(self.0.sign(payload).to_bytes().to_vec())
    }
}

/// A single-leaf, fully self-consistent bundle signed by `seed`.
fn attacker_bundle(seed: u8) -> Value {
    let signer = SeedSigner(SigningKey::from_bytes(&[seed; 32]));
    let kid = signer.kid();
    let params = json!({
        "sessionId": "d0-attacker",
        "toolCall": {"toolCallId": "call-0", "kind": "d0"},
    });
    let payload = build_v1_2(&ReceiptV12BuildInput {
        base: ReceiptBuildInput {
            params: &params,
            verdict: &AcpVerdict {
                decision: Decision::Allow,
                option_id: None,
                rule_id: "K1.allow",
            },
            policy_hash: "d0",
            counters: &TurnCounters::default(),
            ts: "2026-12-25T00:00:00Z",
            kid: &kid,
            seq: 0,
            prev_hash: nexus_acp::receipt::GENESIS_PREV_HASH,
            decided_by: DecidedBy::Protocol,
            final_outcome: json!({ "kindCode": ReceiptKind::Decision.code() }),
            breaker_open: false,
            redaction: "hash-only",
        },
        kind: ReceiptKind::Decision,
        decision_ref: None,
        posture_ref: None,
        gap: None,
    });
    let receipt = sign_with_spi(&signer, payload).expect("sign");
    let leaf = leaf_hash(&serde_json::to_value(&receipt).expect("serialize")).expect("leaf");
    let public = signer.public_key_bytes();
    json!({
        "receipt": receipt,
        "leafIndex": 0,
        "treeSize": 1,
        "root": hex(&merkle_root(&[leaf])),
        "inclusionProof": [],
        "keyDirectory": {"keys": [{
            "kid": kid,
            "publicKey": hex(&public),
            "fingerprint": sha256_hex(&public),
            "label": "attacker's declared directory",
        }]},
        "tsaRoots": [hex(&fixture("attacker-root.der"))],
    })
}

#[test]
fn attacker_signed_full_bundle_stays_coherent_with_unknown_issuer() {
    let bundle: Bundle =
        serde_json::from_value(attacker_bundle(ATTACKER_ISSUER_SEED)).expect("bundle");
    let (kid, public) = trusted_issuer();
    let policy = Policy::from_json(
        &serde_json::to_string(&policy_json(
            vec![json!({"kid": kid, "publicKey": public})],
            vec![hex(&fixture("tsa-root.der"))],
            json!({"issuer": true, "timestamp": true, "witnessQuorum": 0}),
        ))
        .expect("serialize policy"),
    )
    .expect("policy");

    let verdict = verify_bundle_with_policy(&bundle, &policy);
    assert!(verdict.valid);
    assert_eq!(verdict.level, Some(VerdictLevel::Coherent));
    assert_eq!(verdict.timestamped, Some(false));
    assert_eq!(
        verdict.check(CHECK_KEY_DIRECTORY).expect("check").code,
        Some(VerifyCode::UnknownIssuer)
    );
    assert!(verdict
        .check(CHECK_KEY_DIRECTORY)
        .expect("check")
        .detail
        .contains("unknown_issuer"));
    assert!(verdict
        .does_not_prove
        .iter()
        .any(|s| s.contains("unknown_issuer")));

    let (stdout, _, code) = run_cli(
        &serde_json::to_value(&bundle).expect("json"),
        &serde_json::to_value(&policy).expect("json"),
        &[],
    );
    assert_eq!(code, i32::from(exit::POLICY_ISSUER));
    assert!(stdout.contains("verdict: VALID"), "{stdout}");
    assert!(stdout.contains("level: COHERENT"), "{stdout}");
    assert!(stdout.contains("unknown_issuer"), "{stdout}");
}

#[test]
fn attacker_tsa_authority_does_not_produce_timestamped() {
    let (kid, public) = trusted_issuer();
    let mut bundle = valid_basic();
    bundle["tsaToken"] = json!(hex(&fixture("attacker-token.tsr")));
    // Declared roots in the bundle are information only, never trust.
    bundle["tsaRoots"] = json!([hex(&fixture("attacker-root.der"))]);
    let policy = Policy::from_json(
        &serde_json::to_string(&policy_json(
            vec![json!({"kid": kid, "publicKey": public})],
            vec![hex(&fixture("tsa-root.der"))],
            json!({"issuer": true, "timestamp": true, "witnessQuorum": 0}),
        ))
        .expect("serialize policy"),
    )
    .expect("policy");
    let parsed: Bundle = serde_json::from_value(bundle.clone()).expect("bundle");

    let verdict = verify_bundle_with_policy(&parsed, &policy);
    assert!(verdict.valid, "{verdict:?}");
    assert_eq!(verdict.level, Some(VerdictLevel::IssuerTrusted));
    assert_eq!(verdict.timestamped, Some(false));
    assert_eq!(
        verdict.check(CHECK_TSA_TOKEN).expect("check").code,
        Some(VerifyCode::TsaCertUntrusted)
    );
    assert_ne!(
        verdict.check(CHECK_TSA_TOKEN).expect("check").status,
        CheckStatus::Failed
    );

    let (stdout, _, code) = run_cli(&bundle, &serde_json::to_value(&policy).expect("json"), &[]);
    assert_eq!(code, i32::from(exit::POLICY_TIMESTAMP));
    assert!(stdout.contains("timestamped: no"), "{stdout}");
    assert!(stdout.contains("tsa_cert_untrusted"), "{stdout}");
}

#[test]
fn altered_token_signature_with_correct_imprint_is_invalid() {
    let (kid, public) = trusted_issuer();
    let mut token = fixture("tsa-token.tsr");
    // The RSA CMS signature is the last 256 bytes of this fixture; flipping
    // one bit leaves the TSTInfo and its message imprint intact.
    let last = token.len() - 1;
    token[last] ^= 0x01;
    let mut bundle = valid_basic();
    bundle["tsaToken"] = json!(hex(&token));
    let policy = Policy::from_json(
        &serde_json::to_string(&policy_json(
            vec![json!({"kid": kid, "publicKey": public})],
            vec![hex(&fixture("tsa-root.der"))],
            json!({"issuer": true, "timestamp": true, "witnessQuorum": 0}),
        ))
        .expect("serialize policy"),
    )
    .expect("policy");
    let parsed: Bundle = serde_json::from_value(bundle.clone()).expect("bundle");

    let verdict = verify_bundle_with_policy(&parsed, &policy);
    assert!(!verdict.valid);
    assert_eq!(verdict.level, Some(VerdictLevel::Invalid));
    assert_eq!(verdict.timestamped, Some(false));
    let check = verdict.check(CHECK_TSA_TOKEN).expect("check");
    assert_eq!(check.status, CheckStatus::Failed);
    assert_eq!(check.code, Some(VerifyCode::TsaSignatureInvalid));

    let (stdout, _, code) = run_cli(
        &bundle,
        &serde_json::to_value(&policy).expect("json"),
        &["--json"],
    );
    assert_eq!(code, i32::from(exit::TSA_TOKEN));
    let printed: Value = serde_json::from_str(&stdout).expect("verdict JSON");
    assert_eq!(printed["level"], "INVALID");
    assert_eq!(printed["timestamped"], false);
}

#[test]
fn no_token_when_required_has_no_timestamp_and_nonzero_exit() {
    let (kid, public) = trusted_issuer();
    let mut bundle = valid_basic();
    bundle["tsaToken"] = Value::Null;
    let policy = Policy::from_json(
        &serde_json::to_string(&policy_json(
            vec![json!({"kid": kid, "publicKey": public})],
            vec![hex(&fixture("tsa-root.der"))],
            json!({"issuer": true, "timestamp": true, "witnessQuorum": 0}),
        ))
        .expect("serialize policy"),
    )
    .expect("policy");
    let parsed: Bundle = serde_json::from_value(bundle.clone()).expect("bundle");

    let verdict = verify_bundle_with_policy(&parsed, &policy);
    assert!(verdict.valid);
    assert_eq!(verdict.level, Some(VerdictLevel::IssuerTrusted));
    assert_eq!(verdict.timestamped, Some(false));
    assert_eq!(
        verdict.check(CHECK_TSA_TOKEN).expect("check").code,
        Some(VerifyCode::TsaRequiredMissing)
    );

    let (stdout, _, code) = run_cli(&bundle, &serde_json::to_value(&policy).expect("json"), &[]);
    assert_eq!(code, i32::from(exit::POLICY_TIMESTAMP));
    assert!(stdout.contains("timestamped: no"), "{stdout}");
    assert!(stdout.contains("level: ISSUER_TRUSTED"), "{stdout}");
}

#[test]
fn unmodified_bundle_with_correct_policy_is_issuer_trusted_and_timestamped() {
    let (kid, public) = trusted_issuer();
    let mut bundle = valid_basic();
    bundle["tsaToken"] = json!(hex(&fixture("tsa-token.tsr")));
    let policy = Policy::from_json(
        &serde_json::to_string(&policy_json(
            vec![json!({"kid": kid, "publicKey": public})],
            vec![hex(&fixture("tsa-root.der"))],
            json!({"issuer": true, "timestamp": true, "witnessQuorum": 0}),
        ))
        .expect("serialize policy"),
    )
    .expect("policy");
    let parsed: Bundle = serde_json::from_value(bundle.clone()).expect("bundle");

    let verdict = verify_bundle_with_policy(&parsed, &policy);
    assert!(verdict.valid, "{verdict:?}");
    assert_eq!(verdict.level, Some(VerdictLevel::IssuerTrusted));
    assert_eq!(verdict.timestamped, Some(true));
    assert_eq!(verdict.witnessed, Some(false));
    assert_eq!(
        verdict.check(CHECK_TSA_TOKEN).expect("check").status,
        CheckStatus::Ok
    );

    let (stdout, _, code) = run_cli(&bundle, &serde_json::to_value(&policy).expect("json"), &[]);
    assert_eq!(code, 0, "{stdout}");
    assert!(stdout.contains("verdict: VALID"), "{stdout}");
    assert!(stdout.contains("level: ISSUER_TRUSTED"), "{stdout}");
    assert!(stdout.contains("timestamped: yes"), "{stdout}");
    assert!(stdout.contains("witnessed: no"), "{stdout}");
}

#[test]
fn witness_quorum_is_independent_of_issuer_and_timestamp() {
    let mut bundle = valid_basic();
    bundle["tsaToken"] = Value::Null;
    let parsed: Bundle = serde_json::from_value(bundle.clone()).expect("bundle");
    let root: [u8; 32] = nexus_acp::receipt::decode_hex(&parsed.root)
        .expect("root hex")
        .try_into()
        .expect("32 bytes");
    let body = NoteBody::new_opaque_from_log("d0-log", parsed.tree_size, root).expect("note body");

    let keys: Vec<SigningKey> = (1..=2u8)
        .map(|seed| SigningKey::from_bytes(&[seed; 32]))
        .collect();
    let evidence: Vec<CosignatureEvidence> = keys
        .iter()
        .enumerate()
        .map(|(index, key)| {
            let timestamp = 1_700_000_000 + index as u64;
            CosignatureEvidence::ed25519(
                format!("w{}", index + 1),
                body.clone(),
                &key.verifying_key().to_bytes(),
                timestamp,
                key.sign(cosignature_message(timestamp, &body).as_bytes())
                    .to_bytes(),
            )
        })
        .collect();
    let witnesses: Vec<Value> = keys
        .iter()
        .enumerate()
        .map(|(index, key)| {
            json!({
                "name": format!("w{}", index + 1),
                "operator": format!("org-{}", index + 1),
                "vkey": hex(&key.verifying_key().to_bytes()),
            })
        })
        .collect();
    let policy = Policy::from_json(
        &serde_json::to_string(&policy_json(
            vec![],
            vec![],
            json!({"issuer": false, "timestamp": false, "witnessQuorum": 2}),
        ))
        .expect("serialize policy"),
    )
    .expect("policy");
    let mut policy_value = serde_json::to_value(&policy).expect("json");
    policy_value["witnesses"] = json!(witnesses);
    let policy =
        Policy::from_json(&serde_json::to_string(&policy_value).expect("string")).expect("policy");

    let verdict =
        verify_bundle_with_policy_and_cosignatures(&parsed, &policy, &evidence, None, None);
    assert!(verdict.valid);
    assert_eq!(verdict.level, Some(VerdictLevel::Coherent));
    assert_eq!(verdict.timestamped, Some(false));
    assert_eq!(verdict.witnessed, Some(true));
    assert!(verdict
        .proves
        .iter()
        .any(|claim| claim.contains("witness operators")));

    // Without cosignature evidence, the requirement fails in the CLI.
    let (stdout, _, code) = run_cli(&bundle, &policy_value, &[]);
    assert_eq!(code, i32::from(exit::POLICY_WITNESS));
    assert!(stdout.contains("witnessed: no"), "{stdout}");
}
