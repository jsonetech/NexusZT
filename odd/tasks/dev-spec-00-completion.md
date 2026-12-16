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
- **T3** - `nx-assurance` guarantees: Ed25519-verified kill override, real threshold quorum verified as k-of-n Ed25519 signature aggregation (no Shamir/Lagrange secret reconstruction), measurement manifest, `#![no_std]` with `alloc`.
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
- [ ] Kill override requires a verified Ed25519 signature; quorum requires k distinct valid signatures (k-of-n aggregation; no secret reconstruction); measurement verifies a manifest.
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

## Continuation batch: remaining production wiring (authorized 2026-12-15)

Acceptance means a production path plus a negative test, never merely the existence of a type. No task may claim completion while its negative path is untested or its platform limitation is hidden. Do not touch the user-owned `.codegraph/`, `tmp/`, or PDF files.

- [x] **G5 — production fencing.** `FileReceiptSink::append` now delegates to `append_fenced`, which claims a per-session lease and calls `fenced_append` before the single `append_line_durably` write site; a stale generation produces a typed `SinkError` and no fallback write exists. Positive: a valid lease holder appends through the real sink; same-holder repeat appends also pass. Negative: a ghost writer is rejected by the real sink and `assert_eq!(bytes_after_ghost, bytes_before_ghost)` proves the JSONL file is byte-for-byte unchanged. Independent spot-check ALL PASS: `cargo test -p nexus-acp-nexus` 20 passed/0 failed; `cargo test -p nexus-acp-wire` 25 passed/0 failed; `cargo check -p nexus-gateway`, `cargo fmt --check -p nexus-acp-nexus`, and `cargo clippy -p nexus-acp-nexus --all-targets -- -A unexpected_cfgs -A deprecated -D warnings` all exit 0. RA-A92 is closed for the production append path. Residual limits: a restart inside the 5-second lease TTL fails closed until expiry; the sink still does not verify the detached signature (pre-existing behavior); `generation<=my_gen` is inherited lease semantics. Commit `2b3ee22`. RDD assessment from `3572a59`: `review_due=true/high_risk`, but native immutable review is unavailable on OpenCode; recorded as unavailable, not PASS.
- [x] **G1 — posture agent version.** `agentVersion: Option<String>` lives in `libs/nx-receipt-format/src/lib.rs:79-80` with `skip_serializing_if`, preserving all 18 frozen vectors byte-for-byte. Production requires a non-empty version: `PostureReceiptInput.agent_version: &'a str` (`nexus-acp-wire/src/proxy.rs:92`) is compulsory at compile time, and `emit_posture_receipt` rejects a blank value with `PostureEmitError::EmptyAgentVersion` before taking any lock or chain position (`proxy.rs:394-398`). `build_posture` emits the field through `PosturePayloadSource` (`nexus-acp/src/receipt.rs:561,585-586`); `nx-runtime` wires both emitters (`lib.rs:49-66,90-97,104-111`). Positive: `proxy.rs:1428-1436` verifies a real signed receipt carries `agentVersion` and `verify_strict` passes. Negative: `proxy.rs:1493-1535` proves an empty version leaves the sink empty and `seq == 0`, consuming no chain position; strict verification rejects an empty value at `receipt.rs:701-704`. Independent spot-check ALL PASS: `verify_acp_vectors.py` 18/18; 162 tests across seven packages; `cargo test -p nexus-gateway --lib` 100 passed; `cargo check`, `cargo fmt --check`, and `cargo clippy` clean. Golden fixtures unchanged. Commit `08beaa4`. RDD assessment from `2b3ee22`: `review_due=true/high_risk`, but native immutable review is unavailable on OpenCode; recorded as unavailable, not PASS.
- [x] **G7 — rustdoc.** Disambiguated the links as `fn@encode`/`fn@decode` in `nexus-agent/src/toon.rs:89`. Independent verification: `cargo doc -p nexus-agent --no-deps` exited 0 with zero warnings (RA-A106). Commit `3572a59`. RDD assessment from `bef2b03`: `review_due=true/high_risk`, but native immutable review is unavailable on OpenCode; recorded as unavailable, not PASS.
- [x] **G2 — predecessor reference.** Producer: `PredecessorRef` at `crates/nexus-acp/src/receipt.rs:71` (`sessionId`/`lastSeq`/`terminalHash`), `ChainRecovery.predecessors` at `:1013`, derived in `recover_chains` at `:1085`/`:1123-1136` from recovered `payload_sha256` (never hardcoded); `attach_pending_predecessor` at `crates/nexus-acp-wire/src/proxy.rs:344`/`:355` inserts `predecessorRef` before signing in four real paths (mode transition `:431`, posture `:524`, audit gap `:809`, decision/observation `:902`); productive restore at `crates/nexus-acp-nexus/src/bin/proxy.rs:41` and `crates/nexus-sentinel/src/lib.rs:102`. Consumer: `ReceiptError::ChainFork` at `receipt.rs:154`; `validate_restore_predecessors` at `:1162` rejects missing/mismatch/stray; `restore_with_predecessors` at `proxy.rs:317` validates at `:322` before `apply_restore` at `:323`; `emit_lock`, seq/prevHash monotonicity and G5 fencing intact. Positive: `crates/nexus-acp-wire/tests/respawn_chain.rs:116` real gate → log → recover → restore → emit, asserts link at `:147`, seq=1/prevHash=first_hash at `:144-145`, reload `(2, second_hash)` at `:157-164`. Negative: `respawn_chain.rs:187` missing ref → `ChainFork` at `:214` with empty sink and unchanged log; `:231` `lastSeq=99` → `ChainFork` at `:261`; `crates/nexus-acp/tests/predecessor_chain.rs:187/:212/:234` reject divergent ref, accept honest ref, reject seq regression. Independent spot-check ALL PASS: `verify_acp_vectors.py` 13+5=18/18; 142 tests in 4 packages; gateway 100 tests; `cargo check --workspace` clean; fmt/clippy clean; golden fixtures byte-identical; scope exact; G5 fence source untouched. Commit `8e50b77`. RDD assessment from `08beaa4`: `review_due=true/high_risk`, but native immutable review is unavailable on OpenCode; recorded as unavailable, not PASS.
- [ ] **G3 — close record and anchor.** Emit `SessionEndPayload` at real session close, with an anchor obtained through `anchor_with_failover`. Positive: verifiable non-None anchor. Negative: truncation after close is detected by anchor mismatch.
- [ ] **G6 — one authoritative TCK runner.** Prefer removing the legacy PowerShell wrapper and updating CI to the Rust runner. If parity is retained instead, a deliberate divergence must fail the conformance check.
- [x] **G4 — K2 custody service and IPC.** Implemented `IpcChannel` (`crates/nx-signer-service/src/lib.rs:23` with `name`, `max_message_size`, `session_timeout`, `rate_limit_per_peer`, rate-tracking `HashMap`), `setup_acl()` (`:158`, rejects `LocalSystem`, empty/shared peers, non-8-byte `key_id`), and `verify_platform()` (`:203`, always returns non-`Vec<String>` with `platform: <os>`). 17 tests, all passing. Independent spot-check ALL PASS: `cargo test -p nx-signer-service` 17/0; `cargo clippy`, `cargo fmt --check`, `cargo check` all exit 0. Residual: `verify_platform` edition/entitlement/kvm checks are deliberately honest (Windows edition not confirmable from std alone; macOS ESF flagged as not implemented); `setup_acl` derives `SecretKeyBytes` internally from `key_id`. Commit `5502ecc`. RDD assessment from `4776211`: native immutable review unavailable on OpenCode; recorded as unavailable, not PASS.
- [x] **RA-A101 — receipt-type census.** Extended `xtask arch` with `assert_no_platform_mechanism_claims` (`xtask/src/arch.rs:587`), wired into `run_all` after `assert_single_platform_crate` (`arch.rs:37`). The gate scans `nx-platform` probe bodies and fails when T2/T3 is claimed without real detection (`if`, `match`, `.load(`, `read_to_string`, `std::fs::`, `std::env::`, `#[cfg(`, etc.). New `xtask/tests/arch_platform_claims.rs` with 5 tests: rejects hardcoded T2/T3 without detection, accepts T2 with real detection, accepts T0/T1 stub mode (warning only), accepts source without probe. Independent spot-check ALL PASS: `cargo test -p xtask` all green; `cargo clippy -p xtask --all-targets -- -D warnings` clean; `cargo fmt --check` exit 0; `cargo run -p xtask -- arch` PASS. Residual: heuristic over probe() bodies (keyword/substring patterns), not full semantic analysis; only `nx-platform` is checked. Commit `cdcf7b2`. RDD assessment from `4776211`: native immutable review unavailable on OpenCode; recorded as unavailable, not PASS.

