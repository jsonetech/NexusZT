//! Verification of a self-contained anchor evidence bundle.
//!
//! A bundle is the JSON form of the anchor evidence directory
//! (`scripts/anchor/make-bundle.sh`): one signed receipt, its RFC 9162
//! inclusion proof, the checkpoint (tree size and root) it is included in,
//! and, optionally, an RFC 3161 timestamp token over the checkpoint root and
//! the trusted TSA roots.
//!
//! Nothing here reads the receipt log, a tenant key or any installation state:
//! every fact comes from the bundle itself, which is what makes the same code
//! serve a public verifier. The verdict says per check what was established,
//! and what the bundle proves and does not prove.
//!
//! The Merkle leaf is the one the log commits to: `SHA-256(0x00 ||
//! canonical_strict(record))` over the signed receipt (see
//! [`nexus_acp::merkle::leaf_hash`]).

use nexus_acp::merkle::{leaf_hash, node_hash, verify_inclusion};
use nexus_acp::receipt::{decode_hex, verify_receipt_strict, SignedReceipt, GENESIS_PREV_HASH};
use nexus_acp_wire::format_rfc3339_utc;
use serde::{Deserialize, Serialize};

use crate::tsa::verify::verify_attached_token;

/// Check id: the receipt's Ed25519 signature against its embedded key.
pub const CHECK_RECEIPT_SIGNATURE: &str = "receipt_signature";
/// Check id: the chain link to the previous receipt.
pub const CHECK_CHAIN_PREV_HASH: &str = "chain_prev_hash";
/// Check id: the RFC 9162 inclusion proof.
pub const CHECK_MERKLE_INCLUSION: &str = "merkle_inclusion";
/// Check id: the checkpoint root against the proof (and the timestamp when
/// one is present).
pub const CHECK_CHECKPOINT_ROOT: &str = "checkpoint_root";
/// Check id: the RFC 3161 timestamp token, when the bundle carries one.
pub const CHECK_TSA_TOKEN: &str = "tsa_token";

/// Request body of `POST /v1/verify`.
///
/// Field names are the bundle's own (`checkpoint.json`, `receipt.json`, ...)
/// in camelCase; the snake_case spellings of the files are accepted too.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BundleRequest {
    /// The signed receipt, exactly as the log stores it.
    pub receipt: SignedReceipt,
    /// Index of the receipt's leaf in the tree.
    #[serde(alias = "leaf_index")]
    pub leaf_index: u64,
    /// Size of the tree the checkpoint commits to.
    #[serde(alias = "tree_size")]
    pub tree_size: u64,
    /// The checkpoint root (64 lowercase hex characters).
    pub root: String,
    /// The RFC 9162 inclusion proof, bottom-up, one 64-hex hash per element.
    #[serde(alias = "inclusion_proof")]
    pub inclusion_proof: Vec<String>,
    /// The previous receipt hash the chain should link to, when the caller
    /// has the predecessor.
    #[serde(default, alias = "expected_prev_hash")]
    pub expected_prev_hash: Option<String>,
    /// The RFC 3161 `TimeStampResp` over the checkpoint root bytes (hex DER).
    #[serde(default, alias = "tsa_token")]
    pub tsa_token: Option<String>,
    /// Trusted TSA roots (hex DER X.509 certificates).
    #[serde(default, alias = "tsa_roots")]
    pub tsa_roots: Vec<String>,
}

/// Outcome of one check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckStatus {
    /// The check ran and passed.
    Ok,
    /// The check ran and failed.
    Failed,
    /// The bundle does not carry what the check needs.
    NotChecked,
    /// The optional evidence is not in the bundle.
    NotPresent,
}

/// One named check of the verdict.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckResult {
    /// Stable id ([`CHECK_RECEIPT_SIGNATURE`], ...).
    pub id: &'static str,
    /// What the check decided.
    pub status: CheckStatus,
    /// One sentence: what was checked, or why it failed.
    pub detail: String,
}

impl CheckResult {
    fn ok(id: &'static str, detail: impl Into<String>) -> Self {
        Self {
            id,
            status: CheckStatus::Ok,
            detail: detail.into(),
        }
    }

