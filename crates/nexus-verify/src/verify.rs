//! The bundle verification: seven checks, one verdict.

use std::collections::BTreeSet;

use nexus_acp::merkle::{leaf_hash, node_hash, verify_inclusion};
use nexus_acp::receipt::{
    decode_hex, encode_hex, verify_receipt_strict, SignedReceipt, GENESIS_PREV_HASH,
};
use sha2::{Digest, Sha256};

use crate::bundle::Bundle;
use crate::keydir::KeyDirectory;
use crate::redaction::{marker_of, resolve_path, Redacted};
use crate::tsa::{self, OID_SHA256};
use crate::verdict::{
    CheckResult, CheckStatus, Verdict, VerifyCode, CHECK_CHAIN_PREV_HASH, CHECK_CHECKPOINT_ROOT,
    CHECK_KEY_DIRECTORY, CHECK_MERKLE_INCLUSION, CHECK_PAYLOAD_REDACTION, CHECK_RECEIPT_SIGNATURE,
    CHECK_TSA_TOKEN,
};

/// Decodes one 32-byte hex hash.
fn decode_hash(hex: &str) -> Result<[u8; 32], String> {
    let bytes = decode_hex(hex).map_err(|error| error.to_string())?;
    bytes
        .try_into()
        .map_err(|value: Vec<u8>| format!("expected 32 bytes, got {}", value.len()))
}

/// The Merkle leaf of the receipt, as the log commits to it.
fn leaf_of(receipt: &SignedReceipt) -> Result<[u8; 32], String> {
    let record = serde_json::to_value(receipt).map_err(|error| error.to_string())?;
    leaf_hash(&record).map_err(|error| error.to_string())
}

/// Rebuilds the tree root from a leaf and its RFC 9162 §2.1.3.2 path.
///
/// `None` when the tree size, the index and the proof length do not agree;
/// the final root is returned otherwise.
fn rebuild_root(
    leaf: &[u8; 32],
    index: u64,
    tree_size: u64,
    proof: &[[u8; 32]],
) -> Option<[u8; 32]> {
    if tree_size == 0 || index >= tree_size {
        return None;
    }
    let mut node = index;
    let mut last = tree_size - 1;
    let mut root = *leaf;
    for sibling in proof {
        if last == 0 {
            return None;
        }
        if node & 1 == 1 || node == last {
            root = node_hash(sibling, &root);
            if node != 0 {
                let shift = node.trailing_zeros();
                node >>= shift;
                last >>= shift;
            }
        } else {
            root = node_hash(&root, sibling);
        }
        node >>= 1;
        last >>= 1;
    }
    (last == 0).then_some(root)
}

/// The chain link check: the receipt's own chain fields are coherent, and
/// the predecessor is compared when the bundle declares it.
fn chain_check(bundle: &Bundle) -> CheckResult {
    let receipt = &bundle.receipt.receipt;
    let Some(sequence) = receipt["seq"].as_u64() else {
        return CheckResult::failed(
            CHECK_CHAIN_PREV_HASH,
            VerifyCode::ChainMalformed,
            "the receipt carries no sequence",
        );
    };
    let Some(previous) = receipt["prevHash"].as_str() else {
        return CheckResult::failed(
            CHECK_CHAIN_PREV_HASH,
            VerifyCode::ChainMalformed,
            "the receipt carries no prevHash",
        );
    };
    if sequence == 0 && previous != GENESIS_PREV_HASH {
        return CheckResult::failed(
            CHECK_CHAIN_PREV_HASH,
            VerifyCode::ChainPrevHashMismatch,
            "the first receipt of a chain must carry the genesis prevHash",
        );
    }
    if sequence > 0 && previous == GENESIS_PREV_HASH {
        return CheckResult::failed(
            CHECK_CHAIN_PREV_HASH,
            VerifyCode::ChainPrevHashMismatch,
            "a receipt after the first cannot chain to the genesis prevHash",
        );
    }
    match bundle.expected_prev_hash.as_deref() {
        Some(expected) if expected != previous => CheckResult::failed(
            CHECK_CHAIN_PREV_HASH,
            VerifyCode::ChainPrevHashMismatch,
            format!("the receipt chains to {previous}, the bundle declares {expected}"),
        ),
        Some(_) => CheckResult::ok(
            CHECK_CHAIN_PREV_HASH,
            format!("prevHash {previous} is the predecessor the bundle declares"),
        ),
        None => CheckResult::not_checked(
            CHECK_CHAIN_PREV_HASH,
            format!(
                "the bundle carries no predecessor receipt: the signed prevHash is \
                 {previous}, the link itself is not verified"
            ),
        ),
    }
}

