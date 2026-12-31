// SPDX-License-Identifier: Apache-2.0
//! RFC 9162 Merkle tree over the receipt log.
//!
//! The tree commits to receipt records with the RFC 9162 §2.1 hash families:
//!
//! - leaf: `SHA-256(0x00 || canonical_strict(record))`
//! - node: `SHA-256(0x01 || left || right)`
//! - empty tree: `SHA-256()` (the digest of the empty string)
//!
//! `inclusion_proof` lets a verifier check that one receipt is committed by a
//! checkpoint, and `consistency_proof` lets it check that a newer checkpoint
//! extends an older one, without receiving the whole log. Both are the
//! primitives an external auditor needs to accept a signed tree head.

use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::receipt::{canonical_strict, ReceiptError};

/// Domain-separation prefix of a leaf hash (RFC 9162 §2.1).
pub const LEAF_PREFIX: u8 = 0x00;

/// Domain-separation prefix of an interior node hash (RFC 9162 §2.1).
pub const NODE_PREFIX: u8 = 0x01;

/// Hashes one receipt record into a tree leaf: `SHA-256(0x00 || canonical_strict(record))`.
///
/// The record is canonicalized exactly like the signed receipt payload, so two
/// encodings of the same JSON value commit to the same leaf.
///
/// # Errors
///
/// Returns [`ReceiptError`] if the record contains a float or cannot be
/// serialized.
pub fn leaf_hash(record: &Value) -> Result<[u8; 32], ReceiptError> {
    Ok(leaf_hash_bytes(&canonical_strict(record)?))
}

/// Hashes raw leaf bytes: `SHA-256(0x00 || data)`.
///
/// This is the leaf domain used by [`merkle_root`]; it lets callers commit to
/// bytes that are not JSON records.
#[must_use]
pub fn leaf_hash_bytes(data: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update([LEAF_PREFIX]);
    hasher.update(data);
    hasher.finalize().into()
}

/// Hashes two child nodes: `SHA-256(0x01 || left || right)`.
#[must_use]
pub fn node_hash(left: &[u8; 32], right: &[u8; 32]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update([NODE_PREFIX]);
    hasher.update(left);
    hasher.update(right);
    hasher.finalize().into()
}

/// Minimum subtree size to spawn a scoped worker thread in [`merkle_root_parallel`].
const PARALLEL_MERKLE_THRESHOLD: usize = 1024;

/// Maximum fork depth for [`merkle_root_parallel`] (caps spawned threads at 2^3 = 8).
const PARALLEL_MERKLE_MAX_DEPTH: usize = 3;

/// Computes the RFC 9162 Merkle Tree Hash of `leaf_hashes`.
///
/// `leaf_hashes` are already leaf-hashed values (see [`leaf_hash`]). The empty
/// tree hashes to `SHA-256()` so a checkpoint always commits to something.
#[must_use]
pub fn merkle_root(leaf_hashes: &[[u8; 32]]) -> [u8; 32] {
    match leaf_hashes.len() {
        0 => Sha256::digest([]).into(),
        1 => leaf_hashes[0],
        n => {
            let k = largest_power_of_two_less_than(n);
            node_hash(
                &merkle_root(&leaf_hashes[..k]),
                &merkle_root(&leaf_hashes[k..]),
            )
        }
    }
}

/// Computes the RFC 9162 Merkle Tree Hash using bounded `std::thread::scope`
/// parallelism (zero external dependencies) for large trees.
///
/// Produces the exact same root as [`merkle_root`] for every input length.
#[must_use]
pub fn merkle_root_parallel(leaf_hashes: &[[u8; 32]]) -> [u8; 32] {
    merkle_root_parallel_inner(leaf_hashes, PARALLEL_MERKLE_MAX_DEPTH)
}

