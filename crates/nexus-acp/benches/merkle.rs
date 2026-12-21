//! Benchmarks for the Merkle log and the crypto-agility policy check.
//!
//! Run with `cargo bench -p nexus-acp`; the numbers are only meaningful
//! comparative to each other (a debug-free release profile with
//! `codegen-units = 1` would be even more stable, but the defaults suffice to
//! catch an accidental complexity regression).

use std::hint::black_box;

use criterion::{criterion_group, criterion_main, Criterion};
use nexus_acp::merkle::{inclusion_proof, leaf_hash_bytes, merkle_root, verify_inclusion};
use nexus_acp::verify_policy::{
    verify_with_mode, AlgorithmId, CheckpointV2, SignatureSlot, VerifyMode, VerifyPolicy,
};

fn leaves(count: u32) -> Vec<[u8; 32]> {
    (0..count)
        .map(|i| leaf_hash_bytes(&i.to_be_bytes()))
        .collect()
}

fn merkle(c: &mut Criterion) {
    let leaves = leaves(1024);
    let root = merkle_root(&leaves);
    let proof = inclusion_proof(&leaves, 512).expect("index in range");

    c.bench_function("merkle_root/1024_leaves", |b| {
        b.iter(|| merkle_root(black_box(&leaves)))
    });

    c.bench_function("verify_inclusion/1024_leaves", |b| {
        b.iter(|| {
            verify_inclusion(
                black_box(&leaves[512]),
                black_box(512),
                black_box(1024),
                black_box(&proof),
                black_box(&root),
            )
        })
    });

    let checkpoint = CheckpointV2 {
        tree_size: 1024,
        root,
        signatures: vec![SignatureSlot {
            alg: AlgorithmId::Ed25519.code(),
            key_id: [7u8; 32],
            signed_at: 0,
            bytes: vec![9u8; 64],
        }],
    };
    let policy = VerifyPolicy {
        version: 1,
        trusted_algs: vec![AlgorithmId::Ed25519],
        min_signatures: 1,
    };
    c.bench_function("verify_with_mode/enforce_1_slot", |b| {
        b.iter(|| {
            verify_with_mode(
                black_box(&checkpoint),
                black_box(&policy),
                VerifyMode::Enforce,
            )
        })
    });
}

criterion_group!(merkle_benches, merkle);
criterion_main!(merkle_benches);
