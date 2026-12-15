# Release Gate Checklist

## Pre-release requirements

- [ ] `cargo test --workspace` passes
- [ ] `cargo clippy --all-targets -- -D warnings` is clean
- [ ] `cargo fmt --check` passes
- [ ] `cargo run -p xtask -- arch` passes (architecture gates)
- [ ] `cargo run -p xtask -- tck --agent <binary>` passes (TCK lanes A/B/C)
- [ ] `python scripts/verify_acp_vectors.py` verifies 18/18 vectors
- [ ] Kani proofs verified (CI-only, compile-gated on OpenCode)
- [ ] Proptest properties pass (CUSUM/EWMA/canonicalization)

## Binary linkage (P2-09)

- [ ] `nexus-sentinel` does not link `nexus-browser`, `nexus-network`, or `nexus-secrets`
- [ ] `nexus-gateway` may link network/secrets by design (dashboard functionality)

## No-std proof

- [ ] `nx-crypto-ct` compiles as `#![no_std]` + `alloc`
- [ ] `nx-assurance` compiles as `#![no_std]` + `alloc`
- [ ] No `std::` references in production code of either crate

## Tier honesty

- [ ] No adapter reports a tier above its real mechanism
- [ ] Absent mechanisms report `T0` and fail closed
- [ ] Kill override requires verified Ed25519 signature
- [ ] Quorum requires k distinct valid signatures (k-of-n aggregation)
