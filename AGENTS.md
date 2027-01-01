# NexusZT agent guide

Rust workspace (edition 2021): root `Cargo.toml` has 58 members — 56 crates under `crates/`, `libs/nx-receipt-format`, `xtask`. `apps/nexus-desktop/` is a **separate** workspace with its own `Cargo.lock`; root `--workspace` commands do not touch it.

## Toolchain & dependencies

- **Pinned to Rust 1.100.1** (`rust-toolchain.toml`, minimal profile, rustfmt + clippy). Do not bump casually — CI pins it and a new compiler can turn the build red on its own.
- **Two coordinated version pins in `Cargo.toml`**: `rusqlite 0.31` (required by `agentscope-durable-sqlite`; two `libsqlite3-sys` versions cannot both link sqlite3) and the RustCrypto ASN.1 set `der 0.7 / spki 0.7 / x509-cert 0.2` next to `cms 0.2` (mixing generations breaks CMS types). See `book/src/security/dependencies.md` before bumping.
- **License gate**: `deny.toml` enforces permissive-only licenses (no AGPL, LicenseRef-Commercial, WTFPL, MPL-2.0). `cargo deny check bans sources` runs on every push; `advisories` runs on manifest/lock changes and daily. `RUSTSEC-2026-0459` is ignored until 2027-03-31 (see `docs/security/dependencies.md`). **Always check `deny.toml` before adding a dependency.**
- **SPDX header**: `nexus-acp`, `nexus-acp-wire`, `nexus-acp-nexus` require `// SPDX-License-Identifier: Apache-2.0` on every source file. `nexus-acp` keeps `forbid(unsafe_code)`.

## Build, test, verify (in order)

1. `cargo fmt --all -- --config newline_style=Windows --check` — `.rustfmt.toml` sets Unix newlines but the checkout is CRLF; without `--config newline_style=Windows` you get repo-wide false diffs. `just fmt`, `just fmt-fix`, and `just ci` do **not** pass it.
2. `cargo clippy --workspace --all-targets --locked -- -D warnings`
3. `cargo test --workspace --locked`
4. `cargo run -p xtask -- arch` — workspace acyclicity, Sentinel linkage, dependency-free `nexus-acp`, library isolation, single-platform crate, BINSEC eligibility, `no_std`. **Do not weaken these boundaries.**
5. `cargo deny check bans sources licenses` — may need network for advisories.

Focused commands:
```
cargo test -p <crate> --locked
cargo clippy -p <crate> --all-targets --locked -- -D warnings
cargo test -p nx-receipt-format -p nx-assurance -p nx-crypto-ct -p nx-platform -p nx-runtime -p nexus-acp
cargo test -p nexus-gateway --test f5_trust_anchoring --locked
```

## Windows specifics

- `.gitattributes` forces LF for `*.sh`, `*.service`, `justfile`, `docs/diagrams/*.puml`. `crates/nexus-gateway/tests/fixtures/` is `-text` (byte-exact signed-token inputs — never convert line endings).
- Shell-based checks need **Git Bash explicitly** (`C:\Program Files\Git\bin\bash.exe`); plain `bash` may resolve to WSL, whose Graphviz differs and would rewrite committed SVGs.
- Tests reading repository files must match content without line endings and trim them — never split on a literal `\n`.

## Generated WASM

`ui/wasm/nexus_context_wasm.wasm` and `ui/wasm/nexus_verify_wasm.wasm` are committed and embedded by the gateway. They are **never rebuilt automatically**. After changing `nexus-context`/`nexus-context-wasm` or `nexus-verify`/`nexus-verify-wasm`, rebuild and commit the affected module:

```sh
rustup target add wasm32-unknown-unknown
bash scripts/build-wasm.sh              # builds context module only; use --out FILE without replacing committed module
cargo build --target wasm32-unknown-unknown --release -p nexus-verify-wasm
cp target/wasm32-unknown-unknown/release/nexus_verify_wasm.wasm ui/wasm/nexus_verify_wasm.wasm
node --test tests/ui/verify-wasm-conformance.test.mjs
```

