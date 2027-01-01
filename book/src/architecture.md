# Architecture Overview

NEXUS-ZT implements **DEV-SPEC-00**: *"SENTINEL over NEXUS-ZT: one product, three OS, graduated guarantees."* This chapter covers both the SENTINEL posture architecture and the gateway runtime documented in `docs/ARCHITECTURE.md` (v5.0).

Sources: `docs/NEW-DEV-SPEC-00.md`, `docs/ARCHITECTURE.md`.

## Core principle

The architecture separates the **invariant layer** (portable, deterministic, verifiable) from the **mechanism layer** (platform-specific enforcement).

> "What is sold is the invariant; what is installed is the mechanism."

| Layer | Responsibility | Components |
|---|---|---|
| **Invariant** | Policy, evidence chain, canonical serialization, monotonic kill switch, CUSUM/EWMA, E/I/A/K tier model 0–3 | `nexus-acp`, `nx-assurance`, `libs/nx-receipt-format` |
| **Mechanism** | Platform-specific enforcement adapters per OS | `nx-platform` (linux/windows/macos), `nx-runtime` |

## Workspace layout

The root Cargo workspace has **58 members** (`crates/*` (56), `libs/nx-receipt-format`, `xtask`); `apps/nexus-desktop` (Tauri) is a **separate** workspace with its own `Cargo.lock`.

```
NexusZT/
├── crates/
│   ├── nexus-acp/              ACP policy + evidence chain + Merkle/anchor (dependency-free, gate-enforced)
│   ├── nexus-acp-wire/         PolicyGate + stdio proxy
│   ├── nexus-acp-nexus/        Receipt store + lease/fencing
│   ├── nexus-acp-ffi/          C ABI native verifier (bounded unsafe)
│   ├── nexus-sentinel/         ACP/enforcement binary (P2-09 boundary)
│   ├── nexus-gateway/          Network/dashboard gateway (/api/artex/tasks, ArcSwapOption cache, fail-closed sealing)
│   ├── nexus-a2a/              Agent-to-Agent (A2A) protocol support
│   ├── nx-assurance/           Tiers, kill switch, quorum, measurement (#![no_std])
│   ├── nx-crypto-ct/           Constant-time crypto primitives (#![no_std])
│   ├── nx-platform/            OS-specific E/I/A/K adapters (single platform crate)
│   ├── nx-runtime/             probe_runtime_posture, reconcile_posture
│   ├── nx-signer-service/      Custody service (IPC + ACL)
│   ├── nx-{agent-core,llm,tool,perm,transcript,compact}/  Layer 1 agent core (6 crates)
│   ├── nexus-artex-{core,store,graph,traffic,budget,intercept,capability,finding,worker,planner,agent,sandbox,wire,api}/  Layer 2 ARTEX (14 crates)
│   ├── strands-evals/          Strands evals library & CLI (parity with Python 1.14.0)
│   ├── nexus-eval-{core,attest,runner,cli,factory}/  Offline evals & Harbor runner (5 crates)
│   ├── nexus-harness-core/     Clean-room deepseek-harness port (73/73 specs, 82 .rs files, forbid(unsafe_code))
│   ├── nexus-ai-infra-guard/   Pure-Rust AI infra scanner (271 MIT YAML rules)
│   ├── nexus-scope-scan/       Clean-room ScopeSentry orchestrator
│   ├── nexus-skill-guard/      Skill frontmatter & static safety gate
│   ├── nexus-verify/           Pure offline verifier + D2 C2SP checkpoint notes
│   └── ...
├── libs/nx-receipt-format/     Receipt schema (Posture, SessionEnd, ...)
├── xtask/                      Architecture gates + TCK runner
├── evals/zerotrust-verify/v0/  28 pinned Harbor tasks + 28 real defect patches
├── book/                       Documentation (mdBook)
├── docs/                       Specifications + PlantUML diagrams
├── odd/                        ODD task tracking
└── .gabarit/jigs/              Coding-agent jigs
```