fn merkle_root_parallel_inner(leaf_hashes: &[[u8; 32]], depth_remaining: usize) -> [u8; 32] {
    let n = leaf_hashes.len();
    if n < PARALLEL_MERKLE_THRESHOLD || depth_remaining == 0 {
        return merkle_root(leaf_hashes);
    }
    let k = largest_power_of_two_less_than(n);
    let (left_slice, right_slice) = leaf_hashes.split_at(k);
    let next_depth = depth_remaining - 1;
    let (left, right) = std::thread::scope(|s| {
        let left_handle = s.spawn(move || merkle_root_parallel_inner(left_slice, next_depth));
        let right = merkle_root_parallel_inner(right_slice, next_depth);
        let left = left_handle
            .join()
            .unwrap_or_else(|_| merkle_root(left_slice));
        (left, right)
    });
    node_hash(&left, &right)
}

/// Builds the RFC 9162 §2.1.3.1 inclusion proof for the leaf at `seq`.
///
/// Returns `None` if `seq` is not a valid index into `leaf_hashes`.
#[must_use]
pub fn inclusion_proof(leaf_hashes: &[[u8; 32]], seq: u64) -> Option<Vec<[u8; 32]>> {
    let index = usize::try_from(seq).ok()?;
    if index >= leaf_hashes.len() {
        return None;
    }
    Some(audit_path(index, leaf_hashes))
}

/// Advances the `(fn, sn)` pair past the common trailing zero bits after a
/// fold, as both RFC 9162 walks require: while the index is even and not
/// zero, both it and the sibling count halve together.
fn normalize(fn_: &mut u64, sn: &mut u64) {
    if *fn_ != 0 {
        let shift = fn_.trailing_zeros();
        *fn_ >>= shift;
        *sn >>= shift;
    }
}

/// Verifies an inclusion proof per RFC 9162 §2.1.3.2.
///
/// `leaf` is the leaf hash of the record, `seq` its index, `tree_size` the
/// checkpoint size, `proof` the path from [`inclusion_proof`], and `root` the
/// checkpoint root.
#[must_use]
pub fn verify_inclusion(
    leaf: &[u8; 32],
    seq: u64,
    tree_size: u64,
    proof: &[[u8; 32]],
    root: &[u8; 32],
) -> bool {
    if tree_size == 0 || seq >= tree_size {
        return false;
    }
    let mut fn_ = seq;
    let mut sn = tree_size - 1;
    let mut r = *leaf;
    for p in proof {
        if sn == 0 {
            return false;
        }
        if fn_ & 1 == 1 || fn_ == sn {
            r = node_hash(p, &r);
            normalize(&mut fn_, &mut sn);
        } else {
            r = node_hash(&r, p);
        }
        fn_ >>= 1;
        sn >>= 1;
    }
    sn == 0 && r == *root
}

/// Builds the RFC 9162 §2.1.4.1 consistency proof that the tree of
/// `old_size` leaves is a prefix of the tree of `new_size` leaves.
///
/// Returns `None` if `old_size > new_size` or `new_size` exceeds the number of
/// supplied leaves. A zero `old_size` yields the empty proof: an empty tree is
/// a prefix of every tree.
#[must_use]
pub fn consistency_proof(
    leaf_hashes: &[[u8; 32]],
    old_size: u64,
    new_size: u64,
) -> Option<Vec<[u8; 32]>> {
    let m = usize::try_from(old_size).ok()?;
    let n = usize::try_from(new_size).ok()?;
    if m > n || n > leaf_hashes.len() {
        return None;
    }
    if m == 0 {
        return Some(Vec::new());
    }
    Some(subproof(m, &leaf_hashes[..n], true))
}