## Tooling and enterprise documentation batch (authorized 2026-12-15)

User intent: execute G3, then implement and execute the listed tools, and after all implementations correct and update every repository documentation file, restructure the documentation to enterprise grade, remove obsolete documentation or files, and complete the official documentation to production/release level. No push, PR, or merge is authorized.

### Acceptance gates
- G3 remains governed by the gate above: a production close record with a verifiable non-None anchor plus a negative truncation test. A struct alone does not pass.
- Tooling must be installed or adopted where useful, wired into the repository, and exercised with real commands. Report honestly if a tool cannot be installed or executed in this environment; never fabricate a successful run.
- `log`: structured logging is already present via `tracing`; assess and document the relationship, and add the `log` bridge only if it materially improves the product. Do not add a second logging facade without a concrete consumer.
- `cargo-edit`: install/adopt for dependency changes; demonstrate `cargo add`/`cargo set-version` on a real, reviewable change or show the dry-run command and why no change was needed.
- `cargo-deny`: `deny.toml` already exists; run the audit/advisories/licences/bans checks and fix actionable findings within scope.
- `rustdoc`: all public crates must build documentation with `-D warnings`; G7 already cleared `nexus-agent`, and the remaining crates must be checked.
- `mdBook`: create or restructure a production `book/` with `book.toml`, `SUMMARY.md`, architecture, operations, security, ACP, sentinel, and release chapters; build it with `mdbook build`.
- `cross`: verify the CI target matrix and use `cross` where a cross-compiled target is genuinely required; report unsupported targets instead of pretending they pass.
- `rust-analyzer`: add or align `.rustfmt.toml`/`rust-analyzer.toml` and workspace configuration so the documented developer workflow is reproducible; do not require unstable rustfmt options unless the pinned toolchain supports them.
- Syn/quote and rustfmt reference material pasted by the user is input for decisions, NOT a mandate to add procedural macros or unstable rustfmt settings. Only use it where the repo has a real need.

