//! F5 offline witness quorum evidence on a real conformance bundle: no network,
//! no witness call, no operator state; split view fails closed.

use ed25519_dalek::{Signer as _, SigningKey};
use nexus_verify::{
    verify_bundle_with_quorum, Bundle, CosignatureEvidence, NoteBody, QuorumFailure,
    WitnessDirectory, WitnessKey, DEFAULT_QUORUM, ORIGIN_PREFIX,
};

fn corpus() -> serde_json::Value {
    let text = std::fs::read_to_string("tests/vectors/conformance.json").expect("corpus");
    serde_json::from_str(&text).expect("corpus JSON")
}

fn witness_set() -> (WitnessDirectory, Vec<SigningKey>) {
    let keys: Vec<SigningKey> = (1..=3u8)
        .map(|byte| SigningKey::from_bytes(&[byte; 32]))
        .collect();
    let witnesses = keys
        .iter()
        .enumerate()
        .map(|(index, key)| WitnessKey {
            witness_id: format!("witness-{}", index + 1),
            operator_id: format!("operator-{}", index + 1),
            public_key: key.verifying_key().to_bytes(),
        })
        .collect();
    (WitnessDirectory { witnesses }, keys)
}

fn cosign(key: &SigningKey, witness_id: &str, body: &NoteBody) -> CosignatureEvidence {
    CosignatureEvidence {
        witness_id: witness_id.to_owned(),
        body: body.clone(),
        signature: key.sign(body.canonical_text().as_bytes()).to_bytes(),
    }
}

#[test]
fn a_bundle_with_a_2_of_3_quorum_verifies_offline() {
    let corpus = corpus();
    let vector = corpus["vectors"]
        .as_array()
        .expect("vectors")
        .iter()
        .find(|entry| entry["name"] == "valid_basic")
        .expect("valid_basic");
    let bundle: Bundle = serde_json::from_value(vector["bundle"].clone()).expect("bundle");
    let root: [u8; 32] = nexus_acp::receipt::decode_hex(&bundle.root)
        .expect("root hex")
        .try_into()
        .expect("root bytes");
    let body = NoteBody::new("tenant-acme", bundle.tree_size, root).expect("note body");
    let (directory, keys) = witness_set();
    let evidence = vec![
        cosign(&keys[0], "witness-1", &body),
        cosign(&keys[1], "witness-2", &body),
    ];
    let verdict = verify_bundle_with_quorum(&bundle, &directory, &evidence, DEFAULT_QUORUM);
    assert!(verdict.valid, "{verdict:?}");
    assert_eq!(verdict.checks.len(), 8);
    assert_eq!(
        verdict
            .checks
            .iter()
            .find(|check| check.id == "witness_quorum")
            .expect("quorum check")
            .status,
        nexus_verify::CheckStatus::Ok
    );
    assert_eq!(body.origin, format!("{ORIGIN_PREFIX}tenant-acme"));
}

#[test]
fn a_split_view_bundle_is_rejected_offline() {
    let corpus = corpus();
    let vector = corpus["vectors"]
        .as_array()
        .expect("vectors")
        .iter()
        .find(|entry| entry["name"] == "valid_basic")
        .expect("valid_basic");
    let bundle: Bundle = serde_json::from_value(vector["bundle"].clone()).expect("bundle");
    let root: [u8; 32] = nexus_acp::receipt::decode_hex(&bundle.root)
        .expect("root hex")
        .try_into()
        .expect("root bytes");
    let body = NoteBody::new("tenant-acme", bundle.tree_size, root).expect("note body");
    let forked = NoteBody::new("tenant-acme", bundle.tree_size, [0x77; 32]).expect("fork body");
    let (directory, keys) = witness_set();
    let evidence = vec![
        cosign(&keys[0], "witness-1", &body),
        cosign(&keys[1], "witness-2", &forked),
        cosign(&keys[2], "witness-3", &body),
    ];
    let verdict = verify_bundle_with_quorum(&bundle, &directory, &evidence, DEFAULT_QUORUM);
    assert!(!verdict.valid, "split view must fail closed");
    let check = verdict
        .checks
        .iter()
        .find(|check| check.id == "witness_quorum")
        .expect("quorum check");
    assert_eq!(check.status, nexus_verify::CheckStatus::Failed);
    assert_eq!(
        check.code,
        Some(nexus_verify::VerifyCode::WitnessQuorumInvalid)
    );
    assert!(check.detail.contains("split view"), "{check:?}");
    assert_eq!(
        nexus_verify::verify_cosignatures(&evidence, &directory, DEFAULT_QUORUM)
            .failure
            .expect("failure"),
        QuorumFailure::SplitView
    );
}