`bash scripts/build-wasm.sh --check` exits nonzero on mismatch; CI also runs conformance with `NEXUS_VERIFY_WASM_FILE` set. `node scripts/ci/check_wasm_abi.mjs` rejects any imports and requires exact exports.

## Runtime smoke test

```sh
cargo build --locked -p nexus-gateway --bin nexus-gateway
scripts/ci/smoke-boot.sh target/debug/nexus-gateway
cargo run -p nexus-gateway --bin nexus-gateway
```

Smoke boot needs Bash, curl, and an executable binary. It checks both shipped configurations with an empty HOME, public `/health`, and bearer protection on `/admin/arbiter`. The gateway reads `config/nexus-zt.toml` or `NEXUS_ZT_CONFIG`, requires `NEXUS_ZT_TOKEN`, and rejects unknown config keys. `${NAME}` / `${NAME:-default}` env interpolation is recursive (`crates/nexus-core/src/config.rs`); `<NAME>_FILE` secret mounts take precedence over plaintext env vars in `bootstrap.rs::load_seed_hex()`. `GET /readyz` is public: `200` active/single-node, `503` standby. `nexus-gateway` and `nexus-sentinel` are separate binaries — gateway checks do not substitute for Sentinel-specific checks.

## Architecture boundaries (do not weaken)

- `nexus-acp` is dependency-free (gate-enforced): owns RFC 9162 Merkle log, MTC landmark types, `VerifyPolicy` crypto-agility, `Anchor` SPI port.
- `nx-platform` is the **single platform crate**; `nx-runtime` sits on it.
- `nx-crypto-ct` and `nx-assurance` are gate-enforced `no_std`.
- Anchor implementations never live in `nexus-acp-nexus` (Sentinel links it); `nexus-gateway` hosts `TsaAnchor`, `FileCheckpointAnchor`, `AnchorAggregator`, and Ed25519 + ML-DSA-65 `DoubleSigner` (ML-DSA-65 signing itself is in `nexus-crypto::ml_dsa`).
- `nexus-harness-core` keeps `forbid(unsafe_code)` and zero OS/network side effects (all 73/73 `deepseek-harness` specs, 82 `.rs` files, optional `sqlite` feature). Live external I/O adapters (SSH, LSP stdio, OTel HTTP/JSON, TTS/STT, SSRF-hardened web fetch) live in `crates/nexus-gateway/src/harness_adapters.rs` (79 total `/api/harness/*` routes, 31 UI widgets in `ui/registry.json`).
- `nexus-acp-ffi` is the only crate with `unsafe` on the ACP path; its header is hand-written and compiled in CI, and its error-code table is a never-renumber contract.

Run `cargo run -p xtask -- arch` to verify all boundaries. Do not add dependencies across these boundaries to resolve a dependency error.

## Documentation

Build from `book/` so `book/book.toml` selects the correct source root: `just docs-build` / `just docs-check`. `bash scripts/docs/check-docs-sync.sh --all` also audits `docs/` and `odd/`. Diagrams are PlantUML sources in `docs/diagrams/*.puml` (zero committed documentation SVGs); embed via `{{#include ../../../docs/diagrams/<name>.puml}}`. Do not hand-edit generated `book/book/` HTML.

## Local tooling

- `.graf/` is a `ctx` code-graph cache (`index.db*` is gitignored). Re-index: `ctx graph index .`; delete `.graf/index.db*` first if it points at an old checkout. Never hand-edit the manifest.
- `fuzz/` is a detached cargo-fuzz workspace (nightly, own `[workspace]`): `cargo +nightly fuzz run <target>` from repo root. On Windows DER targets are commented out; `canonical_strict` is the only target proven on both Windows and Linux.
- `crates/nexus-acp-ffi/swift/` and `swift-mcp/` are SwiftPM packages: do not build with Windows Swift toolchain; use WSL/Linux or macOS.
- `crates/nexus-acp-ffi/tests/header.c` is compiled by CI (`scripts/ci/check-ffi-header.sh` with cbindgen 0.29.4).
- Additional CI jobs in `.github/workflows/ci.yml`: `cross-check`, `mbx-cache`, `mdbook`, `communique-release-notes`, and `packslip-publish`.