`nexus-gateway` (network/dashboard) and `nexus-sentinel` (ACP/enforcement) are separate binaries: gateway checks never cover Sentinel.

## Sentinel posture model

Posture is the tuple `(E, I, A, K)` of enforcement, isolation, attestation and key-custody tiers, each graded 0–3. The runtime detects the active tier and records it in the evidence:

- `probe()` decides the real tier; `declared()` is only the aspiration.
- If `probe() < declared()`, the system degrades and registers the degradation. It never claims a tier it does not have.
- The base built today is **E1 / I0 / A1 / K1** on Linux, Windows and macOS. Higher tiers are added as opt-in backends, not as separate products.

See [Tier Model E/I/A/K](./tiers-model.md) for the canonical tier tables and per-OS capabilities.

## Phase plan S0–S7

| Phase | Adds |
|---|---|
| S0 | ADR, no code |
| S1 | `nx-assurance` pure (posture rules, anomaly, kill machine, quorum math, measurement) |
| S2 | `nx-platform` E1/I0/A1/K1 across the three OS, with honest probes |
| S3 | Posture receipt + honest degradation |
| S4 | E2 native per OS (seccomp+Landlock, AppContainer+Job, sandbox profile) with real kill-switch actuators |
| S5 | A2/K2 hardware (TPM 2.0 on Linux/Windows, Secure Enclave wrapping on macOS), real detection |
| S6 | I2 isolation (Firecracker / Hyper-V / Virtualization.framework); forensic snapshot on freeze |
| S7 | E3 opt-in + A3 + interactive threshold quorum — **deferred**: needs drivers, entitlements, or specific hardware |

Current delivery status is tracked in `odd/tasks/dev-spec-00-completion.md`; the specification's §11 marks S7 deferred.

## Gateway runtime (v5.0)

### Crate dependency topology

Read from the Cargo manifests (`cargo metadata`), so it shows what is linked, not what was once planned.

- `nexus-providers`, `nexus-context`, `nexus-crypto`, `nexus-acp` and `nexus-core` depend on no other workspace crate.
- `nexus-browser` is a library nothing depends on; `nexus-context-wasm` is built for `wasm32`. Neither is part of the gateway binary.
- `unsafe` exists only in `nexus-context-wasm` (C ABI) and the `toon-lab` binary of `nexus-context` (one `GlobalAlloc` block). Every other crate has none; most enforce `#![forbid(unsafe_code)]`.
- Zero OpenSSL C-toolchain dependency on Windows: `nexus-auth` uses bundled `rusqlite` + `chacha20poly1305`, and `nexus-crypto` uses `aws-lc-rs` + `rustls` + `ed25519-dalek`.

See [Diagrams](./diagrams.md) for the rendered architecture graphs.

### Request and observability lifecycle

1. **Ingress:** `build_app` wraps the router in `ResilientService`, but only `POST /v1/chat/completions` gets the concurrency limit (`503` over `gateway.max_concurrent_requests`), the circuit breaker and the time limiter. Inside the router: `RequestBodyLimitLayer` (10 MiB) → `TimeoutLayer` → `TraceLayer` → `CorsLayer` (`gateway.cors_allowed_origins`, empty by default: no cross-origin access) → routing. All routes except `/`, `/ui*`, `/fonts/*`, `/brand/*`, `/assets/*` and `/health` require the Bearer token.
2. **Context optimization** (opt-in headers `x-preprocess-structured: true` or `x-format-arbiter: true`): `scan_segments` isolates prose from fenced JSON/YAML blocks; `FormatArbiter` in `AppState` shares `TtlCache`, `AuditLog` and `RecentErrorsRing`, updating `CacheMetrics` for `GET /metrics`.
3. **Budget and execution:** `BudgetGuard` reserves estimated tokens per `user_id` before calling `NvidiaKimiClient` (`nexus-providers`) or `NexusAgent`, wrapped in retry middleware.
4. **Durable ledger:** completed model replies are persisted via `DurableBackend::run_step`.
5. **Introspection:** `GET /ready` (crypto, durable, secrets, agent), `GET /metrics` (Prometheus), `GET /admin/errors` (`RecentErrorsRing`), `GET /admin/arbiter` (`toon_disabled`, cache metrics, `network_healthy`, `auth_store_ready`).