/// Verifies a consistency proof per RFC 9162 §2.1.4.2.
///
/// A size-zero checkpoint is accepted only with the canonical empty-tree root
/// and an empty proof; the RFC leaves that case undefined.
#[must_use]
pub fn verify_consistency(
    old_size: u64,
    old_root: &[u8; 32],
    new_size: u64,
    new_root: &[u8; 32],
    proof: &[[u8; 32]],
) -> bool {
    if old_size > new_size {
        return false;
    }
    if old_size == new_size {
        return proof.is_empty() && old_root == new_root;
    }
    if old_size == 0 {
        return proof.is_empty() && old_root == &merkle_root(&[]);
    }
    if proof.is_empty() {
        return false;
    }

    let mut fn_ = old_size - 1;
    let mut sn = new_size - 1;
    let shift = fn_.trailing_ones();
    fn_ >>= shift;
    sn >>= shift;

    // If the first tree is a complete subtree (fn == 0), its root is known;
    // otherwise the first proof element is the root of the deepest complete
    // subtree of the first tree and seeds both accumulators.
    let mut fr: [u8; 32];
    let mut sr: [u8; 32];
    let mut rest = proof;
    if fn_ == 0 {
        fr = *old_root;
        sr = *old_root;
    } else {
        fr = rest[0];
        sr = rest[0];
        rest = &rest[1..];
    }

    for p in rest {
        if sn == 0 {
            return false;
        }
        if fn_ & 1 == 1 || fn_ == sn {
            fr = node_hash(p, &fr);
            sr = node_hash(p, &sr);
            normalize(&mut fn_, &mut sn);
        } else {
            sr = node_hash(&sr, p);
        }
        fn_ >>= 1;
        sn >>= 1;
    }
    fr == *old_root && sr == *new_root
}

/// Largest power of two strictly less than `n` (`n > 1`).
fn largest_power_of_two_less_than(n: usize) -> usize {
    debug_assert!(n > 1);
    1 << (n - 1).ilog2()
}

/// RFC 9162 §2.1.3.1 `PATH(m, D[n])`.
fn audit_path(m: usize, leaves: &[[u8; 32]]) -> Vec<[u8; 32]> {
    if leaves.len() == 1 {
        return Vec::new();
    }
    let k = largest_power_of_two_less_than(leaves.len());
    if m < k {
        let mut path = audit_path(m, &leaves[..k]);
        path.push(merkle_root(&leaves[k..]));
        path
    } else {
        let mut path = audit_path(m - k, &leaves[k..]);
        path.push(merkle_root(&leaves[..k]));
        path
    }
}

