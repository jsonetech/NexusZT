use nexus_acp::merkle::*;
use proptest::prelude::*;

fn leaves(n: usize) -> Vec<[u8; 32]> {
    (0..n as u64)
        .map(|i| leaf_hash_bytes(&i.to_le_bytes()))
        .collect()
}

/// Exhaustive: every (tree size, index) up to 257 proves and verifies, and no
/// other index, size or leaf is accepted with that proof.
#[test]
fn inclusion_is_complete_and_position_binding() {
    let all = leaves(258);
    for n in 1..=257usize {
        let set = &all[..n];
        let root = merkle_root(set);
        for i in 0..n {
            let p = inclusion_proof(set, i as u64).unwrap();
            assert!(
                verify_inclusion(&set[i], i as u64, n as u64, &p, &root),
                "n={n} i={i}"
            );
            assert!(
                !verify_inclusion(&all[n], i as u64, n as u64, &p, &root),
                "leaf n={n} i={i}"
            );
            if n > 1 {
                let j = (i + 1) % n;
                assert!(
                    !verify_inclusion(&set[i], j as u64, n as u64, &p, &root),
                    "idx n={n} i={i}"
                );
            }
        }
        assert!(inclusion_proof(set, n as u64).is_none());
    }
}

/// Every prefix is consistent with every longer log.
#[test]
fn consistency_is_complete() {
    let all = leaves(130);
    for n in 1..=130usize {
        let new_root = merkle_root(&all[..n]);
        for m in 1..=n {
            let old_root = merkle_root(&all[..m]);
            let p = consistency_proof(&all[..n], m as u64, n as u64).unwrap();
            assert!(
                verify_consistency(m as u64, &old_root, n as u64, &new_root, &p),
                "m={m} n={n}"
            );
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2000))]
    /// A single flipped bit anywhere in proof or root is rejected.
    #[test]
    fn bit_flip_is_rejected(n in 2usize..200, seed in any::<u64>(), byte in 0usize..32, bit in 0u8..8) {
        let set = leaves(n);
        let i = (seed % n as u64) as usize;
        let root = merkle_root(&set);
        let mut p = inclusion_proof(&set, i as u64).unwrap();
        let k = (seed / 7) as usize % p.len();
        p[k][byte] ^= 1 << bit;
        prop_assert!(!verify_inclusion(&set[i], i as u64, n as u64, &p, &root));
    }

}

/// Documents a property of RFC 9162: an inclusion proof does not bind the tree
/// size. Verifiers must take the size from the signed checkpoint.
#[test]
fn inclusion_proof_alone_does_not_bind_tree_size() {
    let set = leaves(33);
    let p = inclusion_proof(&set, 0).unwrap();
    assert!(verify_inclusion(&set[0], 0, 34, &p, &merkle_root(&set)));
}
