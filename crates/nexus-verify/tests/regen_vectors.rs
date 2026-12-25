//! Regenerates the committed conformance corpus (`tests/vectors/conformance.json`).
//!
//! ```sh
//! cargo test -p nexus-verify --test regen_vectors -- --ignored
//! ```
//!
//! The corpus is deterministic: every receipt is signed with a fixed seed, so
//! regenerating it on another machine produces the same bytes. Each vector
//! declares its expected per-check verdict by hand; this test verifies every
//! declaration against the library before writing, so a drift between a check's
//! behavior and its expectation fails here instead of silently updating the
//! corpus.
//!
//! The TSA vectors embed the RFC 3161 fixture of `nexus-gateway`
//! (`tests/fixtures/tsa/`): a real `TimeStampResp` whose message imprint is the
//! SHA-256 of `data.txt`. This crate checks the imprint only, so the
//! `tsa_imprint_ok_root_mismatch` vector is the one where the declared root is
//! that digest: the timestamp check passes while the tree checks cannot.

use std::collections::BTreeMap;
use std::path::PathBuf;

use ed25519_dalek::{Signer as _, SigningKey};
use nexus_acp::merkle::{inclusion_proof, leaf_hash, merkle_root};
use nexus_acp::policy::Decision;
use nexus_acp::receipt::{
    build_v1_1, build_v1_2, canonical_strict, canonical_strict_str, compute_kid, decode_hex,
    domain_separated_bytes, encode_hex, sha256_hex, sign_with_spi, DecidedBy, ReceiptBuildInput,
    ReceiptError, ReceiptKind, ReceiptV12BuildInput, SignedReceipt, GENESIS_PREV_HASH,
    MAX_CANONICAL_DEPTH,
};
use nexus_acp::spi::{ReceiptSigner, SignError, TurnCounters};
use nexus_acp::Verdict;
use nexus_verify::bundle::Bundle;
use nexus_verify::keydir::{KeyDirectory, KeyEntry};
use nexus_verify::redaction::{RedactionDescriptor, RedactionField};
use nexus_verify::verdict::{CheckStatus, CHECK_IDS};
use nexus_verify::verify_bundle;
use serde_json::{json, Value};

/// Seed of the conformance signing key (deterministic corpus).
const SEED: u8 = 0x42;
/// Seed of a second key the directory never (or wrongly) lists.
const OTHER_SEED: u8 = 0x17;
/// Receipts in the main conformance chain.
const CHAIN: usize = 8;
/// Leaf the main conformance bundle proves.
const INDEX: usize = 4;

/// An Ed25519 signer over a fixed seed.
struct SeedSigner {
    key: SigningKey,
}

impl ReceiptSigner for SeedSigner {
    fn kid(&self) -> String {
        compute_kid(&self.key.verifying_key().to_bytes())
    }

    fn public_key_bytes(&self) -> [u8; 32] {
        self.key.verifying_key().to_bytes()
    }

    fn sign(&self, payload: &[u8]) -> Result<Vec<u8>, SignError> {
        Ok(self.key.sign(payload).to_bytes().to_vec())
    }
}

fn signer(seed: u8) -> SeedSigner {
    SeedSigner {
        key: SigningKey::from_bytes(&[seed; 32]),
    }
}

