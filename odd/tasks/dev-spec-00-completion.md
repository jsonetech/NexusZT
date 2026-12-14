# DEV-SPEC-00 Completion

## Objective

Raise the real DEV-SPEC-00 / SENTINEL implementation coverage from the audited ~30% to the specified end state for the five explicitly authorized work areas, with honest tier reporting and cryptographically verified guarantees.

## Problem / Why

The read-only audit (2026-12-14) found that the structural skeleton exists but the mechanisms are stubs:

- Posture is computed in memory and never written to the signed evidence log.
- `EnforcementPort::probe()` returns a hardcoded `Tier::T1` that misreports actual enforcement.
- `nx-assurance` security guarantees (signed kill override, threshold quorum, measurement manifest, `no_std`) are incomplete.
- Formal verification (Kani / proptest) and CI parity gates are missing.
- `xtask tck` only prints a line and three architecture assertions are absent.

The user explicitly authorized completing all of it ("100% sin excepciones") in five concrete bullets.

## Scope

### In scope

- **T1** - Posture end-to-end: `probe_runtime_posture` -> signed `ReceiptKind::Posture` in `nexus-acp-wire` -> persisted with `seq`/`prevHash`; optional `posture_ref` on decision/observation without changing frozen canonical bytes.
- **T2** - Honest probes: `EnforcementPort::probe()` / `NativeE2Enforcer::probe()` report the real mechanism, returning `Tier::T0` when none exists; `apply`/`revoke` fail closed instead of `Ok(())` no-ops.
- **T3** - `nx-assurance` guarantees: Ed25519-verified kill override, real threshold quorum with signature verification + Lagrange reconstruction, measurement manifest, `#![no_std]` with `alloc`.
- **T4** - Formal verification: Kani (kill monotonicity, `reconcile_posture`), proptest (CUSUM/EWMA/canonicalization), `verify_acp_vectors.py` as a PR step on all 3 OS.
- **T5** - Real `xtask tck` (spawn/parse/report lanes A,B,C) and the three missing arch assertions (no_std, acyclic graph, binary linkage), removing silent bypasses.

### Out of scope (the spec itself defers these)

E3 kernel drivers / EV certificate, A3 hardware attestation, I2 hypervisor isolation, S7 threshold opt-in. They require external hardware or certificates and are explicitly scheduled for later phases. Any residual limitation MUST be recorded as a degraded tier, never silently claimed.

## Constraints

- Technical artifacts and code comments in English; chat in Spanish (Rioplatense).
- Conventional Commits; no `Co-Authored-By` or AI attribution.
- Work-unit commits on this feature branch; NO push, PR, or merge without explicit user authorization.
- RDD is ON by default: each work-unit commit requires native `gentle-ai review assess --cwd <repo> --agent opencode --base-ref <boundary> --committed-only --json`. Relay consent envelopes losslessly; never toggle the mode.
- Effective TDD: OFF (no `strict_dd` / `strict_tdd` config found). Write tests alongside every change and run ordinary functional checks.
- Delegation rules: 4+ file mapping -> `explore` subagent; 2+ non-trivial file writes -> one `general` writer; tests/builds -> fresh worker.
- Preserve the 17 frozen ACP vectors byte-for-byte; no canonicalization regressions.

## Authorized scope

Full read/write inside `C:\Users\sonet\Documents\GitHub\nexus-zt-rust` for the five areas above. No remote operations, no repository-wide refactors outside those areas.

## Acceptance criteria

- [ ] A `Posture` receipt is produced from a real probe, signed, appended to the evidence log with `seq`/`prevHash`, and reloadable via `load_last_chains`.
- [ ] Existing 17 golden vectors still verify byte-for-byte; new posture vectors are additive only.
- [ ] No adapter reports a tier higher than its actual mechanism; absent mechanisms report `T0` and fail closed.
- [ ] Kill override requires a verified Ed25519 signature; quorum requires k distinct valid signatures and reconstructs via Lagrange; measurement verifies a manifest.
- [ ] `nx-assurance` compiles as `#![no_std]` + `alloc` with no `std::` references and no `build.rs`.
- [ ] Kani proofs and proptests exist for the named invariants; vector parity runs as a PR step on Linux, Windows and macOS.
- [ ] `xtask tck` actually executes lanes A/B/C and reports; `xtask arch` enforces no_std, acyclic graph and binary linkage.
- [ ] All applicable `cargo test`, `cargo clippy`, `cargo run -p xtask -- arch` and vector checks pass.

