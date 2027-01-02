use nx_evidence_export::merkle::*;
use proptest::prelude::*;

#[test]
fn empty_root_is_sha256_of_empty() {
    assert_eq!(
        hex(&empty_root()),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
}

#[test]
fn three_leaves_not_pairwise() {
    // Explicit C1 regression: RFC 9162 split(3) = 2, so MTH = H(01 || MTH(d0,d1) || d2),
    // NOT H(01 || H(01 || d0 || d1) || H(00 || d2)).
    let leaves = vec![leaf_hash(b"alpha"), leaf_hash(b"beta"), leaf_hash(b"gamma")];
    let expected = node_hash(&node_hash(&leaves[0], &leaves[1]), &leaves[2]);
    let naive_pairwise = node_hash(&node_hash(&leaves[0], &leaves[1]), &leaf_hash(&leaves[2]));
    assert_eq!(split(3), 2);
    assert_eq!(mth(&leaves), expected);
    assert_ne!(mth(&leaves), naive_pairwise);

    // Inclusion paths for all three leaves verify against the RFC root.
    let r = mth(&leaves);
    for (i, l) in leaves.iter().enumerate() {
        let path = audit_path(i, &leaves);
        assert!(verify_inclusion(l, i, leaves.len(), &path, &r));
        assert!(!verify_inclusion(
            l,
            i,
            leaves.len(),
            &path,
            &naive_pairwise
        ));
    }
}

proptest! {
    /// For every tree size and leaf index the inclusion path verifies, and
    /// flipping any bit of any sibling in the path invalidates it.
    #[test]
    fn inclusion_sound_and_complete(
        data in prop::collection::vec(prop::collection::vec(any::<u8>(), 1..40), 1..70),
        bit in 0u32..8,
        which in any::<usize>()
    ) {
        let ls: Vec<Hash> = data.iter().map(|d| leaf_hash(d)).collect();
        let r = mth(&ls);
        for i in 0..ls.len() {
            let p = audit_path(i, &ls);
            prop_assert!(verify_inclusion(&ls[i], i, ls.len(), &p, &r), "n={} i={}", ls.len(), i);
            if !p.is_empty() {
                let mut bad = p.clone();
                let j = which % bad.len();
                bad[j][0] ^= 1 << bit;
                prop_assert!(!verify_inclusion(&ls[i], i, ls.len(), &bad, &r));
            }
        }
    }

    /// RFC 9162 split is the largest power of two strictly below n.
    #[test]
    fn split_is_largest_power_of_two_below(n in 2usize..200) {
        let k = split(n);
        prop_assert!(k >= 1 && k < n && k * 2 >= n);
        prop_assert!(k.is_power_of_two());
    }
}
