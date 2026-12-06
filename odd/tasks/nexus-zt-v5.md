# NEXUS-ZT Gateway v5.0 — Organic Task Document (Self-Hosted Profile)

## Objective
Implement the v5.0 architecture from `docs/nexus-zt-gateway-rust.md` (lines 3595–4420) directly, in SELF-HOSTED mode, on top of the already-verified v1.0 foundation (P1/P2 complete on main).

## Problem / Why
The user explicitly changed scope from incremental v1.0 work to direct v5.0 development and chose the SELF-HOSTED profile: no AWS account, no Lambda, no credsd daemon, no SAM template. v1.0 P3–P7 are abandoned; v5.0 supersedes them. The roadmap's v5 code is largely pseudo-code with undefined functions, non-object-safe traits, API mismatches and stale versions; all of that must be corrected during implementation rather than copied.

## Scope (authorized)
- Seven phases F1–F7 from the v5.0 section of the roadmap.
- Self-hosted substitutes: `basil-core` secret broker instead of credsd; `agentscope-durable` instead of AWS Lambda durable SDK; portable `aws-lc-rs` (FIPS requires cmake + C toolchain); Strands, Axum, tokio, stygian-browser, gotatun/shadowsocks all local.
- Keep the `SecretProvider` abstraction; implement a basil-core client behind it.
- Pin exact versions for preview components (Strands 0.1.0, strands-harness 0.1.0, basil-core 0.7.1, agentscope-durable 0.3.0).
- All commits DIRECTLY to `main`. Push to `origin/main` only at user-authorized sync; no PR unless asked.

## Constraints / Decisions
- TDD mode: UNKNOWN (no `sdd-init`, no project/session config). Do NOT invent strict TDD. Use ordinary functional checks (`cargo check`, `cargo test`, `cargo fmt`, `cargo clippy`).
- RDD: native mode ON by default, but `gentle-ai review assess` returns `high`/`unassessable` on OpenCode (runtime ineligible for immutable receipt review). Native review cannot run; do NOT toggle the user-owned switch. Use writer self-verification + independent verifier for each work unit, as in v1.0.
- Route: delegated-direct. Mandatory triggers: 4+ file exploration → one narrow explore agent; 2+ non-trivial file writes → one writer subagent.
- Artifacts in English. User-facing replies: Spanish Rioplatense voseo.
- Delivery strategy: direct-to-main (user-chosen). Advisory ~400 authored changed lines per task; not a hard cap.

## Verified crate facts (do NOT trust doc versions blindly)
- Real versions: strands 0.1.0, strands-harness 0.1.0, aws-lc-rs 1.19.0, agentscope-durable 0.3.0, basil-core 0.7.1, tower-resilience 0.13.0, llm-budget 0.10.0, rhapsody 0.0.1, y-octo 0.4.3, spacedb-crdt 0.7.4, extism 1.41.0, ed25519-dalek 3.0.0, sha2 0.11.3, gotatun 0.10.3, shadowsocks-rust 1.25.0, rustls 0.23.x stable.
- Doc drift to fix: gotatun git tag v0.8.1 (use real 0.10.3), agentscope-durable 0.2 (use 0.3.0), aws-lc-rs 1.16 (use 1.19.0), tower-resilience 0.9 (use 0.13.0), llm-budget 0.2 (use 0.10.0), ed25519-dalek 2.1 (use 3.0.0), sha2 0.10 (use 0.11.3), reqwest 0.12 (use 0.13.x).
- Not found on crates.io: credsd, credential-daemon, kian-runtime, leanctx, argentor, navra. basil-core is a local broker, not a daemon socket API — verify its real interface before writing the client.

## Known v5 pseudo-code defects to correct
1. `Config::load` and `is_ready` are called but never defined in the doc.
2. `DurableBackend` trait has a generic `async fn run_step`, so `Box<dyn DurableBackend>` cannot compile — make it object-safe.
3. Crypto signing uses an ECDSA key but verifies with `signature::ML_DSA_65` — choose one algorithm.
4. Two `todo!()` in OffloadStrategy / EmergencyTruncateStrategy.
5. `config/nexus-zt-v5.toml` contains a literal token instead of `${ENV_VAR}`.
6. `nexus_core::v4::*` self-references from inside nexus-core.
7. `base64::decode` used with no `base64` dependency.
8. `fips`/`prefer-post-quantum` features declared but never configured; `CryptoProvider::install_default` must be called once process-wide before TLS.
9. Gateway ignores `config.gateway`, `audit_signing_key`, `user_id`; only `/health` registered.
10. Doc comments and error strings in Spanish — artifacts must be English.

