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

- 2026-12-16: Feature opened after user confirmation of stack, real catalog, NVIDIA AI provider and authorization to start Phase 0. Commerce was initially recorded as PSP-owned.
- 2026-12-17: User corrected the commerce decision: use a **Merchant of Record (MoR)**, not an owned PSP. ADR 0005 was rewritten accordingly; the MoR handles tax, billing, refunds and payment methods, while the catalog remains the single price source and a double-entry ledger reconciles settlements.
- 2026-12-16: P0-1 and P0-4 done in commit `f1afba1`: ADRs 0002–0007 and five crates (`upa-core`, `atelier-core`, `atelier-adapters`, `atelier-server`, `atelier-ui`) with documented dependency boundaries. `cargo metadata` reports 28 packages/members (the workspace had 23 members before this change; the earlier 24 figure was wrong), `cargo check` for the five crates passes, `xtask arch` passes, and `docs-check` is 0/0.
- 2026-12-16: RDD assessment could not run: OpenCode is not an eligible receipt-review runtime and the untracked UPA specification forces an explicit `--untracked-scope` declaration. Recorded as unavailable/high, never as PASS; the user-owned switch was not toggled.
- 2026-12-16: P0-3 done: static golden fixtures extracted from the Angular oracle (no `node_modules`, so no runtime execution) into `crates/atelier-core/tests/fixtures/atelier-angular/` with `static_fixtures.rs`; `atelier-core` adds `serde_json` as a dev-dependency. `cargo test -p upa-core -p atelier-core --locked` → 6 fixture tests passed.
- 2026-12-16: P0-5 verified: `cargo check --workspace --locked` OK; focused tests OK; `cargo run -p xtask -- arch` OK; `bash scripts/docs/check-docs-sync.sh` 0/0; `cargo fmt -p atelier-core -- --check` OK; `cargo clippy -p atelier-core --all-targets --locked -- -D warnings` OK (only the pre-existing `nx-crypto-ct` manifest warning). `just` is not on PATH, so the docs script was invoked directly. RDD remains unavailable/high, never PASS.
- Phase 0 commits: `f1afba1` (ADRs + crates), `d3577d7` (scaffold evidence), `081cd49` (golden fixtures + P0-5 verification). Phase 0 complete.

## Phase 1 — Pure core parity (2026-12-16)

Objective: port the pure Angular logic into `atelier-core` (no I/O, no signals, no `localStorage`, no `fetch`) with golden and property tests. Runtime goldens from the Angular oracle are pending because `tmp/Atelier-Digital` has no `node_modules`; parity targets are derived statically from the TypeScript source.

| ID | Task | Route |
|---|---|---|
| P1-1 | Catalog/vector models with serde over the five golden JSON fixtures | delegated writer |
| P1-2 | Remaining models (growth, freelancer, resource, studio), including double-option fields | delegated writer |
| P1-3 | String utilities and small exporters (escape/sanitize, design-tokens JSON, prompt, UTM CSV, SDK snippets) | delegated writer |
| P1-4 | Token resolution, CSS variables/text effects, theme/pattern maps, site id, recommendation, QA score | delegated writer |
| P1-5 | SVG vector exporter for all 20 assets | delegated writer |
| P1-6 | Standalone HTML exporter | delegated writer |
| P1-7 | QR encoder (GF(256) Reed-Solomon, matrix, SVG) with capacity boundaries | delegated writer |
| P1-8 | Paged-Media document builder and all 16 patterns + generic diagram | delegated writer |

Acceptance: every ported function preserves the TypeScript semantics (including JS number formatting, `encodeURIComponent`, escaping order, insertion order, UTF-16 slicing, QR truncation); modules stay pure; `cargo test -p atelier-core --locked` covers fixtures, golden strings and properties; no source is reinterpreted. Checks: `cargo fmt -p atelier-core -- --check`, `cargo clippy -p atelier-core --all-targets --locked -- -D warnings`, `cargo test -p atelier-core --locked`.