## Applicable checks

- `cargo test -p nx-assurance -p nx-platform -p nx-runtime -p nx-crypto-ct -p nx-receipt-format -p nexus-acp -p nexus-acp-wire`
- `cargo test -p nexus-acp-nexus --lib`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo run -p xtask -- arch`
- `python scripts/verify_acp_vectors.py` (with `uv run --with cryptography`)
- `cargo check -p nx-assurance --no-default-features` (no_std proof)
- native RDD `gentle-ai review assess` per work-unit commit

## Tasks

### T1 - Posture end-to-end wiring
Route: delegated direct. Trigger: touches 4+ files and 2+ non-trivial writes.
- [x] T1.1 Read exact files: `libs/nx-receipt-format/src/lib.rs`, `libs/nx-receipt-format/src/canonical.rs`, `crates/nexus-acp/src/receipt.rs`, `crates/nexus-acp-wire/src/proxy.rs`, `crates/nx-runtime/src/lib.rs`, `crates/nexus-gateway/src/main.rs`, golden vectors + `scripts/verify_acp_vectors.py`.
- [x] T1.2 Add `Posture` receipt kind/payload alignment between `nx-receipt-format` and `nexus-acp` (canonical, domain-separated).
- [x] T1.3 Add optional `posture_ref` on decision/observation with `skip_serializing_if`; prove frozen vectors unchanged.
- [x] T1.4 Emit, sign and persist a posture receipt with `seq`/`prevHash`; add reload test via `load_last_chains`.
- [x] T1.5 Add additive golden vector(s) and update counts; keep `assert_eq!(vecs.len(), N)` consistent.
- [x] T1.6 Tests + checks + work-unit commit. Note: `GET /admin/acp/posture` stays read-only (idempotent); the signed receipt is emitted by the CLI `posture` subcommand and `emit_posture_receipt`. Both surfaces share `declared_base_posture()` to avoid drift.

### T2 - Honest probes and fail-closed actuators
Route: delegated direct. Trigger: touches 2+ non-trivial files plus tests.
- [ ] T2.1 `ProtocolEnforcer::probe()` derives `T1` from a real policy-engine capability signal, never a literal.
- [ ] T2.2 `NativeE2Enforcer::probe()` returns `T0` (or degrades) unless a real OS mechanism is detected; `/proc/self/status` is not seccomp detection.
- [ ] T2.3 `apply`/`revoke` return an explicit `Unsupported` error when no mechanism exists; document and test.
- [ ] T2.4 Degradation test: declared > probed => `degraded = true`, no claim above probe.
- [ ] T2.5 Tests + checks + work-unit commit.

### T3 - nx-assurance guarantees
Route: delegated direct. Trigger: touches 4+ files, new crypto logic.
- [ ] T3.1 `SignedOverride` carries signer identity + Ed25519 signature verified over canonical bytes; reject empty/forged/unsigned and enforce `target < current` for de-escalation.
- [ ] T3.2 `QuorumPort` trait + real threshold: verify k distinct Ed25519 signatures and reconstruct via Lagrange interpolation; tests for k-of-n, duplicates, forged signatures.
- [ ] T3.3 `measurement`: manifest struct with canonical hash verification, not just a digest compare.
- [ ] T3.4 `#![no_std]` + `extern crate alloc`; replace `std::collections::HashSet`; configure serde/thiserror for alloc; prove with `cargo check --no-default-features`.
- [ ] T3.5 Tests + checks + work-unit commit.

### T4 - Formal verification and CI parity
Route: delegated direct. Trigger: touches 4+ files (nx-assurance, CI workflows, scripts, vectors).
- [ ] T4.1 Kani harness: kill monotonicity (no silent de-escalation, `level>0` never Allow).
- [ ] T4.2 Kani harness: `reconcile_posture` invariants (`verified <= declared` per field, degraded flag correctness).
- [ ] T4.3 Proptest: CUSUM/EWMA numeric invariants and canonicalization (control chars, duplicate keys, floats rejected).
- [ ] T4.4 Add `verify_acp_vectors.py` step to `sentinel-ci.yml` `core-invariants` job across the 3-OS matrix.
- [ ] T4.5 Tests + checks + work-unit commit.

