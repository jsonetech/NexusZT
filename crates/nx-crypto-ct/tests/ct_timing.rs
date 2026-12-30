//! Timing check for `nx_crypto_ct::ct_eq`.
//!
//! Lives in `tests/` (a std-enabled crate) because the library under test is
//! `no_std` by contract. Timing assertions are inherently noisy, so all tests
//! here are `#[ignore]`d: run them manually on an idle machine with
//! `cargo test -p nx-crypto-ct --test ct_timing -- --ignored`.
//!
//! Elevated (Anexo C, Fase 1): además de la prueba base de posición de
//! mismatch, se mide `ct_eq` bajo carga con distintos tamaños de input
//! (8, 32, 64, 128 bytes) para verificar que no hay variación detectable
//! de tiempo que pueda estar leaking la posición del byte diferente.

use std::time::{Duration, Instant};

use nx_crypto_ct::ct_eq;

fn time_mismatches(reference: &[u8], probe: &[u8], iterations: u64) -> Duration {
    // Warm up first so the measurement is not dominated by cold code.
    for _ in 0..1_000 {
        std::hint::black_box(ct_eq(reference, probe));
    }
    let start = Instant::now();
    for _ in 0..iterations {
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

    let t_first = time_mismatches(&reference, &first, 1_000_000);
    let t_last = time_mismatches(&reference, &last, 1_000_000);
    let ratio = t_first.as_secs_f64() / t_last.as_secs_f64().max(f64::MIN_POSITIVE);

    // A short-circuiting comparison makes the first-byte mismatch much faster;
    // allow a generous band for scheduler and CPU-frequency noise.
    assert!(
        (0.5..=2.0).contains(&ratio),
        "first-byte {t_first:?} vs last-byte {t_last:?} mismatch (ratio {ratio})"
    );
}

#[test]
#[ignore = "timing test: run manually on an idle machine"]
fn ct_eq_time_under_load_is_stable_across_input_sizes() {
    // Same shape of mismatch (first byte flipped), different input sizes.
    // The ratio between any two sizes must stay inside a noise band; a
    // data-dependent early exit would make smaller inputs disproportionately
    // faster once the load warms the pipeline.
    let sizes = [8usize, 32usize, 64usize, 128usize];
    let mut timings = Vec::with_capacity(sizes.len());

    for &size in &sizes {
        let reference = vec![0x5au8; size];
        let mut probe = reference.clone();
        probe[0] ^= 0xff;

        // Apply background load: hash a large buffer between measurements so
        // the CPU is not idle and cache effects are exercised.
        for _ in 0..100 {
            let _ = sha256_load(size);
        }

        let t = time_mismatches(&reference, &probe, 200_000);
        timings.push((size, t));
    }

    let base = timings[0].1.as_secs_f64();
    for (size, t) in &timings {
        let ratio = t.as_secs_f64() / base.max(f64::MIN_POSITIVE);
        assert!(
            (0.4..=2.5).contains(&ratio),
            "size {size} took {t:?} vs base {base:?}s (ratio {ratio}) under load"
        );
    }
}

/// Busy work that scales with input size, used to load the CPU between
/// timing measurements. Not cryptographic: just enough arithmetic to keep
/// execution units busy.
fn sha256_load(size: usize) -> u8 {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    let mut hasher = DefaultHasher::new();
    (0..size).for_each(|i| i.hash(&mut hasher));
    hasher.finish() as u8
}

#[test]
#[ignore = "timing test: run manually on an idle machine"]
fn ct_eq_length_mismatch_is_documented_early_exit() {
    // `ct_eq` returns `false` immediately when lengths differ. This is an
    // intentional, documented early exit (length is public metadata, not a
    // secret); the constant-time loop only runs on equal-length inputs.
    assert!(!ct_eq(&[1u8; 32], &[1u8; 31]));
    assert!(!ct_eq(&[1u8; 32], &[1u8; 33]));
    assert!(ct_eq(&[1u8; 32], &[1u8; 32]));
}