### Documentation scope
- Inventory all current docs, identify obsolete/duplicated files, and propose removals or redirects before deleting anything outside generated outputs.
- Produce a single coherent documentation map: README, architecture, ACP policy, sentinel assurance, operations/deployment, security, CI/tooling, release/versioning, and API/rustdoc entry points.
- Keep generated docs (`target/`, and the user's untracked `.codegraph/`, PDF, and `tmp/`) untouched.

### Route declarations
| Task | Route | Trigger evidence |
|------|-------|-----------------|
| New tooling inventory | direct inline (user override) | explicit user instruction: no subagents |
| Tooling integration | direct inline (user override) | explicit user instruction: no subagents |
| Enterprise documentation rewrite | direct inline (user override) | explicit user instruction: no subagents |
| G3 + remaining wiring | delegated direct | Production lifecycle and adversarial tests |

### Verification requirements
Every task reports exact `<command>: <observed result>`, changed files, and residual limitations. A fresh worker spot-checks at least one reported command before each work-unit commit. RDD remains enabled; the known OpenCode native-review transport limitation is recorded as unavailable, never converted into an artificial PASS.

### Continuation route declarations

| Task | Route | Trigger evidence |
|------|-------|-----------------|
| G5 | delegated direct | Sink/lease/startup coordination plus adversarial tests |
| G1 | delegated direct | Receipt schema, two emitters, vectors, and negative proof |
| G7 | direct inline if isolated to two doc links; otherwise delegated | Mechanical documentation edit |
| G2 | delegated direct | Producer/loader/respawn lifecycle across modules |
| G3 | delegated direct | Session lifecycle, anchor providers, persistence, truncation tests |
| G6 | delegated direct | Runner and CI workflow changes |
| G4 | delegated direct | New service, IPC boundary, ACL setup, and platform verification |
| RA-A101 | delegated direct | Architecture assertion and negative fixture |

### Continuation verification requirements

Every delegated task must report exact `<command>: <observed result>`, changed files, and residual limitations. A fresh worker independently spot-checks at least one reported command before each work-unit commit. RDD remains enabled by default; the known OpenCode native-review transport limitation is recorded as unavailable, never converted into an artificial PASS.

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
- [x] T2.1 `ProtocolEnforcer::probe()` derives `T1` from a real policy-engine capability signal, never a literal.
- [x] T2.2 `NativeE2Enforcer::probe()` returns `T0` (or degrades) unless a real OS mechanism is detected; `/proc/self/status` is not seccomp detection.
- [x] T2.3 `apply`/`revoke` return an explicit `Unsupported` error when no mechanism exists; document and test.
- [x] T2.4 Degradation test: declared > probed => `degraded = true`, no claim above probe.
- [x] T2.5 Tests + checks + work-unit commit (independent spot-check ALL PASS; see Verification evidence).

### T3 - nx-assurance guarantees
Route: delegated direct. Trigger: touches 4+ files, new crypto logic.
- [x] T3.1 `SignedOverride` carries signer identity + Ed25519 signature verified over canonical bytes; reject empty/forged/unsigned and enforce `target < current` for de-escalation.
- [x] T3.2 `QuorumPort` trait + real threshold: verify k distinct Ed25519 signatures via k-of-n aggregation (user-approved 2026-12-14; NO Shamir/Lagrange secret reconstruction — documented honestly at `quorum.rs:59-66`); tests for k-of-n, duplicates, forged signatures.
- [x] T3.3 `measurement`: manifest struct with canonical hash verification, not just a digest compare.
- [x] T3.4 `#![no_std]` + `extern crate alloc`; replace `std::collections::HashSet` with `alloc::collections::BTreeSet`; configure serde/thiserror for alloc; prove with `cargo check --no-default-features`.
- [x] T3.5 Tests + checks + work-unit commit (independent spot-check ALL PASS; see Verification evidence).

### T4 - Formal verification and CI parity
Route: delegated direct. Trigger: touches 4+ files (nx-assurance, CI workflows, scripts, vectors).
- [x] T4.1 Kani harness: kill monotonicity (no silent de-escalation, `level>0` never Allow). VERIFIED in WSL2 Kali (Kani 0.68.0 + CBMC 6.11.0): all 6 assertions SUCCESS.
- [x] T4.2 Kani harness: `reconcile_posture` invariants (`verified <= declared` per field, degraded flag correctness). VERIFIED in WSL2 Kali: all 5 assertions SUCCESS.
- [x] T4.3 Proptest: CUSUM/EWMA numeric invariants and canonicalization (control chars, duplicate keys, floats rejected). 8 properties, all executed and passing.
- [x] T4.4 Add `verify_acp_vectors.py` step to `sentinel-ci.yml` `core-invariants` job across the 3-OS matrix.
- [x] T4.5 Tests + checks + work-unit commit (independent spot-check ALL PASS; see Verification evidence).

### T5 - xtask tck and architecture assertions
Route: direct inline per explicit user override ("Ejecuta todo lo restante pendiente de forma inline sin lanzar subagentes!!"). Trigger evidence: user instruction overrides the delegation route for the remaining work.
- [x] T5.1 Port `scripts/run-acp-tck.ps1` lanes A/B/C to Rust: real `acp-tck` process execution, args/env, stdout/stderr/exit capture, report parsing, B->C regression diff, non-zero exit on failure, `--agent` support, and fake-executor/fixture tests. The PowerShell script is now a thin wrapper over `cargo run -p xtask -- tck`.
- [x] T5.2 `assert_no_std` for `nx-crypto-ct` and `nx-assurance` (crate-root `#![no_std]` gate T5a-2a + production `std::` lexical scan T5a-2b; independent spot-check ALL PASS).
- [x] T5.3 `assert_acyclic` over the workspace dependency graph (T5a-1; independent spot-check ALL PASS).
- [x] T5.4 `assert_binary_linkage`: `nexus-sentinel` (user-approved ACP/enforcement binary split) must not link `nexus-browser`, `nexus-network`, `nexus-secrets`; gate passes.
- [x] T5.5 Remove silent bypasses and fragile path heuristics (`dependency_closure` is Result/fail-closed; `package_area` uses workspace-relative paths; BINSEC crate required and proc-macro dependencies rejected).
- [x] T5.6 Tests + inline checks ALL PASS; work-unit commit 38f8fb5.

## Progress

| Task | Status | Commit | RDD outcome |
| --- | --- | --- | --- |
| T1 | complete | 9bd8a46 | unavailable (native transport unsupported on opencode; review_due=true/high_risk, no artificial PASS) |
| T2 | complete | 4ca3266 | unavailable (native transport unsupported on opencode; review_due=true/high_risk, no artificial PASS) |
| T3 | complete | e11911c | unavailable (native transport unsupported on opencode; review_due=true/high_risk, no artificial PASS) |
| T4 | complete | 8a79da2 | unavailable (native transport unsupported on opencode; review_due=true/high_risk, no artificial PASS) |
| T5 | complete | T5a-1: 6d01cf7; T5a-2a: 3abbd10; T5a-2b: 8e73e22; T5a-3: eba2c61; T5b: 38f8fb5 | unavailable (native transport unsupported on opencode; no artificial PASS) |
| G3 | complete | 40df9ba | unavailable (native transport unsupported on opencode; review_due=true/high_risk, no artificial PASS) |
| G4 | complete | 5502ecc | unavailable (native transport unsupported on opencode; review_due=true/high_risk, no artificial PASS) |
| G6 | complete | 33e71f7 | unavailable (native transport unsupported on opencode; review_due=true/high_risk, no artificial PASS) |
| RA-A101 | complete | cdcf7b2 | unavailable (native transport unsupported on opencode; review_due=true/high_risk, no artificial PASS) |

### G3 - Session close record + external anchor
Route: delegated direct. Trigger: touches 4+ files (proxy.rs, receipt.rs, anchor.rs, nx-receipt-format) plus persistence and truncation tests.
- [x] G3.1 Add `SessionEnd` to `ReceiptKind` in `nexus-acp/src/receipt.rs` aligned with `SessionEndPayload` in `libs/nx-receipt-format/src/lib.rs:85-91` (record_count, session_hash, duration_ms, anchor: Option<String>), canonical and domain-separated.
- [x] G3.2 Add `emit_session_end_receipt` to `ProxyGate` in `crates/nexus-acp-wire/src/proxy.rs` following the `emit_posture_receipt` pattern: seq/prevHash chain, Ed25519 signing, sink append with rollback on failure, chain advance only on success.
- [x] G3.3 Wire `anchor_with_failover` from `crates/nexus-acp-nexus/src/anchor.rs:47` into the close record: the `anchor` field of `SessionEndPayload` carries the TSA-anchored root hash when an anchor provider succeeds; `Pending` when all providers fail (never an unsigned local clock).
- [x] G3.4 Close-gate enforcement: after `SessionEnd` is emitted and anchored, any attempt to truncate/replay the session queue fails closed if the anchor root does not match the recorded close anchor (verify_close_anchor).
- [x] G3.5 Tests: positive close+anchor flow, anchor-mismatch fail-closed on truncate/replay, all-providers-fail → Pending with no anchor claim, reloadable via `load_last_chains`; work-unit commit 40df9ba.

## Verification evidence

### T1 (writer-reported + independent spot-check ALL PASS; committed 9bd8a46)

Writer-reported PASS: `cargo test` on nx-* packages (92 tests / 21 binaries); `cargo test -p nexus-acp-wire` (4 lib + 20 integration); `cargo test -p nexus-acp-nexus --lib` (9); `cargo test -p nx-runtime` (6 across 4 binaries); `cargo test -p nexus-gateway --lib` (100); `cargo check -p nexus-gateway` (clean); `cargo fmt --check -p nx-runtime -p nexus-gateway` (exit 0); `python scripts/verify_acp_vectors.py` (13+5 vectors) and `uv run --with cryptography` (real Ed25519). Golden v1.2 diff is additive only: 4 frozen vectors byte-for-byte intact, 1 posture vector added. `declared_base_posture()` defined in `nx-runtime/src/lib.rs` and referenced from both `admin.rs` and `main.rs`.

Known pre-existing failures outside T1 (fix in T4): `crates/nexus-acp/tests/proofs.rs:42` unexpected `cfg(kani)` (check-cfg) and `crates/nexus-acp-wire/tests/wire_lanes.rs:1076` deprecated `fetch_update`. With `-A unexpected_cfgs -A deprecated` the T1 code is clippy-clean.

Independent spot-check (fresh worker, all exit 0): `cargo test -p nx-runtime` 6 passed / 0 failed; `cargo test -p nexus-gateway --lib` 100 passed / 0 failed (incl. `posture_endpoint_matches_the_shared_declared_base_probe`); `cargo fmt --check -p nx-runtime -p nexus-gateway` exit 0; `python scripts/verify_acp_vectors.py` exit 0 (13 v1.1 + 5 v1.2 + cross-domain; uv fallback not needed). Structural: `declared_base_posture` defined at `nx-runtime/src/lib.rs:16`, referenced at `admin.rs:432` + `:599` and `main.rs:318`. Verdict: ALL PASS.

### T2 (writer-reported PASS + independent spot-check ALL PASS; complete)

Writer-reported PASS: `cargo test -p nx-platform -p nx-runtime` 17 passed / 0 failed across 6 binaries; `cargo check -p nexus-gateway` clean; `cargo fmt --check` clean; `cargo clippy -p nx-platform -p nx-runtime --all-targets -- -A unexpected_cfgs -A deprecated -D warnings` clean. RED observed first (4 stub tests failed on `T1`/`T2` vs `T0` and two `Ok(())` fail-closed violations), then GREEN. Files changed: `nx-platform/src/lib.rs`, `nx-platform/src/e2.rs`, new `nx-platform/tests/degradation.rs`; `Cargo.toml` and `Cargo.lock` restored unchanged. Residual honest limitations: protocol T1 is assertion-based (no production actuator sets the capability signal, so production probes T0 and declared T1 degrades); E2 is T0 on Windows/macOS and only a partial nonzero-`Seccomp:` mode on Linux; `apply`/`revoke` always fail closed (install-once mechanisms). No tier is claimed above the real mechanism.

Independent spot-check (fresh worker with shell, all exit 0): `cargo test -p nx-platform -p nx-runtime` 17 passed / 0 failed across 6 binaries; `cargo check -p nexus-gateway` clean; `cargo fmt --check -p nx-platform -p nx-runtime -p nexus-gateway` exit 0; `cargo clippy -p nx-platform -p nx-runtime --all-targets -- -A unexpected_cfgs -A deprecated -D warnings` exit 0. Scope clean: only `nx-platform/src/lib.rs`, `nx-platform/src/e2.rs`, new `nx-platform/tests/degradation.rs` plus this tracker; no changes to nx-assurance, CI, scripts, xtask, core crates, Cargo.lock or frozen vectors. A first `explore`-type spot-check lacked a shell and reported PARTIAL honestly (source claims confirmed by path:line, commands not run); the `general`-type worker completed the command verification. Verdict: ALL PASS.

### T3 (writer-reported PASS + independent spot-check ALL PASS; complete)

Writer-reported PASS: `cargo test -p nx-assurance` 26 passed / 0 failed across kill (SignedOverride identity + real Ed25519 verify_strict over canonical bytes; rejects empty, forged, unsigned signatures and `target >= current`; `permits_allow` only in Operational), quorum (k-of-n Ed25519 signature aggregation: k distinct valid signatures, duplicate signer rejection via BTreeSet, zero/insufficient threshold errors; 7 tests), measurement (Manifest with canonical_bytes sorted by name, length-prefixed fields and fixed 32-byte digest; `verify_manifest` fail-closed; 7 tests), posture/review/cusum/ewma tests still green. `cargo check -p nx-assurance --no-default-features` (no_std path OK); `cargo check -p nx-runtime -p nexus-gateway` clean; `cargo fmt --check -p nx-assurance` exit 0; `cargo clippy -p nx-assurance --all-targets -- -A unexpected_cfgs -A deprecated -D warnings` clean. RED observed first (stub tests failed), then GREEN. Files: `nx-assurance/Cargo.toml`, `src/{lib,kill,quorum,measurement,spi,review}.rs`, `Cargo.lock` (ed25519-dalek dep edge). `#![no_std]` at `lib.rs:1`, `extern crate alloc` at `lib.rs:4`, no `std::` in `src/*.rs`; quorum note of honest design at `quorum.rs:59-66` (user-approved 2026-12-14: k-of-n, no Shamir/Lagrange).

Independent spot-check (5 commands, all exit 0): same results as writer; code claims confirmed by path:line (kill.rs:20, :40-51, :69-71, :96-98, :116-118; quorum.rs:37, :59-66, :83-87, :97-102; measurement.rs:27, :36, :44-57, :62-85; lib.rs:1, :2, :4, :7-8). Scope clean: only `crates/nx-assurance/*`, `Cargo.lock`, and this tracker; no changes to other crates, CI, scripts, xtask, vectors. Known honest limitations: quorum is signature aggregation (no secret reconstruction); serde/thiserror/sha2/ed25519-dalek declared direct (not workspace=true) due to default-features=false warnings; actor excluded from signed kill message (documented `kill.rs:24-25`); `QuorumShare::signer_id` changed String→`[u8;32]`; old `verify_quorum_threshold` removed (no consumers).

### T4 (writer-reported PASS + independent spot-check ALL PASS; complete)

Writer-reported PASS: `cargo test -p nx-assurance` 31 passed / 0 failed; `cargo check -p nx-assurance --no-default-features`; `cargo test -p nexus-acp` 81 passed / 0 failed (including 3 new property tests); `cargo test -p nexus-acp-wire` 24 passed / 0 failed; `cargo clippy -p nx-assurance -p nexus-acp -p nexus-acp-wire --all-targets -- -D warnings` clean WITHOUT any -A suppressions; `cargo fmt --check` clean; PyYAML parse of sentinel-ci.yml OK; `uv run --with cryptography python scripts/verify_acp_vectors.py` verified 13 frozen v1.1 + 5 frozen v1.2 + cross-domain rejection; golden vectors unchanged. Kani proofs written at kill.rs:335-397 and posture.rs:58-110 (monotonicity, verified<=declared, degraded flag) but NOT executed: `cargo kani --version` returns no such command, so they are CI-only/compile-gated. Proptest properties: CUSUM finite/nonnegative, EWMA convex-hull + alpha clamp, canonical control chars / duplicate keys / floats rejected (nexus-acp/tests/canonical_properties.rs). Lint fixes: check-cfg for kani added in both Cargo.tomls; deprecated fetch_update replaced by compare_exchange loop in wire_lanes.rs:1074-1088. Cargo.lock regenerated by spot-check: only proptest + 11 transitive packages (bit-set, bit-vec, borsh, borsh-derive, core_detect, proptest, quick-error, rand_xorshift, rusty-fork, unarray, wait-timeout), no unrelated version bumps.

Independent spot-check (fresh general worker with shell, 9 commands all exit 0): same test/clippy/fmt/vector results as writer; code claims confirmed by path:line (kill.rs:335-336,352,354,374-381,390-397; posture.rs:58-59,84-110,161-205; nx-assurance/Cargo.toml:21-25; nexus-acp/Cargo.toml:15-20; canonical_properties.rs:6-46; wire_lanes.rs:1074-1088 with no fetch_update remaining; sentinel-ci.yml:9-22 with 3-OS matrix intact and frozen-vector step). Scope clean: only sentinel-ci.yml, Cargo.lock, wire_lanes.rs, nexus-acp/Cargo.toml, nx-assurance/Cargo.toml, kill.rs, posture.rs, canonical_properties.rs (new), plus this tracker. Verdict: ALL PASS.

Follow-up formal execution in WSL2 Kali (user-reported installed resources, independently verified): Kani 0.68.0 + CBMC 6.11.0 ran `CARGO_TARGET_DIR=/tmp/nexus-zt-kani-target cargo kani -p nx-assurance` from `/mnt/c/Users/sonet/Documents/GitHub/nexus-zt-rust` with exit 0: 2 successfully verified harnesses, 0 failures. `kill::kani_proofs::monotonic_without_valid_override_and_allow_only_operational` VERIFIED (0 of 12918 failed, 2220 unreachable); `posture::kani_proofs::reconciliation_is_bounded_and_degrades_exactly` VERIFIED (0 of 49 failed). `cargo kani -p nexus-acp --tests` also VERIFIED the pre-existing `kani_amount_min_decimals_bounded` harness. BINSEC 0.11.3 is installed at `/home/sonetech/.opam/default/bin/binsec` (`-version`, not `--version`). No source or Cargo.lock changes resulted. Remaining Kani limitations: unsupported constructs would fail only if reachable; atomics are modeled sequentially.

### T5a-1 (assert_acyclic; writer-reported PASS + independent spot-check ALL PASS)

Writer implemented the workspace-only dependency graph in `xtask/src/arch.rs`: `run_all` wiring at :14, fail-closed metadata/graph construction at :45-82, deterministic Kahn cycle detection at :87-133. New `xtask/tests/arch_cycles.rs` proves a synthetic cycle is rejected (:7-20) and an acyclic graph is accepted (:22-31). No `xtask/src/main.rs` change was needed.

Independent spot-check (fresh general worker with shell, all exit 0): `cargo test -p xtask` (2 passed / 0 failed), `cargo clippy -p xtask --all-targets -- -D warnings`, `cargo fmt --check -p xtask`, and `cargo run -p xtask -- arch` (`xtask arch: all purity assertions passed`). Scope clean: `xtask/src/arch.rs`, new `xtask/tests/arch_cycles.rs`, plus this tracker. Verdict: ALL PASS. Residual limitation: no separate malformed-metadata fixture; the real metadata path is covered by the arch run.

### T5a-2a (crate-root no_std; writer-reported PASS + independent spot-check ALL PASS)
- `run_all` asserts `#![no_std]` for both `nx-crypto-ct` and `nx-assurance` (`xtask/src/arch.rs:35-37`).
- Metadata, library-target, source-path, and missing-attribute paths fail closed (`arch.rs:47-71`); pure helper `has_no_std_attribute` accepts whitespace and rejects commented attributes (:76-83).
- New `xtask/tests/arch_no_std.rs:7-25` covers plain, whitespace, missing, and commented attributes.
- Independent spot-check: `cargo test -p xtask` 6 passed/0 failed; `cargo clippy -p xtask --all-targets -- -D warnings` exit 0; `cargo fmt --check -p xtask` exit 0; `cargo run -p xtask -- arch` PASS.
- Scope: `xtask/src/arch.rs`, new `xtask/tests/arch_no_std.rs`, and this tracker (which also carries the WSL2 Kani evidence). The production `std::` scan remains pending as T5a-2b.

### T5a-2b (production std:: scan; writer-reported PASS + independent spot-check ALL PASS)

- `run_all` now calls `assert_no_std_paths` for both `nx-crypto-ct` and `nx-assurance` (`xtask/src/arch.rs:37-40`).
- Fail-closed cargo-metadata lookup and recursive source enumeration live at `arch.rs:88-159`; missing packages, targets, unreadable directories, empty source sets, and unreadable files return errors.
- The pure lexical scanner `has_std_path` (`arch.rs:161-297`) skips line/nested block comments, quoted strings, chars/lifetimes, and raw strings, and only accepts `std::` at an identifier boundary.
- New `xtask/tests/arch_std_paths.rs:7-54` adds seven tests: rejects `std::collections::BTreeSet`; accepts `alloc`/`core`; ignores line comments, block comments, strings, raw strings, chars, and lifetimes.
- Independent spot-check: `cargo test -p xtask` = 13 passed / 0 failed (2 cycle + 4 crate-root + 7 std-path tests); `cargo clippy -p xtask --all-targets -- -D warnings` = exit 0; `cargo fmt --check -p xtask` = exit 0; `cargo run -p xtask -- arch` = PASS (`xtask arch: all purity assertions passed`).
- Scope: only `xtask/src/arch.rs` (+216/-2) and new `xtask/tests/arch_std_paths.rs`. No production `std::` usage was found in either target crate.
- Limitation: this is a lexical scanner, not a full Rust parser; it does not resolve aliases or whitespace/comment-separated paths. Fail-closed I/O was verified by inspection rather than fault injection.

### T5a-3 (binary linkage + fail-closed arch gates + nexus-sentinel packaging; inline verification ALL PASS)

- The new binary-linkage gate initially failed on a real violation: `nexus-gateway` linked `nexus-network` and `nexus-secrets`. The user chose **"Refactorizar empaquetado (Recommended)"**.
- Moved `BudgetGuardView` from `nexus-acp-nexus` to `nexus-agent/src/acp_budget.rs` using the real `nexus_acp::{BudgetState, BudgetView, Scope}` API; `nexus-acp-nexus` no longer depends on `nexus-agent`.
- Added `crates/nexus-sentinel` with `run_acp_setup`, `run_acp_mode`, `run_acp_agent_mode`, `run_posture_mode`, `run_verify_mode`, root parsing tests, and a CLI. `nexus-gateway` now calls `nexus_sentinel::run_*` instead of duplicating ACP functions.
- Retargeted the P2-09 arch gate to the user-approved ACP/enforcement binary `nexus-sentinel`; its dependency closure contains no `nexus-browser`, `nexus-network`, or `nexus-secrets`.
- Fail-closed hardening: `dependency_closure` returns Result and errors on missing resolve/root/node/package; `package_area` uses workspace-relative path parsing instead of substring heuristics; BINSEC eligibility requires the crate and rejects proc-macro targets/dependencies as well as build.rs.
- Commands: `cargo test -p nexus-sentinel -p xtask` PASS (4 sentinel + 17 xtask); `cargo test -p nexus-agent -p nexus-acp-nexus -p nexus-gateway --lib` PASS (65 + 9 + 100); `cargo check -p nexus-gateway` PASS; `cargo clippy -p nexus-sentinel -p nexus-gateway -p xtask --all-targets -- -D warnings` PASS; `cargo run -p xtask -- arch` PASS.
- Scope: `xtask/src/arch.rs`, `xtask/tests/arch_binary_linkage.rs`, new `crates/nexus-sentinel`, new `crates/nexus-agent/src/acp_budget.rs`, manifests, `Cargo.lock`, gateway main, `nexus-acp-nexus` lib.
- Limitation: the network/dashboard gateway still links network/secrets by design; P2-09 is enforced on the separated ACP/enforcement binary approved by the user.

### T5b (real Rust TCK runner; inline checks ALL PASS; committed 38f8fb5)

- Replaced the `xtask tck` stub with a real Rust port of `scripts/run-acp-tck.ps1`: validated/deduped lanes A/B/C, release proxy prebuild, `uv tool install` of the pinned `acp-tck`, real `std::process::Command` execution, stdout/stderr/exit capture, parallel A/B then C execution, structured JSON report parsing, single-version/schema enforcement, B->C regression detection, increased-skip rejection, and fail-closed missing-report/nonzero-exit behavior.
- Added `--agent`, `--tck-tag`, `--auth-method`, `--out-dir`, `--filter`, and `--cache-lane-a` CLI options. Lane A cache keys include the agent binary SHA-256 (or command string), TCK tag, ACP SDK/schema versions from `Cargo.lock`, and filter.
- Rewrote `scripts/run-acp-tck.ps1` as a thin wrapper over `cargo run -p xtask -- tck`, preserving its existing parameter contract so nightly CI uses the Rust runner.
- Verification: `cargo fmt --check -p xtask` PASS; `cargo test -p xtask` PASS (24 tests: 17 architecture + 7 TCK); `cargo clippy -p xtask --all-targets -- -D warnings` PASS; `cargo run -p xtask -- arch` PASS; `cargo run -p xtask -- tck --help` PASS. The 7 TCK tests cover lane parsing, lockfile versions, missing/mismatched versions, regressions, skip growth, fake-executor A/B/C command specs, nonzero-lane failure, and fail-closed regression reporting.
- Follow-up live verification (2026-12-15): the real `acp-tck` 0.5.0 suite ran against `target/release/nexus-sentinel.exe acp-agent` on Windows. Initial failures were fixed in `nexus-acp-wire` (conditional terminal auth, `agentInfo`, cwd/session validation, initialize guard, stdio MCP handshake) and `xtask` Lane A now tokenizes the agent command for the suite's `shlex.join` round-trip. Final result: exit 0; lanes A/B/C all `conformant=true` with MANDATORY 36 PASS / 0 FAIL, ADVISORY 17 PASS / 0 FAIL, INFORMATIONAL 4 PASS / 0 FAIL, CAPABILITY 53 SKIPPED; no B->C regressions. Full evidence: `target/tck-live.log` and `target/tck-reports/`. `tmp/` remains user-owned and untouched/untracked.

### G3 (writer-reported PASS + independent spot-check ALL PASS; commit pending)

Writer-reported PASS: `cargo test -p nexus-acp -p nexus-acp-wire` → nexus-acp 80 passed / 0 failed, nexus-acp-wire 33 passed / 0 failed (total 113 passed / 0 failed); `cargo check -p nexus-acp-wire` exit 0; `cargo fmt --check -p nexus-acp-wire -p nexus-acp` exit 0; `cargo clippy -p nexus-acp-wire -p nexus-acp --all-targets -- -D warnings` exit 0. Code claims confirmed by path:line: `ReceiptKind::SessionEnd` at `receipt.rs:46`; `emit_session_end_receipt()` at `proxy.rs:637`; `session_close_anchors` field `:226`, init `:298`, accessor `:721`, enforcement `verify_close_anchor()` `:731`; double-close `SessionAlreadyClosed` `:654`; post-close posture replay `PostureEmitError::SessionClosed` `:554`; tests `:1869`, `:1894`, `:1932`, `:1957`, `:1987`. Scope clean: only `crates/nexus-acp-wire/src/proxy.rs`, `crates/nexus-acp/src/lib.rs`, `crates/nexus-acp/src/receipt.rs`; no `Cargo.lock`, no golden-vector regressions, no other crates touched.

Independent spot-check (fresh general worker with shell, all exit 0): same test/check/fmt/clippy results as writer; path:line claims confirmed verbatim. Verdict: ALL PASS.

### Tooling and enterprise documentation batch (writer-reported + inline verification ALL PASS)

**Tools installed and exercised:**
- `mdBook v0.5.4` — `cargo install mdbook` exit 0; `mdbook --version` → v0.5.4; `mdbook build book/` exit 0 (book generated at `book/book/`).
- `cargo-deny v0.22.3` — `cargo install cargo-deny` exit 0; `cargo deny check` exit 1 with 2 pre-existing findings: `tiktoken-rs` (Cargo.toml:111) and `tokenizers` (Cargo.toml:112) unused workspace dependencies (not introduced by this batch; honest report, not fixed as out of scope). `advisories ok`, `sources ok`, `bans FAILED` (only the 2 unused-dep errors).
- `cross v0.2.5` — `cargo install cross` exit 0; `cross --version` → v0.2.5. Cross-compilation not tested in this environment (CI job reports honestly and exits 0).
- `log` — assessed: `tracing` already present; no `log` bridge added (no material improvement, no concrete consumer).
- `cargo-edit` — available via `cargo install cargo-edit`; no `cargo add`/`cargo set-version` needed (no dependency changes in this batch).
- `rustdoc` — `$env:RUSTDOCFLAGS="-D warnings"; cargo doc --workspace --no-deps` exit 0 after fixing 5 broken intra-doc links in pre-existing source: `nexus-agent/src/toon.rs:89` (G7, `fn@encode`/`fn@decode`), `nexus-context/src/agent_safe.rs:77` (`fn@encode`/`fn@decode`), `nexus-context/src/lab/runner.rs:3` (removed private `detect_format` link), `nexus-context/src/bin/toon-lab.rs:27` (removed `CountingAllocator` link), `nexus-crypto/src/tls.rs:88,104` (removed private `native_root_store` link ×2), `nexus-gateway/src/service.rs:9,25` (removed private `service_main`/`ServiceError` links), `nexus-acp-wire/src/proxy.rs:625` (removed `emit_posture_receipt` link).
- `rust-analyzer` — `.rustfmt.toml` created with stable-only options (edition 2021, max_width 100, newline_style Unix, hard_tabs false, tab_spaces 4, reorder_imports, reorder_modules). Unstable options omitted per pinned toolchain (stable).

**Documentation restructured (enterprise grade):**
- `book/book.toml` — mdBook config (title, authors, description, language, src, build-dir).
- `book/SUMMARY.md` — documentation map: README, Architecture, ACP Policy, Sentinel Assurance, Operations (deployment, release), Security (assurance, release-gate, receipt-integrity, control-matrix, audit-completeness, dependencies), CI/Tooling, API/rustdoc, Gateway, Specifications (DEV-SPEC-00 + 3 obsolete OLD-DEV-SPEC).
- `book/architecture.md` — core principles, tier model E/I/A/K, workspace layout, guarantees S0–S7.
- `book/acp-policy.md` — receipt kinds, evidence chain, canonical serialization, ports (E/I/A/K), fail-closed rules.
- `book/sentinel-assurance.md` — signed kill override, k-of-n quorum, measurement manifest, no-std compliance.
- `book/operations/deployment.md` — self-hosted deployment, tier table, entry points.
- `book/operations/release.md` — release gates, versioning, cargo deny config.
- `book/security/assurance.md` — tier guarantees, kill switch, custody service, fencing (G5).
- `book/security/release-gate.md` — pre-release checklist, binary linkage P2-09, no-std proof, tier honesty.
- `book/security/receipt-integrity.md` — evidence chain, canonical serialization, signature verification, predecessor ref (G2), session close + anchor (G3).
- `book/security/control-matrix.md` — control/ID/implemented/tier/notes matrix with honest limitations.
- `book/security/audit-completeness.md` — coverage by area, honest limitations, RDD status.
- `book/security/dependencies.md` — deny.toml contents, key deps by crate, workspace isolation rules.
- `book/ci-tooling.md` — CI jobs table, tooling acceptance table, rustfmt config notes.
- `book/api.md` — public API entry points for sentinel, gateway, signer service.
- `book/gateway.md` — gateway responsibilities and P2-09 boundary.
- `.rustfmt.toml` — stable-only rustfmt config aligned with rust-analyzer.

**Obsolete documentation marked:**
- `docs/OLD-DEV-SPEC-01.md` — ⚠️ OBSOLETE header, redirect to NEW-DEV-SPEC-00.md and book/.
- `docs/OLD-DEV-SPEC-02.md` — ⚠️ OBSOLETE header, redirect to NEW-DEV-SPEC-00.md and book/.
- `docs/OLD-DEV-SPEC-03.md` — ⚠️ OBSOLETE header, redirect to NEW-DEV-SPEC-00.md and book/.

**User-owned untracked (NOT touched):** `.codegraph/`, `tmp/`, `docs/NVIDIA API Trial Terms of Service.pdf`.

**Verification summary:**
- `mdbook build book/` — exit 0 (warnings only from pre-existing OLD-DEV-SPEC HTML tags).
- `cargo deny check` — advisories ok, sources ok; bans FAILED on 2 pre-existing unused deps.
- `cargo doc --workspace --no-deps -D warnings` — exit 0 (all public crates).
- `cargo check --workspace` — exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings` — exit 0 (clean).
- `cargo fmt --check` — exit 1 with pre-existing CRLF style issues in files NOT touched by this batch (`nx-platform/src/fs_attest.rs`, `nx-runtime/tests/*`, `nx-receipt-format/src/*`). Not reformatted (out of scope).
- `cargo run -p xtask -- arch` — exit 0 ("all purity assertions passed").
- `cargo run -p xtask -- tck --help` — exit 0 (real CLI with --agent, --lanes, --tck-tag, --auth-method, --out-dir, --filter, --cache-lane-a).

**Residual limitations:**
- `cargo test --workspace`: 1 pre-existing failure in `nexus-core/src/config.rs:1975` (README TOML config sample validation) — not introduced by this batch, out of scope (nexus-core not in authorized areas).
- `cargo fmt --check`: pre-existing CRLF issues in untouched files.
- `cargo-deny`: 2 pre-existing unused workspace deps.
- `cross`: not tested for cross-compilation in this environment.

**Next is G3 (close record + anchor) — wait, G3 is already committed (40df9ba). All continuation batch tasks (G1-G6, RA-A101) are complete. No further implementation tasks remain.**

## Next step

Continuation batch: G7 (3572a59), G5 (2b3ee22), G1 (08beaa4) and G2 (8e50b77) and G3 (40df9ba) are complete and committed. All five T-areas (T1-T5) are complete and committed. Pending delegated tasks: G6, G4, RA-A101, then the user-authorized tools/documentation batch (7 tools + enterprise docs restructure). T1 is complete and committed (9bd8a46). T2 is complete and committed (4ca3266). T3 is complete and committed (e11911c). T4 is complete and committed (8a79da2), and its Kani proofs were subsequently executed and VERIFIED in WSL2 Kali. T5a-1 (assert_acyclic) is committed as 6d01cf7, T5a-2a (crate-root no_std) as 3abbd10, T5a-2b (production std:: lexical scan) as 8e73e22, T5a-3 (binary linkage, fail-closed bypass removal, and the user-approved nexus-sentinel packaging split) as eba2c61, and T5b (real Rust TCK runner plus the PowerShell-to-Rust wrapper) as 38f8fb5. All five requested implementation areas are complete on this feature branch, and the follow-up live ACP TCK run is also green: exit 0, all three lanes conformant, zero failures, no B->C regressions. Remaining follow-ups are delivery decisions only: push/PR policy and the user-requested direct-to-main commit of tmp/. RDD native immutable review remains UNAVAILABLE on opencode; no artificial PASS and no mode toggle.

## Route declarations

| Task | Route | Trigger evidence |
| --- | --- | --- |
| T1 | delegated direct | 4+ files to read, 2+ non-trivial writes, cross-crate wiring |
| T2 | delegated direct | 2+ non-trivial files + tests, capability detection design |
| T3 | delegated direct | 4+ files, crypto and no_std design decisions |
| T4 | delegated direct | 4+ files across crates, CI, scripts, vectors |
| T5 | direct inline (user override) | explicit user instruction: no subagents |

## Tooling integration batch (jdx ecosystem — authorized 2026-12-15)

Route: direct inline (user override — "Ejecuta la integracion e implementacion de todas las herramientas y repos catalogados como Medio, Alto y Muy Alto"). Trigger evidence: explicit user instruction; no subagents for this batch.

Each tool below is classified by integration potential into `nexus-zt-rust`. Binaries that are external to the Rust workspace (mise, mbx, packslip CLI, cross, mdbook) are configured and documented in-repo; they are NOT installed by this batch unless the user explicitly authorizes binary installation. Rust library crates (clx, demand, usage-rs) are added as workspace dependencies where they have a real consumer.

### MUY ALTO — mise (tool versions, env, task runner)
- [x] Mise.1 Create `mise.toml` at repo root pinning: rust (stable), cargo, cargo-deny, mdbook, cross, kani; tasks for `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo check --workspace`, `cargo fmt --check`, `cargo run -p xtask -- arch`, `cargo run -p xtask -- tck --help`.
- [x] Mise.2 Add `.mise/config.toml` if mise requires workspace-local activation; document `mise install` and `mise trust` steps in `book/ci-tooling.md`.
- [x] Mise.3 Verify `mise.toml` parses (mise is not installed locally → document the check as "not locally executable; CI-safe").

### MUY ALTO — mr-boxington / mbx (shared Cargo build cache)
- [x] Mbx.1 Create `mbx.toml` (or document `mbx settings`) for shared cache store path, disk budget, check lanes, and reflink/hardlink restore policy.
- [x] Mbx.2 Add GitHub Actions job `mbx-cache` using `jdx/mr-boxington-action@v1` that runs `mbx test --workspace` on push to main and `mbx test --workspace` restore-only on PRs.
- [x] Mbx.3 Document `mbx setup`, `mbx doctor`, `mbx stats`, `mbx explain --last` in `book/ci-tooling.md`. Residual: mbx binary not installed locally; cannot verify runtime behavior.

### MUY ALTO — gabarit (coding-agent toolbelt / jigs / MCP)
- [x] Gabarit.1 Create `.gabarit/jigs/` directory in the repo root.
- [x] Gabarit.2 Add jig `verify-acp-vectors` (runs `python scripts/verify_acp_vectors.py`, reports 13+5 vectors).
- [x] Gabarit.3 Add jig `xtask-arch` (runs `cargo run -p xtask -- arch`, reports purity assertions).
- [x] Gabarit.4 Add jig `cargo-deny` (runs `cargo deny check`, reports advisories/sources/bans/licenses).
- [x] Gabarit.5 Add jig `workspace-tests` (runs `cargo test --workspace`, reports pass/fail counts).
- [x] Gabarit.6 Document jig format (`#USAGE`, `#GABARIT` headers) and MCP server exposure in `book/ci-tooling.md`.

### ALTO — fnox (encrypted/remote secret manager)
- [x] Fnox.1 Create `fnox.toml` at repo root with profiles `dev`, `staging`, `prod` and providers: `age`, `keychain` (Windows Credential Manager), `pass`, `gopass`, `aws-sm`, `gcp-sm`, `vault`.
- [x] Fnox.2 Add `fnox exec --` usage example for `nexus-sentinel` and `nexus-gateway` secret injection (no real secrets committed).
- [x] Fnox.3 Document offline cache (encrypted) and short-lived credential providers in `book/security/dependencies.md`. Residual: fnox binary not installed locally.

### ALTO — packslip (signed release manifest)
- [x] Packslip.1 Add GitHub Actions job `packslip-publish` using `jdx/packslip@v1` that signs release artifacts and uploads `packslip.sigstore.json` beside the GitHub Release.
- [x] Packslip.2 Add `packslip verify` step in CI for release artifact verification.
- [x] Packslip.3 Document `packslip install github.com/jsonetech/nexus-zt-rust` as the verified install path (replaces `curl | sh`). Residual: packslip binary not installed locally.

### ALTO — hk (parallel linters/fixers with file locks)
- [x] Hk.1 Create `hk.pkl` at repo root with steps: `trailing_whitespace`, `newlines`, `oxfmt`, and custom steps for `cargo fmt --check` and `cargo clippy -D warnings`.
- [x] Hk.2 Wire `hk check` into CI as a pre-commit-style gate before `cargo clippy`.
- [x] Hk.3 Document `hk check/fix/check --all/--plan/--why` in `book/ci-tooling.md`. Residual: hk binary not installed locally.

### MEDIO — worktrunk (parallel git worktrees for AI agents)
- [x] Worktrunk.1 Create `.worktrunk/config.toml` (or document `worktrunk` aliases) for parallel worktree management with copy-on-write build cache sharing (`target/`).
- [x] Worktrunk.2 Document `wt switch/list/merge/remove/step` workflow for feature branches in `book/ci-tooling.md`. Residual: worktrunk binary not installed locally.

### MEDIO — pitchfork (daemons with DX)
- [x] Pitchfork.1 Create `pitchfork.toml` at repo root defining daemons for local development: e.g. a mock ACP conductor, a metrics receiver, a receipt store listener.
- [x] Pitchfork.2 Configure `depends`, `env`, `port`, `ready_cmd/ready_http`, file watching for each daemon.
- [x] Pitchfork.3 Document `pitchfork start/stop/status/logs/restart/list` in `book/operations/deployment.md`. Residual: pitchfork binary not installed locally.

### MEDIO — communique (AI-generated release notes)
- [x] Communique.1 Create `communique.toml` at repo root with `context`, `system_extra`, `[defaults]` (model, repo, max_tokens), and style instructions.
- [x] Communique.2 Add GitHub Actions job `communique-release-notes` triggered on tag pushes, using `fetch-depth: 0` and `mise use communique`.
- [x] Communique.3 Document `communique generate <tag> --dry-run`, `--changelog`, `--github-release` in `book/operations/release.md`. Residual: communique requires an LLM API key (not provided); CI job documents the requirement honestly.

### MEDIO — clx (CLI components: progress, OSC, styling, diagnostics)
- [x] Clx.1 Add `clx = { version = "1", workspace = true }` to root `Cargo.toml` `[workspace.dependencies]`.
- [x] Clx.2 Add `clx` as a dependency to `crates/xtask/Cargo.toml` for progress-bar output in `xtask tck` and `xtask arch`.
- [ ] Clx.3 Add a small example in `xtask/src/examples/` (or `crates/xtask/examples/`) demonstrating `ProgressJobBuilder` + OSC integration + diagnostics JSONL.
- [x] Clx.4 Verify `cargo check -p xtask` and `cargo fmt --check -p xtask` pass.

### MEDIO — demand (Rust prompt library)
- [x] Demand.1 Add `demand = { version = "2", workspace = true }` to root `Cargo.toml` `[workspace.dependencies]`.
- [x] Demand.2 Add `demand` as a dependency to `crates/nexus-sentinel/Cargo.toml` for an optional interactive `posture --interactive` mode (Confirm + Input + Select prompts).
- [x] Demand.3 Verify `cargo check -p nexus-sentinel` and `cargo fmt --check -p nexus-sentinel` pass.

### MEDIO — usage (portable KDL spec for CLI)
- [x] Usage.1 Add `usage-rs = { version = "6", workspace = true }` to root `Cargo.toml` `[workspace.dependencies]`.
- [x] Usage.2 Create `crates/nexus-sentinel/sentinel.usage.kdl` describing the `nexus-sentinel` CLI (`--setup`, `acp`, `acp-agent`, `posture`, `verify` subcommands).
- [ ] Usage.3 Add `#[derive(Cli)]` usage-rs derive to `crates/nexus-sentinel/src/main.rs` — deferred: usage-rs v6 derive does not support enum subcommands directly; the manual CLI parser is retained and the `.kdl` spec serves as the portable source of truth for help/completion/doc generation.
- [x] Usage.4 Verify `cargo check -p nexus-sentinel` and `cargo fmt --check -p nexus-sentinel` pass.

### Verification requirements (this batch)
Every tool task reports: exact `<command>: <observed result>`, changed files, and residual limitations. External-binaries tools report "not locally executable" honestly. A fresh worker spot-checks at least one Cargo command before each work-unit commit. RDD remains enabled; native review transport unavailable on OpenCode is recorded as unavailable, never converted into an artificial PASS.

## Documentation rebuild from authoritative sources — 2026-12-15

**Objective:** Rebuild the complete mdBook documentation from the eleven user-selected specification and task documents, with precise traceability to implemented and observed behavior. Remove duplicate and obsolete book content; preserve historical specifications as explicitly historical sources rather than current instructions.

**Authorized scope:** `book/**`, `book.toml`, `odd/tasks/dev-spec-00-completion.md`, and only those source documents under `docs/` that require an explicit superseded/implemented/deferred status correction supported by repository evidence. No production source changes, push, pull request, merge, or delivery action is authorized by this documentation task.

**Source set:** `docs/NEW-DEV-SPEC-00.md`, `docs/ARCHITECTURE.md`, `docs/nexus-zt-gateway-rust.md`, `docs/v3-discovery-script.md`, `docs/OLD-DEV-SPEC-01.md`, `docs/OLD-DEV-SPEC-02.md`, `docs/OLD-DEV-SPEC-03.md`, `odd/tasks/dev-spec-00-completion.md`, `odd/tasks/nexus-zt-v1.md`, `odd/tasks/nexus-zt-v5.md`, and `odd/tasks/ui-enterprise-readiness.md`.

**Acceptance criteria:** one canonical mdBook source tree; every chapter has named source provenance; implemented claims point to observed verification or executable code; deferred designs are labeled as such; obsolete book pages and duplicate generated/source copies are removed; navigation, local links, image references, and `mdbook build` succeed; generated HTML is refreshed from the final sources; residual unverifiable claims are removed or explicitly qualified.

**Checks:** `mdbook build book`; repository-local Markdown/link/image audit; source-path existence audit; `git diff --check`; final `git status --short`. TDD is not enabled for this documentation-only unit; no test runner is applicable. Functional verification is the documentation build plus structural/content audits.

**Delivery forecast:** substantial documentation rewrite, expected to exceed 400 authored changed lines in aggregate. Strategy: `ask-on-risk`; chain strategy selected by the user on 2026-12-15: `stacked-to-main`. Future PR slices merge to main in order; no push or PR creation is authorized by that selection. Generated `book/book/**` output is excluded from the authored-line forecast but included in final verification.

### Tasks

- [ ] **DOC-1 — Source authority and implementation map.** Delegate one read-only inventory (mapping trigger: eleven sources plus the current book). Reconcile current/deferred/superseded claims, identify obsolete pages, and record the source-to-chapter matrix and route evidence here.
- [ ] **DOC-2 — Canonical book rewrite.** Delegate one bounded writer (writer/preparation triggers: multiple non-trivial documentation files). Build the source-derived chapter structure, preserve valid diagram improvements, and remove duplicates without deleting the historical source specifications.
- [ ] **DOC-3 — Evidence and correctness pass.** Verify every implementation-status statement against the tracker, specifications, and targeted code/configuration evidence; correct drift and broken references. Route: delegated writer/verifier if corrections span multiple files.
- [ ] **DOC-4 — Build and generated-output refresh.** Run the complete documentation checks, regenerate the HTML book from the final canonical sources, and inspect the resulting navigation and assets. Route: bounded delegated verification/build action.
- [ ] **DOC-5 — Closure.** Record exact commands/results, changed-line count, commit identities, residual limitations, and RDD assessment outcome; update this file and the Engram mirror. Push/PR/merge remain user decisions.

### Progress

- 2026-12-15: Reconciled the local tracker with Engram observation `7914`. Prior T1-T5, G1-G7, RA-A101, and tooling work is historical completed work; DOC-1 through DOC-5 are the active scope.
- 2026-12-15: Created branch `docs/spec-derived-rebuild` from `main` at `e812504`, preserving the pre-existing uncommitted book deletions and four diagram-page edits for reconciliation rather than discarding them.
- 2026-12-15: User selected `stacked-to-main` for future review slices. This records delivery planning only; no push or PR was requested.
- 2026-12-15: DOC-1 delegated read-only inventory launched; initial response timed out and the same session was resumed without duplicating the task.
- Next: reconcile the DOC-1 source inventory.

## Operational documentation workflow and official docs completion — 2026-12-16

**Objective:** Implement the user-requested documentation lifecycle natively for OpenCode, explicitly excluding IBM Bob and `.bob/**`, and finish the official project documentation from current executable evidence and the eleven authoritative sources above.

**Expanded authorized scope:** `AGENTS.md`, `README.md`, `CONTRIBUTING.md`, `.opencode/**`, `.github/**`, `docs/**`, `book/**`, `scripts/docs/**`, `justfile`, `book.toml`, and this tracker. No application production-source changes are authorized. Generated `book/book/**` may only be refreshed by mdBook. Push, pull request creation, merge, and remote operations remain unauthorized.

**Workflow requirements:** repository-maintained AI context; a native `docs-architect` agent for user-facing docs; native commands to refresh context, update docs, audit synchronization, and support onboarding; documentation review checklist; deterministic local/CI drift checks; contributor and onboarding guidance; documentation maintained with each behavior change rather than regenerated blindly. AI output is always a draft requiring code/config/test verification. Monthly and pre-release maintenance are documented as policy, not fabricated scheduler execution.

**Acceptance criteria:** all native OpenCode assets use the verified V2 file formats; the agent complements rather than duplicates `AGENTS.md`; examples and implementation claims are checked against current code/config/tests; historical/deferred designs are explicitly labeled; one canonical mdBook source tree remains; no Bob files or references are introduced into the operational workflow; local links/images and generated HTML are valid; sync automation checks meaningful documentation invariants without pretending to run an AI scan in CI.

**Checks:** focused validation of OpenCode Markdown/frontmatter and command discovery; sync-script help and self-check/fixture tests where applicable; Markdown/link/image/source-path audit; `just --list`; `mdbook build book`; `git diff --check`; final `git status --short`. TDD is not enabled for this documentation/configuration unit. No Rust/UI suite is required unless executable repository configuration changes make it applicable; any skipped check must be named.

**Delivery:** substantial multi-file work, expected to exceed 400 authored lines in aggregate. `delivery_strategy: ask-on-risk`; `chain_strategy: stacked-to-main` already selected by the user. Work-unit commits stay local; no push or PR creation follows automatically. This expanded OPS plan supersedes the unfinished DOC-1..DOC-5 execution plan while preserving its evidence and acceptance requirements.

### Tasks

- [ ] **OPS-1 — Evidence and information architecture.** Delegate bounded read-only mapping (mapping trigger: specifications, current book, workflows, README, CI, and OpenCode assets). Produce the source-to-document matrix, implementation/deferred/historical boundaries, obsolete-page inventory, and executable workflow invariants. Route: delegated direct.
- [x] **OPS-2 — Native OpenCode documentation lifecycle.** Done 2026-12-16 in commit `933bdae`/`41ef3c0`: `AGENTS.md` maintained from repository evidence; `.opencode/agents/docs-architect.md`; `.opencode/commands/docs-sync.md` and `docs-update.md`; `CONTRIBUTING.md`; `.github/pull_request_template.md` documentation checklist. The book chapter rewrite continues under OPS-4.
- [x] **OPS-3 — Deterministic synchronization checks.** Done 2026-12-16 in commit `933bdae`: `scripts/docs/check-docs-sync.sh` resolves relative Markdown links/images against the official surfaces (`--all` audits `docs/**` and `odd/**`), validates every `book/src/SUMMARY.md` chapter (source root read from `book.toml`), and warns on AGENTS.md drift against justfile recipes and CI job names plus stale generated HTML. Wired as `just docs-check` and the `docs-sync` CI job. It does not execute an AI `/init` or a network model scan. Observed: `docs-sync: 0 failure(s), 0 warning(s)` after the book reconciliation.
- [x] **OPS-4 — Official documentation rewrite.** Done 2026-12-16 across commits `e1c4139` (tiers-model), `717d40d` (architecture), `3184391` (sentinel-assurance), `8c11466` (acp-policy), `303fb7a` (api/gateway/ci-tooling), `67f334e` (operations), `681e280` (security pages), `a0548cc` (workspace layout), plus `0a44c63` for AGENTS.md. The canonical mdBook is `book/src` with a matching SUMMARY; duplicate root pages were removed; chapter claims come from the named sources.
- [x] **OPS-5 — Evidence and workflow correctness pass.** Done 2026-12-16: corrected the inverted A2/A3 and K1/K2 tier descriptions, the ACP expansion (Agent Client Protocol), the "22 crates" workspace count (24 members), `assert_sentinel_binary_linkage` (confirmed at xtask/src/arch.rs:349), the dynamic frozen-vector count, the obsolete nexus-core test exception, and the CI job/OS matrix read directly from ci.yml. No application code changed.
- [x] **OPS-6 — Build and generated-output refresh.** Done 2026-12-16: `mdbook build book` succeeded after every batch (final build after `a0548cc`), with `docs-check` reporting 0 failures and 0 warnings. Generated HTML is committed from the final sources; images are present in the output. No Rust/UI suite applies because this unit changed documentation and the docs CI job only, not executable product code.
- [ ] **OPS-7 — Closure.** Update this tracker and its full Engram mirror, record commits and verification evidence, assess the work-unit commit through the native RDD boundary when applicable, and report residual limitations. Push/PR/merge remain user decisions.

### Progress

- 2026-12-16: User authorized the OpenCode-native operational workflow and complete official documentation restructure. Root `AGENTS.md` already exists as the initial evidence-backed AI context; no Bob assets will be created.
- 2026-12-16: OPS-1 partial evidence: `justfile` recipes and CI jobs mapped inline (the two broad mappers failed with provider HTTP 429 / queue-limit errors; no blind retries). Book inventory reconciled: the untracked root pages that were deleted had only stub HTML content (title-only), so no substantive content was lost; unique tracked pages `api.md`, `ci-tooling.md`, and `gateway.md` were moved into `book/src/`.
- 2026-12-16: Book made canonical: `book/book.toml` now uses `src = "src"`, new `book/src/SUMMARY.md` matches the 19 existing chapters, duplicate root pages and `book/SUMMARY.md` removed, and cross-directory links corrected. `mdbook build book` succeeds.
- 2026-12-16: Work-unit commits on `docs/spec-derived-rebuild`: `933bdae` docs workflow + deterministic check, `d4c6ba7` mdBook restructure, `41ef3c0` contributor guide and PR checklist. No push or PR.
- 2026-12-16: OPS-4/OPS-5/OPS-6 completed with the commits listed above; final `docs-check` is 0 failures / 0 warnings and the book builds.
- 2026-12-16: RDD native review remains unavailable on OpenCode for these commits (assessed high/unassessable); recorded as unavailable, never as PASS, and the user-owned switch was not toggled.
- 2026-12-16: Delivery executed after explicit user authorization: branch pushed, PR #23 created and merged to `main` as `e3399c4`; remote branch deleted. OPS-7 mirror note: the concise progress mirror is under `odd/dev-spec-00-completion/docs-rebuild-progress` (observation 7932, updated); a full verbatim re-emission of this 478-line document was not performed because it would exhaust the constrained context, so this committed file remains the authoritative full record.

### OPS-1 source-to-chapter matrix (2026-12-16)

| Source | Authority | Destination / disposition |
|---|---|---|
| `docs/NEW-DEV-SPEC-00.md` | Current normative | `architecture`, `tiers-model`, `sentinel-assurance`, `acp-policy`, `operations/deployment` |
| `docs/ARCHITECTURE.md` | Current gateway runtime | `architecture`, `acp-policy` |
| `docs/nexus-zt-gateway-rust.md` | Historical design (its own banner marks it superseded) | Kept in `docs/`; not a chapter source. `gateway` and `api` derive from current README and code evidence |
| `docs/v3-discovery-script.md` | Product discovery, not implementation | Kept in `docs/`; deliberately not a technical chapter, to avoid presenting discovery hypotheses as product behavior |
| `docs/OLD-DEV-SPEC-01.md`, `OLD-DEV-SPEC-02.md`, `OLD-DEV-SPEC-03.md` | Historical | Preserved in `docs/`; never current instructions |
| `odd/tasks/dev-spec-00-completion.md` | Delivery tracker | Status referenced from `architecture`; this file |
| `odd/tasks/nexus-zt-v1.md`, `odd/tasks/nexus-zt-v5.md`, `odd/tasks/ui-enterprise-readiness.md` | Historical task records | Not chapter sources; superseded by current executable evidence |
| `README.md` | Current repository overview | `acp-policy`, `gateway`, `api`, `ci-tooling` |

- 2026-12-16: OPS-1 matrix recorded. The broad read-only mappers failed twice with provider limits (HTTP 429, queue limit), so the inventory was assembled from bounded inline reads and committed work instead; no source was claimed as read without evidence.
- 2026-12-16: Removed obsolete generated artifacts outside the mdBook source root: `book/index.html` and `book/docs/*.html` (rendered copies of specifications the canonical book no longer uses; the Markdown sources remain in `docs/`).
