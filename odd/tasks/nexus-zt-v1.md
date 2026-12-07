# NEXUS-ZT Gateway v1.0 — Organic Task Document

## Objective
Implement the v1.0 foundation of the NEXUS-ZT zero-trust AI gateway in Rust, following `docs/nexus-zt-gateway-rust.md` (lines 1–753), as the first increment toward v5.0.

## Problem / Why
The repository currently contains only the architecture roadmap. There is no runnable gateway. The user explicitly requested development up to v5.0 and chose to start with a verified v1.0 foundation (workspace, Axum gateway, browser CDP, Mullvad network, credential store, Kimi provider) before later versions.

## Scope (authorized)
- v1.0 only: 7 phases P1–P7 as described in the roadmap.
- Use REAL crate versions verified against crates.io; correct the roadmap's pseudo-code and stale version pins.
- Self-hosted-friendly choices where the roadmap allows them.
- Never commit real secrets; use `${ENV_VAR}` references.
- Commits go directly to `main` (explicit user decision); push/PR/merge remain the user's decision.

## Constraints / Decisions
- TDD mode: UNKNOWN (no `sdd-init`, no project/session config). Do NOT invent strict TDD. Use ordinary functional checks (`cargo check`, `cargo test`).
- RDD: native mode is ON by default; per-candidate consent still required. Risk assessed per work-unit commit.
- Route: delegated-direct. Triggers observed: 4+ file exploration (explore subagent) and 2+ non-trivial file writes (writer subagent).
- Delivery strategy: user decision (2026-12-06) — ALL work commits DIRECTLY to `main`. No feature branch, no work-tree branch per task. This overrides the default `ask-on-risk` heuristic and the usual ODD feature-branch guidance. Push/PR/merge decisions remain the user's. ~400 authored changed lines per task is advisory only.
- Artifacts in English; user-facing replies in Spanish (Rioplatense, voseo).
- Crate verification already done: axum 0.8.9, tokio 1.54.1, chromiumoxide 0.9.1, gotatun 0.10.3, shadowsocks-rust 1.25.0, udp-over-tcp 0.1.10, fernet 0.2.2, keyring 4.2.0 (API changed vs doc's v3), toml 1.2.3 (doc said 0.8), reqwest 0.13.5 (doc said 0.12), sqlx 0.8, tower-http 0.6, tracing-subscriber 0.3.23.
- API hazards found: keyring 4.x uses `Entry::new(service,user)` + `get_password()`/`set_password()`/`get_secret()` (not `.get()`); fernet 0.2 uses `Fernet::generate_key()`, `encrypt(Vec<u8>)`, `decrypt(&str)`; chromiumoxide 0.9 `Browser::launch` returns `(browser, handler, stream)`; gotatun/shadowsocks snippets in the doc are pseudo-code and must be rewritten from real APIs.

## Acceptance criteria
- `cargo check --workspace` and `cargo test --workspace` pass on Windows with cargo 1.100.1.
- Gateway starts, `/health` answers, token auth rejects unauthorized requests.
- `/v1/chat/completions` forwards to Kimi K3.1 Pro via NVIDIA AI endpoint using the API key from the environment.
- No real credentials in tracked files.

## Checklist

### P1 — Workspace scaffold + configuration
- [x] Root `Cargo.toml` with `resolver = "2"` and real workspace dependencies.
- [x] Six member crates (`nexus-core`, `nexus-gateway`, `nexus-browser`, `nexus-network`, `nexus-auth`, `nexus-providers`) with minimal compiling manifests and `lib.rs`.
- [x] `crates/nexus-core/src/config.rs` with all config structs and `${ENV_VAR}` expansion.
- [x] `config/nexus-zt.toml` using environment references for secrets.
- [x] `cargo check --workspace` passes. Commit directly on `main` (646bfd9).

### P2 — Axum gateway core
- [x] `nexus-gateway` router with `/health`, `/v1/chat/completions`, `/admin/capture` (chat/capture are explicit 501 stubs until P6/P5).
- [x] Bearer-token auth middleware with constant-time comparison, trace/timeout/body-limit layers.
- [x] `cargo test`: 8 auth unit tests + 4 integration tests; live smoke test 200/401. Committed directly on `main` (8cce29a).

### P3 — Browser pool
- [ ] `nexus-browser` chromiumoxide CDP pool with LRU context manager.
- [ ] Firefox Playwright sidecar script (`scripts/firefox_sidecar.py`), optional behind config.
- [ ] Graceful degradation when no browser binary exists. Commit directly on `main`.

### P4 — Network (Mullvad-style)
- [ ] `nexus-network` WireGuard (gotatun) + Shadowsocks + udp-over-tcp modules using real APIs.
- [ ] Feature-gated / optional so `cargo check` works without root/TUN. Commit directly on `main`.

### P5 — Credential store
- [ ] `nexus-auth` SQLite store + fernet encryption + keyring 4.x master key.
- [ ] Tests with in-memory/temp DB. Commit directly on `main`.

### P6 — Kimi provider
- [ ] `nexus-providers` NVIDIA-compatible client for `moonshotai/kimi-k3.1-pro`.
- [ ] Streaming and error mapping. Commit directly on `main`.

### P7 — Deployment scripts
- [ ] systemd unit, launchd plist, Windows service wiring.
- [ ] Deployment docs. Commit directly on `main`.

## Progress / Verification evidence
- Started: 2026-12-06.
- Disk truth at start: only `docs/nexus-zt-gateway-rust.md` existed; no git repo, no Cargo project. Earlier session summary claiming scaffold files existed was incorrect and was discarded.
- P1: VERIFIED COMPLETE. Writer subagent created the scaffold; parent spot check re-ran `cargo check --workspace` PASS. Independent verifier PASS on commit `646bfd9` (base `b02a8d6`): `cargo test --workspace` 9/9, `cargo fmt --all -- --check` clean, `cargo clippy --workspace --all-targets -- -D warnings` clean, no secrets, `target/` untracked. Two LOW non-blocking observations: 18 expected unused-workspace-dependency warnings (P2–P7 deps pre-declared) and this task-doc staleness (now corrected). RDD assess returned high/unassessable (OpenCode runtime ineligible for immutable receipt review); native review could not run and the user-owned switch was not toggled.
- P2: VERIFIED COMPLETE. Commit `8cce29a` direct on `main`, not yet pushed (base `646bfd9`). Parent spot check re-ran `cargo test --workspace` PASS (21 tests). RDD assess returned high/unassessable again (OpenCode runtime ineligible for immutable receipt review); native review could not run and the user-owned switch was not toggled. Independent verifier PASS: `cargo check/test/fmt/clippy --workspace` all exit 0, no secrets, no unwrap/expect/panic!/unsafe in production, Cargo.lock consistent, auth covers all routes, health shape stable, 501 stubs present. Four LOW non-blocking observations: 10 pre-existing unused-workspace-dependency warnings, hardcoded 10 MiB body limit (spec-consistent), hand-rolled constant-time compare (criteria met; `subtle::ConstantTimeEq` would be stronger), and unused `max_concurrent_requests` (spec sketch omits it too).
- P3–P7: pending.

## Route log
- P1: delegated-direct (writer subagent for 2+ non-trivial files). Exploration was delegated to one narrow explore subagent. Independent verification delegated to a fresh-context general subagent.
- P2: delegated-direct (writer subagent for 2+ non-trivial files). Independent verifier after commit.

## Next step
Delegate one writer subagent for P3: `nexus-browser` chromiumoxide CDP pool with LRU context manager, optional Firefox Playwright sidecar (`scripts/firefox_sidecar.py`), and graceful degradation when no browser binary exists. Must use Context7 for chromiumoxide 0.9 APIs. Commit directly on `main`, then independent verification. Push the accumulated P2–P7 commits to `origin/main` at the next user-authorized sync.