/// The inclusion check: the exact RFC 9162 path walk against the checkpoint.
fn inclusion_check(
    bundle: &Bundle,
    leaf: &Result<[u8; 32], String>,
    root: &Result<[u8; 32], String>,
    proof: &Result<Vec<[u8; 32]>, String>,
) -> CheckResult {
    let (leaf, root, proof) = match (leaf, root, proof) {
        (Ok(leaf), Ok(root), Ok(proof)) => (leaf, root, proof),
        (Err(error), _, _) => {
            return CheckResult::failed(
                CHECK_MERKLE_INCLUSION,
                VerifyCode::MerkleProofMalformed,
                format!("the receipt cannot be hashed: {error}"),
            )
        }
        (_, Err(error), _) => {
            return CheckResult::failed(
                CHECK_MERKLE_INCLUSION,
                VerifyCode::CheckpointMalformed,
                format!("the checkpoint root is not readable: {error}"),
            )
        }
        (_, _, Err(error)) => {
            return CheckResult::failed(
                CHECK_MERKLE_INCLUSION,
                VerifyCode::MerkleProofMalformed,
                format!("the inclusion proof is not readable: {error}"),
            )
        }
    };
    if verify_inclusion(leaf, bundle.leaf_index, bundle.tree_size, proof, root) {
        CheckResult::ok(
            CHECK_MERKLE_INCLUSION,
            format!(
                "leaf {} of {} follows the proof to the checkpoint root",
                bundle.leaf_index, bundle.tree_size
            ),
        )
    } else {
        CheckResult::failed(
            CHECK_MERKLE_INCLUSION,
            VerifyCode::MerkleInclusionInvalid,
            format!(
                "leaf {} of {} does not follow the proof to the checkpoint root",
                bundle.leaf_index, bundle.tree_size
            ),
        )
    }
}

/// The checkpoint check: the declared root is the one the receipt and the
/// proof rebuild.
fn checkpoint_check(
    bundle: &Bundle,
    leaf: &Result<[u8; 32], String>,
    root: &Result<[u8; 32], String>,
    proof: &Result<Vec<[u8; 32]>, String>,
) -> CheckResult {
    let (leaf, root, proof) = match (leaf, root, proof) {
        (Ok(leaf), Ok(root), Ok(proof)) => (leaf, root, proof),
        (Err(error), _, _) => {
            return CheckResult::failed(
                CHECK_CHECKPOINT_ROOT,
                VerifyCode::MerkleProofMalformed,
                format!("the receipt cannot be hashed: {error}"),
            )
        }
        (_, Err(error), _) => {
            return CheckResult::failed(
                CHECK_CHECKPOINT_ROOT,
                VerifyCode::CheckpointMalformed,
                format!("the checkpoint root is not readable: {error}"),
            )
        }
        (_, _, Err(error)) => {
            return CheckResult::failed(
                CHECK_CHECKPOINT_ROOT,
                VerifyCode::MerkleProofMalformed,
                format!("the inclusion proof is not readable: {error}"),
            )
        }
    };
    match rebuild_root(leaf, bundle.leaf_index, bundle.tree_size, proof) {
        Some(rebuilt) if &rebuilt == root => CheckResult::ok(
            CHECK_CHECKPOINT_ROOT,
            format!(
                "the receipt and proof rebuild the declared checkpoint root {}",
                encode_hex(root)
            ),
        ),
        Some(rebuilt) => CheckResult::failed(
            CHECK_CHECKPOINT_ROOT,
            VerifyCode::CheckpointRootMismatch,
            format!(
                "the receipt and proof rebuild {}, the bundle declares {}",
                encode_hex(&rebuilt),
                encode_hex(root)
            ),
        ),
        None => CheckResult::failed(
            CHECK_CHECKPOINT_ROOT,
            VerifyCode::CheckpointRootMismatch,
            "the tree size and the leaf index do not agree with the proof",
        ),
    }
}

