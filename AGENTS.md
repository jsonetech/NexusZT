# NEXUS-ZT agent guide

## Workspace layout

Root workspace (`Cargo.toml`) has 30 members (28 crates under `crates/*`, `libs/nx-receipt-format`, `xtask`).

- **Invariant layer** (portable): `nexus-acp` (gate-enforced dependency-free; owns the RFC 9162 Merkle log, the MTC landmark types, the `VerifyPolicy` crypto-agility module and the `Anchor` SPI port), `nx-assurance` and `nx-crypto-ct` (gate-enforced `no_std`), `libs/nx-receipt-format`.
- **Mechanism layer**: `nx-platform` — the single platform crate; `nx-runtime`.
- **Custody**: `nx-signer-service`.
- **Binaries**: `nexus-gateway` (network/dashboard) and `nexus-sentinel` (ACP/enforcement) are separate programs; gateway checks never cover Sentinel.
- **Anchor implementations** never live in `nexus-acp-nexus` (Sentinel links it); `nexus-gateway` hosts `TsaAnchor`, `FileCheckpointAnchor`, the `AnchorAggregator` and the Ed25519 + ML-DSA-65 `DoubleSigner` (`ML-DSA-65` signing itself is in `nexus-crypto::ml_dsa`).
- **Licenses**: the entire workspace (`NexusZT` and `apps/nexus-desktop/`) is licensed under **`Apache-2.0`** (`LICENSE-APACHE`, `NOTICE`, `THIRD_PARTY_NOTICES.md`). `nexus-acp`, `nexus-acp-wire`, and `nexus-acp-nexus` keep their `// SPDX-License-Identifier: Apache-2.0` headers on every source file — keep the header on new files. `deny.toml` enforces permissive licenses only (no `AGPL`, `LicenseRef-Commercial`, `WTFPL`, `MPL-2.0`).
- **C ABI**: `nexus-acp-ffi` is the only crate with `unsafe` on the ACP path (`nexus-acp` keeps `forbid(unsafe_code)`); its header is hand-written and compiled in CI, and its error-code table is a never-renumber contract.
- **Gates**: `xtask` runs the architecture and TCK gates.

`apps/nexus-desktop/` (Tauri) is a **separate** Cargo workspace with its own `Cargo.lock`; root `--workspace` commands do not touch it.

## Required checks

Run the narrowest relevant checks while iterating, then the applicable full checks before delivery:

```sh
cargo fmt --all -- --check
cargo fmt --manifest-path apps/nexus-desktop/Cargo.toml -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
node --test tests/ui/*.test.mjs
node scripts/ci/check_wasm_abi.mjs
cargo run -p xtask -- arch
cargo deny check bans sources licenses
```

`just ci` runs format (including the desktop workspace), Clippy, Rust tests, and UI tests — **not** `xtask arch` (CI enforces it in `sentinel-ci.yml`), `cargo-deny`, smoke boot, mdBook, CBOM, FFI header checks, or WASM build. CI's `ui` job additionally runs `node scripts/ui/build-registry.mjs --check` and `node scripts/ci/check_wasm_abi.mjs --verify`; `just deny` omits `licenses`. `node --test tests/ui/*.test.mjs` needs Node 22 but no package installation.

Useful focused commands:

```sh
cargo test -p <crate> --locked
cargo test -p <crate> --lib <test-name-filter> --locked
cargo clippy -p <crate> --all-targets --locked -- -D warnings
cargo test -p nx-receipt-format -p nx-assurance -p nx-crypto-ct -p nx-platform -p nx-runtime -p nexus-acp
cargo test -p nexus-acp-nexus --lib lease
cargo test -p nexus-acp --lib anchor
cargo test -p nexus-gateway --test f5_trust_anchoring --locked
cargo test -p nexus-verify --test checkpoint_quorum --locked
```

