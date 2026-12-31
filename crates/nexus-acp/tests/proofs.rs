// SPDX-License-Identifier: Apache-2.0
//! Bounded model checking harnesses (Kani) + unit test equivalents.

use nexus_acp::domain::{AmountMin, DecisionOption, IdemClass, NonEmptyOptions, StrictToolKind};

#[test]
fn non_empty_options_first_is_total() {
    let opts = NonEmptyOptions::parse(vec![DecisionOption {
        id: "allow-once".to_string(),
        kind: "allow_once",
    }])
    .expect("non-empty");
    assert_eq!(opts.first().id, "allow-once");
    assert!(NonEmptyOptions::parse(vec![]).is_err());
}

#[test]
fn amount_min_rejects_excess_decimals() {
    assert!(AmountMin::parse(10_000, 6).is_ok());
    assert!(AmountMin::parse(10_000, 19).is_err());
}

#[test]
fn known_tool_kinds_never_fall_through() {
    for k in [
        "read",
        "edit",
        "delete",
        "move",
        "search",
        "execute",
        "think",
        "fetch",
        "switch_mode",
        "other",
    ] {
        assert_ne!(StrictToolKind::parse(k), StrictToolKind::Extension);
    }
    assert_eq!(StrictToolKind::Read.idem_class(), IdemClass::ReadOnly);
    assert_eq!(StrictToolKind::Execute.idem_class(), IdemClass::NonIdem);
}

#[test]
fn i2_merkle_inclusion_and_single_bit_tamper_rejected() {
    use nexus_acp::merkle::{inclusion_proof, leaf_hash_bytes, merkle_root, verify_inclusion};
    let leaves: Vec<[u8; 32]> = (0..4u8).map(|i| leaf_hash_bytes(&[i])).collect();
    let root = merkle_root(&leaves);
    for idx in 0..leaves.len() {
        let proof = inclusion_proof(&leaves, idx as u64).expect("valid proof");
        assert!(verify_inclusion(
            &leaves[idx],
            idx as u64,
            leaves.len() as u64,
            &proof,
            &root,
        ));
        let mut bad_leaf = leaves[idx];
        bad_leaf[0] ^= 0x01;
        assert!(!verify_inclusion(
            &bad_leaf,
            idx as u64,
            leaves.len() as u64,
            &proof,
            &root,
        ));
    }
}

#[test]
fn i2_merkle_root_parallel_matches_sequential() {
    use nexus_acp::merkle::{leaf_hash_bytes, merkle_root, merkle_root_parallel};
    for count in [0usize, 1, 2, 3, 4, 17] {
        let leaves: Vec<[u8; 32]> = (0..count).map(|i| leaf_hash_bytes(&i.to_le_bytes())).collect();
        assert_eq!(merkle_root(&leaves), merkle_root_parallel(&leaves));
    }
}

#[cfg(kani)]
mod kani_proofs {
    use super::*;

    #[kani::proof]
    fn kani_amount_min_decimals_bounded() {
        let u: u64 = kani::any();
        let d: u8 = kani::any();
        if let Ok(a) = AmountMin::parse(u, d) {
            kani::assert(a.decimals() <= 18, "decimals must be <= 18");
        }
    }

    #[kani::proof]
    fn kani_i2_merkle_single_bit_flip_detected() {
        use nexus_acp::merkle::{inclusion_proof, leaf_hash_bytes, merkle_root, verify_inclusion};
        let b0: u8 = kani::any();
        let b1: u8 = kani::any();
        let leaves = [leaf_hash_bytes(&[b0]), leaf_hash_bytes(&[b1])];
        let root = merkle_root(&leaves);
        let proof = inclusion_proof(&leaves, 0).unwrap();
        kani::assert(
            verify_inclusion(&leaves[0], 0, 2, &proof, &root),
            "valid proof must verify",
        );
        let mut tampered = leaves[0];
        tampered[0] ^= 0x01;
        kani::assert(
            !verify_inclusion(&tampered, 0, 2, &proof, &root),
            "1-bit flip must fail",
        );
    }
}
