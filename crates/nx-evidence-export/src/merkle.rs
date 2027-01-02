//! RFC 9162 section 2.1 Merkle Tree Hash:
//! `MTH({}) = H("")`, `MTH({d}) = H(0x00 || d)`,
//! `MTH(D[n]) = H(0x01 || MTH(D[0:k]) || MTH(D[k:n]))`,
//! where `k` is the largest power of two strictly smaller than `n`.
//!
//! Fix C1: this is NOT pairwise chunking. Pairwise reduction gives a different
//! root whenever `n` is not a power of two (see `three_leaves_not_pairwise`).

use sha2::{Digest, Sha256};

pub type Hash = [u8; 32];

fn h(parts: &[&[u8]]) -> Hash {
    let mut d = Sha256::new();
    for p in parts {
        d.update(p);
    }
    d.finalize().into()
}

pub fn empty_root() -> Hash {
    h(&[b""])
}

pub fn leaf_hash(data: &[u8]) -> Hash {
    h(&[&[0x00], data])
}

pub fn node_hash(l: &Hash, r: &Hash) -> Hash {
    h(&[&[0x01], l, r])
}

/// Largest power of two strictly smaller than `n` (requires `n > 1`).
pub fn split(n: usize) -> usize {
    assert!(n > 1, "split requires n > 1");
    let mut k = 1usize;
    while k.saturating_mul(2) < n {
        k *= 2;
    }
    k
}

/// MTH over already-hashed leaves.
pub fn mth(leaves: &[Hash]) -> Hash {
    match leaves.len() {
        0 => empty_root(),
        1 => leaves[0],
        n => {
            let k = split(n);
            node_hash(&mth(&leaves[..k]), &mth(&leaves[k..]))
        }
    }
}

/// Root over raw data items (applies `leaf_hash` to each).
pub fn root(data: &[Vec<u8>]) -> Hash {
    let leaves: Vec<Hash> = data.iter().map(|d| leaf_hash(d)).collect();
    mth(&leaves)
}

/// `PATH(m, D[n])`: ordered inclusion path, leaf to root.
pub fn audit_path(index: usize, leaves: &[Hash]) -> Vec<Hash> {
    fn rec(i: usize, ls: &[Hash], out: &mut Vec<Hash>) {
        let n = ls.len();
        if n <= 1 {
            return;
        }
        let k = split(n);
        if i < k {
            rec(i, &ls[..k], out);
            out.push(mth(&ls[k..]));
        } else {
            rec(i - k, &ls[k..], out);
            out.push(mth(&ls[..k]));
        }
    }
    assert!(index < leaves.len(), "leaf index out of range");
    let mut out = Vec::new();
    rec(index, leaves, &mut out);
    out
}

/// Verifies an RFC 9162 section 2.1.3.2 inclusion path for `leaf` at `index`
/// in a tree of `size`, matching `ZeroTrust/internal/d2note.VerifyInclusionRFC9162`.
pub fn verify_inclusion(
    leaf: &Hash,
    index: usize,
    size: usize,
    path: &[Hash],
    root: &Hash,
) -> bool {
    if index >= size || size == 0 {
        return false;
    }
    let (mut fn_, mut sn) = (index as u64, (size - 1) as u64);
    let mut r = *leaf;
    for p in path {
        if sn == 0 {
            return false;
        }
        if (fn_ & 1) == 1 || fn_ == sn {
            r = node_hash(p, &r);
            while fn_ != 0 && (fn_ & 1) == 0 {
                fn_ >>= 1;
                sn >>= 1;
            }
        } else {
            r = node_hash(&r, p);
        }
        fn_ >>= 1;
        sn >>= 1;
    }
    sn == 0 && &r == root
}

pub fn hex(b: &[u8]) -> String {
    use std::fmt::Write;
    let mut s = String::with_capacity(b.len() * 2);
    for x in b {
        let _ = write!(s, "{x:02x}");
    }
    s
}
