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

#### F1 independent verification and adjudications
- Independent verifier (read-only) reported `status=concerns` with NO blocking defects; commit `cc8e6a1` (base `8cce29a`). All checks pass: `cargo check`, `cargo test` (25 passed), `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, plus `--locked` and a secret scan. F1 is VERIFIED COMPLETE.
- `Config.resilience` is absent: the roadmap lists `resilience: nexus_core::v4::ResilienceConfig`, but this feature deliberately avoids a `v4` module. ADJUDICATION: define a local `ResilienceConfig` and wire it in F6, where tower-resilience layers are actually installed. Tracked as a follow-up, not a defect.
- `DurableBackendConfig` has only `SelfHosted { db_path }` with no `Lambda` variant. ADJUDICATION: intentional under the self-hosted profile (no AWS account, Lambda or SAM). Keep as is and document.
- `shadowsocks-rust` is pinned from crates.io 1.25.0 instead of the doc's "git tag v1.25.0". ADJUDICATION: version matches; this task mandates no git dependencies, so the crates.io pin stands.
- No test calls `Config::load` on the shipped `config/nexus-zt-v5.toml`; inline TOML tests cover the same shapes. ADJUDICATION: acceptable for F1; add an end-to-end load test in F6 when the full v5 config is consumed by the gateway.
- Expected non-blocking observations confirmed: 29 unused-workspace-dependency manifest warnings, Rust crypto defaults `false`/`false` versus TOML target `true`/`true` (provider installed in F3), `base64` pinned 0.22, and the pre-existing modified `odd/tasks/nexus-zt-v1.md` left untouched.

### F2 — Secret layer via basil-core (3812–3947)
- [x] `SecretProvider` trait + basil-core client (verify real API first) with graceful fallback for local dev.
- [x] Session cookies / provider tokens / audit signing key resolution. Work-unit commit.

#### F2 verification and adjudications
- Independent read-only verifier: status `pass`, commit `95763bf` (base `cc8e6a1`). No CRITICAL/HIGH/MEDIUM candidate-caused defects.
- LOW (style): `crates/nexus-secrets/Cargo.toml` pins `basil-proto`/`hyper-util`/`tonic` as direct version literals instead of `.workspace = true`. Acceptable; `basil-proto` is the correct client crate.
- INFO: 28 pre-existing unused-workspace-dependency warnings (F3+ consumers); `Endpoint::try_from("http://[::]:50051")` is the standard tonic custom-connector placeholder idiom.
- Confirmed: no hardcoded secrets; object-safe `SecretProvider`; real `basil-proto` 0.7.1 gRPC surface; graceful degradation typed; F1 structs untouched; no AWS/Lambda coupling; tests cover the no-broker path.
- ADJUDICATION: keep the direct pins and placeholder URI as-is; revisit only if workspace dependency hygiene becomes a goal.

#### F2 decisions and discoveries
- The roadmap's `credsd` JSON-RPC client is replaced by a Basil broker client behind the same `SecretProvider` abstraction. The real client crate is `basil` 0.7.1 (not `basil-core`, which is the server). `basil::Client` is Unix-only: it imports `tokio::net::UnixStream`, which is `#[cfg(all(unix, feature = "net"))]`, so `basil` does NOT compile on Windows (verified: E0432 on `cargo check`). The client here is therefore built directly on the portable generated gRPC surface `basil-proto` 0.7.1 (`SecretServiceClient<Channel>` + `GetSecretRequest`), with the Unix-socket tonic connector behind `#[cfg(unix)]` and a non-unix fallback returning `SecretsError::UnsupportedPlatform`. This keeps the workspace compiling and testable on Windows while using the real broker wire API (confirmed via docs.rs source, not the roadmap pseudo-code).
- `GetSecretResponse` implements `Drop` (zeroize), so the secret bytes are taken with `std::mem::take` from a mutable binding, mirroring the upstream `basil` client; the value is never moved out by field access.
- Graceful degradation: `BasilSecretProvider::connect` probes the socket and returns typed `SecretsError::{SocketNotFound, Transport}`; `BasilSecretProvider::lazy` defers connecting to first use. No production path unwraps/expects/panics or blocks startup. A missing broker surfaces as a typed error, never a panic.
- `SecretProvider` is object-safe via `async_trait` and covers the three credential classes from `SecretsConfig.credential_names`: `session_cookies`, `provider_token`, `audit_signing_key`. Secret ids are formed as `{name}/{user}` and `{name}/{provider}/{user}`; the audit key uses the bare name.
- `StaticSecretProvider` provides an in-memory implementation for tests and broker-less local dev. 6 new unit tests (provider construction, missing-socket mapping, non-unix unsupported, lazy typed-error, object-safety, static values) require no live broker. No F1 config struct changed. `config/nexus-zt-v5.toml` stays free of real secrets.

### F3 — Cryptographic layer with aws-lc-rs (3949–4012)
- [x] `CryptoProvider::install_default` once; portable aws-lc-rs; FIPS behind feature + cmake requirement documented.
- [x] Consistent sign/verify algorithm; PQC configured via rustls where actually supported. Work-unit commit.

#### F3 verification and adjudications
- Independent read-only verifier: status `pass`, commit `a0575e3` (base `95763bf`). No CRITICAL/HIGH/MEDIUM candidate-caused defects.
- LOW (test isolation): `crates/nexus-crypto/src/tls.rs` tests `install_is_reported_once_without_panicking` and `fips_request_without_feature_is_typed_error` both mutate the process-global rustls provider; under the opt-in `--features fips` build the FIPS test can install first and flake the install-once assertion. Default gate is safe (FIPS test returns `FipsNotEnabled` early). ADJUDICATION: non-blocking; make install-once test tolerant of a pre-installed provider when FIPS is next exercised.
- INFO: `crates/nexus-crypto/Cargo.toml` lacks a trailing newline (cosmetic; `cargo fmt` does not format TOML); 26 pre-existing unused-workspace-dependency manifest warnings (F4+ consumers), not rustc lints.
- Confirmed: install-once typed no-panic second call; FIPS opt-in only, portable default, cmake documented; PQC X25519MLKEM768 via real default provider with typed `PqcUnsupported` fallback; single ECDSA P-256 SHA-256 sign/verify; no production unwrap/expect/panic/unsafe; no F1/F2 changes; no secrets; `--locked` consistent; all four gate commands pass (40 tests).

