# NEXUS-ZT Gateway Architecture (v5.0 Production)

This document details the production architecture of the `nexus-zt-rust` workspace, the runtime integration of all 12 crates, and the 53-pattern TOON context optimization pipeline.

---

## 1. Crate Dependency Topology

```mermaid
flowchart TD
    GW["nexus-gateway"] --> CORE["nexus-core"]
    GW --> CTX["nexus-context"]
    GW --> AG["nexus-agent"]
    GW --> AUTH["nexus-auth"]
    GW --> BRW["nexus-browser"]
    GW --> NET["nexus-network"]
    GW --> CRY["nexus-crypto"]
    GW --> DUR["nexus-durable"]
    GW --> PRV["nexus-providers"]
    GW --> SEC["nexus-secrets"]
    AG --> CORE
    AG --> SEC
    BRW --> CORE
    AUTH --> CORE
    NET --> CORE
    DUR --> CORE
    PRV --> CORE
    SEC --> CORE
```

- **Zero `unsafe` in library crates:** `nexus-context`, `nexus-agent`, `nexus-auth`, `nexus-crypto`, `nexus-network`, and `nexus-secrets` enforce `#![forbid(unsafe_code)]` and `#![deny(missing_docs)]` (the single `GlobalAlloc` instrumentation block lives in the `toon-lab` CLI binary).
- **Zero OpenSSL C-toolchain dependency on Windows:** `nexus-auth` uses bundled `rusqlite` 0.31 + `chacha20poly1305`, and `nexus-crypto` uses `aws-lc-rs` + `rustls` + `ed25519-dalek`.

---

## 2. Gateway Request & Observability Lifecycle

1. **Ingress (`nexus-gateway`):**
   - `build_app` wraps the whole router in `ResilientService`. For `POST /v1/chat/completions` only it applies the concurrency limit (`gateway.max_concurrent_requests`, over the limit: `503`), then the `tower-resilience` circuit breaker, then the time limiter (`[resilience]`). Every other route (`/health`, `/ready`, `/metrics`, `/admin/*`, `/ui*`) goes straight to the router.
   - Inside the router a request passes `RequestBodyLimitLayer` (10 MiB) -> `TimeoutLayer` (`gateway.request_timeout_secs`) -> `TraceLayer` -> `CorsLayer` -> routing. All routes except `/`, `/ui*`, `/fonts/*`, `/brand/*`, `/assets/*` and `/health` then go through `auth_middleware` (Bearer token).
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
- `ChromiumPool`: native CDP instance pool (`chromiumoxide`) with graceful degradation when no browser binary is installed.
- `FirefoxSidecarClient`: WebDriver BiDi JSON-RPC command builder (`session.new`, `browsingContext.navigate`) and TCP reachability probe.
- `BrowserRouter` & `StealthProfile`: routes providers between `Protocol::Cdp` and `Protocol::Bidi` with `stygian-browser` stealth configuration.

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
