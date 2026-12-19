# CI / Tooling

## CI jobs (`.github/workflows/ci.yml`)

| Job | OS | Purpose |
|---|---|---|
| `fmt` | ubuntu | `cargo fmt --check` |
| `clippy` | ubuntu, windows | `cargo clippy --all-targets -- -D warnings` |
| `test` | ubuntu, windows | `cargo test --workspace` |
| `ui` | ubuntu | `node --test tests/ui/*.test.mjs` + `node scripts/ci/check_wasm_abi.mjs` |
| `wasm` | ubuntu | Fresh WASM build to `target/wasm-check`, bridge test with `NEXUS_WASM_FILE`, ABI check. Comparing against the committed module reports a warning only |
| `deny` | ubuntu | `cargo-deny` bans/sources/licenses check, plus the cryptography inventory (CBOM) comparison against its baseline (`scripts/ci/gen-cbom.mjs`, `diff-cbom.mjs`) |
| `smoke-boot` | ubuntu | Boot the gateway and check `/health` plus bearer protection |
| `mdbook` | ubuntu | `cd book && mdbook build` (skipped if there is no `book.toml`) |
| `docs-sync` | ubuntu | `bash scripts/docs/check-docs-sync.sh` and `bash scripts/docs/render-diagrams.sh --check` |
| `cross-check` | ubuntu | Best-effort cross builds (`x86_64-pc-windows-gnu`, `aarch64-unknown-linux-gnu`); reports honestly and exits 0 |
| `mbx-cache` | ubuntu | `mbx test` with a `cargo test` fallback; `continue-on-error` |
| `packslip-publish` | ubuntu | Tag-only publishing (needs `test` and `clippy`) |
| `communique-release-notes` | ubuntu | Tag-only release notes (needs a provider key; dry-run) |

The macOS matrix row and a dedicated posture-degradation job required by `NEW-DEV-SPEC-00` §8 are not present in `ci.yml` yet. (macOS is covered by `sentinel-ci.yml` below, not by `ci.yml`.)

## Other workflows

| Workflow | Trigger | Purpose |
|---|---|---|
| `sentinel-ci.yml` | Every pull request and push to main | Core-invariant matrix on ubuntu, windows **and macos**: `xtask arch`, the invariant-crate tests (`nx-receipt-format`, `nx-assurance`, `nx-crypto-ct`, `nx-platform`, `nx-runtime`, `nexus-acp`), the `nexus-acp-nexus` lease tests and the `nexus-acp` anchor and Merkle tests, and the frozen ACP vector check (`verify_acp_vectors.py`) |
| `release.yml` | `v*.*.*` tags | `verify-tag` checks the tag against the workspace version, `ci` reuses `ci.yml`, then the Windows release job builds `nexus-gateway.exe`, runs the `authMethods` preflight, and publishes `nexus-gateway-windows-x86_64.zip` with its SHA-256 |
| `nightly-acp.yml` | Daily cron (04:00 UTC) and manual dispatch | Pinned gate on windows-latest (fmt, Clippy, workspace tests, frozen vectors, 3-lane TCK) that blocks on regression, plus a non-blocking tripwire against upstream `main` to surface spec drift |
| `audit.yml` | Daily, and on changes to a manifest, lock file or `deny.toml` | `cargo deny check advisories` for the workspace and for `apps/nexus-desktop` |

## Tooling acceptance

| Tool | Status | Notes |
|---|---|---|
| `log` | Assessed | `tracing` already present; no `log` bridge added (no material improvement, no concrete consumer) |
| `cargo-edit` | Available | `cargo install cargo-edit` recommended for dependency changes |
| `cargo-deny` | Available | `deny.toml` configured; CI uses `cargo-deny-action` v2.1.5 (cargo-deny 0.22.2) |
| `rustdoc` | Available | `RUSTDOCFLAGS="-D warnings" cargo doc`; G7 cleared `nexus-agent` |
| `mdBook` | Installed | v0.5.4; builds `book/` from `book/book.toml` + `book/src/SUMMARY.md` |
| `cross` | Not installed | Not installable in this environment; the CI job reports honestly and exits 0 |
| `rust-analyzer` | Configured | `.rustfmt.toml` uses stable-only options |

## rustfmt configuration

`.rustfmt.toml` uses only stable options (no `unstable_features`), aligned with the pinned toolchain (rustc 1.100.1).
