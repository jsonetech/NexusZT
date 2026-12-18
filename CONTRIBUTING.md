# Contributing to NEXUS-ZT

Thanks for contributing. This guide covers the development workflow; `AGENTS.md` holds the compact command and boundary reference that AI tooling reads first.

## Prerequisites

- Rust 1.100.1 (pinned by `rust-toolchain.toml`, with rustfmt and Clippy).
- Node 22 for the UI tests.
- Bash (Git Bash on Windows) for the shell-based checks and smoke scripts.
- `mdbook` for the documentation book, and `cargo-deny` for dependency audits.
- `wasm32-unknown-unknown` only if you change `nexus-context` or `nexus-context-wasm`.

## Setup

```sh
git clone https://github.com/<org>/nexus-zt-rust.git
cd nexus-zt-rust
cargo build --locked
```

The desktop app under `apps/nexus-desktop/` is a separate Cargo workspace.

## Before you open a pull request

Run the applicable checks locally:

```sh
cargo fmt --all -- --check
cargo fmt --manifest-path apps/nexus-desktop/Cargo.toml -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
node --test tests/ui/*.test.mjs
```

`just ci` runs format (including the desktop workspace), Clippy, Rust tests, and UI tests. The UI job includes the WASM ABI check of the committed module, but not the WASM build or the fresh-vs-committed comparison. It does not run smoke boot, mdBook, cargo-deny, or the architecture gates.

Focused iteration is encouraged: `cargo test -p <crate> --locked` or `cargo test -p <crate> --lib <filter> --locked`.

## Architecture boundaries

The architecture gate encodes the project's core invariants (workspace acyclicity, Sentinel linkage, dependency-free `nexus-acp`, single platform crate, `no_std` for `nx-crypto-ct` and `nx-assurance`). After changing crate dependencies, feature wiring, platform abstractions, or ACP behavior run:

```sh
cargo run -p xtask -- arch
cargo run -p xtask -- tck --help
uv run --with cryptography python scripts/verify_acp_vectors.py
```

Do not weaken a gate or its check to make a dependency error disappear; fix the dependency instead.

## Generated WASM

`ui/wasm/nexus_context_wasm.wasm` is committed and embedded by the gateway. After changing `nexus-context` or `nexus-context-wasm`:

```sh
bash scripts/build-wasm.sh
```

Commit the regenerated module together with the source change.

## Documentation

- `AGENTS.md` is the AI-readable project context. Update it when commands, gates, generated artifacts, or boundaries change; the `.opencode/commands/docs-sync.md` command guides the refresh from repository evidence.
- The documentation book lives in `book/`. Build it with `just docs-build` and check links, chapters, and AGENTS.md drift with `just docs-check`.
- Do not edit generated `book/book/` HTML by hand: edit the Markdown under `book/src/`, keep `book/src/SUMMARY.md` consistent, and rebuild.
- User-facing docs must describe implemented behavior. Deferred or historical mechanisms are labeled as such, never presented as current.

## Commits and pull requests

- Use [Conventional Commits](https://www.conventionalcommits.org/) (`feat:`, `fix:`, `docs:`, `test:`, `refactor:`, `chore:`).
- Keep each commit a reviewable work unit: one behavior or documentation unit with its tests and docs, and a message that explains the outcome rather than the file list.
- Do not add AI attribution or `Co-Authored-By` trailers.
- Fill in the pull request template, including the documentation checklist.
- Link the issue your change resolves when one exists.

## Reporting problems

Open an issue with the exact command you ran, expected and actual behavior, the relevant log excerpt (redacted of tokens and paths), and your OS and Rust version.
