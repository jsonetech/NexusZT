# CI / Tooling

## CI jobs (.github/workflows/ci.yml)

| Job | OS | Purpose |
|-----|-----|---------|
| fmt | ubuntu, windows | `cargo fmt --check` |
| clippy | ubuntu, windows | `cargo clippy --all-targets -- -D warnings` |
| test | ubuntu, windows | `cargo test --workspace` |
| ui | ubuntu | UI checks |
| wasm | ubuntu | Wasm target |
| deny | ubuntu | `cargo-deny` bans/sources check |
| smoke-boot | ubuntu | Smoke boot test |
| mdbook | ubuntu | `mdbook build` (skip if no book.toml) |
| cross-check | ubuntu | Cross-compilation targets |

## Tooling acceptance

| Tool | Status | Notes |
|------|--------|-------|
| `log` | Assessed | `tracing` already present; no `log` bridge added (no material improvement, no concrete consumer) |
| `cargo-edit` | Available | `cargo install cargo-edit` recommended for dependency changes |
| `cargo-deny` | Available | `deny.toml` configured; run via `cargo deny check` |
| `rustdoc` | Available | `cargo doc -D warnings` per crate; G7 cleared nexus-agent |
| `mdBook` | Installed | v0.5.4; `book/book.toml` + `book/SUMMARY.md` created |
| `cross` | Not installed | Not installable in this environment; CI job reports honestly and exits 0 |
| `rust-analyzer` | Configured | `.rustfmt.toml` created (stable-only options) |

## rustfmt configuration

`.rustfmt.toml` uses only stable options (no `unstable_features`), aligned with the pinned toolchain (rustc 1.100.1).