/// One signed v1.2 decision receipt continuing `previous` at `sequence`.
fn receipt(signer: &SeedSigner, sequence: u64, previous: &str) -> SignedReceipt {
    let kid = signer.kid();
    let params = json!({
        "sessionId": "conformance",
        "toolCall": { "toolCallId": format!("call-{sequence}"), "kind": "conformance" },
    });
    let verdict = Verdict {
        decision: Decision::Allow,
        option_id: None,
        rule_id: "K1.allow",
    };
    let payload = build_v1_2(&ReceiptV12BuildInput {
        base: ReceiptBuildInput {
            params: &params,
            verdict: &verdict,
            policy_hash: "conformance",
            counters: &TurnCounters::default(),
            ts: "2026-12-22T00:00:00Z",
            kid: &kid,
            seq: sequence,
            prev_hash: previous,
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
    sign_with_spi(signer, payload).expect("sign")
}

/// The conformance chain: `CHAIN` receipts, oldest first.
fn chain() -> Vec<SignedReceipt> {
    let signer = signer(SEED);
    let mut previous = GENESIS_PREV_HASH.to_owned();
    (0..CHAIN as u64)
        .map(|sequence| {
            let signed = receipt(&signer, sequence, &previous);
            previous = signed.payload_sha256.clone();
            signed
        })
        .collect()
}

/// The Merkle leaf of a signed receipt, as the log commits to it.
fn leaf_of(signed: &SignedReceipt) -> [u8; 32] {
    leaf_hash(&serde_json::to_value(signed).expect("serialize")).expect("leaf")
}

/// A complete bundle proving the `index`-th of the first `count` conformance
/// receipts.
fn bundle(count: usize, index: usize) -> Bundle {
    let receipts = chain();
    let receipts = &receipts[..count];
    let leaves: Vec<[u8; 32]> = receipts.iter().map(leaf_of).collect();
    let proof = inclusion_proof(&leaves, index as u64).expect("proof");
    Bundle {
        receipt: receipts[index].clone(),
        leaf_index: index as u64,
        tree_size: count as u64,
        root: encode_hex(&merkle_root(&leaves)),
        inclusion_proof: proof.iter().map(|hash| encode_hex(hash)).collect(),
        expected_prev_hash: if index == 0 {
            Some(GENESIS_PREV_HASH.to_owned())
        } else {
            Some(receipts[index - 1].payload_sha256.clone())
        },
        tsa_token: None,
        tsa_roots: Vec::new(),
        key_directory: None,
        payload: None,
        redaction: None,
    }
}

/// A single-leaf bundle over one signed receipt.
fn single_bundle(signed: SignedReceipt, expected_prev_hash: Option<String>) -> Bundle {
    let leaves = [leaf_of(&signed)];
    Bundle {
        receipt: signed,
        leaf_index: 0,
        tree_size: 1,
        root: encode_hex(&merkle_root(&leaves)),
        inclusion_proof: Vec::new(),
        expected_prev_hash,
        tsa_token: None,
        tsa_roots: Vec::new(),
        key_directory: None,
        payload: None,
        redaction: None,
    }
}

/// Nested single-element arrays wrapping the integer `1`, for depth tests.
fn nested_arrays(count: usize) -> Value {
    let mut value = json!(1);
    for _ in 0..count {
        value = json!([value]);
    }
    value
}

/// Re-signs a copy of `signed` after `edit` changes its receipt payload and
/// wraps it in a single-leaf bundle.
///
/// When the envelope itself exceeds `MAX_CANONICAL_DEPTH`, the leaf cannot be
/// canonicalized: the bundle carries placeholder tree data so the verifier
/// reports the depth failure in its inclusion and checkpoint checks.
fn edited_bundle<F>(signed: &SignedReceipt, edit: F) -> Bundle
where
    F: FnOnce(&mut Value),
{
    let signer = signer(SEED);
    let mut edited = signed.clone();
    edit(&mut edited.receipt);
    let bytes = domain_separated_bytes(&edited.receipt).expect("canonical receipt");
    edited.signature_hex = encode_hex(&signer.sign(&bytes).expect("sign"));
    edited.payload_sha256 =
        sha256_hex(&canonical_strict(&edited.receipt).expect("payload canonical"));
    let prev_hash = edited.receipt["prevHash"]
        .as_str()
        .expect("prevHash")
        .to_owned();
    let root = leaf_hash(&serde_json::to_value(&edited).expect("envelope"))
        .map(|leaf| encode_hex(&merkle_root(&[leaf])))
        .unwrap_or_else(|_| "00".repeat(32));
    Bundle {
        receipt: edited,
        leaf_index: 0,
        tree_size: 1,
        root,
        inclusion_proof: Vec::new(),
        expected_prev_hash: Some(prev_hash),
        tsa_token: None,
        tsa_roots: Vec::new(),
        key_directory: None,
        payload: None,
        redaction: None,
    }
}

/// The directory entry of one signer's key.
fn entry(signer: &SeedSigner, label: &str) -> KeyEntry {
    let public = signer.public_key_bytes();
    KeyEntry {
        kid: compute_kid(&public),
        public_key: encode_hex(&public),
        fingerprint: sha256_hex(&public),
        label: Some(label.to_owned()),
    }
}

/// A directory listing exactly `keys`.
fn directory(keys: Vec<KeyEntry>) -> KeyDirectory {
    KeyDirectory { keys }
}

/// One RFC 3161 fixture of the gateway test data.
fn tsa_fixture(name: &str) -> Vec<u8> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../nexus-gateway/tests/fixtures/tsa")
        .join(name);
    std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// The digest the fixture token stamped (SHA-256 of `data.txt`).
fn tsa_stamped_root() -> String {
    sha256_hex(&tsa_fixture("data.txt"))
}

/// The fixture token with its message imprint rewritten to `SHA-256(root)`.
///
/// The digest is the same length, so the DER structure is unchanged. The
/// token's CMS signature is not checked by this verifier; it would not verify
/// after the rewrite, and the vector says so.
fn patched_token(root: &[u8; 32]) -> String {
    let mut token = tsa_fixture("resp.tsr");
    let old = decode_hex(&tsa_stamped_root()).expect("digest");
    let new = decode_hex(&sha256_hex(root)).expect("digest");
    let position = token
        .windows(old.len())
        .position(|window| window == old.as_slice())
        .expect("the imprint is in the token");
    token[position..position + new.len()].copy_from_slice(&new);
    encode_hex(&token)
}

/// What a vector's verdict must be.
struct Expected {
    valid: bool,
    /// Per check, in [`CHECK_IDS`] order; `None` for a vector that is not JSON
    /// of the bundle shape at all.
    statuses: Option<[CheckStatus; 7]>,
}

/// The expected verdict of a well-formed bundle.
fn expect(valid: bool, statuses: [CheckStatus; 7]) -> Expected {
    Expected {
        valid,
        statuses: Some(statuses),
    }
}

/// The expected result of a bundle that does not parse.
fn expect_malformed() -> Expected {
    Expected {
        valid: false,
        statuses: None,
    }
}

/// One corpus entry.
struct Vector {
    name: &'static str,
    class: &'static str,
    description: &'static str,
    bundle: Option<Bundle>,
    raw: Option<String>,
    expected: Expected,
}

/// A well-formed vector.
fn vector(
    name: &'static str,
    class: &'static str,
    description: &'static str,
    bundle: Bundle,
    expected: Expected,
) -> Vector {
    Vector {
        name,
        class,
        description,
        bundle: Some(bundle),
        raw: None,
        expected,
    }
}

/// A vector whose input is not a bundle.
fn raw_vector(
    name: &'static str,
    class: &'static str,
    description: &'static str,
    raw: impl Into<String>,
) -> Vector {
    Vector {
        name,
        class,
        description,
        bundle: None,
        raw: Some(raw.into()),
        expected: expect_malformed(),
    }
}

/// The status of the main chain bundle when nothing is wrong and no optional
/// evidence is present.
const BASE: [CheckStatus; 7] = [
    CheckStatus::Ok,
    CheckStatus::Ok,
    CheckStatus::Ok,
    CheckStatus::Ok,
    CheckStatus::NotPresent,
    CheckStatus::NotChecked,
    CheckStatus::NotPresent,
];

/// `BASE` with the listed `(position, status)` overrides.
fn with(overrides: &[(usize, CheckStatus)]) -> [CheckStatus; 7] {
    let mut statuses = BASE;
    for (position, status) in overrides {
        statuses[*position] = *status;
    }
    statuses
}

/// The machine name of a status, as the corpus stores it.
fn status_name(status: CheckStatus) -> String {
    serde_json::to_value(status)
        .expect("status serializes")
        .as_str()
        .expect("status is a string")
        .to_owned()
}

/// The corpus path.
fn corpus_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/vectors/conformance.json")
}

fn all_vectors() -> Vec<Vector> {
    let main = signer(SEED);
    let other = signer(OTHER_SEED);
    let main_entry = entry(&main, "conformance installation key");
    let other_entry = entry(&other, "unrelated key");
    let token = encode_hex(&tsa_fixture("resp.tsr"));
    let ca = encode_hex(&tsa_fixture("ca.der"));
    let base = bundle(CHAIN, INDEX);
    let root_bytes: [u8; 32] = decode_hex(&base.root)
        .expect("root hex")
        .try_into()
        .expect("32 bytes");

    let mut vectors = Vec::new();

    // ---- valid variants
    vectors.push(vector(
        "valid_basic",
        "valid",
        "A chain of 8 receipts, proving leaf 4, with the declared predecessor.",
        base.clone(),
        expect(true, BASE),
    ));
    let mut no_prev = base.clone();
    no_prev.expected_prev_hash = None;
    vectors.push(vector(
        "valid_without_predecessor",
        "valid",
        "No predecessor declared: the chain link is honestly not checked.",
        no_prev,
        expect(true, with(&[(1, CheckStatus::NotChecked)])),
    ));
    let mut with_directory = base.clone();
    with_directory.key_directory = Some(directory(vec![main_entry.clone()]));
    vectors.push(vector(
        "valid_with_key_directory",
        "valid",
        "The key directory lists the receipt key under its key id.",
        with_directory,
        expect(true, with(&[(5, CheckStatus::Ok)])),
    ));

    // The redacted vector: the payload holds hash-only markers and the
    // descriptor declares the same commitments.
    let name_commitment = sha256_hex(b"Ana");
    let reading_commitment = sha256_hex(b"71.5");
    let mut redacted = bundle(CHAIN, INDEX);
    redacted.payload = Some(json!({
        "cook": {"name": {"redactedByProducer": {"sha256": name_commitment}}, "station": "grill"},
        "readings": [{"celsius": {"redactedByProducer": {"sha256": reading_commitment}}}],
    }));
    redacted.redaction = Some(RedactionDescriptor {
        fields: vec![
            RedactionField {
                path: "cook.name".to_owned(),
                sha256: name_commitment.clone(),
                reason: Some("personal data".to_owned()),
            },
            RedactionField {
                path: "readings[0].celsius".to_owned(),
                sha256: reading_commitment.clone(),
                reason: None,
            },
        ],
    });
    vectors.push(vector(
        "valid_redacted_payload",
        "valid",
        "Two payload fields exported hash-only: reported as redacted by the producer, never as verified content.",
        redacted,
        expect(true, with(&[(6, CheckStatus::Redacted)])),
    ));

    vectors.push(vector(
        "valid_single_leaf",
        "valid",
        "A one-receipt tree: the proof is empty and the root is the leaf.",
        bundle(1, 0),
        expect(true, BASE),
    ));
    vectors.push(vector(
        "valid_last_leaf",
        "valid",
        "The last leaf of an odd-sized tree (7 leaves, index 6).",
        bundle(7, 6),
        expect(true, BASE),
    ));

    // A v1.1 receipt: the verifier keeps supporting the older receipt version.
    let v1_1_signer = signer(SEED);
    let kid = v1_1_signer.kid();
    let params = json!({
        "sessionId": "conformance-v1.1",
        "toolCall": { "toolCallId": "call-0", "kind": "conformance" },
    });
    let verdict = Verdict {
        decision: Decision::Allow,
        option_id: None,
        rule_id: "K1.allow",
    };
    let v1_1 = build_v1_1(&ReceiptBuildInput {
        params: &params,
        verdict: &verdict,
        policy_hash: "conformance",
        counters: &TurnCounters::default(),
        ts: "2026-12-22T00:00:00Z",
        kid: &kid,
        seq: 0,
        prev_hash: GENESIS_PREV_HASH,
        decided_by: DecidedBy::Protocol,
        final_outcome: json!({ "kindCode": 1 }),
        breaker_open: false,
        redaction: "hash-only",
    });
    vectors.push(vector(
        "valid_v1_1_receipt",
        "valid",
        "A v1.1 receipt signed and proven alone: both receipt versions are supported.",
        single_bundle(
            sign_with_spi(&v1_1_signer, v1_1).expect("sign"),
            Some(GENESIS_PREV_HASH.to_owned()),
        ),
        expect(true, BASE),
    ));

    // The snake_case file spelling of the gateway's bundle directory parses
    // to the same bundle.
    let mut snake = base.clone();
    snake.expected_prev_hash = None;
    let snake_value = {
        let mut value = serde_json::to_value(&snake).expect("bundle");
        let object = value.as_object_mut().expect("object");
        for (camel, snake_case) in [
            ("leafIndex", "leaf_index"),
            ("treeSize", "tree_size"),
            ("inclusionProof", "inclusion_proof"),
            ("expectedPrevHash", "expected_prev_hash"),
            ("tsaToken", "tsa_token"),
            ("tsaRoots", "tsa_roots"),
            ("keyDirectory", "key_directory"),
        ] {
            if let Some(v) = object.remove(camel) {
                object.insert(snake_case.to_owned(), v);
            }
        }
        value
    };
    // Store the alias form by parsing it back: the corpus entry is a bundle
    // written with the snake_case names.
    let snake_bundle: Bundle = serde_json::from_value(snake_value).expect("aliases parse");
    vectors.push(vector(
        "valid_snake_case_aliases",
        "valid",
        "The same bundle written with the snake_case field names of the directory form.",
        snake_bundle,
        expect(true, with(&[(1, CheckStatus::NotChecked)])),
    ));

    // ---- receipt failures
    let mut bad_signature = base.clone();
    bad_signature.receipt.receipt["ruleId"] = json!("K2.deny");
    vectors.push(vector(
        "bad_signature_payload",
        "bad_signature",
        "A receipt payload altered after signing: the payload hash no longer matches, and the leaf changed with it.",
        bad_signature,
        expect(
            false,
            with(&[
                (0, CheckStatus::Failed),
                (2, CheckStatus::Failed),
                (3, CheckStatus::Failed),
            ]),
        ),
    ));
    let mut bad_signature_hex = base.clone();
    let signature = bad_signature_hex.receipt.signature_hex.clone();
    let flipped = if signature.starts_with('0') { "1" } else { "0" };
    bad_signature_hex.receipt.signature_hex = format!("{flipped}{}", &signature[1..]);
    vectors.push(vector(
        "bad_signature_bytes",
        "bad_signature",
        "One hex character of the signature flipped: Ed25519 verification fails (and the leaf changed with the envelope).",
        bad_signature_hex,
        expect(
            false,
            with(&[
                (0, CheckStatus::Failed),
                (2, CheckStatus::Failed),
                (3, CheckStatus::Failed),
            ]),
        ),
    ));

    // ---- chain failures
    let mut wrong_prev = base.clone();
    wrong_prev.expected_prev_hash = Some("00".repeat(32));
    vectors.push(vector(
        "wrong_prev_hash",
        "wrong_prev_hash",
        "The bundle declares a predecessor the receipt does not chain to.",
        wrong_prev,
        expect(false, with(&[(1, CheckStatus::Failed)])),
    ));
    let genesis_violated = single_bundle(
        receipt(&main, 0, &"11".repeat(32)),
        Some(GENESIS_PREV_HASH.to_owned()),
    );
    vectors.push(vector(
        "chain_first_receipt_not_genesis",
        "wrong_prev_hash",
        "Sequence 0 must carry the genesis prevHash.",
        genesis_violated,
        expect(false, with(&[(1, CheckStatus::Failed)])),
    ));
    let after_genesis = single_bundle(
        receipt(&main, 3, GENESIS_PREV_HASH),
        Some(GENESIS_PREV_HASH.to_owned()),
    );
    vectors.push(vector(
        "chain_after_first_links_genesis",
        "wrong_prev_hash",
        "A receipt after the first cannot chain to the genesis prevHash.",
        after_genesis,
        expect(false, with(&[(1, CheckStatus::Failed)])),
    ));

    // ---- proof and checkpoint failures
    let mut bad_proof = base.clone();
    let first = bad_proof.inclusion_proof[0].clone();
    let flipped = if first.starts_with('0') { "1" } else { "0" };
    bad_proof.inclusion_proof[0] = format!("{flipped}{}", &first[1..]);
    vectors.push(vector(
        "bad_proof_element",
        "bad_proof",
        "One sibling hash of the inclusion proof altered.",
        bad_proof,
        expect(
            false,
            with(&[(2, CheckStatus::Failed), (3, CheckStatus::Failed)]),
        ),
    ));
    let mut truncated = base.clone();
    truncated.inclusion_proof.pop();
    vectors.push(vector(
        "bad_proof_truncated",
        "bad_proof",
        "The last sibling of the proof removed: the walk is short of the root.",
        truncated,
        expect(
            false,
            with(&[(2, CheckStatus::Failed), (3, CheckStatus::Failed)]),
        ),
    ));
    let mut wrong_root = base.clone();
    wrong_root.root = "11".repeat(32);
    vectors.push(vector(
        "wrong_root",
        "wrong_root",
        "The declared checkpoint root is not the one the proof rebuilds.",
        wrong_root,
        expect(
            false,
            with(&[(2, CheckStatus::Failed), (3, CheckStatus::Failed)]),
        ),
    ));
    let mut wrong_size = base.clone();
    wrong_size.tree_size = CHAIN as u64 + 1;
    vectors.push(vector(
        "wrong_tree_size",
        "wrong_tree_size",
        "The declared tree size is one past the real one.",
        wrong_size,
        expect(
            false,
            with(&[(2, CheckStatus::Failed), (3, CheckStatus::Failed)]),
        ),
    ));
    let mut wrong_index = base.clone();
    wrong_index.leaf_index = INDEX as u64 + 1;
    vectors.push(vector(
        "wrong_leaf_index",
        "wrong_leaf_index",
        "The declared leaf index is not the proven one.",
        wrong_index,
        expect(
            false,
            with(&[(2, CheckStatus::Failed), (3, CheckStatus::Failed)]),
        ),
    ));

    // ---- key directory failures
    let mut unknown_kid = base.clone();
    unknown_kid.key_directory = Some(directory(vec![other_entry.clone()]));
    vectors.push(vector(
        "unknown_kid",
        "unknown_kid",
        "The directory lists another key: the issuer is unknown, never a silent pass.",
        unknown_kid,
        expect(false, with(&[(5, CheckStatus::Failed)])),
    ));
    let mut empty_directory = base.clone();
    empty_directory.key_directory = Some(directory(Vec::new()));
    vectors.push(vector(
        "key_directory_empty",
        "unknown_kid",
        "An empty directory still fails the lookup instead of passing.",
        empty_directory,
        expect(false, with(&[(5, CheckStatus::Failed)])),
    ));
    let mut wrong_key = base.clone();
    wrong_key.key_directory = Some(directory(vec![KeyEntry {
        kid: main_entry.kid.clone(),
        public_key: other_entry.public_key.clone(),
        fingerprint: other_entry.fingerprint.clone(),
        label: None,
    }]));
    vectors.push(vector(
        "key_directory_wrong_key",
        "unknown_kid",
        "The entry for the receipt's key id holds a different key.",
        wrong_key,
        expect(false, with(&[(5, CheckStatus::Failed)])),
    ));
    let mut bad_fingerprint = base.clone();
    bad_fingerprint.key_directory = Some(directory(vec![KeyEntry {
        fingerprint: other_entry.fingerprint.clone(),
        ..main_entry.clone()
    }]));
    vectors.push(vector(
        "key_directory_bad_fingerprint",
        "unknown_kid",
        "The entry's fingerprint is not the hash of its key.",
        bad_fingerprint,
        expect(false, with(&[(5, CheckStatus::Failed)])),
    ));
    let mut duplicate = base.clone();
    duplicate.key_directory = Some(directory(vec![main_entry.clone(), main_entry.clone()]));
    vectors.push(vector(
        "key_directory_duplicate_kid",
        "unknown_kid",
        "The same key id listed twice is a malformed directory.",
        duplicate,
        expect(false, with(&[(5, CheckStatus::Failed)])),
    ));

    // ---- TSA failures (imprint only; see the module docs)
    let mut missing_roots = base.clone();
    missing_roots.tsa_token = Some(token.clone());
    vectors.push(vector(
        "tsa_token_without_roots",
        "missing_tsa",
        "A timestamp token with no trusted roots is refused, not silently unchecked.",
        missing_roots,
        expect(false, with(&[(4, CheckStatus::Failed)])),
    ));
    let mut bad_imprint = base.clone();
    bad_imprint.tsa_token = Some(token.clone());
    bad_imprint.tsa_roots = vec![ca.clone()];
    vectors.push(vector(
        "tsa_bad_imprint",
        "bad_tsa_imprint",
        "The fixture token stamped another digest: its imprint does not cover this checkpoint root.",
        bad_imprint,
        expect(false, with(&[(4, CheckStatus::Failed)])),
    ));
    let mut malformed_token = base.clone();
    malformed_token.tsa_token = Some("zz".to_owned());
    malformed_token.tsa_roots = vec![ca.clone()];
    vectors.push(vector(
        "tsa_malformed_token",
        "bad_tsa_imprint",
        "The timestamp token is not hex.",
        malformed_token,
        expect(false, with(&[(4, CheckStatus::Failed)])),
    ));
    let mut malformed_root = base.clone();
    malformed_root.tsa_token = Some(token.clone());
    malformed_root.tsa_roots = vec!["zz".to_owned()];
    vectors.push(vector(
        "tsa_malformed_root",
        "bad_tsa_imprint",
        "A trusted root is not hex.",
        malformed_root,
        expect(false, with(&[(4, CheckStatus::Failed)])),
    ));
    let mut imprint_ok = base.clone();
    imprint_ok.tsa_token = Some(patched_token(&root_bytes));
    imprint_ok.tsa_roots = vec![ca];
    vectors.push(vector(
        "tsa_imprint_covers_root",
        "valid",
        "The fixture token's message imprint rewritten to the real checkpoint root: the imprint check passes. The token's CMS signature is not checked by this verifier (and would not verify after the rewrite).",
        imprint_ok,
        expect(true, with(&[(4, CheckStatus::Ok)])),
    ));

    // ---- redaction failures
    let mut not_applied = bundle(CHAIN, INDEX);
    not_applied.payload = Some(json!({"cook": {"name": "Ana"}}));
    not_applied.redaction = Some(RedactionDescriptor {
        fields: vec![RedactionField {
            path: "cook.name".to_owned(),
            sha256: name_commitment.clone(),
            reason: None,
        }],
    });
    vectors.push(vector(
        "redaction_not_applied",
        "redacted_fields",
        "The descriptor names a field that is still exported in clear.",
        not_applied,
        expect(false, with(&[(6, CheckStatus::Failed)])),
    ));
    let mut hash_mismatch = bundle(CHAIN, INDEX);
    hash_mismatch.payload =
        Some(json!({"cook": {"name": {"redactedByProducer": {"sha256": reading_commitment}}}}));
    hash_mismatch.redaction = Some(RedactionDescriptor {
        fields: vec![RedactionField {
            path: "cook.name".to_owned(),
            sha256: name_commitment.clone(),
            reason: None,
        }],
    });
    vectors.push(vector(
        "redaction_hash_mismatch",
        "redacted_fields",
        "The marker's commitment differs from the descriptor's.",
        hash_mismatch,
        expect(false, with(&[(6, CheckStatus::Failed)])),
    ));
    let mut path_missing = bundle(CHAIN, INDEX);
    path_missing.payload =
        Some(json!({"cook": {"name": {"redactedByProducer": {"sha256": name_commitment}}}}));
    path_missing.redaction = Some(RedactionDescriptor {
        fields: vec![RedactionField {
            path: "cook.age".to_owned(),
            sha256: name_commitment.clone(),
            reason: None,
        }],
    });
    vectors.push(vector(
        "redaction_path_missing",
        "redacted_fields",
        "The descriptor names a path the payload does not have.",
        path_missing,
        expect(false, with(&[(6, CheckStatus::Failed)])),
    ));
    let mut without_payload = bundle(CHAIN, INDEX);
    without_payload.redaction = Some(RedactionDescriptor {
        fields: vec![RedactionField {
            path: "cook.name".to_owned(),
            sha256: name_commitment.clone(),
            reason: None,
        }],
    });
    vectors.push(vector(
        "redaction_without_payload",
        "redacted_fields",
        "A descriptor without the payload it describes is malformed.",
        without_payload,
        expect(false, with(&[(6, CheckStatus::Failed)])),
    ));
    let mut malformed_commitment = bundle(CHAIN, INDEX);
    malformed_commitment.payload =
        Some(json!({"cook": {"name": {"redactedByProducer": {"sha256": "not-a-hash"}}}}));
    malformed_commitment.redaction = Some(RedactionDescriptor {
        fields: vec![RedactionField {
            path: "cook.name".to_owned(),
            sha256: "not-a-hash".to_owned(),
            reason: None,
        }],
    });
    vectors.push(vector(
        "redaction_malformed_commitment",
        "redacted_fields",
        "The commitment is not a SHA-256 hex string.",
        malformed_commitment,
        expect(false, with(&[(6, CheckStatus::Failed)])),
    ));

    // ---- malformed inputs
    vectors.push(raw_vector(
        "malformed_json",
        "malformed_json",
        "The file is not JSON.",
        "{not json",
    ));
    vectors.push(raw_vector(
        "malformed_bundle_shape",
        "malformed_json",
        "The file is JSON but not a bundle: the receipt is not a signed receipt.",
        r#"{"receipt": "nope", "leafIndex": 0, "treeSize": 1, "root": "00", "inclusionProof": []}"#,
    ));
    let mut malformed_root = base.clone();
    malformed_root.root = "not-hex".to_owned();
    vectors.push(vector(
        "malformed_root_hex",
        "malformed_json",
        "The checkpoint root is not hex: the inclusion and root checks say what is unreadable.",
        malformed_root,
        expect(
            false,
            with(&[(2, CheckStatus::Failed), (3, CheckStatus::Failed)]),
        ),
    ));
    let mut malformed_proof = base.clone();
    malformed_proof.inclusion_proof.push("zz".to_owned());
    vectors.push(vector(
        "malformed_proof_element",
        "malformed_json",
        "A proof element is not hex.",
        malformed_proof,
        expect(
            false,
            with(&[(2, CheckStatus::Failed), (3, CheckStatus::Failed)]),
        ),
    ));
    let mut malformed_receipt = base.clone();
    malformed_receipt.receipt.receipt = json!({});
    vectors.push(vector(
        "malformed_receipt_payload",
        "malformed_json",
        "The receipt payload is empty: no version, no sequence, nothing to verify.",
        malformed_receipt,
        expect(
            false,
            with(&[
                (0, CheckStatus::Failed),
                (1, CheckStatus::Failed),
                (2, CheckStatus::Failed),
                (3, CheckStatus::Failed),
            ]),
        ),
    ));

    // ---- tree shapes and boundary indices (D1)
    for (name, count, index) in [
        ("tree_1_index_0", 1, 0),
        ("tree_2_index_0", 2, 0),
        ("tree_2_index_1", 2, 1),
        ("tree_3_index_0", 3, 0),
        ("tree_3_index_1", 3, 1),
        ("tree_3_index_2", 3, 2),
        ("tree_7_index_0", 7, 0),
        ("tree_7_index_6", 7, 6),
        ("tree_8_index_0", 8, 0),
        ("tree_8_index_7", 8, 7),
    ] {
        vectors.push(vector(
            name,
            "tree_shape",
            "RFC 9162 tree shape with a valid inclusion proof at a boundary index.",
            bundle(count, index),
            expect(true, BASE),
        ));
    }
    let mut index_at_size = base.clone();
    index_at_size.leaf_index = CHAIN as u64;
    vectors.push(vector(
        "leaf_index_equals_tree_size",
        "boundary_index",
        "The declared leaf index equals treeSize: no such leaf exists in the tree.",
        index_at_size,
        expect(
            false,
            with(&[(2, CheckStatus::Failed), (3, CheckStatus::Failed)]),
        ),
    ));
    let mut index_past_size = base.clone();
    index_past_size.leaf_index = CHAIN as u64 + 1;
    vectors.push(vector(
        "leaf_index_past_tree_size",
        "boundary_index",
        "The declared leaf index is beyond treeSize: the proof walk cannot start.",
        index_past_size,
        expect(
            false,
            with(&[(2, CheckStatus::Failed), (3, CheckStatus::Failed)]),
        ),
    ));
    let mut size_zero = base.clone();
    size_zero.tree_size = 0;
    vectors.push(vector(
        "tree_size_zero",
        "boundary_index",
        "treeSize is zero: no checkpoint commits to any leaf.",
        size_zero,
        expect(
            false,
            with(&[(2, CheckStatus::Failed), (3, CheckStatus::Failed)]),
        ),
    ));

    // ---- canonical strict boundaries and Unicode (D1)
    // The corpus itself is parsed as a JSON Value with serde_json's 128-level
    // recursion limit and adds six wrapper levels above the receipt payload,
    // so the deepest representable corpus vector is 120 nested arrays. The
    // exact MAX_CANONICAL_DEPTH=128 / 129 boundary is asserted directly against
    // canonical_strict_str in `canonical_strict_raw_rules_are_deterministic`.
    vectors.push(vector(
        "canonical_deep_nesting_ok",
        "canonical",
        "Deep non-float nesting (120 nested arrays) signs and hashes canonically.",
        edited_bundle(&base.receipt, |payload| {
            payload["deep"] = nested_arrays(120);
        }),
        expect(true, BASE),
    ));
    let deep_raw = format!(
        r#"{{"receipt":{{"receipt":{{"v":"1.2","deep":{}1{}}},"payloadSha256":"00","signatureHex":"00","publicKeyHex":"00","kid":"00","alg":"Ed25519"}},"leafIndex":0,"treeSize":1,"root":"00","inclusionProof":[]}}"#,
        "[".repeat(127),
        "]".repeat(127),
    );
    vectors.push(raw_vector(
        "raw_canonical_depth_129_rejected",
        "canonical",
        "Raw bundle whose receipt reaches canonical depth 129 of the envelope (MAX_CANONICAL_DEPTH is 128): parsed input is refused.",
        deep_raw,
    ));
    vectors.push(vector(
        "valid_unicode_escaping",
        "canonical",
        "Non-ASCII UTF-8 keys and values, quotes, backslashes and control characters canonicalize verbatim/escaped.",
        edited_bundle(&base.receipt, |payload| {
            payload["-clé"] = json!("café \"Ω\" 中文\n\t\u{0001} \\");
        }),
        expect(true, BASE),
    ));
    vectors.push(raw_vector(
        "raw_duplicate_bundle_key",
        "canonical",
        "A raw bundle JSON text repeats the leafIndex key: duplicate keys are rejected.",
        r#"{"receipt": "nope", "leafIndex": 0, "leafIndex": 1, "treeSize": 1, "root": "00", "inclusionProof": []}"#,
    ));
    vectors.push(raw_vector(
        "raw_unescaped_control_char",
        "canonical",
        "A raw JSON string carries an unescaped control character: the parser refuses it.",
        "{\"root\": \"a\nb\"}",
    ));

    // ---- unknown algorithm and version (D1 evolution rules)
    let mut unknown_envelope_alg = base.clone();
    unknown_envelope_alg.receipt.alg = "Ed25519ph".to_owned();
    vectors.push(vector(
        "unknown_envelope_alg",
        "unknown_algorithm",
        "The envelope declares an algorithm other than Ed25519: the verifier rejects it.",
        unknown_envelope_alg,
        expect(
            false,
            with(&[
                (0, CheckStatus::Failed),
                (2, CheckStatus::Failed),
                (3, CheckStatus::Failed),
            ]),
        ),
    ));
    vectors.push(vector(
        "unknown_receipt_alg",
        "unknown_algorithm",
        "The signed receipt declares an algorithm other than Ed25519, even with a valid Ed25519 signature over its canonical bytes.",
        edited_bundle(&base.receipt, |payload| {
            payload["alg"] = json!("ML-DSA-65");
        }),
        expect(false, with(&[(0, CheckStatus::Failed)])),
    ));
    // Sign the v1.2 canonical bytes, then declare an unknown version: the
    // verifier refuses to select a domain for "1.3".
    let mut unknown_version = base.receipt.clone();
    unknown_version.receipt["v"] = json!("1.3");
    let v1_2_bytes = domain_separated_bytes(&base.receipt.receipt).expect("v1.2 domain bytes");
    unknown_version.signature_hex = encode_hex(&main.sign(&v1_2_bytes).expect("sign"));
    vectors.push(vector(
        "unknown_receipt_version",
        "unknown_version",
        "The signed receipt declares an unknown version: the verifier refuses to select a signing domain.",
        single_bundle(
            unknown_version,
            Some(base.receipt.receipt["prevHash"].as_str().expect("prevHash").to_owned()),
        ),
        expect(false, with(&[(0, CheckStatus::Failed)])),
    ));

    vectors
}

#[test]
fn canonical_strict_raw_rules_are_deterministic() {
    assert_eq!(
        canonical_strict_str(r#"{"b": 1, "a": [2, {"d": 3, "c": 4}]}"#).expect("canonical"),
        br#"{"a":[2,{"c":4,"d":3}],"b":1}"#
    );
    assert!(matches!(
        canonical_strict_str(r#"{"a": 1, "a": 2}"#).unwrap_err(),
        ReceiptError::DuplicateKey(key) if key == "a"
    ));
    assert!(matches!(
        canonical_strict(&json!({"a": 1.5})).unwrap_err(),
        ReceiptError::FloatForbidden
    ));
    // at_limit: 126 nested arrays — within the 128 limit of canonical_strict.
    // Built programmatically to bypass serde_json's own parse depth limit,
    // which would reject 127+ arrays before canonical_strict can check them.
    let at_limit: Value = {
        let mut v = json!(1);
        for _ in 0..126 {
            v = json!([v]);
        }
        v
    };
    assert!(canonical_strict(&at_limit).is_ok());
    // past_limit: 129 nested arrays — past the 128 limit.
    let past_limit: Value = {
        let mut v = json!(1);
        for _ in 0..129 {
            v = json!([v]);
        }
        v
    };
    assert!(matches!(
        canonical_strict(&past_limit).unwrap_err(),
        ReceiptError::NestingTooDeep { limit } if limit == MAX_CANONICAL_DEPTH
    ));
    let escaped =
        canonical_strict_str(r#"{"-clé": "café \"Ω\" 中文\n\t\u0001 \\"}"#).expect("escaping");
    assert_eq!(
        escaped,
        "{\"-clé\":\"café \\\"Ω\\\" 中文\\n\\t\\u0001 \\\\\"}".as_bytes()
    );
}

#[test]
#[ignore = "regenerates the committed conformance corpus"]
fn regenerate_the_conformance_corpus() {
    let vectors = all_vectors();

    // Every declared expectation is checked against the library before it is
    // written: a drift fails here instead of silently updating the corpus.
    for vector in &vectors {
        match (&vector.bundle, vector.expected.statuses) {
            (Some(bundle), Some(expected)) => {
                let verdict = verify_bundle(bundle);
                assert_eq!(
                    verdict.valid, vector.expected.valid,
                    "{}: valid",
                    vector.name
                );
                let actual: Vec<CheckStatus> =
                    verdict.checks.iter().map(|check| check.status).collect();
                assert_eq!(
                    actual,
                    expected.to_vec(),
                    "{}: per-check verdict",
                    vector.name
                );
            }
            (None, None) => {
                assert!(
                    Bundle::from_json(&vector.raw.clone().expect("raw vector")).is_err(),
                    "{}: must not parse",
                    vector.name
                );
            }
            _ => panic!(
                "{}: a vector has either a bundle or raw text, with its expectation",
                vector.name
            ),
        }
    }

    let mut entries = Vec::with_capacity(vectors.len());
    for vector in &vectors {
        let mut object = serde_json::Map::new();
        object.insert("name".to_owned(), json!(vector.name));
        object.insert("class".to_owned(), json!(vector.class));
        object.insert("description".to_owned(), json!(vector.description));
        if let Some(bundle) = &vector.bundle {
            object.insert(
                "bundle".to_owned(),
                serde_json::to_value(bundle).expect("bundle"),
            );
        }
        if let Some(raw) = &vector.raw {
            object.insert("raw".to_owned(), json!(raw));
        }
        let checks: BTreeMap<String, String> = vector
            .expected
            .statuses
            .map(|statuses| {
                CHECK_IDS
                    .iter()
                    .zip(statuses)
                    .map(|(id, status)| ((*id).to_owned(), status_name(status)))
                    .collect()
            })
            .unwrap_or_default();
        object.insert(
            "expected".to_owned(),
            json!({ "valid": vector.expected.valid, "checks": checks }),
        );
        entries.push(Value::Object(object));
    }

    let corpus = json!({
        "format": "nexus-verify-conformance/1",
        "note": "Generated by `cargo test -p nexus-verify --test regen_vectors -- --ignored`. Do not edit by hand: every vector is checked against the library before it is written.",
        "vectors": entries,
    });
    let path = corpus_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("vector directory");
    }
    std::fs::write(
        &path,
        format!(
            "{}\n",
            serde_json::to_string_pretty(&corpus).expect("corpus")
        ),
    )
    .expect("write the corpus");
    println!("wrote {} vectors to {}", vectors.len(), path.display());
}
