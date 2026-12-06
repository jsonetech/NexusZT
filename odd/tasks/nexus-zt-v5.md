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
- Writer self-check PASS; all four gate commands pass on Windows with cargo 1.100.1: `cargo check --workspace`, `cargo test --workspace` (50 tests: 13 core, 9 crypto, 8 middleware, 4 gateway integration, 6 secrets, 10 agent), `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`. 26 pre-existing unused-workspace-dependency manifest warnings remain (cargo manifest warnings, not rustc lints; do not fail clippy -D warnings). Independent read-only verifier pending.
- Confirmed against the real `strands` 0.1.0 crate source (not the roadmap pseudo-code): `Agent::builder()` + `AgentConfig`/`ContextManagerStrategy`, per-invocation `InvokeLimits::turns` for `max_iterations`, `Offload::{summarize,truncate,drop}` + `EmergencyTruncateStrategy` behind `ContextManagerConfig`, `#[strands::tools]`/`#[strands::tool]` with `ToolContext`, `add_hook` for `BeforeModelCallEvent`/`AfterToolCallEvent`. No production unwrap/expect/panic/unsafe; typed errors via thiserror; no F1/F2/F3 struct changed; no secrets; tests need no broker/network.

#### F4 decisions and discoveries
- The roadmap's `AgentBuilder::max_iterations(..)`, `SummarizeStrategy`/`OffloadStrategy`/`EmergencyTruncateStrategy` builder calls, `event.model_id()`/`event.tool_name()`, and `ctx.invocation_state().get("user_id")` are TypeScript/Python-shaped pseudo-code that does not exist verbatim in the Rust preview crate. Corrected to the real API: `max_iterations` -> `InvokeLimits { turns: Some(..) }` on `InvokeOptions`; the three strategies -> `Offload::summarize(..)`/`Offload::truncate(..)`/`Offload::drop(..)` + the real `EmergencyTruncateStrategy`, all wrapped in `ContextManagerStrategy::Config(ContextManagerConfig { strategies, .. })`; hooks read `event.model().model_id()` (`Option<String>`) and `event.tool_use().name`; the user id is a typed `UserId` stored in `InvocationState` and read with `ctx.invocation_state().get::<UserId>()`.
- `strands` 0.1.0 and `strands-macros` 0.1.0 build on Windows (verified). The crate depends on `strands` directly; `strands-harness` (`create_harness`) is not needed for the loop and is left declared at the workspace level only. `AgentResult` has no `.text()`; `Display` (`result.to_string()`) yields the final text.
- The session tool resolves the provider token through the F2 `SecretProvider` and reports only `active`/`inactive`; the token is never returned to the model. A missing broker surfaces as a typed `SecretsError` (via `SessionToolError::Secrets`), and a missing user id as `SessionToolError::MissingUserId` — never a panic or a default user.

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
- F1: VERIFIED COMPLETE with work-unit commit `cc8e6a1` direct on `main` (base `8cce29a`). Writer self-check and independent read-only verifier PASS; all four checks pass on Windows with cargo 1.100.1 (25 tests: 13 core, 8 middleware, 4 gateway integration). RDD assess `high`/`unassessable` on OpenCode; native review could not run; user-owned switch not toggled. Adjudications recorded above.
- F2: VERIFIED COMPLETE with work-unit commit `95763bf` direct on `main` (base `cc8e6a1`). Writer self-check and independent read-only verifier PASS; all four checks pass on Windows with cargo 1.100.1 (31 tests: 13 core, 8 middleware, 4 gateway integration, 6 secrets). RDD assess `high`/`unassessable` on OpenCode; native review could not run; user-owned switch not toggled. Two LOW/INFO nits recorded above; no blocking defects.
- F3: VERIFIED COMPLETE with work-unit commit `a0575e3` direct on `main` (base `95763bf`). Writer self-check and independent read-only verifier PASS; all four checks pass on Windows with cargo 1.100.1 (40 tests: 13 core, 9 crypto, 8 middleware, 4 gateway integration, 6 secrets). RDD assess `high`/`unassessable` on OpenCode; native review could not run; user-owned switch not toggled. One LOW test-isolation nit recorded above; no blocking defects.
- F4: VERIFIED (writer self-check) with work-unit commit on `main`. All four gate commands pass on Windows with cargo 1.100.1: `cargo check --workspace`, `cargo test --workspace` (50 tests: 13 core, 9 crypto, 8 middleware, 4 gateway integration, 6 secrets, 10 agent), `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`. 26 pre-existing unused-workspace-dependency manifest warnings remain (not rustc lints). Independent read-only verifier pending.
- F5–F7: pending.

## Route log
- F1–F7: delegated-direct (one writer per phase, independent verifier after each commit).
- Exploration for v5 was delegated to one narrow explore subagent.

## Next step
Delegate ONE writer subagent for F5 (durable runtime, self-hosted: object-safe `DurableBackend` trait with no generic `async fn`, `agentscope-durable` + SQLite backend with leases/fencing, no Lambda code path); commit directly to main; run the same verification gate as F1–F4. F4 is complete: agent loop on the real `strands` 0.1.0 APIs (`Agent::builder()` + `ContextManagerStrategy`), all three context strategies implemented over the real `Offload`/`EmergencyTruncateStrategy` types with no `todo!()`, `max_iterations` applied as `InvokeLimits::turns`, hooks for model/tool observability, and a `check_session_status` tool that resolves credentials through the F2 `SecretProvider` and reports only active/inactive.