Windows gotchas: `.rustfmt.toml` sets `newline_style = "Unix"` but the checkout is CRLF, so plain `cargo fmt --all -- --check` reports newline-style diffs repo-wide; add `--config newline_style=Windows` to see real diffs (`just fmt` / `just ci` do not pass it, and `just fmt-fix` uses `powershell.exe` recipes — keep bash-specific syntax out of recipes). Tests that read repository files must tolerate CRLF: match content without its line ending and trim it, never split on a literal `\n`. Shell-based checks need Bash — invoke Git Bash explicitly (`C:\Program Files\Git\bin\bash.exe`); plain `bash` may resolve to WSL, whose Graphviz differs and would rewrite every committed SVG.

Toolchain is pinned to 1.100.1 in `rust-toolchain.toml` (minimal profile + rustfmt + Clippy) on purpose; do not bump casually. Two coordinated version pins in `Cargo.toml`: `rusqlite 0.31` (latest `agentscope-durable-sqlite` requires it; two `libsqlite3-sys` versions cannot both link sqlite3) and the RustCrypto ASN.1 set `der 0.7 / spki 0.7 / x509-cert 0.2` next to `cms 0.2` (mixing generations breaks CMS types) — see `book/src/security/dependencies.md` before bumping. `cargo deny check advisories` needs network access and also covers the desktop manifest separately; `deny.toml` has one time-boxed advisory ignore (`RUSTSEC-2026-0459`, expires 2027-03-31).

## Generated WASM

`ui/wasm/nexus_context_wasm.wasm` and `ui/wasm/nexus_verify_wasm.wasm` are committed and embedded by the gateway. They are never rebuilt automatically. After changing `nexus-context`/`nexus-context-wasm` or `nexus-verify`/`nexus-verify-wasm`, rebuild and commit the affected module:

```sh
rustup target add wasm32-unknown-unknown
bash scripts/build-wasm.sh
bash scripts/build-wasm.sh --check
# S8's local verifier:
cargo build --target wasm32-unknown-unknown --release -p nexus-verify-wasm
cp target/wasm32-unknown-unknown/release/nexus_verify_wasm.wasm ui/wasm/nexus_verify_wasm.wasm
node --test tests/ui/verify-wasm-conformance.test.mjs
```

`scripts/build-wasm.sh` builds only the context module; use `--out FILE` to build without replacing the committed module. Byte identity is not guaranteed across compiler versions or absolute build paths: CI treats a committed/fresh mismatch as a warning, but `bash scripts/build-wasm.sh --check` exits nonzero. CI also runs the fresh bridge test with `NEXUS_WASM_FILE` set and conformance with `NEXUS_VERIFY_WASM_FILE` set. `node scripts/ci/check_wasm_abi.mjs` rejects any imports and requires exact exports.

## Architecture, protocol and supply-chain gates

```sh
cargo run -p xtask -- arch
cargo run -p xtask -- tck --agent <agent-command>
uv run --with cryptography python scripts/verify_acp_vectors.py
node scripts/ci/gen-cbom.mjs > docs/security/cbom-baseline.json
node scripts/ci/diff-cbom.mjs
```

`arch` checks workspace acyclicity, Sentinel linkage, dependency-free `nexus-acp`, library isolation, the single platform crate, platform-mechanism claims, BINSEC eligibility, and `no_std` for `nx-crypto-ct` and `nx-assurance`. Do not weaken these boundaries to resolve a dependency error. TCK defaults to lanes `A,B,C`, tag `v0.5.0`, `target/tck-reports`; `cargo run -p xtask -- tck --help` lists filters. `diff-cbom.mjs` fails on added/removed/re-versioned crypto crates; adding or re-versioning a cryptographic dependency fails CI's CBOM check — update `docs/security/cbom-baseline.json` deliberately.

## Runtime smoke test

```sh
cargo build --locked -p nexus-gateway --bin nexus-gateway
scripts/ci/smoke-boot.sh target/debug/nexus-gateway
cargo run -p nexus-gateway --bin nexus-gateway
```