### T5 - xtask tck and architecture assertions
Route: delegated direct. Trigger: touches 4+ files (xtask source, CI, scripts).
- [ ] T5.1 Port `scripts/run-acp-tck.ps1` lanes A/B/C to Rust: spawn `acp-tck`, pass args, capture output, parse results, regression diff B->C, non-zero exit on failure, `--agent` support.
- [ ] T5.2 `assert_no_std` for `nx-crypto-ct` and `nx-assurance`.
- [ ] T5.3 `assert_acyclic` over the workspace dependency graph.
- [ ] T5.4 `assert_binary_linkage`: gateway binary must not link `nexus-browser`, `nexus-network`, `nexus-secrets`.
- [ ] T5.5 Remove silent bypasses at `arch.rs:46-48` and `:125-127` and fragile path heuristics.
- [ ] T5.6 Tests + checks + work-unit commit.

## Progress

| Task | Status | Commit | RDD outcome |
| --- | --- | --- | --- |
| T1 | implementation complete; verification pending | - (uncommitted) | pending |
| T2 | pending | - | - |
| T3 | pending | - | - |
| T4 | pending | - | - |
| T5 | pending | - | - |

## Verification evidence

### T1 (writer-reported, independent spot-check pending)

Writer-reported PASS: `cargo test` on nx-* packages (92 tests / 21 binaries); `cargo test -p nexus-acp-wire` (4 lib + 20 integration); `cargo test -p nexus-acp-nexus --lib` (9); `cargo test -p nx-runtime` (6 across 4 binaries); `cargo test -p nexus-gateway --lib` (100); `cargo check -p nexus-gateway` (clean); `cargo fmt --check -p nx-runtime -p nexus-gateway` (exit 0); `python scripts/verify_acp_vectors.py` (13+5 vectors) and `uv run --with cryptography` (real Ed25519). Golden v1.2 diff is additive only: 4 frozen vectors byte-for-byte intact, 1 posture vector added. `declared_base_posture()` defined in `nx-runtime/src/lib.rs` and referenced from both `admin.rs` and `main.rs`.

Known pre-existing failures outside T1 (fix in T4): `crates/nexus-acp/tests/proofs.rs:42` unexpected `cfg(kani)` (check-cfg) and `crates/nexus-acp-wire/tests/wire_lanes.rs:1076` deprecated `fetch_update`. With `-A unexpected_cfgs -A deprecated` the T1 code is clippy-clean.

Independent spot-check (fresh worker, all exit 0): `cargo test -p nx-runtime` 6 passed / 0 failed; `cargo test -p nexus-gateway --lib` 100 passed / 0 failed (incl. `posture_endpoint_matches_the_shared_declared_base_probe`); `cargo fmt --check -p nx-runtime -p nexus-gateway` exit 0; `python scripts/verify_acp_vectors.py` exit 0 (13 v1.1 + 5 v1.2 + cross-domain; uv fallback not needed). Structural: `declared_base_posture` defined at `nx-runtime/src/lib.rs:16`, referenced at `admin.rs:432` + `:599` and `main.rs:318`. Verdict: ALL PASS.

## Next step

Complete T1: independent spot-check, mirror progress to Engram, work-unit commit with Conventional Commit message, then RDD `review assess` from base `c341ed2`. Then delegate T2 (honest probes / fail-closed actuators).

## Route declarations

| Task | Route | Trigger evidence |
| --- | --- | --- |
| T1 | delegated direct | 4+ files to read, 2+ non-trivial writes, cross-crate wiring |
| T2 | delegated direct | 2+ non-trivial files + tests, capability detection design |
| T3 | delegated direct | 4+ files, crypto and no_std design decisions |
| T4 | delegated direct | 4+ files across crates, CI, scripts, vectors |
| T5 | delegated direct | 4+ files in xtask/CI/scripts, tool orchestration logic |