    fn failed(id: &'static str, detail: impl Into<String>) -> Self {
        Self {
            id,
            status: CheckStatus::Failed,
            detail: detail.into(),
        }
    }

    fn not_checked(id: &'static str, detail: impl Into<String>) -> Self {
        Self {
            id,
            status: CheckStatus::NotChecked,
            detail: detail.into(),
        }
    }

    fn not_present(id: &'static str, detail: impl Into<String>) -> Self {
        Self {
            id,
            status: CheckStatus::NotPresent,
            detail: detail.into(),
        }
    }
}

/// The structured verdict of `POST /v1/verify`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BundleVerdict {
    /// No check failed (`not_checked` and `not_present` do not invalidate).
    pub valid: bool,
    /// Every check, in a fixed order.
    pub checks: Vec<CheckResult>,
    /// What the verified bundle establishes, as one sentence per claim.
    pub proves: Vec<String>,
    /// What it does not establish, so a green verdict is never read as more.
    pub does_not_prove: Vec<String>,
}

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
fn chain_check(input: &BundleRequest) -> CheckResult {
    let receipt = &input.receipt.receipt;
    let Some(sequence) = receipt["seq"].as_u64() else {
        return CheckResult::failed(CHECK_CHAIN_PREV_HASH, "the receipt carries no sequence");
    };
    let Some(previous) = receipt["prevHash"].as_str() else {
        return CheckResult::failed(CHECK_CHAIN_PREV_HASH, "the receipt carries no prevHash");
    };
    if sequence == 0 && previous != GENESIS_PREV_HASH {
        return CheckResult::failed(
            CHECK_CHAIN_PREV_HASH,
            "the first receipt of a chain must carry the genesis prevHash",
        );
    }
    if sequence > 0 && previous == GENESIS_PREV_HASH {
        return CheckResult::failed(
            CHECK_CHAIN_PREV_HASH,
            "a receipt after the first cannot chain to the genesis prevHash",
        );
    }
    match input.expected_prev_hash.as_deref() {
        Some(expected) if expected != previous => CheckResult::failed(
            CHECK_CHAIN_PREV_HASH,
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
    leaf: &Result<[u8; 32], String>,
    root: &Result<[u8; 32], String>,
    proof: &Result<Vec<[u8; 32]>, String>,
    input: &BundleRequest,
) -> CheckResult {
    let (leaf, root, proof) = match (leaf, root, proof) {
        (Ok(leaf), Ok(root), Ok(proof)) => (leaf, root, proof),
        (Err(error), _, _) => {
            return CheckResult::failed(
                CHECK_MERKLE_INCLUSION,
                format!("the receipt cannot be hashed: {error}"),
            )
        }
        (_, Err(error), _) => {
            return CheckResult::failed(
                CHECK_MERKLE_INCLUSION,
                format!("the checkpoint root is not readable: {error}"),
            )
        }
        (_, _, Err(error)) => {
            return CheckResult::failed(
                CHECK_MERKLE_INCLUSION,
                format!("the inclusion proof is not readable: {error}"),
            )
        }
    };
    if verify_inclusion(leaf, input.leaf_index, input.tree_size, proof, root) {
        CheckResult::ok(
            CHECK_MERKLE_INCLUSION,
            format!(
                "leaf {} of {} follows the proof to the checkpoint root",
                input.leaf_index, input.tree_size
            ),
        )
    } else {
        CheckResult::failed(
            CHECK_MERKLE_INCLUSION,
            format!(
                "leaf {} of {} does not follow the proof to the checkpoint root",
                input.leaf_index, input.tree_size
            ),
        )
    }
}

/// The checkpoint check: the declared root is the one the receipt and the
/// proof rebuild.
fn checkpoint_check(
    leaf: &Result<[u8; 32], String>,
    root: &Result<[u8; 32], String>,
    proof: &Result<Vec<[u8; 32]>, String>,
    input: &BundleRequest,
) -> CheckResult {
    let (leaf, root, proof) = match (leaf, root, proof) {
        (Ok(leaf), Ok(root), Ok(proof)) => (leaf, root, proof),
        (Err(error), _, _) => {
            return CheckResult::failed(
                CHECK_CHECKPOINT_ROOT,
                format!("the receipt cannot be hashed: {error}"),
            )
        }
        (_, Err(error), _) => {
            return CheckResult::failed(
                CHECK_CHECKPOINT_ROOT,
                format!("the checkpoint root is not readable: {error}"),
            )
        }
        (_, _, Err(error)) => {
            return CheckResult::failed(
                CHECK_CHECKPOINT_ROOT,
                format!("the inclusion proof is not readable: {error}"),
            )
        }
    };
    match rebuild_root(leaf, input.leaf_index, input.tree_size, proof) {
        Some(rebuilt) if &rebuilt == root => CheckResult::ok(
            CHECK_CHECKPOINT_ROOT,
            format!(
                "the receipt and proof rebuild the declared checkpoint root {}",
                nexus_acp::encode_hex(root)
            ),
        ),
        Some(rebuilt) => CheckResult::failed(
            CHECK_CHECKPOINT_ROOT,
            format!(
                "the receipt and proof rebuild {}, the bundle declares {}",
                nexus_acp::encode_hex(&rebuilt),
                nexus_acp::encode_hex(root)
            ),
        ),
        None => CheckResult::failed(
            CHECK_CHECKPOINT_ROOT,
            "the tree size and the leaf index do not agree with the proof",
        ),
    }
}

/// The timestamp check: an attached token must cover the checkpoint root and
/// verify against the bundle's own trusted roots.
fn tsa_check(input: &BundleRequest, root: &Result<[u8; 32], String>) -> CheckResult {
    let Some(token_hex) = input.tsa_token.as_deref() else {
        return CheckResult::not_present(CHECK_TSA_TOKEN, "no timestamp token in the bundle");
    };
    let root = match root {
        Ok(root) => root,
        Err(error) => {
            return CheckResult::failed(
                CHECK_TSA_TOKEN,
                format!("the checkpoint root is not readable: {error}"),
            )
        }
    };
    let token = match decode_hex(token_hex) {
        Ok(token) => token,
        Err(error) => {
            return CheckResult::failed(
                CHECK_TSA_TOKEN,
                format!("the timestamp token is not hex: {error}"),
            )
        }
    };
    let mut roots = Vec::with_capacity(input.tsa_roots.len());
    for (index, der) in input.tsa_roots.iter().enumerate() {
        match decode_hex(der) {
            Ok(root_der) => roots.push(root_der),
            Err(error) => {
                return CheckResult::failed(
                    CHECK_TSA_TOKEN,
                    format!("trusted root {index} is not hex: {error}"),
                )
            }
        }
    }
    if roots.is_empty() {
        return CheckResult::failed(
            CHECK_TSA_TOKEN,
            "the bundle carries a timestamp token but no trusted roots to verify it against",
        );
    }
    match verify_attached_token(&token, &roots, Some(root)) {
        Ok(verified) => CheckResult::ok(
            CHECK_TSA_TOKEN,
            format!(
                "the token covers the checkpoint root and verifies against the bundle's roots; \
                 stamped {}",
                format_rfc3339_utc(verified.gen_time.as_secs())
            ),
        ),
        Err(error) => CheckResult::failed(CHECK_TSA_TOKEN, format!("{error:#}")),
    }
}

/// Verifies one bundle and returns the structured verdict.
///
/// This never returns an error: a malformed part is a failed check with its
/// reason, so the caller can show exactly which part did not verify.
#[must_use]
pub fn verify_bundle(input: &BundleRequest) -> BundleVerdict {
    let root = decode_hash(&input.root);
    let proof = input
        .inclusion_proof
        .iter()
        .map(|hash| decode_hash(hash))
        .collect::<Result<Vec<_>, _>>();
    let leaf = leaf_of(&input.receipt);

    // The verdict order is the check order: signature, chain, inclusion, root, time.
    let checks = vec![
        match verify_receipt_strict(&input.receipt, None) {
            Ok(()) => CheckResult::ok(
                CHECK_RECEIPT_SIGNATURE,
                "the Ed25519 signature matches the public key embedded in the receipt",
            ),
            Err(error) => CheckResult::failed(CHECK_RECEIPT_SIGNATURE, error.to_string()),
        },
        chain_check(input),
        inclusion_check(&leaf, &root, &proof, input),
        checkpoint_check(&leaf, &root, &proof, input),
        tsa_check(input, &root),
    ];

    let valid = checks
        .iter()
        .all(|check| check.status != CheckStatus::Failed);
    let timestamped = checks
        .iter()
        .any(|check| check.id == CHECK_TSA_TOKEN && check.status == CheckStatus::Ok);

    let mut proves = vec![
        "The receipt is signed by the key it embeds: its hash, key id and signature agree."
            .to_owned(),
        "The receipt is committed by the checkpoint: its leaf follows the inclusion proof to the \
         checkpoint root."
            .to_owned(),
    ];
    let mut does_not_prove = vec![
        "That the attested fact is true: the signer asserts it.".to_owned(),
        "Who the signing key belongs to: the bundle carries no trusted key to compare it with."
            .to_owned(),
    ];
    if timestamped {
        proves.push(
            "That a timestamp authority stamped the checkpoint root, and when (the time in the \
             timestamp check)."
                .to_owned(),
        );
    } else {
        does_not_prove
            .push("When the checkpoint existed: no trusted timestamp was verified.".to_owned());
    }

    BundleVerdict {
        valid,
        checks,
        proves,
        does_not_prove,
    }
}

#[cfg(test)]
mod tests {
    use nexus_acp::merkle::merkle_root;
    use nexus_acp::policy::Decision;
    use nexus_acp::spi::ReceiptSigner as _;
    use nexus_acp::{
        build_v1_2, sign_with_spi, DecidedBy, ReceiptBuildInput, ReceiptKind, ReceiptV12BuildInput,
        TurnCounters, Verdict,
    };
    use nexus_acp_nexus::{signing_key, CryptoReceiptSigner};
    use serde_json::json;

    use super::*;

    /// A signer over a throwaway installation directory.
    fn signer(dir: &std::path::Path) -> CryptoReceiptSigner {
        CryptoReceiptSigner::new(
            signing_key::load_or_create_signer(dir).expect("the test signing key"),
        )
    }

    /// One signed receipt continuing `previous` at `sequence`.
    fn receipt(signer: &CryptoReceiptSigner, sequence: u64, previous: &str) -> SignedReceipt {
        let kid = signer.kid();
        let params = json!({"sessionId": "bundle", "toolCall": {"toolCallId": "t", "kind": "x"}});
        let verdict = Verdict {
            decision: Decision::Allow,
            option_id: None,
            rule_id: "K1.allow",
        };
        let payload = build_v1_2(&ReceiptV12BuildInput {
            base: ReceiptBuildInput {
                params: &params,
                verdict: &verdict,
                policy_hash: "p",
                counters: &TurnCounters::default(),
                ts: "2026-12-22T00:00:00Z",
                kid: &kid,
                seq: sequence,
                prev_hash: previous,
                decided_by: DecidedBy::Protocol,
                final_outcome: json!({"kindCode": ReceiptKind::Decision.code()}),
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

    /// A bundle of `count` receipts, proving the `index`-th one.
    fn bundle(count: usize, index: usize) -> BundleRequest {
        let dir = tempfile::tempdir().expect("temp dir");
        let signer = signer(dir.path());
        let mut receipts = Vec::new();
        let mut previous = GENESIS_PREV_HASH.to_owned();
        for sequence in 0..count as u64 {
            let signed = receipt(&signer, sequence, &previous);
            previous = signed.payload_sha256.clone();
            receipts.push(signed);
        }
        let leaves: Vec<[u8; 32]> = receipts
            .iter()
            .map(|signed| leaf_of(signed).unwrap())
            .collect();
        let proof = nexus_acp::merkle::inclusion_proof(&leaves, index as u64).expect("proof");
        BundleRequest {
            receipt: receipts[index].clone(),
            leaf_index: index as u64,
            tree_size: count as u64,
            root: nexus_acp::encode_hex(&merkle_root(&leaves)),
            inclusion_proof: proof
                .iter()
                .map(|hash| nexus_acp::encode_hex(hash))
                .collect(),
            expected_prev_hash: if index == 0 {
                Some(GENESIS_PREV_HASH.to_owned())
            } else {
                Some(receipts[index - 1].payload_sha256.clone())
            },
            tsa_token: None,
            tsa_roots: Vec::new(),
        }
    }

    fn check<'a>(verdict: &'a BundleVerdict, id: &str) -> &'a CheckResult {
        verdict
            .checks
            .iter()
            .find(|check| check.id == id)
            .unwrap_or_else(|| panic!("{id} is in the verdict"))
    }

    #[test]
    fn a_valid_bundle_passes_every_decidable_check() {
        let verdict = verify_bundle(&bundle(8, 4));
        assert!(verdict.valid, "{verdict:?}");
        assert_eq!(
            check(&verdict, CHECK_RECEIPT_SIGNATURE).status,
            CheckStatus::Ok
        );
        assert_eq!(
            check(&verdict, CHECK_CHAIN_PREV_HASH).status,
            CheckStatus::Ok
        );
        assert_eq!(
            check(&verdict, CHECK_MERKLE_INCLUSION).status,
            CheckStatus::Ok
        );
        assert_eq!(
            check(&verdict, CHECK_CHECKPOINT_ROOT).status,
            CheckStatus::Ok
        );
        assert_eq!(
            check(&verdict, CHECK_TSA_TOKEN).status,
            CheckStatus::NotPresent
        );
        assert_eq!(verdict.checks.len(), 5);
        assert!(verdict
            .proves
            .iter()
            .any(|claim| claim.contains("signed by the key")));
        assert!(verdict
            .does_not_prove
            .iter()
            .any(|claim| claim.contains("true")));
        assert!(verdict
            .does_not_prove
            .iter()
            .any(|claim| claim.contains("timestamp")));
    }

    #[test]
    fn a_tampered_receipt_fails_its_signature() {
        let mut input = bundle(8, 4);
        input.receipt.receipt["ruleId"] = json!("K2.deny");
        let verdict = verify_bundle(&input);
        assert!(!verdict.valid);
        assert_eq!(
            check(&verdict, CHECK_RECEIPT_SIGNATURE).status,
            CheckStatus::Failed
        );
    }

    #[test]
    fn a_tampered_proof_fails_the_inclusion_and_the_root() {
        let mut input = bundle(8, 4);
        let first = input.inclusion_proof[0].clone();
        let (head, tail) = first.split_at(1);
        let flipped = format!("{}{tail}", if head == "0" { "1" } else { "0" });
        input.inclusion_proof[0] = flipped;
        let verdict = verify_bundle(&input);
        assert!(!verdict.valid);
        assert_eq!(
            check(&verdict, CHECK_MERKLE_INCLUSION).status,
            CheckStatus::Failed
        );
        assert_eq!(
            check(&verdict, CHECK_CHECKPOINT_ROOT).status,
            CheckStatus::Failed
        );
    }

    #[test]
    fn a_wrong_root_fails_inclusion_against_the_checkpoint() {
        let mut input = bundle(8, 4);
        input.root = "11".repeat(32);
        let verdict = verify_bundle(&input);
        assert!(!verdict.valid);
        assert_eq!(
            check(&verdict, CHECK_MERKLE_INCLUSION).status,
            CheckStatus::Failed
        );
        assert_eq!(
            check(&verdict, CHECK_CHECKPOINT_ROOT).status,
            CheckStatus::Failed
        );
    }

    #[test]
    fn a_malformed_bundle_reports_the_part_that_is_unreadable() {
        let mut input = bundle(8, 4);
        input.root = "not-hex".to_owned();
        input.inclusion_proof.push("zz".to_owned());
        let verdict = verify_bundle(&input);
        assert!(!verdict.valid);
        assert!(check(&verdict, CHECK_CHECKPOINT_ROOT)
            .detail
            .contains("not readable"));
    }

    #[test]
    fn the_chain_link_is_compared_when_the_bundle_declares_it() {
        let mut input = bundle(8, 4);
        input.expected_prev_hash = Some("00".repeat(32));
        let verdict = verify_bundle(&input);
        assert_eq!(
            check(&verdict, CHECK_CHAIN_PREV_HASH).status,
            CheckStatus::Failed
        );
        assert!(check(&verdict, CHECK_CHAIN_PREV_HASH)
            .detail
            .contains("declares"));

        input.expected_prev_hash = None;
        let verdict = verify_bundle(&input);
        assert_eq!(
            check(&verdict, CHECK_CHAIN_PREV_HASH).status,
            CheckStatus::NotChecked
        );
    }
}