### Subsystems

| Crate | What it does |
|---|---|
| `nexus-auth` | `MasterKeyResolver` (OS keyring or file), `SessionCipher` (ChaCha20-Poly1305, context-bound `v2.` tokens, zeroized), SQLite `SessionStore` with per-row binding and expiry enforcement |
| `nexus-secrets` | `SecretProvider` for session cookies, provider token and audit key; `BasilSecretProvider` over a local Unix socket (gRPC), connection reused and reset on failure |
| `nexus-network` | Validates WireGuard/Shadowsocks settings only: nothing routes traffic (`is_active()` false), and the gateway refuses to start when a `[network.*]` section is present |
| `nexus-browser` | **Not used by the gateway**: the `[browser]` section is parsed and ignored; `GET /admin/browsers` reports `chromium_pool_ready: false`. Library kept for future browser-based providers |
| `nexus-acp` trio | Permission gate split in three (`Apache-2.0`; rest of workspace `MIT`): `nexus-acp` decides (no workspace crate or ACP SDK dependency) and owns the Merkle log and the `Anchor` port, `nexus-acp-wire` is the SDK side (signed receipt per decision, degrades to ask if the receipt cannot be written), `nexus-acp-nexus` implements the NEXUS ports (budget view, receipt signer, file sink, correlation store, proxy binary) |
| `nexus-context-wasm` + UI | Exposes `FormatArbiter` through a C ABI so the dashboard converts JSON/YAML to TOON offline; the compiled module is committed at `ui/wasm/nexus_context_wasm.wasm` and embedded by the gateway |
| `nexus-crypto` | Installs the `aws-lc-rs` rustls provider (`X25519MLKEM768` PQC key exchange), ECDSA P-256 audit signing, Ed25519 receipt signing |

### TOON 53-pattern matrix

The context optimizer is described as 53 numbered patterns in four series (`docs/ARCHITECTURE.md` §4):

| Series | Range | Count | Scope (summary) |
|---|---|---|---|
| **A** | `A1..A14` | 14 | Zero-copy `Document<'a>`, iterative FSM parser, generational `NodeHandle`, canonical SHA-256, builder FSM + LIFO arena, limits, error locations, dual hashes, strict UTF-8, duplicate-key rejection |
| **B** | `B1..B12` | 12 | `TtlCache` lazy eviction and touch, composite `CacheKey`, `ToonEnvelope`, Prometheus `CacheMetrics`, startup self-test, validated `BlockId`, flat frames, ephemeral persistence |
| **C** | `C1..C12` | 12 | Multiplicative `ArbiterDecision`, sanitized factors, 60s deduplicating `AuditLog`, exhaustive `RecoveryAction`, `RecentErrorsRing`, rotating audit log, bitflag sinks, `ChangeDetector`, multi-stage format detection, reparse invalidation |
| **D** | `D1..D15` | 15 | Parity corpus, strict anti-ridge policy, golden harness, black-box sink + control, benchmark cost instrumentation, batched benches, probe corpus, refutation suite, provenance, monotonicity and scale-invariance checks, recursive reference decode, empty-block rejection, one-shot dedup, instance isolation |

## See also

* [Diagrams](./diagrams.md)
* [Tier Model E/I/A/K](./tiers-model.md)
* [Sentinel Assurance](./sentinel-assurance.md)
* [Gateway](./gateway.md)
* [API](./api.md)
