//! Derived evaluation for `nx_platform`: extreme pressure on the platform
//! enforcement surface (sandbox E2 and posture probe). Adversarial
//! counterpart to the native `degradation.rs` test (Anexo C, Fase 4).
//!
//! Uses only the public API: `ProtocolEnforcer.probe()` and
//! `detect_nested_host()`.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use nx_assurance::spi::EnforcementPort;
use nx_platform::{detect_nested_host, ProtocolEnforcer};

#[test]
fn probe_stays_t0_under_extreme_pressure() {
    // Under extreme concurrent pressure the posture probe must not inflate:
    // no policy engine is wired, so `enforce` stays T0.
    let enforcer = ProtocolEnforcer;
    let hits = AtomicUsize::new(0);
    let handles: Vec<_> = (0..64)
        .map(|_| {
            let e = ProtocolEnforcer;
            let h = AtomicUsize::new(0);
            thread::spawn(move || {
                for _ in 0..1_000 {
                    if e.probe().is_ok() {
                        h.fetch_add(1, Ordering::Relaxed);
                    }
                }
                h
            })
        })
        .collect();
    let mut total_ok = 0usize;
    for h in handles {
        total_ok += h.join().unwrap().load(Ordering::Relaxed);
    }
    hits.store(total_ok, Ordering::Relaxed);
    // Every probe must succeed (no panics, no errors) and report T0.
    assert_eq!(hits.load(Ordering::Relaxed), 64_000);
    assert_eq!(enforcer.probe().unwrap(), nx_assurance::spi::Tier::T0);
}

#[test]
fn nested_host_detection_is_deterministic() {
    // `detect_nested_host()` must return a stable bool under repeated calls
    // and under concurrent pressure: never panic, never change mid-process.
    let first = detect_nested_host();
    for _ in 0..10_000 {
        assert_eq!(
            detect_nested_host(),
            first,
            "nested-host flag must be stable"
        );
    }
    let handles: Vec<_> = (0..32)
        .map(|_| {
            thread::spawn(move || {
                for _ in 0..1_000 {
                    assert_eq!(detect_nested_host(), first);
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
}
