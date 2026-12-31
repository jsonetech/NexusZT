// SPDX-License-Identifier: Apache-2.0
//! Criterion benchmark comparing naive linear scan vs Aho-Corasick DFA at 1,000 canaries.

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use nexus_artex_intercept::canary::CanaryScanner;

fn build_fixture(count: usize) -> (Vec<(String, Vec<u8>)>, Vec<u8>) {
    let entries: Vec<(String, Vec<u8>)> = (0..count)
        .map(|i| {
            (
                format!("canary-{i}"),
                format!("SECRET_CANARY_TOKEN_{i:06}_END").into_bytes(),
            )
        })
        .collect();
    let mut haystack = "benign request payload data ".repeat(512).into_bytes();
    haystack.extend_from_slice(b"SECRET_CANARY_TOKEN_000999_END");
    (entries, haystack)
}

fn naive_scan<'a>(entries: &'a [(String, Vec<u8>)], haystack: &[u8]) -> Option<&'a str> {
    for (id, needle) in entries {
        if haystack.windows(needle.len()).any(|w| w == needle.as_slice()) {
            return Some(id.as_str());
        }
    }
    None
}

fn bench_canary_scan(c: &mut Criterion) {
    let (entries, haystack) = build_fixture(1_000);
    let scanner = CanaryScanner::new(&entries).unwrap();

    c.bench_function("canary_scan_aho_corasick_1000", |b| {
        b.iter(|| black_box(scanner.scan_first(black_box(&haystack))))
    });
    c.bench_function("canary_scan_naive_1000", |b| {
        b.iter(|| black_box(naive_scan(black_box(&entries), black_box(&haystack))))
    });
}

criterion_group!(benches, bench_canary_scan);
criterion_main!(benches);
