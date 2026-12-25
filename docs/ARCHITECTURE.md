# NEXUS-ZT Gateway Architecture (v5.0 Production)

This document details the production architecture of the `NexusZT` workspace, the runtime integration of its crates, and the 53-pattern TOON context optimization pipeline.

---

## 1. Crate Dependency Topology

```mermaid
flowchart TD
    GW["nexus-gateway"] --> ACP["nexus-acp"]
    GW --> ACPN["nexus-acp-nexus"]
    GW --> ACPW["nexus-acp-wire"]
    GW --> AG["nexus-agent"]
    GW --> AUTH["nexus-auth"]
    GW --> CORE["nexus-core"]
    GW --> CRY["nexus-crypto"]
    GW --> CTX["nexus-context"]
    GW --> DUR["nexus-durable"]
    GW --> NET["nexus-network"]
    GW --> PRV["nexus-providers"]
    GW --> SEC["nexus-secrets"]
    ACPN --> ACP
    ACPN --> ACPW
    ACPN --> AG
    ACPN --> CRY
    ACPW --> ACP
    AG --> CORE
    AG --> SEC
    CTXW["nexus-context-wasm"] --> CTX
    AUTH --> CORE
    BRW["nexus-browser"] --> CORE
    NET --> CORE
    DUR --> CORE
    SEC --> CORE
```

- **Read from the Cargo manifests** (`cargo metadata`), so it shows what is linked, not what was once planned. `nexus-providers`, `nexus-context`, `nexus-crypto`, `nexus-acp` and `nexus-core` depend on no other workspace crate. `nexus-browser` is a library that nothing depends on, and `nexus-context-wasm` is built for `wasm32` (see below), so neither is part of the gateway binary.
- **`unsafe`:** only two places contain any. `nexus-context-wasm` needs it for its C ABI (`wasm_dealloc`, `wasm_arbitrate_json`), and the `toon-lab` binary of `nexus-context` has one `GlobalAlloc` instrumentation block. Every other crate has none; all but `nexus-core`, `nexus-durable`, `nexus-gateway` and `nexus-browser` also enforce it with `#![forbid(unsafe_code)]` and `#![deny(missing_docs)]` (`nexus-context-wasm` only the latter).
- **Zero OpenSSL C-toolchain dependency on Windows:** `nexus-auth` uses bundled `rusqlite` 0.31 + `chacha20poly1305`, and `nexus-crypto` uses `aws-lc-rs` + `rustls` + `ed25519-dalek`.

---

## 2. Gateway Request & Observability Lifecycle

1. **Ingress (`nexus-gateway`):**
   - `build_app` wraps the whole router in `ResilientService`. For `POST /v1/chat/completions` only it applies the concurrency limit (`gateway.max_concurrent_requests`, over the limit: `503`), then the `tower-resilience` circuit breaker, then the time limiter (`[resilience]`). Every other route (`/health`, `/ready`, `/metrics`, `/admin/*`, `/ui*`) goes straight to the router.
   - Inside the router a request passes `RequestBodyLimitLayer` (10 MiB) -> `TimeoutLayer` (`gateway.request_timeout_secs`) -> `TraceLayer` -> `CorsLayer` (`gateway.cors_allowed_origins`, empty by default: no cross-origin access) -> routing. All routes except `/`, `/ui*`, `/fonts/*`, `/brand/*`, `/assets/*` and `/health` then go through `auth_middleware` (Bearer token).
