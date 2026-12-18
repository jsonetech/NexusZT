//! Timing check for `nx_crypto_ct::ct_eq`.
//!
//! Lives in `tests/` (a std-enabled crate) because the library under test is
//! `no_std` by contract. Timing assertions are inherently noisy, so this test
//! is `#[ignore]`d: run it manually on an idle machine with
//! `cargo test -p nx-crypto-ct --test ct_timing -- --ignored`.

use std::time::{Duration, Instant};

use nx_crypto_ct::ct_eq;

fn time_mismatches(reference: &[u8; 64], probe: &[u8; 64]) -> Duration {
    // Warm up first so the measurement is not dominated by cold code.
    for _ in 0..10_000 {
        std::hint::black_box(ct_eq(reference, probe));
    }
    let start = Instant::now();
    for _ in 0..1_000_000 {
        std::hint::black_box(ct_eq(reference, probe));
    }
    start.elapsed()
}

#[test]
#[ignore = "timing test: run manually on an idle machine"]
fn ct_eq_time_does_not_depend_on_the_mismatch_position() {
    let reference = [0x5au8; 64];
    let mut first = reference;
    first[0] ^= 0xff;
    let mut last = reference;
    last[63] ^= 0xff;

    let t_first = time_mismatches(&reference, &first);
    let t_last = time_mismatches(&reference, &last);
    let ratio = t_first.as_secs_f64() / t_last.as_secs_f64().max(f64::MIN_POSITIVE);

    // A short-circuiting comparison makes the first-byte mismatch much faster;
    // allow a generous band for scheduler and CPU-frequency noise.
    assert!(
        (0.5..=2.0).contains(&ratio),
        "first-byte {t_first:?} vs last-byte {t_last:?} mismatch (ratio {ratio})"
    );
}