Smoke boot needs Bash, curl, and an executable binary. It checks both shipped configurations with an empty HOME, public `/health`, and bearer protection on `/admin/arbiter`. The gateway reads `config/nexus-zt.toml` or `NEXUS_ZT_CONFIG`, requires `NEXUS_ZT_TOKEN`, and rejects unknown config keys. `${NAME}` / `${NAME:-default}` env interpolation is recursive (`crates/nexus-core/src/config.rs`); `<NAME>_FILE` secret mounts take precedence over plaintext env vars in `bootstrap.rs::load_seed_hex()`. `GET /readyz` is public: `200` active/single-node, `503` standby (`routes/ready.rs`). `nexus-gateway` and `nexus-sentinel` are separate binaries; gateway checks do not substitute for Sentinel-specific checks.

## Documentation

Build the book from its own directory so `book/book.toml` selects the correct source root:

```sh
just docs-build
just docs-check
bash scripts/docs/check-docs-sync.sh --all   # also audits docs/ and odd/
bash scripts/docs/check-diagrams.sh
```

`check-docs-sync.sh` hard-fails broken relative links/images and missing `SUMMARY.md` chapters, and warns on stale `book/book/` or justfile/CI names missing from `AGENTS.md`. CI's `docs-sync` job also compiles the hand-written C header (`crates/nexus-acp-ffi/tests/header.c`) and runs `scripts/ci/check-ffi-header.sh` with `cbindgen 0.29.4`. Diagrams are text-only **PlantUML** sources in `docs/diagrams/*.puml` sharing `_theme.puml` (zero committed documentation SVGs; UI/brand SVGs such as `ui/brand/mark.svg`, `ui/design/icons.svg`, `registry/nexus-zt/icon.svg` remain untouched). Keep `README.md` visual summaries in native Mermaid and link directly to `.puml` sources for full UML detail. Embed `.puml` sources in `book/src/diagrams/*.md` via `{{#include ../../../docs/diagrams/<name>.puml}}`. Do not hand-edit generated `book/book/` HTML; `book/book/index.html` and `ui/registry.json` are generated (from `ui/widgets/*/manifest.json`). `.opencode/agents/docs-architect.md` and `.opencode/commands/docs-*.md` define the documentation workflow; `AGENTS.md` is refreshed from repository evidence, never regenerated by an opaque `/init`.

## Local tooling

- `.graf/` is a local code-graph cache owned by the `ctx` CLI (`index.db*` is gitignored). Re-index from the repo root with `ctx graph index .`; delete `.graf/index.db*` first if the database points at an old checkout path. Never hand-edit the manifest.
- `crates/nexus-gateway/tests/fixtures/` is `-text` in `.gitattributes`: the timestamp fixtures are byte-exact inputs of a signed token, so never convert their line endings. `.gitattributes` forces LF for `*.sh`, `*.service`, `justfile`, and `docs/diagrams/*.puml`.
- `fuzz/` is a detached cargo-fuzz workspace (nightly, its own `[workspace]`): run it with `cargo +nightly fuzz run <target>` from the repo root. On Windows the DER targets are commented out in `fuzz/Cargo.toml` because `gotatun` fails to link under the fuzz profile; `canonical_strict` is the only target proven to build and run on both Windows and Linux. The proptest suites (`canonical_fuzz.rs`, `tsa_fuzz.rs`) cover the same parsers in CI.
- `crates/nexus-acp-ffi/swift/` and `crates/nexus-acp-ffi/swift-mcp/` are SwiftPM packages: SwiftPM does not build with the Windows Swift toolchain (its SDK path is hardcoded), so build them in WSL/Linux or on macOS. `swift-mcp` targets the official MCP Swift SDK, which supports Apple platforms and Linux only.
- Instruction files: `CONTRIBUTING.md`, `.opencode/agents/docs-architect.md`, `.opencode/commands/docs-*.md`. No committed pre-commit hook config; `.atl/` is gitignored.