#### F3 decisions and discoveries
- The roadmap's `tls.rs::install_crypto_provider` has an identical if/else stub (both branches return the same provider) and `signing.rs` signs with ECDSA but verifies with `signature::ML_DSA_65`. Both are defects fixed here.
- Real rustls 0.23.48 API (verified against the installed crate source, not the 0.24 docs): `CryptoProvider::install_default(self)` consumes the provider by value and returns `Result<(), Arc<CryptoProvider>>`; the second call is handled as a typed `CryptoError::ProviderAlreadyInstalled`, never a panic. Builders are `ClientConfig::builder_with_provider(Arc<CryptoProvider>)` / `ServerConfig::builder_with_provider(...)`, advanced with `.with_safe_default_protocol_versions()` then `.with_root_certificates(...)` / `.with_no_client_auth()`. `SupportedKxGroup::name()` returns a `NamedGroup` whose `.as_str()` yields the group name; `kx_groups` is a `Vec<&dyn SupportedKxGroup>`.
- PQC: the `aws-lc-rs` default provider already lists `X25519MLKEM768` first in `DEFAULT_KX_GROUPS`, so hybrid post-quantum key exchange is negotiated by default. There is no separate `prefer-post-quantum` config knob to set in this rustls line; `build_pqc_client_config_with` / `build_pqc_server_config_with` verify the provider offers an MLKEM group and return a typed `CryptoError::PqcUnsupported` otherwise instead of fabricating a knob.
- Signing: the doc's `signature::ML_DSA_65` does not exist (ML-DSA lives in the `pqdsa` module with a different API). Sign and verify both use ECDSA P-256 SHA-256 (`ECDSA_P256_SHA256_FIXED_SIGNING` / `ECDSA_P256_SHA256_FIXED`), fixing the sign/verify mismatch with one real, consistent algorithm.
- FIPS is opt-in via the crate `fips` feature (`aws-lc-rs/fips`), NOT enabled by default; it requires `cmake` + a C toolchain. Requesting FIPS without the feature returns a typed `CryptoError::FipsNotEnabled`.
- Typed errors via `thiserror`; `#![forbid(unsafe_code)]` + `#![deny(missing_docs)]`; no unwrap/expect/panic in production paths (tests use `expect` only). 9 new unit tests (sign→verify roundtrip, tampered-message and wrong-key rejection, raw-key roundtrip, provider-offers-PQC, client config builds, PQC-unsupported path, install-once, FIPS-without-feature) need no network or FIPS. No F1/F2 struct changed.

### F4 — Agent engine with Strands (4014–4093)
- [x] Agent loop with real Strands 0.1.0 APIs; all three context strategies implemented (no `todo!()`).
- [x] Hooks and ToolContext wired through `SecretProvider`. Work-unit commit.

#### F4 verification and adjudications
- Writer self-check PASS; all four gate commands pass on Windows with cargo 1.100.1: `cargo check --workspace`, `cargo test --workspace` (50 tests: 13 core, 9 crypto, 8 middleware, 4 gateway integration, 6 secrets, 10 agent), `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`. 26 pre-existing unused-workspace-dependency manifest warnings remain (cargo manifest warnings, not rustc lints; do not fail clippy -D warnings).
- Independent read-only verifier: status `pass`, conclusion APPROVE, commit `14f9133` (base `a0575e3`). No CRITICAL/HIGH/MEDIUM defects. All 7 criteria PASS with code-line evidence; every `strands` symbol cross-checked against the installed `strands-0.1.0` source. INFO only: 26 manifest warnings (not rustc); `crates/nexus-agent/Cargo.toml` lacks trailing newline (cosmetic); `agent.rs:67` `unwrap_or(u64::MAX)` on `u64::try_from(max_iterations)` is total/non-panicking and acceptable. ADJUDICATION: non-blocking, keep as-is.
- Confirmed against the real `strands` 0.1.0 crate source (not the roadmap pseudo-code): `Agent::builder()` + `AgentConfig`/`ContextManagerStrategy`, per-invocation `InvokeLimits::turns` for `max_iterations`, `Offload::{summarize,truncate,drop}` + `EmergencyTruncateStrategy` behind `ContextManagerConfig`, `#[strands::tools]`/`#[strands::tool]` with `ToolContext`, `add_hook` for `BeforeModelCallEvent`/`AfterToolCallEvent`. No production unwrap/expect/panic/unsafe; typed errors via thiserror; no F1/F2/F3 struct changed; no secrets; tests need no broker/network.

#### F4 decisions and discoveries
- The roadmap's `AgentBuilder::max_iterations(..)`, `SummarizeStrategy`/`OffloadStrategy`/`EmergencyTruncateStrategy` builder calls, `event.model_id()`/`event.tool_name()`, and `ctx.invocation_state().get("user_id")` are TypeScript/Python-shaped pseudo-code that does not exist verbatim in the Rust preview crate. Corrected to the real API: `max_iterations` -> `InvokeLimits { turns: Some(..) }` on `InvokeOptions`; the three strategies -> `Offload::summarize(..)`/`Offload::truncate(..)`/`Offload::drop(..)` + the real `EmergencyTruncateStrategy`, all wrapped in `ContextManagerStrategy::Config(ContextManagerConfig { strategies, .. })`; hooks read `event.model().model_id()` (`Option<String>`) and `event.tool_use().name`; the user id is a typed `UserId` stored in `InvocationState` and read with `ctx.invocation_state().get::<UserId>()`.
- `strands` 0.1.0 and `strands-macros` 0.1.0 build on Windows (verified). The crate depends on `strands` directly; `strands-harness` (`create_harness`) is not needed for the loop and is left declared at the workspace level only. `AgentResult` has no `.text()`; `Display` (`result.to_string()`) yields the final text.
- The session tool resolves the provider token through the F2 `SecretProvider` and reports only `active`/`inactive`; the token is never returned to the model. A missing broker surfaces as a typed `SecretsError` (via `SessionToolError::Secrets`), and a missing user id as `SessionToolError::MissingUserId` — never a panic or a default user.