2. **Context Optimization (`POST /v1/chat/completions`):**
   - Controlled via opt-in headers (`x-preprocess-structured: true` or `x-format-arbiter: true`).
   - `scan_segments` isolates prose from fenced ```` ```json ```` / ```` ```yaml ```` / ```` ```yml ```` blocks and standalone JSON runs.
   - `FormatArbiter` lives in `AppState` (`Arc<FormatArbiter>`), sharing `TtlCache`, `AuditLog`, and `RecentErrorsRing` across all HTTP requests and updating `CacheMetrics` exported on `GET /metrics`.
3. **Budget & Execution:**
   - `BudgetGuard` (`nexus-agent`) checks and reserves estimated tokens per `user_id` before invoking `NvidiaKimiClient` (`nexus-providers`) or `NexusAgent` (Strands 0.1.0), wrapped in retry middleware.
4. **Durable Ledger (`nexus-durable`):**
   - Completed model replies are persisted via `DurableBackend::run_step` (`agentscope-durable-sqlite`).
5. **Operational Introspection:**
   - `GET /ready` reports `crypto`, `durable`, `secrets`, and `agent` states.
   - `GET /metrics` exposes Prometheus metrics.
   - `GET /admin/errors` exposes `RecentErrorsRing` (`rate_per_second`, `byte_offset`, `RecoveryAction`).
   - `GET /admin/arbiter` exposes `toon_disabled`, `cache_size`, `cache_hit_ratio`, `network_healthy`, and `auth_store_ready`.

---

## 3. Subsystem Details

### `nexus-auth`
- `MasterKeyResolver`: resolves a 32-byte URL-safe base64 key from OS `keyring` or `MasterKeySource::File`.
- `SessionCipher`: `ChaCha20Poly1305` authenticated encryption with random 96-bit nonces. A token is `v2.` + base64url(`nonce || ciphertext`) and is **bound to a context**: the caller's context strings are authenticated as associated data (length-prefixed, behind a fixed label), so a token opens only with the same context. The key and the decrypted bytes are wiped from memory on drop (`zeroize`). A token without the `v2.` marker (written before the binding existed) is refused, not opened unbound.
- `SessionStore`: SQLite `sessions` table with `(user_id, provider)` primary key, `put_session`, lazy-evicting `get_session`, `delete_session`, and `purge_expired`. Each ciphertext is bound to its user, provider and expiry, so a ciphertext copied into another row, or kept after someone edited the unencrypted `expires_at` column, fails to open instead of opening as another session or outliving its expiry. The gateway opens it at start-up and reports `auth_store_ready` on the admin endpoints; no route stores or reads a session yet.

### `nexus-secrets`
- `SecretProvider`: the three credentials the gateway asks for at request time (session cookies, a provider token, the audit signing key). `StaticSecretProvider` keeps them in memory for local runs; its `Debug` output never shows them.
- `BasilSecretProvider`: asks a local Basil broker over its Unix socket (gRPC). The connection is made once (by `connect`, or by the first request of a `lazy` provider, which is what the gateway uses) and reused by every later request and every clone; a request that fails drops it, so the next one dials a fresh connection.
- User ids and provider names are validated before they become part of a secret id (`validate_user_id`, `validate_provider`).

### `nexus-network`
- `NetworkManager::from_config`: validates `WireGuardTunnel` (32-byte base64 keys + `SocketAddr` + `gotatun` linkage) and `ShadowsocksProxy` (AEAD cipher validation + `shadowsocks-rust` linkage).
- **Settings only.** Nothing brings a tunnel up or connects to a proxy, so a configured transport carries no traffic (`is_active()` is `false`, `NetworkManager::unrouted_transports()` lists it) and `nexus-gateway` refuses to start with a `[network.*]` section present, rather than send requests out directly while the operator believes they are tunnelled.

### `nexus-browser`
- **Not used by the gateway.** No crate depends on it: the `[browser]` section is parsed by `nexus-core` and then ignored, and `GET /admin/browsers` answers with a fixed `chromium_pool_ready: false`. It is a library kept for browser-based providers that are not wired in.
- `ChromiumPool`: native CDP instance pool (`chromiumoxide`) with graceful degradation when no browser binary is installed.
- `FirefoxSidecarClient`: WebDriver BiDi JSON-RPC command builder (`session.new`, `browsingContext.navigate`) and TCP reachability probe.
- `BrowserRouter` & `StealthProfile`: routes providers between `Protocol::Cdp` and `Protocol::Bidi` with `stygian-browser` stealth configuration.

### `nexus-acp`, `nexus-acp-wire` and `nexus-acp-nexus`
An ACP (Agent Client Protocol) permission gate, split so that the part that decides has no dependencies to speak of. These three crates are `Apache-2.0`; the rest of the workspace is `MIT`.
- `nexus-acp`: depends on no other workspace crate and on no ACP SDK (`cargo tree -p nexus-acp` shows neither). `policy` answers a `session/request_permission` from what the agent *reports* (the tool call's `kind` and `locations`, and the counters of the turn) with allow, deny or ask, by launch-time profile (`observe`, `observer`, `developer`, `operator`), workspace roots, sensitive paths and per-turn limits; credential forms (`elicitation/create`) are refused. `links` turns an allow into an ask when a symbolic link is on the way into a root. `receipt` builds v1.2 (and v1.1) receipts, signs them with Ed25519 over domain-separated canonical JSON, chains them per session by `prevHash`, and recovers the chains from the log on start (`ReceiptStore::recover_chains`); the schema is `docs/security/receipt-v1.2.schema.json`. `spi` holds the ports the host implements (`BudgetView`, `Clock`, `ReceiptSigner`, `ReceiptSink`, `PolicySource`, `Anchor`) and the per-turn counters. `merkle` is the RFC 9162 Merkle log: leaves hash `canonical_strict` records with domain separation, and it builds roots plus inclusion and consistency proofs. `anchor` holds TSA RFC 3161 anchoring with failover and publishes checkpoints through the `Anchor` port; its production implementations live in `nexus-gateway`, not in `nexus-acp-nexus` (Sentinel links it). D2 C2SP checkpoint notes: the pure module `nexus_verify::checkpoint_note` (in `crates/nexus-verify/src/checkpoint_note.rs`) defines the opaque log origin `nexus-zt.log/<hex>`, canonical body lines, em-dash U+2014 signature lines with blank separator, `key_id = SHA-256(name||0x0A||type||pubkey)[:4]`, signature types 0x01 (log) / 0x04 (Ed25519 cosignature) / 0x06 (ML-DSA-44 cosignature), per-log checkpoint key (`LogVkey`) distinct from the receipt key, legacy `nexus-zt.tlog/v1/` reader (parses, not witnessed), and 2-of-3 distinct-operator witness quorum with split-view detection that fails closed. The gateway adapter in `crates/nexus-gateway/src/anchor/checkpoint_note.rs` re-exports `nexus_verify::checkpoint_note` types rather than duplicating them, and implements `QuorumCheckpointPublisher` plus `CheckpointPublisher`. The offline bundle verifier `scripts/anchor/verify-bundle.sh` is updated for D2. `hub` is the catalog of coding agents and the validated `acp.json` that the `/admin/acp-hub/*` routes edit.
- `nexus-acp-wire`: the SDK side. `PolicyGate` is a handler in an ACP proxy chain (`run_stdio_proxy`): it decides permission and elicitation requests through `nexus-acp`, appends a signed receipt for each decision (when the receipt cannot be written the answer degrades to ask), records `fs/*` and `terminal/*` operations as observations, and forwards everything else untouched. `run_stdio_agent` is the small standalone agent behind `nexus-gateway acp-agent`, and `mcp_stdio_shim` lets a stdio-only agent call the gateway's MCP tools (`POST /v1/mcp`).
- `nexus-acp-nexus`: the NEXUS side of the ports: `BudgetGuardView` (over `nexus-agent`), `CryptoReceiptSigner` (over `nexus-crypto`), `FileReceiptSink`, the persisted signing key (`signing_key`), the SQLite `CorrelationStore`, and the `nexus-acp-proxy` binary. That binary does not read `acp-policy.json`: it runs with the default policy, which has no workspace root (see section 11 of the deployment guide).
- In the gateway: the subcommands `nexus-gateway --setup`, `nexus-gateway acp` and `nexus-gateway acp-agent`, and the routes `/admin/acp/*` and `/admin/acp-hub/*`. State directory, signing key and receipts: [docs/deployment/self-hosted.md](deployment/self-hosted.md) sections 9 to 11.

### `nexus-context-wasm` and the Control Center
- `nexus-context-wasm` exposes `FormatArbiter` through a C ABI (`wasm_alloc`, `wasm_dealloc`, `wasm_arbitrate_json`, `wasm_result_ptr`, `wasm_result_len`) so the dashboard can convert JSON/YAML to TOON in the browser, offline.
- The compiled module is **committed** as `ui/wasm/nexus_context_wasm.wasm`: `nexus-gateway` embeds `ui/` in the binary (`crates/nexus-gateway/src/routes/ui.rs`) and serves it at `/ui`, and `apps/nexus-desktop` (Tauri) loads the same directory. Nothing rebuilds it when `nexus-context` changes. `scripts/build-wasm.sh` does (`--check` only compares), and the `wasm` job of `ci.yml` builds it from source, checks that it needs no imports and exports what `ui/wasm_bridge.js` calls, and runs the dashboard tests on the fresh build.
- The files are served straight from those statics, each with `X-Content-Type-Options: nosniff`, `Referrer-Policy: no-referrer` and `Content-Security-Policy: frame-ancestors 'none'; base-uri 'none'; object-src 'none'`. There is no `script-src` policy yet, because `ui/index.html` has inline `onclick` handlers. The page keeps the gateway URL and the bearer token in `localStorage` (`ui/api.js`), which is why `tests/ui/no_html_sinks.test.mjs` forbids turning text from the gateway into HTML or code (`innerHTML`, `eval`, ...).

### `nexus-crypto`
- `install_crypto_provider`: installs `aws-lc-rs` rustls provider with `X25519MLKEM768` PQC key exchange.
- `AuditSigner` / `verify_audit_entry`: ECDSA P-256 SHA-256.
- `Ed25519ReceiptSigner` / `verify_ed25519_receipt`: Ed25519 receipt signing (`ed25519-dalek`).

---

## 4. TOON 53-Pattern Matrix (`A1..D15`)

| Series | Range | Count | Scope |
| --- | --- | --- | --- |
| **A** | `A1..A14` | 14 | Zero-copy `Document<'a>`, iterative FSM parser, generational `NodeHandle`, canonical SHA-256, `ToonBuilder` FSM + LIFO arena, `NumberNode`, `ToonLimits`, `ArbiterError` + `line_column`, `ToonFragment`, dual hashes, `const assert!`, strict UTF-8, duplicate-key rejection. |
| **B** | `B1..B12` | 12 | `TtlCache` lazy eviction, `get_or_set`, `touch`, composite `CacheKey`, `format_of`, `ToonEnvelope`, Prometheus `CacheMetrics`, startup `self_test`, lazy `OnceCell` buckets, validated `BlockId`, `to_flat_frame`, ephemeral `persist() -> Ok(false)`. |
| **C** | `C1..C12` | 12 | Multiplicative `ArbiterDecision`, `sanitize_factor`, exposed `ArbiterFactors`, 60s deduplicating `AuditLog`, exhaustive `RecoveryAction`, `RecentErrorsRing`, `RotatingAuditLog`, `AuditSinks` bitflags, `toon_err!` macro, `ChangeDetector`, multi-stage `detect_format`, `reparse` invalidation. |
| **D** | `D1..D15` | 15 | `run_parity_corpus`, anti-ridge `StrictPolicy`, `GoldenHarness`, `black_box` sink + control, `BenchmarkResult` instrument cost, `BatchedBench`, `probe_corpus`, `run_refutation_suite`, `Provenance`, `check_monotonicity`, `check_scale_invariance`, recursive `reference_decode`, `EmptyBlock` rejection, one-shot dedup, instance isolation. |