/// RFC 9162 §2.1.4.1 `SUBPROOF(m, D[n], b)`.
fn subproof(m: usize, leaves: &[[u8; 32]], complete: bool) -> Vec<[u8; 32]> {
    if m == leaves.len() {
        return if complete {
            Vec::new()
        } else {
            vec![merkle_root(leaves)]
        };
    }
    let k = largest_power_of_two_less_than(leaves.len());
    if m <= k {
        let mut proof = subproof(m, &leaves[..k], complete);
        proof.push(merkle_root(&leaves[k..]));
        proof
    } else {
        let mut proof = subproof(m - k, &leaves[k..], false);
        proof.push(merkle_root(&leaves[..k]));
        proof
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The Certificate Transparency test corpus (8 leaves) and its published
    /// tree heads for sizes 1..=8. Cross-checked against an independent
    /// implementation written directly from the RFC 9162 recursion.
    const CT_LEAVES: [&str; 8] = [
        "",
        "00",
        "10",
        "2021",
        "3031",
        "40414243",
        "5051525354555657",
        "606162636465666768696a6b6c6d6e6f",
    ];
    const CT_ROOTS: [&str; 8] = [
        "6e340b9cffb37a989ca544e6bb780a2c78901d3fb33738768511a30617afa01d",
        "fac54203e7cc696cf0dfcb42c92a1d9dbaf70ad9e621f4bd8d98662f00e3c125",
        "aeb6bcfe274b70a14fb067a5e5578264db0fa9b51af5e0ba159158f329e06e77",
        "d37ee418976dd95753c1c73862b9398fa2a2cf9b4ff0fdfe8b30cd95209614b7",
        "4e3bbb1f7b478dcfe71fb631631519a3bca12c9aefca1612bfce4c13a86264d4",
        "76e67dadbcdf1e10e1b74ddc608abd2f98dfb16fbce75277b5232a127f2087ef",
        "ddb89be403809e325750d3d263cd78929c2942b7942a34b77e122c9594a74c8c",
        "5dc9da79a70659a9ad559cb701ded9a2ab9d823aad2f4960cfe370eff4604328",
    ];

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    fn ct_leaves() -> Vec<[u8; 32]> {
        CT_LEAVES
            .iter()
            .map(|s| leaf_hash_bytes(&decode(s)))
            .collect()
    }

    fn decode(s: &str) -> Vec<u8> {
        (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
            .collect()
    }

    #[test]
    fn roots_match_the_ct_test_corpus() {
        let leaves = ct_leaves();
        for (n, expected) in CT_ROOTS.iter().enumerate() {
            assert_eq!(
                hex(&merkle_root(&leaves[..=n])),
                *expected,
                "size {}",
                n + 1
            );
        }
    }

    #[test]
    fn empty_tree_hashes_the_empty_string() {
        assert_eq!(
            hex(&merkle_root(&[])),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn every_inclusion_proof_verifies_and_tampered_ones_do_not() {
        let leaves = ct_leaves();
        for n in 1..=leaves.len() {
            let root = merkle_root(&leaves[..n]);
            for (seq, leaf) in leaves[..n].iter().enumerate() {
                let proof = inclusion_proof(&leaves[..n], seq as u64).unwrap();
                assert!(
                    verify_inclusion(leaf, seq as u64, n as u64, &proof, &root),
                    "size {n} seq {seq}"
                );
                // Wrong index, wrong leaf and a flipped proof element must fail.
                if n > 1 {
                    let other = (seq + 1) % n;
                    assert!(!verify_inclusion(
                        leaf,
                        other as u64,
                        n as u64,
                        &proof,
                        &root
                    ));
                }
                let mut bad_leaf = *leaf;
                bad_leaf[0] ^= 1;
                assert!(!verify_inclusion(
                    &bad_leaf, seq as u64, n as u64, &proof, &root
                ));
                if let Some(first) = proof.first() {
                    let mut bad = proof.clone();
                    bad[0][0] ^= first[0] ^ 0xff;
                    assert!(!verify_inclusion(leaf, seq as u64, n as u64, &bad, &root));
                }
            }
        }
        assert!(inclusion_proof(&leaves, 8).is_none());
    }

    #[test]
    fn every_consistency_proof_verifies_and_rewrites_are_detected() {
        let leaves = ct_leaves();
        for old in 1..=leaves.len() {
            for new in old..=leaves.len() {
                let old_root = merkle_root(&leaves[..old]);
                let new_root = merkle_root(&leaves[..new]);
                let proof = consistency_proof(&leaves, old as u64, new as u64).unwrap();
                assert!(
                    verify_consistency(old as u64, &old_root, new as u64, &new_root, &proof),
                    "old {old} new {new}"
                );
            }
        }
        // A rewritten log of the same size produces a different root: the
        // anchored checkpoint no longer verifies.
        let mut rewritten = leaves.clone();
        rewritten[2] = leaf_hash_bytes(b"rewritten");
        assert!(!verify_consistency(
            3,
            &merkle_root(&leaves[..3]),
            8,
            &merkle_root(&rewritten),
            &consistency_proof(&leaves, 3, 8).unwrap()
        ));
    }

    #[test]
    fn a_zero_size_checkpoint_precedes_any_tree() {
        let empty = merkle_root(&[]);
        let leaves = ct_leaves();
        let root = merkle_root(&leaves);
        assert!(verify_consistency(0, &empty, 8, &root, &[]));
        assert_eq!(consistency_proof(&leaves, 0, 8), Some(Vec::new()));
        // The size-zero checkpoint must carry the canonical empty root.
        assert!(!verify_consistency(0, &root, 8, &root, &[]));
    }

    #[test]
    fn leaf_hash_rejects_floats() {
        assert!(leaf_hash(&serde_json::json!({"a": 1.5})).is_err());
        assert!(leaf_hash(&serde_json::json!({"a": 1})).is_ok());
    }

    /// A `seq` outside the tree must be refused even when the path walk would
    /// otherwise rebuild the supplied root (this pins the range check itself,
    /// which a walk-only test can never reach).
    #[test]
    fn an_out_of_range_sequence_is_refused_before_the_path_walk() {
        let leaves = ct_leaves();
        let leaf = leaves[1];
        let proof = inclusion_proof(&leaves[..2], 1).unwrap();
        // seq == tree_size with this proof rebuilds exactly `crafted`.
        let crafted = node_hash(&leaf, &proof[0]);
        assert!(!verify_inclusion(&leaf, 2, 2, &proof, &crafted));
    }

    #[test]
    fn consistency_proof_refuses_impossible_sizes() {
        let leaves = ct_leaves();
        assert_eq!(consistency_proof(&leaves, 2, 1), None);
        assert_eq!(consistency_proof(&leaves[..1], 1, 2), None);
    }

    #[test]
    fn an_equal_size_checkpoint_needs_an_empty_proof_and_the_same_root() {
        let leaves = ct_leaves();
        let root = merkle_root(&leaves[..3]);
        let other = merkle_root(&leaves[..4]);
        assert!(verify_consistency(3, &root, 3, &root, &[]));
        assert!(!verify_consistency(3, &root, 3, &root, &[other]));
        assert!(!verify_consistency(3, &root, 3, &other, &[]));
    }

    /// A proof longer than the tree requires must be refused: extra elements
    /// may not be folded in after the accumulator is already exhausted.
    #[test]
    fn a_trailing_proof_element_after_the_tree_is_exhausted_is_refused() {
        let old_root = merkle_root(&ct_leaves()[..2]);
        let p1 = merkle_root(&ct_leaves()[2..4]);
        let p2 = leaf_hash_bytes(b"extra");
        let new_root = node_hash(&node_hash(&old_root, &p1), &p2);
        assert!(!verify_consistency(2, &old_root, 4, &new_root, &[p1, p2]));
    }

    /// Every single-element corruption of a consistency proof must be
    /// refused: no subset of the path may still satisfy verification.
    #[test]
    fn every_tampered_consistency_proof_is_detected() {
        let leaves = ct_leaves();
        for new_size in 1..=8usize {
            for old_size in 1..=new_size {
                let (old, new) = (old_size as u64, new_size as u64);
                let Some(proof) = consistency_proof(&leaves[..new_size], old, new) else {
                    continue;
                };
                if proof.is_empty() {
                    continue;
                }
                let old_root = merkle_root(&leaves[..old_size]);
                let new_root = merkle_root(&leaves[..new_size]);
                assert!(verify_consistency(old, &old_root, new, &new_root, &proof));
                for i in 0..proof.len() {
                    let mut tampered = proof.clone();
                    tampered[i][0] ^= 1;
                    assert!(
                        !verify_consistency(old, &old_root, new, &new_root, &tampered),
                        "tampered consistency proof element {i} verified for old={old} new={new}"
                    );
                }
            }
        }
    }

    #[test]
    fn merkle_root_parallel_matches_sequential_across_boundaries() {
        for &n in &[0usize, 1, 2, 1023, 1024, 1025, 2048, 3000, 4097] {
            let leaves: Vec<[u8; 32]> = (0..n).map(|i| leaf_hash_bytes(&i.to_le_bytes())).collect();
            assert_eq!(
                merkle_root_parallel(&leaves),
                merkle_root(&leaves),
                "parallel merkle root mismatch for n={n}"
            );
        }
    }
}