### F5 — Durable runtime, self-hosted (4095–4197)
- [x] Object-safe `DurableBackend`; `agentscope-durable` SQLite backend with leases/fencing.
- [x] No Lambda code path. Work-unit commit.

#### F5 verification and adjudications
- Independent read-only verifier: status `pass`, conclusion APPROVE, commit `5fc7d3f` (base `14f9133`). No CRITICAL/HIGH defects. All 7 criteria PASS with code-line evidence against the installed `agentscope-durable` 0.3.0 / `agentscope-durable-sqlite` source.
- LOW: `crates/nexus-durable/Cargo.toml:15` declares `tracing.workspace = true` but does not use it (dependency hygiene, non-blocking). ADJUDICATION: acceptable; remove or consume when F6–F7 wiring lands.
- INFO: 23 pre-existing unused-workspace-dependency manifest warnings (F6–F7 consumers); file-backed test suffix namespaced by `std::process::id()` (theoretical same-PID collision only, acceptable).
- Confirmed: `DurableBackend` object-safe (`#[async_trait]`, boxed `StepFn`, `Box<dyn DurableBackend>` proven); real `agentscope-durable` 0.3.0 ledger API (`ExecutionStore::{admit,begin,renew,finish,mark_unknown}` + `RecordStoreExecutionStore`/`SqliteStore`), real lease/fencing (record `lease_until` as fencing token); NO Lambda/AWS path; `DurableConfig::SelfHosted { db_path }` honored; typed thiserror; no production unwrap/expect/panic/unsafe; no secrets; `--locked` consistent; all gate commands pass (56 tests).
- KEY discovery: the doc's `DurableRuntime::acquire_lease/fencing_token/commit` do NOT exist in the real crate; the real lease/fencing ledger is the dyn-compatible `ExecutionStore` trait. Context7 had no match for the Rust crate; code based on docs.rs source. `mark_unknown` on step error means a failed effect is never auto-retried (by design); F6 must drive steps via `DurableBackend::run_step`, not a turn-based `DurableRuntime`.

### F6 — Gateway integration (4199–4286)
- [x] Extend Axum router with v5 endpoints, auth, agent + durable wiring, `/ready` via real `is_ready`.
- [x] Tests for health/readiness/auth. Work-unit commit.

#### F6 verification and adjudications
- Writer self-check PASS; all four gate commands pass on Windows with cargo 1.100.1: `cargo check --workspace`, `cargo test --workspace` (62 tests: 10 agent, 13 core, 9 crypto, 6 durable, 8 gateway unit, 9 gateway integration, 1 config_load, 6 secrets), `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`. 21 pre-existing unused-workspace-dependency manifest warnings remain (not rustc lints).
- Independent read-only verifier: status `pass`, conclusion APPROVE, commit `46e6899` (base `5fc7d3f`). All 7 criteria PASS with code-line evidence; NO CRITICAL/HIGH.
- MEDIUM (non-blocking, doc-accuracy): `crates/nexus-gateway/src/routes/chat.rs:64-82` comment overstates idempotent dedup — the agent is invoked BEFORE `durable.run_step` (chat.rs:70 then :82), so the model call is not actually deduplicated; the step only records the already-produced reply (closure ignores payload, returns captured reply). Satisfies the F6 checklist and never panics. ADJUDICATION: follow-up to reword the comment or move the model call inside the step closure; tracked, not blocking.
- INFO: single `Arc<Mutex<NexusAgent>>` global throughput bottleneck (acceptable for single self-hosted); 21 manifest warnings; `tests/config_load.rs` `set_var`/`remove_var` safe (sole test in a separate integration binary).
- Confirmed: router-wide bearer auth on `/health`,`/ready`,`/v1/chat/completions`,`/admin/capture`; `is_ready` real probe 200/503; NexusAgent + object-safe `DurableBackend::run_step` + SecretProvider wired into AppState; local `ResilienceConfig` in nexus-core with NO v4 module + tower-resilience layers; end-to-end `Config::load` test on shipped `config/nexus-zt-v5.toml`; no hardcoded secrets / prod unwrap/expect/panic/unsafe / `--locked` consistent; tests cover health/ready/auth + durable/agent smoke no network. F1 adjudications (local ResilienceConfig, end-to-end v5 TOML load test) satisfied here.
- Known follow-up carried forward: `build_pqc_client_config` still returns an empty root store (no live TLS trust anchors wired yet); chat returns typed 5xx until `NEXUS_ZT_MODEL_ID` + reachable model/broker are configured.

### F7 — Deployment and operations (4288–4355)
- [x] Self-hosted systemd unit, Windows service, deployment docs. Work-unit commit.
- [x] Windows service dispatcher wired into `main.rs` entrypoint (follow-up to the F7 MEDIUM). Work-unit commit.

#### F7 verification and adjudications
- Writer self-check PASS; all four gate commands pass on Windows with cargo 1.100.1: `cargo check --workspace`, `cargo test --workspace` (62 tests), `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`. 21 pre-existing unused-workspace-dependency manifest warnings remain (not rustc lints).
- F7 body commit `e752523` (base `46e6899`): independent read-only verifier status `concerns`, conclusion APPROVE, all 7 criteria PASS, NO CRITICAL/HIGH. One MEDIUM: `service::run` existed but `main.rs` was not wired to dispatch to it, so the binary could not launch as a Windows service yet (documented in `docs/deployment/self-hosted.md` §5). INFO: windows-service 0.8 resolved 0.8.1; 21 manifest warnings.
- ORCHESTRATOR DECISION: did not accept "complete-pending-follow-up"; delegated a minimal writer to wire the `#[cfg(windows)]` dispatcher into `main.rs`. Wiring commit `31ef9f6` (base `e752523`, +36 in `crates/nexus-gateway/src/main.rs` only): console fallback on Winapi error 1063 (`ERROR_FAILED_SERVICE_CONTROLLER_CONNECT`), non-windows and console paths byte-identical, no unwrap/expect/panic/unsafe introduced.
- Independent read-only verifier for `31ef9f6`: status `pass`, conclusion APPROVE, all 7 criteria PASS. Strongest evidence: host is win32 so `cargo check` actually compiled the `#[cfg(windows)]` block AND `service` module against the real windows-service 0.8.1 API; `Error::Winapi` + `service_dispatcher::start` signatures confirmed against installed source; lockfile SHA256 unchanged; `git ls-files target` empty. No CRITICAL/HIGH/MEDIUM.
- F7 VERIFIED COMPLETE (commits `e752523` + `31ef9f6`). RDD assess `high`/`unassessable` on OpenCode; native review could not run; user-owned switch not toggled.