/// The timestamp check: an attached token must cover the checkpoint root and
/// the bundle must carry roots for it.
///
/// The imprint is checked; the token's CMS signature and certificate chain
/// need the X.509 stack of `nexus-gateway` and are not verified here. A
/// matching imprint is reported as a commitment, never as a trusted time.
fn tsa_check(bundle: &Bundle, root: &Result<[u8; 32], String>) -> CheckResult {
    let Some(token_hex) = bundle.tsa_token.as_deref() else {
        return CheckResult::not_present(CHECK_TSA_TOKEN, "no timestamp token in the bundle");
    };
    let root = match root {
        Ok(root) => root,
        Err(error) => {
            return CheckResult::failed(
                CHECK_TSA_TOKEN,
                VerifyCode::CheckpointMalformed,
                format!("the checkpoint root is not readable: {error}"),
            )
        }
    };
    let token = match decode_hex(token_hex) {
        Ok(token) => token,
        Err(error) => {
            return CheckResult::failed(
                CHECK_TSA_TOKEN,
                VerifyCode::TsaMalformedToken,
                format!("the timestamp token is not hex: {error}"),
            )
        }
    };
    for (index, der) in bundle.tsa_roots.iter().enumerate() {
        if let Err(error) = decode_hex(der) {
            return CheckResult::failed(
                CHECK_TSA_TOKEN,
                VerifyCode::TsaMalformedRoot,
                format!("trusted root {index} is not hex: {error}"),
            );
        }
    }
    if bundle.tsa_roots.is_empty() {
        return CheckResult::failed(
            CHECK_TSA_TOKEN,
            VerifyCode::TsaMissingRoots,
            "the bundle carries a timestamp token but no trusted roots to verify it against",
        );
    }
    let imprint = match tsa::message_imprint(&token) {
        Ok(imprint) => imprint,
        Err(error) => {
            return CheckResult::failed(
                CHECK_TSA_TOKEN,
                VerifyCode::TsaMalformedToken,
                error.to_string(),
            )
        }
    };
    if imprint.hash_algorithm != OID_SHA256 {
        return CheckResult::failed(
            CHECK_TSA_TOKEN,
            VerifyCode::TsaUnsupportedDigest,
            "the token's message imprint uses a digest this verifier does not know",
        );
    }
    let digest: [u8; 32] = Sha256::digest(root).into();
    if imprint.hashed_message != digest {
        return CheckResult::failed(
            CHECK_TSA_TOKEN,
            VerifyCode::TsaImprintMismatch,
            format!(
                "the token's message imprint {} does not cover the checkpoint root {}",
                encode_hex(&imprint.hashed_message),
                encode_hex(root)
            ),
        );
    }
    CheckResult::ok(
        CHECK_TSA_TOKEN,
        "the token's message imprint covers the checkpoint root (SHA-256); the TSA \
         certificate chain and signature are not verified by this verifier",
    )
}

