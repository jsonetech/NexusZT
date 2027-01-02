# Developer shortcuts: https://github.com/casey/just
#
# Every recipe runs what the CI job of the same name runs (.github/workflows/ci.yml), so a green
# `just ci` means those jobs are green. Besides just you need the pinned toolchain
# (rust-toolchain.toml) and Node 22 for the UI tests; `wasm` also needs the wasm32 target and
# bash (Git Bash on Windows), `deny` and `audit` need cargo-deny, and the `smoke-boot` job is
# scripts/ci/smoke-boot.sh.

set windows-shell := ["powershell.exe", "-NoLogo", "-NoProfile", "-Command"]

# List the recipes (what `just` does with no arguments).
default:
    @just --list

# The CI jobs that need only the toolchain and Node: fmt, clippy, test, ui.
ci: fmt clippy test ui

# rustfmt, check only: the workspace and the desktop shell (its own workspace, so `--all` skips it).
fmt:
    cargo fmt --all -- --check
    cargo fmt --manifest-path apps/nexus-desktop/Cargo.toml -- --check

# rustfmt, rewriting the files.
fmt-fix:
    cargo fmt --all
    cargo fmt --manifest-path apps/nexus-desktop/Cargo.toml

# Clippy with warnings as errors, all targets.
clippy:
    cargo clippy --workspace --all-targets --locked -- -D warnings

# The workspace tests.
test:
    cargo test --workspace --locked

# The dashboard's Node tests (nothing to install) and the shape check of the committed wasm module.
ui:
    node --test tests/ui/*.test.mjs
    node scripts/ci/check_wasm_abi.mjs

# Rebuild ui/wasm/nexus_context_wasm.wasm from source; `just wasm --check` only compares, `--out FILE` writes elsewhere.
wasm *args:
    bash scripts/build-wasm.sh {{ args }}

# The deny.toml rules the `deny` CI job enforces: shared dependencies and sources (needs cargo-deny).
deny:
    cargo deny check bans sources

# Known vulnerabilities in the dependencies, what audit.yml runs every day (needs cargo-deny and network).
audit:
    cargo deny check advisories

# Run the gateway on config/nexus-zt.toml, or the file in NEXUS_ZT_CONFIG; it needs NEXUS_ZT_TOKEN set.
run:
    cargo run -p nexus-gateway --bin nexus-gateway

# Documentation consistency: broken links, missing book chapters, AGENTS.md drift (needs bash).
docs-check:
    bash scripts/docs/check-docs-sync.sh

# Build the mdBook from its source root (needs mdbook).
docs-build:
    cd book && mdbook build

# Save a Criterion baseline named `pre` for regression comparison. Run this
# BEFORE a perf-sensitive change, then `cargo bench --baseline pre` afterwards
# to diff. Target the nexus-acp Merkle benches by default.
bench-baseline target="nexus-acp" bench="merkle":
    cargo bench -p {{ target }} --bench {{ bench }} -- --save-baseline pre

adapters:            # lógica de adaptación + cripto de referencia (verde hoy tras compilar)
    cargo test -p nx-effects-adapters --locked

adapters-real:       # ROJO deliberado hasta WIRE-1..7; verde = producto probado
    cargo test -p nx-effects-adapters --features real-wiring --locked -- --include-ignored

adapters-probe:      # sonda de compilación del pegamento
    cargo check -p nx-effects-adapters --features real-wiring

precedence-report:
    cargo test -p nx-effects-adapters assurance_precedence_report -- --ignored

mandate:            # núcleo + invariantes (verde tras compilar)
    cargo test -p nx-mandate --locked
mandate-kani:
    cargo kani -p nx-mandate
mandate-real:       # ROJO hasta WIRE-8..11
    cargo test -p nx-effects-adapters --features real-wiring -- --include-ignored
e2e-o-to-a0:        # ciclo completo: mint → A0 commit → export → verify-d2
    cargo test -p nx-effects --test e2e_mandate --locked
    cd ../ZeroTrust && go run ./cmd/verify-d2 ./export --json   # exit 0 exigido
