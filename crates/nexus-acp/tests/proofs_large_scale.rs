// SPDX-License-Identifier: Apache-2.0
//! Large-scale (100,000-leaf) RFC 9162 Merkle tree verification tests.
//!
//! Covers:
//! - exact equivalence between `merkle_root_parallel` and `merkle_root`
//! - inclusion proofs at boundary and interior indices (plus tamper rejection)
//! - consistency proofs across power-of-two checkpoints (plus tamper rejection)

use nexus_acp::merkle::{
    consistency_proof, inclusion_proof, leaf_hash_bytes, merkle_root, merkle_root_parallel,
    verify_consistency, verify_inclusion,
};

const TREE_SIZE: usize = 100_000;

fn build_leaves(count: usize) -> Vec<[u8; 32]> {
    (0..count)
        .map(|i| leaf_hash_bytes(&(i as u64).to_le_bytes()))
        .collect()
}

#[test]
fn merkle_100k_parallel_matches_sequential_and_verifies_inclusions() {
    let leaves = build_leaves(TREE_SIZE);
    let root_seq = merkle_root(&leaves);
    let root_par = merkle_root_parallel(&leaves);
    assert_eq!(
        root_par, root_seq,
        "parallel root must equal sequential root"
    );

    let sample_indices: [u64; 10] = [
        0,
        1,
        1_023,
        1_024,
        32_767,
        32_768,
        50_000,
        65_535,
        65_536,
        (TREE_SIZE - 1) as u64,
    ];

    for seq in sample_indices {
        let idx = seq as usize;
        let proof = inclusion_proof(&leaves, seq).expect("inclusion proof must exist");
        assert!(
            verify_inclusion(&leaves[idx], seq, TREE_SIZE as u64, &proof, &root_par),
            "valid inclusion proof failed for seq={seq}"
        );

        // Tampered leaf must fail.
        let mut bad_leaf = leaves[idx];
        bad_leaf[0] ^= 0x01;
        assert!(
            !verify_inclusion(&bad_leaf, seq, TREE_SIZE as u64, &proof, &root_par),
            "tampered leaf passed for seq={seq}"
        );

        // Tampered proof node must fail.
        let mut bad_proof = proof.clone();
        bad_proof[0][0] ^= 0x80;
        assert!(
            !verify_inclusion(&leaves[idx], seq, TREE_SIZE as u64, &bad_proof, &root_par),
            "tampered proof passed for seq={seq}"
        );

        // Wrong index must fail.
        let wrong_seq = if seq == 0 { 1 } else { seq - 1 };
        assert!(
            !verify_inclusion(&leaves[idx], wrong_seq, TREE_SIZE as u64, &proof, &root_par),
            "wrong seq passed for seq={seq}"
        );

        // Truncated proof must fail.
        assert!(
            !verify_inclusion(
                &leaves[idx],
                seq,
                TREE_SIZE as u64,
                &proof[..proof.len() - 1],
                &root_par
            ),
            "truncated proof passed for seq={seq}"
        );
    }

    // Out-of-range sequence must return None.
    assert!(inclusion_proof(&leaves, TREE_SIZE as u64).is_none());
}

#[test]
fn merkle_100k_consistency_proofs_and_tamper_rejection() {
    let leaves = build_leaves(TREE_SIZE);
    let new_root = merkle_root_parallel(&leaves);

    for &old_size in &[1_024usize, 32_768, 65_536] {
        let old_root = merkle_root_parallel(&leaves[..old_size]);
        let proof = consistency_proof(&leaves, old_size as u64, TREE_SIZE as u64)
            .expect("consistency proof must exist");
        assert!(
            verify_consistency(
                old_size as u64,
                &old_root,
                TREE_SIZE as u64,
                &new_root,
                &proof
            ),
            "consistency proof failed for old_size={old_size}"
        );

        // Tampered proof element must fail.
        let mut bad_proof = proof.clone();
        bad_proof[0][0] ^= 0xFF;
        assert!(
            !verify_consistency(
                old_size as u64,
                &old_root,
                TREE_SIZE as u64,
                &new_root,
                &bad_proof
            ),
            "tampered consistency proof passed for old_size={old_size}"
        );

        // Tampered old root must fail.
        let mut bad_old = old_root;
        bad_old[31] ^= 0x01;
        assert!(
            !verify_consistency(
                old_size as u64,
                &bad_old,
                TREE_SIZE as u64,
                &new_root,
                &proof
            ),
            "tampered old_root passed for old_size={old_size}"
        );
    }
}
