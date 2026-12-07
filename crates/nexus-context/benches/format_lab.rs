//! Criterion micro-benchmarks for the format lab (F13).
//!
//! These benches time the corpus through the runner under the all-OFF baseline,
//! each wired single pattern, and all-ON, so per-pattern and joint latency can
//! be compared with Criterion's statistics. The corpus is small so the bench
//! completes quickly; run with `cargo bench -p nexus-context --bench format_lab`.
//!
//! The bench is intentionally self-contained and offline.

use std::hint::black_box;

use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion};
use nexus_context::lab::{default_corpus, run, PatternId, ToggleConfig};

fn bench_configurations(c: &mut Criterion) {
    let corpus = default_corpus();

    let mut group = c.benchmark_group("format_lab");

    // Baseline (all OFF).
    group.bench_function("baseline", |b| {
        b.iter(|| run(black_box(&corpus), black_box(ToggleConfig::all_off())))
    });

    // Each wired single pattern.
    for id in PatternId::ALL.into_iter().filter(|id| id.is_wired()) {
        group.bench_with_input(BenchmarkId::new("single", id.code()), &id, |b, id| {
            b.iter(|| run(black_box(&corpus), black_box(ToggleConfig::only(*id))))
        });
    }

    // All ON.
    group.bench_function("all_on", |b| {
        b.iter(|| run(black_box(&corpus), black_box(ToggleConfig::all_on())))
    });

    group.finish();
}

criterion_group!(benches, bench_configurations);
criterion_main!(benches);
