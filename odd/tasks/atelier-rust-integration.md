# Atelier Rust integration and UPA-2027 operating center

## Objective

Rewrite the Angular studio at `tmp/Atelier-Digital` as a pure-Rust application and integrate it, together with the UPA-2027 production playbook, into NEXUS-ZT as the user's operating center for creating, certifying and distributing digital assets.

## Why

- The studio is a functional prototype with no auth, payments, publishing or multi-user persistence, and unauthenticated APIs with permissive CORS.
- NEXUS-ZT already provides the gateway, ACP enforcement, receipt/evidence chain, custody, auth, secrets, providers and platform mechanisms.
- UPA-2027 is a fail-closed production playbook whose gates, artifacts and certification must be executable, not just prose.

## Confirmed decisions

| Decision | Choice |
|---|---|
| UI | Leptos (SSR + hydration + WASM) on Axum |
| Desktop | Tauri desktop, same UI, `PlatformPort` for filesystem/dialogs/print/updates |
| Commerce | Own PSP through a `CommercePort` (hosted fields/redirect, idempotent webhooks, double-entry ledger, refunds, consent before delivery) |
| Catalog | The 150 products and 183 styles are a real commercial catalog (SKU, price, license, provenance, version, validation) |
| AI | `build.nvidia.com` through `nexus-providers` + `nexus-context`, never a direct client |
| Book/docs | Canonical mdBook in `book/src`; `AGENTS.md` maintained from repository evidence |

## Scope

Authorized: new `crates/upa-core`, `crates/atelier-core`, `crates/atelier-adapters`, `crates/atelier-server`, `crates/atelier-ui`; `nexus-gateway` route mounting; Atelier data/assets imported from `tmp/Atelier-Digital`; `odd/tasks/atelier-rust-integration.md`; documentation updates. `tmp/Atelier-Digital` stays read-only as the migration oracle. No push, PR or merge without user authorization.

Out of scope for Phase 0: product feature implementation, PSP selection, final licenses of `aistudio` assets and catalog.

## Constraints

- `nexus-gateway`/`atelier-server` (network) stay separate from `nexus-sentinel`; never link network/secrets into the enforcement binary.
- No application TypeScript or JavaScript remains after cutover. CSS and Markdown remain static assets processed by Rust; `tracker.js` remains a served third-party payload; WASM is Rust.
- Every claim about the old app is checked against the oracle; no invented behavior.
- Fail-closed: a UPA gate that is not passed stops the phase.
- Human sign-offs (art direction, strategy, legal, accessibility) are captured as evidence, never automated.

## Tasks

| ID | Task | Route |
|---|---|---|
| P0-1 | ADRs for stack, Tauri, commerce, catalog/data and UPA evidence | delegated writer |
| P0-2 | This feature document + Engram mirror | parent |
| P0-3 | Freeze the Angular oracle and extract golden parity fixtures (catalog, tokens, exporters, QR, paged document) | delegated mapper/writer |
| P0-4 | Create the five crates with dependency boundaries and workspace membership | delegated writer |
| P0-5 | Verify `cargo check/test -p ...`, `cargo run -p xtask -- arch`, `just docs-check`, `git diff --check` | delegated verifier |

## Acceptance criteria

- ADRs are dated, decide rather than list options, and record consequences.
- Fixtures are reproducible, committed, and derived from the Angular oracle without reinterpretation.
- The five crates exist with documented allowed dependencies, compile, and pass the architecture gate.
- No production source was removed from the oracle; `tmp/` is unchanged.
- Documentation and AGENTS.md workspace counts stay consistent.

## Checks

`cargo check --workspace --locked`, focused `cargo test -p upa-core -p atelier-core`, `cargo run -p xtask -- arch`, `just docs-check`, `git diff --check`, `git status --short`. TDD is not enabled (no explicit project configuration); ordinary functional tests apply.

## Progress

- 2026-12-16: Feature opened after user confirmation of stack, PSP-owned commerce, real catalog, NVIDIA AI provider and authorization to start Phase 0.
- 2026-12-16: P0-1 and P0-4 done in commit `f1afba1`: ADRs 0002–0007 and five crates (`upa-core`, `atelier-core`, `atelier-adapters`, `atelier-server`, `atelier-ui`) with documented dependency boundaries. `cargo metadata` reports 28 packages/members (the workspace had 23 members before this change; the earlier 24 figure was wrong), `cargo check` for the five crates passes, `xtask arch` passes, and `docs-check` is 0/0.
- 2026-12-16: RDD assessment could not run: OpenCode is not an eligible receipt-review runtime and the untracked UPA specification forces an explicit `--untracked-scope` declaration. Recorded as unavailable/high, never as PASS; the user-owned switch was not toggled.
- 2026-12-16: P0-3 done: static golden fixtures extracted from the Angular oracle (no `node_modules`, so no runtime execution) into `crates/atelier-core/tests/fixtures/atelier-angular/` with `static_fixtures.rs`; `atelier-core` adds `serde_json` as a dev-dependency. `cargo test -p upa-core -p atelier-core --locked` → 6 fixture tests passed.
- 2026-12-16: P0-5 verified: `cargo check --workspace --locked` OK; focused tests OK; `cargo run -p xtask -- arch` OK; `bash scripts/docs/check-docs-sync.sh` 0/0; `cargo fmt -p atelier-core -- --check` OK; `cargo clippy -p atelier-core --all-targets --locked -- -D warnings` OK (only the pre-existing `nx-crypto-ct` manifest warning). `just` is not on PATH, so the docs script was invoked directly. RDD remains unavailable/high, never PASS.
- Phase 0 commits: `f1afba1` (ADRs + crates), `d3577d7` (scaffold evidence), `081cd49` (golden fixtures + P0-5 verification). Phase 0 complete. Next: Phase 1 (pure core parity).