/// Whether `text` is a lowercase-or-uppercase hex SHA-256 string.
fn is_sha256_hex(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// The key directory check: the receipt's key is the one listed for its kid.
///
/// Every entry is validated first (a directory is a trust artifact and one bad
/// entry is a producer error), then the receipt's key id is looked up: an
/// unknown key id is [`VerifyCode::UnknownIssuer`], never a silent pass.
fn key_directory_check(bundle: &Bundle, directory: Option<&KeyDirectory>) -> CheckResult {
    let Some(directory) = directory else {
        return CheckResult::not_checked(
            CHECK_KEY_DIRECTORY,
            "the bundle carries no key directory: the issuer of the signing key is not confirmed",
        );
    };
    let mut seen = BTreeSet::new();
    for entry in &directory.keys {
        let fingerprint = match entry.computed_fingerprint() {
            Ok(fingerprint) => fingerprint,
            Err(error) => {
                return CheckResult::failed(
                    CHECK_KEY_DIRECTORY,
                    VerifyCode::KeyDirectoryMalformed,
                    format!("key {} is not usable: {error}", entry.kid),
                )
            }
        };
        if entry.fingerprint != fingerprint {
            return CheckResult::failed(
                CHECK_KEY_DIRECTORY,
                VerifyCode::KeyDirectoryMalformed,
                format!(
                    "key {} declares fingerprint {}, its key hashes to {fingerprint}",
                    entry.kid, entry.fingerprint
                ),
            );
        }
        let kid = match entry.computed_kid() {
            Ok(kid) => kid,
            Err(error) => {
                return CheckResult::failed(
                    CHECK_KEY_DIRECTORY,
                    VerifyCode::KeyDirectoryMalformed,
                    format!("key {} is not usable: {error}", entry.kid),
                )
            }
        };
        if entry.kid != kid {
            return CheckResult::failed(
                CHECK_KEY_DIRECTORY,
                VerifyCode::KeyDirectoryMalformed,
                format!(
                    "key {} declares id {}, its key hashes to {kid}",
                    entry.kid, entry.kid
                ),
            );
        }
        if !seen.insert(entry.kid.as_str()) {
            return CheckResult::failed(
                CHECK_KEY_DIRECTORY,
                VerifyCode::KeyDirectoryMalformed,
                format!("the key directory lists key id {} twice", entry.kid),
            );
        }
    }
    let Some(entry) = directory.get(&bundle.receipt.kid) else {
        return CheckResult::failed(
            CHECK_KEY_DIRECTORY,
            VerifyCode::UnknownIssuer,
            format!(
                "no key directory entry for key id {}: the issuer is unknown",
                bundle.receipt.kid
            ),
        );
    };
    if entry.public_key != bundle.receipt.public_key_hex {
        return CheckResult::failed(
            CHECK_KEY_DIRECTORY,
            VerifyCode::KeyDirectoryMismatch,
            format!(
                "the directory key for {} differs from the key that signed the receipt",
                bundle.receipt.kid
            ),
        );
    }
    CheckResult::ok(
        CHECK_KEY_DIRECTORY,
        format!(
            "the receipt key {} is the one the bundle's directory lists for its key id",
            bundle.receipt.kid
        ),
    )
}

/// The redaction check: every field the descriptor names is exported hash-only
/// and its commitment agrees with the descriptor.
///
/// A properly redacted field is [`CheckStatus::Redacted`], never
/// [`CheckStatus::Ok`]: the verifier cannot open the commitment, so it reports
/// the field as redacted by the producer, not as verified content.
fn redaction_check(bundle: &Bundle) -> CheckResult {
    let Some(descriptor) = bundle.redaction.as_ref() else {
        return CheckResult::not_present(
            CHECK_PAYLOAD_REDACTION,
            "no redaction descriptor in the bundle",
        );
    };
    if descriptor.fields.is_empty() {
        return CheckResult::not_checked(
            CHECK_PAYLOAD_REDACTION,
            "the redaction descriptor lists no fields",
        );
    }
    let Some(payload) = bundle.payload.as_ref() else {
        return CheckResult::failed(
            CHECK_PAYLOAD_REDACTION,
            VerifyCode::RedactionMalformed,
            "the descriptor lists redacted fields but the bundle carries no payload",
        );
    };
    let mut paths = Vec::with_capacity(descriptor.fields.len());
    for field in &descriptor.fields {
        if !is_sha256_hex(&field.sha256) {
            return CheckResult::failed(
                CHECK_PAYLOAD_REDACTION,
                VerifyCode::RedactionMalformed,
                format!(
                    "the commitment of {} is not a SHA-256 hex string",
                    field.path
                ),
            );
        }
        let value = match resolve_path(payload, &field.path) {
            Ok(Some(value)) => value,
            Ok(None) => {
                return CheckResult::failed(
                    CHECK_PAYLOAD_REDACTION,
                    VerifyCode::RedactionPathMissing,
                    format!("{} is not in the payload", field.path),
                )
            }
            Err(error) => {
                return CheckResult::failed(
                    CHECK_PAYLOAD_REDACTION,
                    VerifyCode::RedactionMalformed,
                    format!("{}: {error}", field.path),
                )
            }
        };
        match marker_of(value) {
            Redacted::Marker(sha256) if sha256 == field.sha256 => paths.push(field.path.as_str()),
            Redacted::Marker(sha256) => {
                return CheckResult::failed(
                    CHECK_PAYLOAD_REDACTION,
                    VerifyCode::RedactionHashMismatch,
                    format!(
                        "{} is redacted with commitment {sha256}, the descriptor declares {}",
                        field.path, field.sha256
                    ),
                )
            }
            Redacted::MalformedMarker => {
                return CheckResult::failed(
                    CHECK_PAYLOAD_REDACTION,
                    VerifyCode::RedactionMalformed,
                    format!("{} carries a malformed redaction marker", field.path),
                )
            }
            Redacted::None => {
                return CheckResult::failed(
                    CHECK_PAYLOAD_REDACTION,
                    VerifyCode::RedactionNotApplied,
                    format!("{} is still exported in clear", field.path),
                )
            }
        }
    }
    CheckResult::redacted(
        CHECK_PAYLOAD_REDACTION,
        format!(
            "{} field(s) redacted by the producer ({}); the verifier cannot open the commitments",
            paths.len(),
            paths.join(", ")
        ),
    )
}

/// Verifies one bundle and returns the structured verdict.
///
/// The key directory used is the one embedded in the bundle, if any. This
/// never panics: a malformed part is a failed check with its reason, so the
/// caller can show exactly which part did not verify.
#[must_use]
pub fn verify_bundle(bundle: &Bundle) -> Verdict {
    verify_bundle_with_keys(bundle, bundle.key_directory.as_ref())
}

/// Verifies one bundle against `directory` (the CLI's `--keys` file, which
/// overrides the bundle's own directory when given).
#[must_use]
pub fn verify_bundle_with_keys(bundle: &Bundle, directory: Option<&KeyDirectory>) -> Verdict {
    let root = decode_hash(&bundle.root);
    let proof = bundle
        .inclusion_proof
        .iter()
        .map(|hash| decode_hash(hash))
        .collect::<Result<Vec<_>, _>>();
    let leaf = leaf_of(&bundle.receipt);

    // The verdict order is the check order (verdict::CHECK_IDS).
    let checks = vec![
        match verify_receipt_strict(&bundle.receipt, None) {
            Ok(()) => CheckResult::ok(
                CHECK_RECEIPT_SIGNATURE,
                "the Ed25519 signature matches the public key embedded in the receipt",
            ),
            Err(error) => CheckResult::failed(
                CHECK_RECEIPT_SIGNATURE,
                VerifyCode::ReceiptSignatureInvalid,
                error.to_string(),
            ),
        },
        chain_check(bundle),
        inclusion_check(bundle, &leaf, &root, &proof),
        checkpoint_check(bundle, &leaf, &root, &proof),
        tsa_check(bundle, &root),
        key_directory_check(bundle, directory),
        redaction_check(bundle),
    ];

    let status = |id: &str| {
        checks
            .iter()
            .find(|check| check.id == id)
            .map(|check| check.status)
    };
    let valid = checks
        .iter()
        .all(|check| check.status != CheckStatus::Failed);

    let mut proves = Vec::new();
    let mut does_not_prove =
        vec!["That the attested fact is true: the signer asserts it.".to_owned()];
    if status(CHECK_RECEIPT_SIGNATURE) == Some(CheckStatus::Ok) {
        proves.push(
            "The receipt is signed by the key it embeds: its hash, key id and signature agree."
                .to_owned(),
        );
    }
    if status(CHECK_MERKLE_INCLUSION) == Some(CheckStatus::Ok)
        && status(CHECK_CHECKPOINT_ROOT) == Some(CheckStatus::Ok)
    {
        proves.push(
            "The receipt is committed by the checkpoint: its leaf follows the inclusion proof to \
             the checkpoint root."
                .to_owned(),
        );
    }
    if status(CHECK_CHAIN_PREV_HASH) == Some(CheckStatus::Ok) {
        proves.push(
            "The receipt follows the predecessor the bundle declares: its signed prevHash is that \
             predecessor."
                .to_owned(),
        );
    }
    match status(CHECK_KEY_DIRECTORY) {
        Some(CheckStatus::Ok) => {
            proves.push(
                "The receipt's signing key is the one the bundle's key directory lists for its \
                 key id."
                    .to_owned(),
            );
            does_not_prove.push(
                "That the key directory is authoritative: it travels inside the bundle and is the \
                 producer's claim, not an independent trust source."
                    .to_owned(),
            );
        }
        Some(CheckStatus::Failed) => does_not_prove.push(
            "Who the signing key belongs to: the key directory does not confirm it.".to_owned(),
        ),
        _ => does_not_prove.push(
            "Who the signing key belongs to: the bundle carries no trusted key to compare it with."
                .to_owned(),
        ),
    }
    if status(CHECK_TSA_TOKEN) == Some(CheckStatus::Ok) {
        proves.push(
            "That a timestamp token in the bundle commits to the checkpoint root: its message \
             imprint is the SHA-256 of the root."
                .to_owned(),
        );
        does_not_prove.push(
            "That a trusted TSA issued the timestamp: the token's certificate chain and signature \
             are not verified by this verifier."
                .to_owned(),
        );
    } else {
        does_not_prove
            .push("When the checkpoint existed: no trusted timestamp was verified.".to_owned());
    }
    if status(CHECK_CHAIN_PREV_HASH) == Some(CheckStatus::NotChecked) {
        does_not_prove.push(
            "That the receipt is the next one of its chain: the bundle carries no predecessor to \
             compare."
                .to_owned(),
        );
    }
    if bundle.payload.is_some() {
        does_not_prove.push(
            "That the display payload is authentic: it is not covered by the receipt signature or \
             the Merkle proof."
                .to_owned(),
        );
    }
    if bundle.redaction.is_some() {
        does_not_prove.push(
            "The original values of redacted fields: the producer replaced them with hash \
             commitments this verifier cannot open."
                .to_owned(),
        );
    }

    Verdict {
        valid,
        checks,
        proves,
        does_not_prove,
    }
}