## Acceptance criteria
- `cargo check --workspace`, `cargo test --workspace`, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` all pass on Windows (cargo 1.100.1).
- Nine member crates compile; no AWS/Lambda/SAM artifacts.
- Secrets come from basil-core behind `SecretProvider`; no real secrets in tracked files.
- Durable execution works through `agentscope-durable` with SQLite; no `Box<dyn>` compile error.
- Agent loop uses real Strands APIs (no `todo!()`), with context strategies implemented.
- Gateway exposes v5 endpoints with auth and health, wired to the agent and durable runtime.
- Deployment docs cover systemd and Windows service, self-hosted only.

## Checklist

### F1 — Workspace, dependencies and global configuration (3605–3810)
- [x] Extend root `Cargo.toml` to nine v5 members with verified real versions; keep v1.0 crates compiling.
- [x] Add v5 config structs (secrets, crypto, agent, durable) with `${ENV_VAR}` expansion and a real `Config::load`.
- [x] Add `config/nexus-zt-v5.toml` with env references only (no literal token).
- [x] `cargo check --workspace` passes. Work-unit commit on main.

#### F1 decisions and discoveries
- The pre-F1 workspace had six members, including an empty `crates/nexus-auth` stub that no crate depends on. The v5 layout (roadmap lines 3609–3626) defines exactly nine crates and has no auth crate, so `nexus-auth` was removed from `members` only; its files remain untouched on disk. Authentication stays in `nexus-core::config::AuthConfig` and `nexus-gateway`.
- `SecretsConfig::credsd_socket` was renamed to `broker_socket` and documented as the local self-hosted broker socket. `basil-core` 0.7.1 was verified on crates.io and docs.rs as a real library crate (broker core, gRPC service adapters, transport wiring, `DEFAULT_SOCKET_PATH`), so it is declared in `[workspace.dependencies]`; the F2 client can be built against its real API.
- All v5 config fields are `Option<T>` on the root `Config` with `#[serde(default)]`, so the existing v1.0 `config/nexus-zt.toml` keeps loading unchanged. Shared structs live directly in `nexus_core::config` and are re-exported from `nexus_core`; no `v4` module was created.
- Rust defaults are conservative (`fips_enabled = false`, `pqc_enabled = false`) because provider installation belongs to F3. `config/nexus-zt-v5.toml` keeps the roadmap's `true`/`true` as the target deployment setting.
- The v5 config binds to `127.0.0.1`, not `0.0.0.0`, for local safety. Every secret-like value is an `${ENV_VAR}` reference; credential names are identifiers, not secrets, and remain literal.
- `gotatun` 0.10.3 and `shadowsocks-rust` 1.25.0 come from crates.io; no git dependencies and no AWS/Lambda/SAM dependencies were added.
- Version verification via crates.io API (2026-12-06): every requested crate exists. `base64` 0.22 was pinned as instructed even though crates.io currently publishes 0.23.1; `rustls` 0.23 was used as instructed (0.24 is still a dev release). `stygian-browser` 0.17.0 is published and usable. No crate had to be omitted.
- Cargo emits non-fatal `unused workspace dependency` manifest warnings for intentionally pre-declared v5 dependencies; these are Cargo manifest warnings, not rustc lints, and do not fail `clippy -D warnings`.
- F1 added four unit tests (13 core tests total, 25 workspace tests total).

### F2 — Secret layer via basil-core (3812–3947)
- [ ] `SecretProvider` trait + basil-core client (verify real API first) with graceful fallback for local dev.
- [ ] Session cookies / provider tokens / audit signing key resolution. Work-unit commit.

### F3 — Cryptographic layer with aws-lc-rs (3949–4012)
- [ ] `CryptoProvider::install_default` once; portable aws-lc-rs; FIPS behind feature + cmake requirement documented.
- [ ] Consistent sign/verify algorithm; PQC configured via rustls where actually supported. Work-unit commit.

### F4 — Agent engine with Strands (4014–4093)
- [ ] Agent loop with real Strands 0.1.0 APIs; all three context strategies implemented (no `todo!()`).
- [ ] Hooks and ToolContext wired through `SecretProvider`. Work-unit commit.

### F5 — Durable runtime, self-hosted (4095–4197)
- [ ] Object-safe `DurableBackend`; `agentscope-durable` SQLite backend with leases/fencing.
- [ ] No Lambda code path. Work-unit commit.

### F6 — Gateway integration (4199–4286)
- [ ] Extend Axum router with v5 endpoints, auth, agent + durable wiring, `/ready` via real `is_ready`.
- [ ] Tests for health/readiness/auth. Work-unit commit.

### F7 — Deployment and operations (4288–4355)
- [ ] Self-hosted systemd unit, Windows service, deployment docs. Work-unit commit.

## Progress / Verification evidence
- Started: 2026-12-06.
- Predecessor state: v1.0 P1 (646bfd9) pushed; P2 (8cce29a) local on main; both verified.
- F1: implemented; all four checks pass on Windows with cargo 1.100.1 (25 tests: 13 core, 8 middleware, 4 gateway integration).
- F2–F7: pending.

## Route log
- F1–F7: delegated-direct (one writer per phase, independent verifier after each commit).
- Exploration for v5 was delegated to one narrow explore subagent.

## Next step
Delegate ONE writer subagent for F1 with exact skill paths and Context7 for unfamiliar APIs; commit directly to main; run the same verification gate as v1.0.
