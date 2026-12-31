//! Zero-dependency Welch's t-test timing harness (dudect-style) for I9
//! (`nx_crypto_ct::ct_eq`). Keeps `nx-crypto-ct` library strictly `#![no_std]`.
//!
//! Run in release mode:
//!   cargo run --release --offline -p nx-crypto-ct --example dudect_ct_eq

use std::hint::black_box;
use std::time::Instant;

use nx_crypto_ct::ct_eq;

const SAMPLES: usize = 50_000;
const INNER_ITERS: usize = 64;

fn measure_class(a: &[u8; 32], b: &[u8; 32]) -> f64 {
    let start = Instant::now();
    for _ in 0..INNER_ITERS {
        black_box(ct_eq(black_box(a), black_box(b)));
    }
    start.elapsed().as_nanos() as f64
}

fn welch_t(xs: &[f64], ys: &[f64]) -> f64 {
    let n1 = xs.len() as f64;
    let n2 = ys.len() as f64;
    let m1 = xs.iter().sum::<f64>() / n1;
    let m2 = ys.iter().sum::<f64>() / n2;
    let v1 = xs.iter().map(|v| (v - m1).powi(2)).sum::<f64>() / (n1 - 1.0);
    let v2 = ys.iter().map(|v| (v - m2).powi(2)).sum::<f64>() / (n2 - 1.0);
    let denom = (v1 / n1 + v2 / n2).sqrt();
    if denom == 0.0 {
        0.0
    } else {
        (m1 - m2) / denom
    }
}

fn main() {
    let a = [0xAAu8; 32];
    let equal = [0xAAu8; 32];
    let mut early = [0xAAu8; 32];
    early[0] = 0x55;

    let mut t_eq = Vec::with_capacity(SAMPLES);
    let mut t_early = Vec::with_capacity(SAMPLES);
    for i in 0..SAMPLES {
        // Interleave classes to cancel CPU frequency drift.
        if i % 2 == 0 {
            t_eq.push(measure_class(&a, &equal));
            t_early.push(measure_class(&a, &early));
        } else {
            t_early.push(measure_class(&a, &early));
            t_eq.push(measure_class(&a, &equal));
        }
    }
    let t = welch_t(&t_eq, &t_early);
    println!("dudect ct_eq Welch |t| = {:.4} (samples={SAMPLES})", t.abs());
}
