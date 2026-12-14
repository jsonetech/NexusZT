# BINSEC Constant-Time Verification Report

- **Tool**: `binsec 0.11.3` (Kali Linux WSL2, `bitwuzla-cxx 0.9.1`, `unisim_archisec 0.0.14`)
- **Target Crate**: `nx-crypto-ct` (`#![no_std]`, `#![forbid(unsafe_code)]`, zero `build.rs` verified by `xtask arch`)
- **Build**: `cargo build --release -p nx-crypto-ct` (`x86_64-unknown-linux-gnu`)

## Scope & Declared Gap
- **Covered by BINSEC**: `nx-crypto-ct` (`ct_eq`, `SecretKeyBytes` stack zeroization, KAT isolation).
- **Declared Gap**: Upstream `ed25519-dalek` / `curve25519-dalek` uses `build.rs` for backend selection and is outside BINSEC's `no_std`/no-`build.rs` boundary. Compensated via upstream CT design, advisory pinning, and dynamic sampling (`gungraun` / `dudect`).
