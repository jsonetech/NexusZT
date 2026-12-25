# NEXUS-ZT agent guide

## Workspace layout

The root workspace (`Cargo.toml`) has 27 members (25 crates under `crates/*`, `libs/nx-receipt-format`, and `xtask`).

- **Invariant layer** (portable): `nexus-acp` (gate-enforced dependency-free; owns the RFC 9162 Merkle log, the MTC landmark types, the `VerifyPolicy` crypto-agility module and the `Anchor` SPI port), `nx-assurance` and `nx-crypto-ct` (gate-enforced `no_std`), `libs/nx-receipt-format`.
- **Mechanism layer**: `nx-platform` — the single platform crate; `nx-runtime`.
- **Custody**: `nx-signer-service`.
- **Binaries**: `nexus-gateway` (network/dashboard) and `nexus-sentinel` (ACP/enforcement) are separate programs; gateway checks never cover Sentinel.
- **Anchor implementations** never live in `nexus-acp-nexus` (Sentinel links it); `nexus-gateway` hosts `TsaAnchor`, `FileCheckpointAnchor`, the `AnchorAggregator` and the Ed25519 + ML-DSA-65 `DoubleSigner` (`ML-DSA-65` signing itself is in `nexus-crypto::ml_dsa`).
- **Licenses**: the workspace is MIT; `nexus-acp`, `nexus-acp-wire` and `nexus-acp-nexus` declare `license = "Apache-2.0"` (the `LICENSE-APACHE` text stays packaged because it is tracked), and every source file there starts with `// SPDX-License-Identifier: Apache-2.0` — keep the header on new files.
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
```

The desktop app is a separate Cargo workspace; root `--all` does not format it. `just ci` runs format (including the desktop workspace), Clippy, Rust tests, and UI tests (the UI job includes the WASM ABI check of the committed module, but not the WASM build or the fresh-vs-committed comparison) - it does **not** run smoke boot, mdBook, cargo-deny, or architecture gates. Use `just fmt-fix` to apply formatting.

Two local gotchas on Windows. With `core.autocrlf=true` the checkout is CRLF, so plain `cargo fmt --all -- --check` reports newline-style diffs repo-wide; add `--config newline_style=Windows` to see the real formatting diffs. And tests that read repository files must tolerate CRLF: match content without its line ending and trim it, never split on a literal `\n` that the checkout may have turned into `\r\n`.

Useful focused commands:

```sh
cargo test -p <crate> --locked
cargo test -p <crate> --lib <test-name-filter> --locked
cargo clippy -p <crate> --all-targets --locked -- -D warnings
cargo test -p nx-receipt-format -p nx-assurance -p nx-crypto-ct -p nx-platform -p nx-runtime -p nexus-acp
cargo test -p nexus-acp-nexus --lib lease
cargo test -p nexus-acp --lib anchor
```

The toolchain is pinned to 1.100.1 in `rust-toolchain.toml` (minimal profile + rustfmt + Clippy) **on purpose**, so a new compiler or Clippy release cannot turn the build red alone. Do not bump it casually: an upgrade changes `channel`, fixes every new warning in the same change, and lets CI confirm. UI tests need Node 22 but no package installation. Shell-based checks need Bash (Git Bash on Windows). On Windows invoke Git Bash explicitly (C:\Program Files\Git\bin\bash.exe): plain `bash` may resolve to WSL, whose Graphviz differs and would rewrite every committed SVG. Dependency audits need `cargo-deny`; advisories need network access and also cover the desktop manifest separately:

```sh
cargo deny check bans sources licenses
cargo deny check advisories
```

Pre-commit hooks check whitespace, final newlines, and formatting; they do not replace Clippy or the test suite. CI also runs `cross-check` (best-effort cross builds), `mbx-cache`, `docs-sync` (documentation consistency), and the tag-only `packslip-publish` and `communique-release-notes` jobs.

`just` recipes run under PowerShell on Windows (`set windows-shell`); keep bash-specific syntax out of recipes.

`Cargo.toml` holds two coordinated version pins on purpose: `rusqlite 0.31` (the latest `agentscope-durable-sqlite` still requires it, and two `libsqlite3-sys` versions cannot both link sqlite3) and the RustCrypto ASN.1 set `der 0.7 / spki 0.7 / x509-cert 0.2` next to `cms 0.2` (the latest stable `cms` is built on `der 0.7`; mixing generations breaks the CMS types). `cargo upgrade --incompatible` breaks both - see `book/src/security/dependencies.md` before bumping them.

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

Use `--out FILE` to build without replacing the committed module. Every build checks the fresh module ABI; Node is used to parse Cargo metadata. Byte identity is not guaranteed across compiler versions or absolute build paths. CI treats a committed/fresh byte mismatch as a warning, but a local `bash scripts/build-wasm.sh --check` mismatch exits nonzero. CI also runs the fresh bridge test with `NEXUS_WASM_FILE` set.

## Architecture and protocol gates

After changing crate dependencies, feature wiring, platform abstractions, or ACP behavior, run the relevant gates:

```sh
cargo run -p xtask -- arch
cargo run -p xtask -- tck --agent <agent-command>
uv run --with cryptography python scripts/verify_acp_vectors.py
```

The architecture gate checks workspace acyclicity, Sentinel linkage, dependency-free `nexus-acp`, library isolation, the single platform crate, platform-mechanism claims, BINSEC eligibility, and `no_std` for `nx-crypto-ct` and `nx-assurance`. Do not weaken these boundaries to resolve a dependency error.

The TCK defaults to lanes `A,B,C`, tag `v0.5.0`, and `target/tck-reports`; `cargo run -p xtask -- tck --help` lists its filters and output options.

## Runtime smoke test

```sh
cargo build --locked -p nexus-gateway --bin nexus-gateway
scripts/ci/smoke-boot.sh target/debug/nexus-gateway
```

Smoke boot needs Bash, curl, and an executable binary. It checks both shipped configurations with an empty HOME, public `/health`, and bearer protection on `/admin/arbiter`.

Run the gateway with:

```sh
cargo run -p nexus-gateway --bin nexus-gateway
```

It reads `config/nexus-zt.toml` or `NEXUS_ZT_CONFIG` and requires `NEXUS_ZT_TOKEN`. Unknown configuration keys are rejected. `nexus-gateway` and `nexus-sentinel` are separate binaries; gateway checks do not substitute for Sentinel-specific checks.

## Documentation

Build the book from its own directory so `book/book.toml` selects the correct source root:

```sh
just docs-build
# or: cd book && mdbook build
```

Check documentation consistency (broken relative links, missing book chapters, AGENTS.md drift against justfile/CI) with:

```sh
just docs-check
# or: bash scripts/docs/check-docs-sync.sh --all   (also audits docs/ and odd/)
```

Diagrams are text-only **PlantUML** sources in `docs/diagrams/*.puml` sharing `docs/diagrams/_theme.puml` (zero committed documentation SVGs; UI/brand SVGs such as `ui/brand/mark.svg`, `ui/design/icons.svg`, and `registry/nexus-zt/icon.svg` remain untouched):

```sh
bash scripts/docs/check-diagrams.sh          # runs in CI's docs-sync job (also runs plantuml -checkonly if installed)
```

Keep `README.md` visual summaries in native Mermaid (GitHub renders Mermaid natively, not PlantUML) and link directly to the `.puml` sources for full UML detail. Embed `.puml` sources in `book/src/diagrams/*.md` via `{{#include ../../../docs/diagrams/<name>.puml}}`.

Do not edit generated `book/book/` HTML by hand. Update the Markdown sources, images, and chapter summary, then rebuild. `.opencode/agents/docs-architect.md` and the `.opencode/commands/docs-*.md` commands define the documentation workflow; `AGENTS.md` is refreshed from repository evidence, never regenerated by an opaque `/init`. No external database or service is required by the inspected integration-test workflows; do not introduce Docker or service prerequisites into routine checks without corresponding repository configuration.

## D2 C2SP Checkpoints

NexusZT implements D2 (C2SP-compatible checkpoints) per BLUEPRINT v3.0 sections 2 and 8:

- **Pure module:** `crates/nexus-verify/src/checkpoint_note.rs` (27 lib tests + 8 quorum tests). Pure I/O-free; no dependencies beyond the workspace.
- **Gateway adapter:** `crates/nexus-gateway/src/anchor/checkpoint_note.rs` — re-exports `nexus_verify::checkpoint_note` types (no duplication), implements `QuorumCheckpointPublisher` and `CheckpointPublisher`.
- **Offline verifier:** `scripts/anchor/verify-bundle.sh` — updated for D2; verifies origin, tree_size, root binding, and Ed25519 cosignatures against `witness-keys/<witness_id>.hex`.
- **Tests:** `crates/nexus-gateway/tests/f5_trust_anchoring.rs` (8/8 pass) and `crates/nexus-verify/tests/checkpoint_quorum.rs`.

### Format

```
nexus-zt.log/<64 hex>
<tree_size>
<root_b64>

— <origin> <base64(68 bytes)>
— <witness_id> <base64(64 bytes)>
```

- **Origin:** `nexus-zt.log/` + exactly 64 lowercase hex (`[0-9a-f]`). Distinct from receipt signing key (`LogVkey`).
- **Body:** origin, tree_size (decimal u64), root base64 (RFC 4648 with padding, 32 bytes).
- **Separator:** blank line required before signature lines.
- **Signature lines:** `— <witness_id> <base64_payload>` (em-dash U+2014 prefix). Payload classified by length: 68B log (type 0x01), 64B Ed25519 cosignature (type 0x04), 2432B ML-DSA-44 cosignature (type 0x06, FIPS 204 `key_id[4] || timestamp[8] || signature[2420]`).
- **key_id:** `SHA-256(name || 0x0A || type || public_key)[0:4]`.
- **Quorum:** `cosignatures >= 2` AND `verified >= 2` from distinct `witness_id`s. Split-view fails closed.
- **Legacy:** `nexus-zt.tlog/v1/` parses but is not witnessed (`LegacyNotWitnessed`).

## Production Wiring (PR #95 & PR #96)

- **TSA RFC 3161:** `TsaProvider::request()` verifies tokens via `crate::tsa::verify::verify_attached_token()` against configured `trusted_roots_der` (`[tsa]` config + `NEXUS_ZT_TSA_*` overrides). `bundle::export_bundle_with_tsa()` fails closed on anchor failure. Endpoints: `POST /v1/anchor` and `GET /v1/anchor/status` (persisted `lastAnchor` snapshot + `anchorPendingTotal`).
- **ML-DSA-65 `DoubleSigner`:** Invalid `NEXUS_ZT_ED25519_SEED` / `NEXUS_ZT_ML_DSA_SEED` fail closed at startup. `SignedReceipt` carries optional `signature_slots` (Ed25519 + ML-DSA-65). `GET /v1/tenant/keys` exposes `doubleSignerActive`, `signingAlgorithms`, and `mlDsa65: { keyId, publicKey }`; receipt list endpoints expose `signingAlgorithms` and `signatureSlots`.
- **Pure verifier (`nexus-verify` / WASM):** Keeps `CHECK_RECEIPT_SIGNATURE` as `Ok` when Ed25519 verifies strictly and emits an additive `pq_signature` check (`NotChecked` / `VerifyCode::MlDsaUnavailable`) when a receipt carries an ML-DSA slot. `ui/wasm/nexus_verify_wasm.wasm` is rebuilt with 2420-byte ML-DSA-44 and `pq_signature`.
- **Salted commitments:** Constant-time `SaltedCommitment::verify()` in `nexus-acp`, per-tenant SQLite table `salted_commitments` in `payload_store.rs`, endpoints `POST /v1/records/salted-commitment`, `POST /v1/records/verify-commitment`, and `GET /v1/records/salted-commitments`.
- **Landmark/MTC scheduler:** `bootstrap::start_landmark_scheduler()` starts `landmark_scheduler::spawn_scheduler()` and `anchor::transparency::build_publishers()` in both `main.rs` and `service.rs` with graceful shutdown. Endpoint: `GET /v1/landmarks/status`.
- **Control Center UI & CSP:** `routes/ui.rs` enforces `script-src 'self'` (zero inline `onclick` handlers). `ui/api.js`, `integrations.js`, `registrar.js`, `today.js`, `history.js`, `verify.js`, `auditor.js`, `tenant.keys`, `index.html`, and `app.js` wire all PR #95/#96 surfaces. `docs/atlas-tecnico-interactivo.html` is a self-contained offline technical atlas (no CDN, no inline handlers).

## Required checks (updated for D2)

In addition to the checks listed above, the D2 C2SP work added these verifications:

```sh
cargo test -p nexus-gateway --test f5_trust_anchoring --locked
cargo test -p nexus-verify --test checkpoint_quorum --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo fmt --all -- --config newline_style=Windows --check
node scripts/ci/check_wasm_abi.mjs
cargo deny check bans sources licenses
```

## Local tooling

`.graf/` is a local code-graph cache owned by the `ctx` CLI (`index.db*` is gitignored; the scan manifest is tracked). Re-index from the repo root with `ctx graph index .` and commit the manifest change; if the database points at an old checkout path, delete `.graf/index.db*` first. Never hand-edit the manifest.

`crates/nexus-gateway/tests/fixtures/` is `-text` in `.gitattributes`: the timestamp fixtures are the byte-exact inputs of a signed token, so never convert their line endings. Adding or re-versioning a cryptographic dependency fails the CBOM check in CI; update the baseline deliberately with `node scripts/ci/gen-cbom.mjs > docs/security/cbom-baseline.json`.

`fuzz/` is a detached cargo-fuzz workspace (nightly, its own `[workspace]`): run it with `cargo +nightly fuzz run <target>` from the repo root. On Windows the DER targets are commented out in `fuzz/Cargo.toml` because `gotatun` fails to link under the fuzz profile; on Linux they currently fail to compile `strands` (E0283) under a recent nightly, so `canonical_strict` is the only target proven to build and run on both sides. The proptest suites (`canonical_fuzz.rs`, `tsa_fuzz.rs`) cover the same parsers in CI.

`crates/nexus-acp-ffi/swift/` and `swift-mcp/` are SwiftPM packages: SwiftPM does not build with the Windows Swift toolchain (its SDK path is hardcoded), so build them in WSL/Linux or on macOS. `swift-mcp` targets the official MCP Swift SDK, which supports Apple platforms and Linux only.