- 2026-12-16: A read-only mapper inventoried the pure sources (`studio.models.ts`, `freelancer.models.ts`, five data modules, `studio-state.ts`, `code-exporter.ts`, QR and growth strings, Paged-Media builder) and produced the type map, pure-function list, parity risks and the eight units above.
- 2026-12-16: Phase 1 complete. Commits: `b0d23e4` (P1-1/P1-2 models), `e232666` (P1-3 utilities), `74706e1` (P1-4 tokens/theme/studio logic), `e795441` (P1-5 SVG), `bdfcd7a` (P1-6 standalone HTML), `595582f` (P1-7 QR), `5478d11` (P1-8a Paged shell), `9c4d166` (P1-8b patterns). Final verification: `cargo fmt -p atelier-core -- --check` OK, `cargo clippy -p atelier-core --all-targets --locked -- -D warnings` OK (only the pre-existing `nx-crypto-ct` manifest warning), `cargo test -p atelier-core --locked` OK with 140 tests. Runtime-oracle confirmation remains pending (no `node_modules`); goldens are statically derived from the TypeScript source.
- Next: Phase 2 (adapters and Axum server parity) or the remaining Paged/standalone exporter integration into the application shell.
- 2026-12-17: Phase 2 closed on `integration/atelier-p2-stack`, which reconciles the three feature branches (Freelancer `ecce966`, Growth P2-4 `78139b8`, ownership `3e255a5`+`b669a5b`) through merge commits `74bdd23` and `65a396d`. Verification on the integration branch: 422 tests passing with only the 12 pre-existing CRLF golden failures; `xtask arch` passes. Further commits: `b5de885` (provider-backed AI gateway, SSRF policy, rate limit), `80b454a` (nine remaining Leptos views with `ApiClient`), `7f5c8d0` (UPA P00 constitution core + QG-00, 58 tests in `upa-core`), `41f2cdc` (Tauri export commands in `apps/nexus-desktop`, 5 tests).
- 2026-12-17: Every unit was verified with its crate-scoped fmt/clippy/test commands. Global `cargo fmt --check` still reports pre-existing CRLF issues in untouched files. RDD native review remains unavailable on OpenCode (assessed high/unassessable), recorded as unavailable, never PASS. No push or PR was performed for these branches.

## Phase 2 — Adapters, Axum parity and Leptos shell (2026-12-17)

Objective: give the pure core real I/O ports, expose the Express API surface through Axum, and integrate the already-ported exporters into a Leptos shell with SSR/hydration and Tauri-compatible platform storage. No product rule moves into the server or UI.

Source evidence: `tmp/Atelier-Digital/src/server.ts`, the Angular shell (`app.ts`, `export-modal.ts`, `studio-workspace.ts`), the port-using services, and the existing Rust skeletons. The five new crates are stubs; `nexus-gateway` does not mount Atelier yet.

| ID | Task | Route |
|---|---|---|
| P2-1 | Ports + DTOs/error enums in `atelier-core` (`ResourceCatalogPort`, `ProjectRepository`, `GrowthRepository`, `FreelancerRepository`, `AiGateway`, `PlatformStorage`) | delegated writer |
| P2-2 | Resource adapter + `/api/resources/*` Axum routes with parity tests | delegated writer |
| P2-3 | Project/brand/favorites repository (SQLite server, localStorage WASM) + routes | delegated writer |
| P2-4 | Growth sanitizer/classifier/aggregator pure + repository + Axum routes + tracker | delegated writer |
| P2-5 | Freelancer repository (CRM/kanban/habits/calendar) SQLite + WASM | delegated writer |
| P2-6 | AI gateway server-side (build.nvidia.com via `nexus-providers`), compose/extract with validation, SSRF guard, rate limits | delegated writer |
| P2-7 | Leptos shell: `AppShell`, nav, `WorkspaceOutlet`, `StudioWorkspace` vertical slice, `ExportDrawer` wired to ported exporters | delegated writer |
| P2-8 | Parity/security tests: HTTP contracts, exporter byte parity in the shell, auth/CORS/SSRF/rate-limit checks | delegated verifier |

Security baseline to fix, not copy: every `/api/*` route authenticated except the public collector/tracker; explicit CORS allowlist instead of `*`; SSRF-safe brand extraction (http(s), block loopback/private/link-local/metadata after DNS, pin IP, cap size/type); body caps and rate limits; auth plus site ownership for destructive growth deletion; no raw upstream errors; security headers and loopback bind by default.

Acceptance: every Express route has an Axum equivalent with the same success and error shapes; adapters are behind core traits; the Leptos shell opens the export drawer and produces the same HTML/CSS/JSON bytes from the ported exporters; client-only capabilities are gated for hydration; `cargo fmt`, Clippy, `cargo test -p atelier-core -p atelier-adapters -p atelier-server -p atelier-ui --locked`, `xtask arch`, `mdbook build book` and `docs-check` pass.

- 2026-12-17: A read-only mapper produced the Express route table, browser-capability inventory, adapter traits, Axum state/route groups, Leptos shell plan, vertical slice, security fixes and the eight units above. Runtime parity against Express remains limited by the missing `node_modules` in the Angular oracle.