### F8 — v1–v4 gap analysis and critical integration (post-F7, user-authorized)
- [x] READ-ONLY analysis of the master roadmap v1.0–v4.0 (doc lines 1–3594): enumerate each version's layers/crates and cross-check against what is actually implemented in `crates/nexus-*` after F7.
- [x] Determine whether v5.0 self-hosted already covers every layer required for correct gateway operation per the roadmap, or whether any v1–v4 component is a critical missing integration.
- [x] IMPLEMENT the critical integrations detected (user explicitly authorized implementation, not just diagnosis), each as its own work-unit with the same gate (writer + independent verifier, four green checks, commit direct to main).
- [x] Deliver an evidence-based verdict (per file/crate), not assumptions.

#### F8 gap-analysis verdict and adjudications
- Explore subagent (read-only) verdict: v5.0 F1–F7 is a correct compiling skeleton but does NOT cover everything. THREE critical gaps: (#1) `nexus-providers` EMPTY stub → `/v1/chat/completions` returned typed 5xx, `config.providers` parsed but never consumed (roadmap core Kimi/NVIDIA path unimplemented); (#2) `nexus-browser` EMPTY stub → `/admin/capture` hard 501 (critical for web-session providers); (#3) `nexus-auth` encrypted on-disk session store removed with no replacement. All v3/v4 advanced layers (CRDT, WASM plugins, guardrails, semantic cache, multi-agent orchestration, MCP, zero-trust IFC/Cedar/OpenFGA, federation, control-plane) MISSING but NON-critical for single-node self-hosted, and mostly built on crates NOT on crates.io (argentor, navra, leanctx, credsd, credential-daemon, kian-runtime) = upstream-blocked.
- Verdict: provider path #1 strictly critical; browser/capture #2/#3 critical for web-session providers (the primary feature the user started the gateway for). User authorized implementing all three.
- (#1) Kimi provider: IMPLEMENTED + VERIFIED, commit `7d038cd` (base `31ef9f6`). `nexus-providers` now a real `NvidiaKimiClient` (reqwest 0.13 rustls+json; POST {base_url}/chat/completions bearer_auth, model moonshotai/kimi-k3.1-pro, max_tokens 65536, typed `ChatOutcome`). Gateway chat consumes `config.providers` config-gated; bearer auth intact; durable step records reply. Independent verifier PASS/APPROVE, no CRITICAL/HIGH; LOW = no gateway-level provider wiring test; INFO = stale root `Cargo.toml` `rustls-tls` 0.12 entry (latent cleanup, tracked separately).
- (#2/#3) Browser + Capture: IMPLEMENTED + VERIFIED, commit `39ce35c` (base `7d038cd`) — see F9 below.

### F9 — Browser + Capture stack (gap-analysis items #2 and #3, user-authorized)
- [x] `crates/nexus-browser`: native Chromium CDP pool (`chromium_pool.rs`) on `chromiumoxide` 0.9 — `BrowserConfig::builder().with_head().port(..).chrome_executable(path).build()?`, `Browser::launch(config)` (2-tuple `(Browser, Handler)`), handler drained on a spawned task, `create_page(port)` via `new_page("about:blank")`. Pool keyed by instance port from `BrowserConfig.chromium_instances`. Typed, non-panicking degradation (`BrowserError`) when no Chrome binary / launch fails; `start` skips failed instances and never blocks startup (empty pool is valid).
- [x] `crates/nexus-browser`: `context_manager.rs` — `tokio::sync::Mutex<HashMap<String, ContextMeta>>`, per-user contexts keyed by `Uuid` v4, `Protocol { Cdp, Bidi }`, LRU eviction by `created_at` honouring `browser.max_contexts_per_user` (min 1) and `ephemeral` (via `clear`).
- [x] Firefox Playwright/BiDi sidecar kept OPTIONAL/config-gated (`FirefoxSidecarConfig::from_core`, endpoint from `FirefoxSidecar`); no Python required at build/test time.
- [x] Capture persistence (#3): encrypted on-disk `CaptureStore` in `nexus-secrets` (`store.rs`) — XChaCha20-Poly1305 AEAD (pure-Rust `chacha20poly1305`, no OpenSSL) with a 256-bit master key from `keyring` 4.x (`nexus-zt/master-key`) OR a file under `AuthConfig.master_key_source`; typed `StoreUnavailable` when neither is available; never panics. Temp-dir/in-memory testable, no network, no broker.
- [x] Wired `/admin/capture` (gateway): accepts `{provider, account_id, user_id, cookies(base64), user_agent}`, persists via the store, returns typed `200 captured` / `503 capture_unavailable` / `500 capture_error`. Bearer-token auth preserved. `nexus-browser` + `nexus-secrets` store added to gateway deps + `AppState` (`browser`, `contexts`, `capture`).
- [x] F1–F8 structs/behavior unchanged; `nexus-network` untouched.
- Decisions / deviations:
  - `chromiumoxide` 0.9 features reduced to `default-features = false`: the `fetcher`/`rustls` features pull `chromiumoxide_fetcher`, which fails to compile against the resolved `zip` version; launching a system Chrome needs no downloader and CDP is local loopback (no TLS).
  - fernet 0.2.2 (roadmap §5.1) transitively requires native OpenSSL, which is absent on this Windows host and architecturally excluded (F3 chose `aws-lc-rs` to stay OpenSSL-free). The store therefore uses pure-Rust XChaCha20-Poly1305 AEAD — same at-rest confidentiality/authentication guarantees, same key sourcing (keyring/file), same typed no-panic surface.
  - Root `Cargo.toml` staged (not in the default list) because the `chromiumoxide` feature fix is mandatory for the workspace to build.
- Verification (Windows, cargo 1.100.1): `cargo check --workspace` OK; `cargo test --workspace` OK (89 tests: 10 agent, 7 browser, 13 core, 9 crypto, 6 durable, 8 gateway unit, 1 config_load, 11 gateway integration, 10 providers, 14 secrets); `cargo fmt --all -- --check` OK; `cargo clippy --workspace --all-targets -- -D warnings` OK (exit 0).

#### F9 independent verification and adjudications
- Independent read-only verifier: status `pass`, conclusion APPROVE, commit `39ce35c` (base `7d038cd`). No CRITICAL/HIGH. Two highest-risk items both clean: (a) chromiumoxide 0.9.1 API usage verified verbatim against the installed registry source — `Browser::launch` returns a 2-tuple `(Browser, Handler)` (browser/mod.rs:154), builder method is `chrome_executable` (config.rs:238); `chromium_pool.rs:108,118` matches exactly. (b) XChaCha20-Poly1305 substitution judged ACCEPTABLE — same at-rest AEAD confidentiality/authentication as Fernet, no OpenSSL (excluded since F3), not Fernet byte-compatible but roadmap intent met.
- LOW (cosmetic): `nexus-secrets/src/error.rs:79` error message still says "not a valid Fernet key" though the key is a raw 32-byte XChaCha key. ADJUDICATION: non-blocking; reword when convenient.
- INFO: `fernet` now unused in the workspace (confirms the deviation); no hardcoded secrets; `--locked` no lock mutation; `nexus-network` untouched (zero files in diff); target/ untracked.
- Confirmed: real CDP pool with typed non-panicking degradation; context manager LRU by created_at honoring max_contexts_per_user + ephemeral; encrypted CaptureStore with keyring 4.x/file key + typed StoreUnavailable; `/admin/capture` wired end-to-end with bearer auth (no longer 501); F1–F8 intact; tests need no Chrome/Python/broker/network.
- F9 VERIFIED COMPLETE (commit `39ce35c`). RDD assess `high`/`unassessable` on OpenCode; native review could not run; user-owned switch not toggled.

#### F10 — TOON base integration (COMPLETED)
- [x] `ToonContextFormatter` in `nexus-agent` over real `toon-format` 0.7.0 (real re-exports `EncodeOptions`/`DecodeOptions`/`Delimiter`/`Indent`/`ToonError`; depth limit 256 not 8; `KeyFoldingMode`/`PathExpansionMode` do NOT exist in 0.7.0).
- [x] Round-trip validation with JSON fallback (encoder emits TOON only if decode(encode(v)) == v; else compact JSON).
- [x] `session_injector.rs` 3 modes; server-side validation (length/depth/64KB); per-provider disable; SKILL.md + references/toon-spec.md.
- [x] Work-unit commit + full gate.

#### F10 independent verification and adjudications
- Independent read-only verifier: status `pass`, conclusion APPROVE, commit `6c2bc9e` (base `19a2bfa`). No CRITICAL/HIGH. Two highest-risk items both clean: (a) `toon-format` 0.7.0 API correctness — every symbol (`encode`/`decode`/`EncodeOptions`/`DecodeOptions`/`Delimiter`/`Indent`/`ToonError`) and builder/field matches the vendored 0.7.0 source exactly; code and docs correctly avoid the non-existent `KeyFoldingMode`/`PathExpansionMode` that Context7 main-branch docs advertise. (b) Round-trip fallback is genuine — `toon.rs:104-118` really does `decode(encode(v)) == v` and falls back to `serde_json::to_string` on mismatch; proven by the `{"score":100000.0}` test asserting `Representation::Json`.
- INFO: 16 pre-existing unused-workspace-dependency manifest warnings (reqwest, sqlx, stygian-browser, etc.), predate F10, none from nexus-agent; no hardcoded secrets; `--locked` no lock mutation; `nexus-network` untouched (zero files in diff); target/ untracked; `#![forbid(unsafe_code)]` + `#![deny(missing_docs)]`; zero production unwrap/expect/panic/unsafe.
- F10 VERIFIED COMPLETE (commit `6c2bc9e`). RDD assess `high`/`unassessable` on OpenCode; native review could not run; user-owned switch not toggled.

#### F11 — Structured-block prompt preprocessor + AgentSafe + TokenSavingsEstimator (planned, after F10)
- [ ] New crate `crates/nexus-context` (10th member): `PromptPreprocessor` detects embedded JSON blocks in user prompts and compresses ONLY those to TOON (prose untouched), with mandatory round-trip (fallback to JSON on #56/#61 corruption), minimum block/array thresholds, opt-in header, silent fallback, savings reporting.
- [ ] `AgentSafe` encoder mode (round-trip guarantee inside the encoder, auto JSON fallback) — reinforces F10.
- [ ] `TokenSavingsEstimator` per provider (tiktoken-rs for OpenAI, tokenizers for open-weight) for adaptive, measured compression policy.
- [ ] Upstream parser bugs (#56/#61) are NOT patched locally; the gateway round-trip neutralizes them (mismatch → JSON). Async decode / WASM are upstream improvements, not gateway blockers (use `spawn_blocking` if needed).
- [ ] Work-unit commit + full gate.

## Progress / Verification evidence
- Started: 2026-12-06.
- Predecessor state: v1.0 P1 (646bfd9) pushed; P2 (8cce29a) local on main; both verified.
- F1: VERIFIED COMPLETE with work-unit commit `cc8e6a1` direct on `main` (base `8cce29a`). Writer self-check and independent read-only verifier PASS; all four checks pass on Windows with cargo 1.100.1 (25 tests: 13 core, 8 middleware, 4 gateway integration). RDD assess `high`/`unassessable` on OpenCode; native review could not run; user-owned switch not toggled. Adjudications recorded above.
- F2: VERIFIED COMPLETE with work-unit commit `95763bf` direct on `main` (base `cc8e6a1`). Writer self-check and independent read-only verifier PASS; all four checks pass on Windows with cargo 1.100.1 (31 tests: 13 core, 8 middleware, 4 gateway integration, 6 secrets). RDD assess `high`/`unassessable` on OpenCode; native review could not run; user-owned switch not toggled. Two LOW/INFO nits recorded above; no blocking defects.
- F3: VERIFIED COMPLETE with work-unit commit `a0575e3` direct on `main` (base `95763bf`). Writer self-check and independent read-only verifier PASS; all four checks pass on Windows with cargo 1.100.1 (40 tests: 13 core, 9 crypto, 8 middleware, 4 gateway integration, 6 secrets). RDD assess `high`/`unassessable` on OpenCode; native review could not run; user-owned switch not toggled. One LOW test-isolation nit recorded above; no blocking defects.
- F4: VERIFIED COMPLETE with work-unit commit `14f9133` direct on `main` (base `a0575e3`). Writer self-check and independent read-only verifier (conclusion APPROVE) PASS; all four checks pass on Windows with cargo 1.100.1 (50 tests: 13 core, 9 crypto, 8 middleware, 4 gateway integration, 6 secrets, 10 agent). RDD assess `high`/`unassessable` on OpenCode; native review could not run; user-owned switch not toggled. INFO nits recorded above; no blocking defects.
- F5: VERIFIED COMPLETE with work-unit commit `5fc7d3f` direct on `main` (base `14f9133`). Writer self-check and independent read-only verifier (conclusion APPROVE) PASS; all four checks pass on Windows with cargo 1.100.1 (56 tests: 10 agent, 13 core, 9 crypto, 6 secrets, 8 middleware, 4 gateway, 6 durable). RDD assess `high`/`unassessable` on OpenCode; native review could not run; user-owned switch not toggled. One LOW/INFO nits recorded above; no blocking defects.
- F6: VERIFIED COMPLETE with work-unit commit `46e6899` direct on `main` (base `5fc7d3f`). Writer self-check and independent read-only verifier (conclusion APPROVE) PASS; all four checks pass on Windows with cargo 1.100.1 (62 tests: 10 agent, 13 core, 9 crypto, 6 durable, 8 gateway unit, 9 gateway integration, 1 config_load, 6 secrets). RDD assess `high`/`unassessable` on OpenCode; native review could not run; user-owned switch not toggled. One MEDIUM doc-accuracy nit (chat.rs replay comment) + INFO nits recorded above; no blocking defects.
- F7: VERIFIED COMPLETE with work-unit commits `e752523` (deployment + Windows service) and `31ef9f6` (wire Windows service dispatcher into `main.rs`), both direct on `main`. Writer self-check and independent read-only verifier (conclusion APPROVE) PASS; all four checks pass on Windows with cargo 1.100.1 (62 tests). RDD assess `high`/`unassessable` on OpenCode; native review could not run; user-owned switch not toggled. No blocking defects.
- F8: VERIFIED COMPLETE — gap analysis done (explore subagent); three critical gaps found. (#1) Kimi provider IMPLEMENTED + VERIFIED, commit `7d038cd` (base `31ef9f6`), independent verifier PASS/APPROVE. (#2/#3) Browser + Capture IMPLEMENTED + VERIFIED, commit `39ce35c` (base `7d038cd`) — see F9. RDD assess `high`/`unassessable` on OpenCode each; native review could not run; user-owned switch not toggled.
- F9: VERIFIED COMPLETE with work-unit commit `39ce35c` direct on `main` (base `7d038cd`). Writer self-check and independent read-only verifier (conclusion APPROVE) PASS; all four checks pass on Windows with cargo 1.100.1 (89 tests: 10 agent, 7 browser, 13 core, 9 crypto, 6 durable, 8 gateway unit, 1 config_load, 11 gateway integration, 10 providers, 14 secrets). RDD assess `high`/`unassessable` on OpenCode; native review could not run; user-owned switch not toggled. One LOW cosmetic nit (stale "Fernet" wording) recorded above; no blocking defects.
- F10: VERIFIED COMPLETE with work-unit commit `6c2bc9e` direct on `main` (base `19a2bfa`). Writer self-check and independent read-only verifier (conclusion APPROVE) PASS; all four checks pass on Windows with cargo 1.100.1 (104 tests: 25 agent, 7 browser, 13 core, 9 crypto, 6 durable, 8 gateway unit, 1 config_load, 11 gateway integration, 10 providers, 14 secrets). RDD assess `high`/`unassessable` on OpenCode; native review could not run; user-owned switch not toggled. No blocking defects; 16 pre-existing manifest warnings.
- F11: VERIFIED COMPLETE with work-unit commit `a394b94` direct on `main` (base `6c2bc9e`). Writer self-check and independent read-only verifier (conclusion APPROVE) PASS; all four checks pass on Windows with cargo 1.100.1 (120 tests: 25 agent, 7 browser, 16 context, 13 core, 9 crypto, 6 durable, 8 gateway unit, 1 config_load, 11 gateway integration, 10 providers, 14 secrets). RDD assess `high`/`unassessable` on OpenCode; native review could not run; user-owned switch not toggled. No blocking defects; 16 pre-existing manifest warnings. **v5.0 SELF-HOSTED FEATURE-COMPLETE (F1–F11).**

#### F11 — Structured-block prompt preprocessor + AgentSafe + TokenSavingsEstimator (implemented)
- [x] New crate `crates/nexus-context` (10th member): `PromptPreprocessor` detects embedded structured JSON blocks (fenced ```json blocks + standalone `{`/`[` runs) and compresses ONLY those to TOON (prose byte-for-byte untouched), with mandatory round-trip (silent fallback to original JSON on #56/#61 corruption/mismatch), `min_block_size`/`min_array_len` thresholds, `scan_segments` -> `Segment::Prose(&str)`/`Segment::JsonBlock(String)` tiling the input, `PreprocessedPrompt { text, blocks_converted, tokens_saved_estimate }`.
- [x] `ToonEncoder` AgentSafe encoder mode: round-trip guarantee inside the encoder, auto compact-JSON fallback on any mismatch/error; reusable primitive reinforcing F10.
- [x] `TokenSavingsEstimator` per provider: default char/4 heuristic; real tokenizers OPT-IN behind cargo features `tiktoken` (tiktoken-rs o200k_base) / `tokenizers` (HF local tokenizer.json) / `full`. Typed `ContextError::TokenizerUnavailable` from `try_new`, graceful heuristic via `or_heuristic`. Heavy deps resolved into the lockfile but only compiled when a feature is enabled (default build stays light).
- [x] Gateway wiring left as a follow-up (opt-in `X-Preprocess-Structured: true`, default OFF); F11 self-contained. `nexus-network` untouched; F1–F10 behavior unchanged.
- [x] Docs: `crates/nexus-context/SKILL.md` + `references/structured-block-policy.md`.
- [x] Work-unit gate (Windows, cargo 1.100.1): `cargo check --workspace` OK; `cargo test --workspace` OK (120 tests: 25 agent, 7 browser, 16 context, 13 core, 9 crypto, 6 durable, 8 gateway unit, 1 config_load, 11 gateway integration, 10 providers, 14 secrets); `cargo fmt --all -- --check` OK; `cargo clippy --workspace --all-targets -- -D warnings` OK (exit 0). Extra: `cargo check/clippy -p nexus-context --features full` also clean (optional tokenizer code verified against real tiktoken-rs 0.12.1 / tokenizers 0.21.4). 16 pre-existing manifest warnings (not rustc lints).
- Decisions: `ToonEncoder` reimplements the round-trip over `toon-format` directly (no `nexus-agent`/`strands` dependency) to keep the crate light; the converted block preserves the region's trailing newline so following prose keeps separation; large tokenizer variants are boxed to satisfy `clippy::large_enum_variant` under `--features full`.

#### F11 independent verification and adjudications
- Independent read-only verifier: status `pass`, conclusion APPROVE, commit `a394b94` (base `6c2bc9e`). No CRITICAL/HIGH. Three highest-risk guarantees all verified empirically: (a) prose byte-for-byte untouched — `scan_segments` tiles the input exactly (test `scan_segments_tiles_the_input_exactly` rebuilds == original) and `preprocess` mutates a region only when beneficial AND round-trip-safe (`leaves_prose_without_blocks_entirely_untouched` asserts `text == prompt`). (b) Round-trip fallback is genuine — `agent_safe.rs:91` `if &decoded == value` is a true value comparison; proven by `falls_back_to_json_on_a_round_trip_mismatch` (`100000.0` → `Representation::Json`, text `{"score":100000.0}`) and the preprocessor's `keeps_original_json_when_round_trip_would_corrupt`; any #56/#61 decode mismatch → JSON → original kept. (c) Zero production panic/unsafe — every `.expect()` is inside `#[cfg(test)]` (agent_safe 122/126/137 ∈ tests@107; token_estimator 277 ∈ tests@225; lib.rs:23 is a doc comment); `#![forbid(unsafe_code)]` + `#![deny(missing_docs)]`.
- INFO: `token_estimator.rs:209` uses `tokenizers::Tokenizer::from_file(tokenizer)` (local path, no `from_pretrained`/network); `Cargo.toml:13` adds `crates/nexus-context` as 10th member; diff secret scan only hit the `tiktoken = ["dep:tiktoken-rs"]` feature name; `git diff --name-only 6c2bc9e a394b94` = 10 files all nexus-context + Cargo.toml/lock, zero nexus-network files, F1–F10 untouched; target/ untracked; `--locked` no lock mutation. 16 pre-existing manifest warnings (not rustc lints).
- F11 VERIFIED COMPLETE (commit `a394b94`). RDD assess `high`/`unassessable` on OpenCode; native review could not run; user-owned switch not toggled.

### F12 — FormatArbiter (format-agnostic, round-trip-safe conversion) (COMPLETED)
- [x] New `format_arbiter` module in `crates/nexus-context` (10th member, extended not new crate): `FormatArbiter` detects an input block's format (`detect_format`: TOON marker `[N]{`/`[N]:` → JSON → XML → YAML → CSV → PlainText/Unknown; strict UTF-8 via `std::str::from_utf8` on the byte path), parses safely (serde_json / serde_yaml strict / toon-format 0.7.0), estimates per-provider token savings (reuses `TokenSavingsEstimator`), runs the MANDATORY `decode(encode(v)) == v` round-trip, and decides via an auditable multiplicative `ArbiterDecision` (exposes size/uniformity/provider/reliability/savings/roundtrip factors + blockers; `should_convert(threshold)`). On ANY mismatch/error/limit violation it returns the ORIGINAL bytes unchanged (silent fallback, never a panic). XML/CSV detected+typed but not parsed/converted. GCF/MaSON/ZEON out (unverified).
- [x] Patterns: zero-copy `Span{start,len}` borrowing input; `exact_integer` (base-10, no f64 round-trip, kills #61); granular `#[non_exhaustive]` thiserror `ArbiterError` (LengthMismatch/DuplicateKey/DepthLimit/InvalidString/BlockTooLarge/RoundtripFailed) with `byte_offset` + cheap `line_column`; `ToonLimits` profiles Agent/Desk/Batch enforced with typed errors; `ArbiterError::recovery()` exhaustive (no wildcard) → `RecoveryAction{Retry,FallbackToJson,SplitBlock,FixLength,FixDuplicate,Abort,Notify}`; lazy TTL `TtlCache` (lazy eviction on get, sliding touch, composite `CacheKey{block_id,format}`, atomic `get_or_set`, `persist()->Ok(false)` ephemeral); window-deduplicating `AuditLog` (occurrence_count, inline FNV-1a index, bounded O(1)). No EMPTY_VALUE/static-singleton/manual-AST/recursive-descent/#define/hand-JSON/__FUNCTION__.
- [x] `#![forbid(unsafe_code)]` + `#![deny(missing_docs)]`; zero production unwrap/expect/panic/unsafe (locks recover via `unwrap_or_else(|p| p.into_inner())`). `serde_yaml 0.9.34` added (cached); no new heavy deps; FNV-1a inline (no foldhash). `nexus-network` untouched; F1–F11 behavior unchanged.
- [x] Work-unit gate (Windows, cargo 1.100.1): `cargo check --workspace` OK; `cargo test --workspace` OK (153 tests: 49 context [16 prior + 33 F12], 25 agent, 7 browser, 13 core, 9 crypto, 6 durable, 8 gateway unit, 1 config_load, 11 gateway integration, 10 providers, 14 secrets); `cargo fmt --all -- --check` OK; `cargo clippy --workspace --all-targets -- -D warnings` OK (exit 0). 16 pre-existing manifest warnings (not rustc lints).
- Decisions: `ToonEncoder`/`PromptPreprocessor` (F11) left intact; the arbiter uses toon-format directly for full control of the round-trip + granular errors, and reuses `TokenSavingsEstimator` for savings. `detect_format` is zero-copy and ordered TOON→JSON→XML→YAML→CSV so JSON wins over YAML and TOON headers are not mistaken for JSON arrays. Multiplicative scoring means a tiny block (low size factor) is not converted by default — by design; tests use threshold 0.0 to isolate the beneficial/round-trip/limits behavior.
- F12 independent verification and adjudications: independent read-only verifier (general ses_db2633872ffeSB4GLhwMYie0jZ) status=pass, conclusion APPROVE, commit 3ff3af2 base a394b94. No CRITICAL/HIGH. Four highest-risk items verified empirically: (a) round-trip fallback genuine — mod.rs:484-551 encode→decode→`if &decoded == value` real PartialEq, `100000.0`→converted=false text_is_original=true, beneficial block→converted=true; (b) exact_integer mod.rs:397-411 parses base-10 to i128 rejecting `.`/`e`, preserves 2^53+1 without f64; (c) zero prod panic/unsafe — error.rs:56-147 + lib.rs:31-32 `#[non_exhaustive]` thiserror 6 variants w/ byte_offset, recovery() exhaustive no wildcard, `#![forbid(unsafe_code)]`+`#![deny(missing_docs)]`, only unwrap_or* in prod, all .expect() in #[cfg(test)]; (d) detect_format mod.rs:340-388 strict UTF-8 via std::str::from_utf8 never lossy. One LOW non-blocking note (L1 audit.rs:100-110): on window-expiry re-insert a stale key remains in `order` deque, a later evict may pop it and drop the newer record early — affects retention timing only, not dedup correctness; bounded O(1) holds. Confirmed: nexus-network zero files in diff, --locked no mutation, target/ untracked, no secrets, 16 pre-existing manifest warnings, F1–F11 intact.

### 5 follow-ups — VERIFIED COMPLETE
- [x] Gateway opt-in header wiring (default OFF, mirror of F11 `X-Preprocess-Structured`): `X-Preprocess-Structured` (PromptPreprocessor) + `X-Format-Arbiter` (FormatArbiter over `scan_segments` blocks); absent/false = byte-identical no-op; header-ON preserves prose + keeps original on round-trip fail. Commit `f30ea81`.
- [x] `nexus-secrets/src/error.rs:79` reword to "not a valid 32-byte XChaCha20-Poly1305 key" (no behavior change).
- [x] `chat.rs` replay comment corrected to accurate invoke-then-record ("not an idempotent model-call dedup").
- [x] `tls.rs build_pqc_client_config` loads platform-native root store via rustls-native-certs 0.8.5 (`add_parsable_certificates`); zero anchors → typed `CryptoError::NoTrustAnchors`; no hardcoded certs / no panic.
- [x] `audit.rs` L1 retention: window-expiry re-insert refreshes in place, no duplicate key in `order` deque (unique/bounded/max_entries/O(1)); regression test added.
- [x] Independent read-only verifier: status PASS, conclusion APPROVE, commit `f30ea81` base `3ff3af2`; all 5 correct with code-line evidence; `cargo test --workspace` 150 passed 0 failed; nexus-network untouched; no secrets; `--locked` clean; target/ untracked. RDD `high`/`unassessable` on OpenCode; switch not toggled.

### F13 — Experimental format-lab benchmark harness + per-pattern toggles (planned)
- [ ] Typed per-pattern toggle config (config/ENV, one bool per audited pattern id A1..C12, ALL DEFAULT OFF; OFF = byte-identical to today). `PatternId` enum covers all 38 ids so missing ones register behind the same toggle.
- [ ] Benchmark corpus (JSON/YAML/TOON; uniform/nested/heterogeneous; small/medium/large) + runner (`benches/` and/or `src/bin/toon-lab.rs`) over nexus-context entry points (detect_format, PromptPreprocessor, FormatArbiter, TokenSavingsEstimator, TtlCache) per toggle config.
- [ ] Metrics per run: tokens_in/out, savings_pct, latency p50/p99, alloc bytes, round_trip_failures, cache hit ratio, ArbiterDecision sub-factors → Prometheus + JSON/Markdown report (baseline vs each single-pattern vs all, absolute + % delta).
- [ ] Wire the 12 IMPLEMENTED patterns as toggled+measurable first; register (not-yet-wired) toggles for the 6 partial + 20 missing. Do NOT implement the missing patterns here (F14+).
- [ ] Tests: default-all-OFF no-op vs baseline; each wired toggle moves its metric in the expected direction; report generated + parseable. Offline. Work-unit commit + full gate.

## Route log
- F1–F7: delegated-direct (one writer per phase, independent verifier after each commit).
- Exploration for v5 was delegated to one narrow explore subagent.

## Next step
v5.0 SELF-HOSTED is FEATURE-COMPLETE: F1–F12 + 5 follow-ups all IMPLEMENTED + VERIFIED (each writer self-check + independent read-only verifier PASS/APPROVE, four green checks on Windows cargo 1.100.1, RDD `high`/`unassessable` on OpenCode, user-owned switch never toggled). Follow-ups landed in commit f30ea81 (base 3ff3af2); verified test count 150 passed. ACTIVE: F13 experimental format-lab harness + per-pattern toggles (harness-first, user-approved) — writer delegated, result pending. After F13 gate: F14+ complete each MISSING pattern (20 missing + 6 partial from the 38-pattern audit) behind its own toggle, measuring independent AND joint impact per pattern. `main` is 16 commits AHEAD of `origin/main` (https://github.com/jsonetech/nexus-zt-rust.git); push ONLY on explicit user authorization. All commits direct to main.
