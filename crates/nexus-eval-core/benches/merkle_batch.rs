// SPDX-License-Identifier: Apache-2.0
//! Criterion benchmark comparing sequential vs `rayon 1.12.0` parallel Merkle leaf hashing.

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use nexus_acp::merkle::{leaf_hash_bytes, merkle_root};
use rayon::prelude::*;

fn bench_merkle_batch(c: &mut Criterion) {
    let leaves_raw: Vec<Vec<u8>> = (0u64..16_384)
        .map(|i| format!("leaf-payload-{i:08}-nexus-zt-eval-merkle").into_bytes())
        .collect();

    c.bench_function("merkle_root_seq_16k", |b| {
        b.iter(|| {
            let hashes: Vec<[u8; 32]> = leaves_raw
                .iter()
                .map(|raw| leaf_hash_bytes(raw))
                .collect();
            black_box(merkle_root(&hashes))
        })
    });

    let pool = rayon::ThreadPoolBuilder::new().build().unwrap();
    c.bench_function("merkle_root_rayon_16k", |b| {
        b.iter(|| {
            pool.install(|| {
                let hashes: Vec<[u8; 32]> = leaves_raw
                    .par_iter()
                    .map(|raw| leaf_hash_bytes(raw))
                    .collect();
                black_box(merkle_root(&hashes))
            })
        })
    });
}

criterion_group!(benches, bench_merkle_batch);
criterion_main!(benches);
