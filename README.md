# NEXUS-ZT Rust Gateway (v5.0 Self-Hosted)

High-performance, zero-trust AI gateway written in Rust. Combines an Axum HTTP server, resilient upstream LLM routing, Strands agent orchestration, SQLite-backed durable execution, ChaCha20-Poly1305 encrypted session storage, an ACP (Agent Client Protocol) permission gate with signed receipts and a hub for coding agents, WireGuard/Shadowsocks tunnel validation, and a 53-pattern **TOON (Token-Oriented Object Notation)** context optimization engine.

"v5.0" names the product generation (the `nexus-zt-v5` service and `config/nexus-zt-v5.toml`). The crates are version 0.1.0, which is what `GET /health` reports.

---

## Architecture Overview

```mermaid
flowchart LR
    Client["Client / Agent"] -->|"Bearer Auth + Timeout + 10 MiB Limit"| GW["nexus-gateway (Axum + tower-resilience)"]
    GW -->|"/v1/chat/completions"| CTX["nexus-context (FormatArbiter + PromptPreprocessor)"]
    CTX -->|"TOON / JSON / YAML"| AG["nexus-agent (Strands + BudgetGuard)"]
    GW -->|"Upstream LLM"| PRV["nexus-providers (NvidiaKimiClient)"]
    GW -->|"Durable Step"| DUR["nexus-durable (SQLite agentscope-durable)"]
    GW --> SEC["nexus-secrets (SecretProvider + Basil broker client)"]
    GW --> AUTH["nexus-auth (rusqlite + ChaCha20-Poly1305)"]
    GW --> NET["nexus-network (WireGuard gotatun + Shadowsocks, validation only)"]
    GW --> CRY["nexus-crypto (aws-lc-rs TLS/PQC + ECDSA + Ed25519)"]
    GW -->|"/admin/acp*, acp, acp-agent"| ACP["nexus-acp, nexus-acp-wire, nexus-acp-nexus (permission gate, signed receipts, hub)"]
    GW -->|"/ui (embedded)"| UI["Control Center (ui/ + nexus-context-wasm module)"]
```

---

## Workspace Crates

| Crate | Responsibility |
| --- | --- |
| [`nexus-core`](crates/nexus-core) | TOML configuration (`Config::load`) with recursive `${ENV_VAR}` / `${ENV_VAR:-default}` expansion and cycle detection. A key it does not know stops the load. |
| [`nexus-gateway`](crates/nexus-gateway) | Axum HTTP server, bearer auth middleware, `tower-resilience` (retry, circuit breaker, time limiter), Windows Service support, the ACP Hub and receipt endpoints, the embedded Control Center (`ui/`), operational routes, and the `--setup`, `acp` and `acp-agent` subcommands. |
| [`nexus-context`](crates/nexus-context) | Zero-copy iterative FSM `Document` parser, `ToonBuilder`, `FormatArbiter` (JSON/YAML/TOON), `PromptPreprocessor` (fenced JSON & YAML), `TokenSavingsEstimator`, and `toon-lab` 53-pattern benchmark harness. |
| [`nexus-context-wasm`](crates/nexus-context-wasm) | C-ABI (`wasm_*`) around `FormatArbiter`, compiled to `ui/wasm/nexus_context_wasm.wasm` so the dashboard converts JSON/YAML to TOON in the browser. The module is committed; `scripts/build-wasm.sh` rebuilds it. |
| [`nexus-agent`](crates/nexus-agent) | Strands 0.1.0 agent loop, context strategies (`summarize`, `offload`, `emergency-truncate`), `SessionInjector`, `SessionTools`, and per-user `BudgetGuard`. |
| [`nexus-auth`](crates/nexus-auth) | Encrypted SQLite session store (`rusqlite` bundled + `ChaCha20-Poly1305`) with OS keyring or file master-key resolution and lazy TTL eviction. |
| [`nexus-browser`](crates/nexus-browser) | Native `ChromiumPool` (CDP via `chromiumoxide`), `FirefoxSidecarClient` (WebDriver BiDi), `StealthProfile` (`stygian-browser`), `BrowserRouter`, and per-user `ContextManager`. A library only: no other crate depends on it, so the gateway's `[browser]` section is read but not used and `GET /admin/browsers` reports a fixed answer. |
| [`nexus-network`](crates/nexus-network) | `NetworkManager`: validates WireGuard (`gotatun`) and Shadowsocks (`shadowsocks-rust`) settings. It does not route traffic yet, so the gateway refuses to start with a `[network.*]` section. |
| [`nexus-secrets`](crates/nexus-secrets) | `SecretProvider` (session cookies, provider token, audit signing key): an in-memory provider for local runs and a gRPC client for a local Basil broker (`basil-proto`). |
| [`nexus-crypto`](crates/nexus-crypto) | `aws-lc-rs` rustls provider (optional FIPS 140-3, X25519MLKEM768 PQC), ECDSA P-256 `AuditSigner`, and `Ed25519ReceiptSigner` (`ed25519-dalek`). |
| [`nexus-durable`](crates/nexus-durable) | Self-hosted SQLite `DurableBackend` (`agentscope-durable-sqlite`) recording completed steps. |
| [`nexus-providers`](crates/nexus-providers) | Upstream Kimi/NVIDIA API client (`NvidiaKimiClient`), and a cookie-replay `WebSessionClient` that the gateway does not use. |
| [`nexus-acp`](crates/nexus-acp) | The ACP permission gate without any SDK or NEXUS dependency: the policy engine (profiles, workspace roots, sensitive paths, per-turn limits), the ports the host implements, Ed25519 hash-chained receipts, and the ACP Hub catalog and files. |
| [`nexus-acp-wire`](crates/nexus-acp-wire) | ACP v5 wire adapter: `PolicyGate`, the proxy between an editor and an agent, and a stdio-to-HTTP shim for MCP. |
| [`nexus-acp-nexus`](crates/nexus-acp-nexus) | The NEXUS side of the ACP ports (budget view, receipt signer and file sink, the persisted signing key, the SQLite correlation store) and the `nexus-acp-proxy` binary. |

---

## HTTP Endpoints

Every route is traced, subject to the configured timeout and limited to a 10 MiB body. Only the routes of the first table are public; everything else needs `Authorization: Bearer <gateway.token>`.

**Public (no token):**

| Method & Path | Description |
| --- | --- |
| `GET /health` | Liveness check: `200` with `{"status":"ok","version":"<build version>"}`. |
| `GET /`, `GET /ui`, `GET /ui/*`, `GET /fonts/*`, `GET /brand/*`, `GET /assets/*` | The Control Center (`ui/`, embedded in the binary) and its static files, including the WebAssembly module. |

**Protected (bearer token):**

| Method & Path | Description |
| --- | --- |
| `GET /ready` | Subsystem readiness (`crypto`, `durable`, `secrets`, `agent`). |
| `GET /metrics` | Prometheus text exposition (`toon_cache_hits_total`, `toon_cache_misses_total`, `toon_cache_entries`, `toon_tokens_saved_total`). |
| `GET /v1/models` | OpenAI-style list of the models `/v1/chat/completions` can serve (the configured provider and the agent engine). |
| `POST /v1/chat/completions` | Chat completion with opt-in `x-preprocess-structured: true` (`PromptPreprocessor`) or `x-format-arbiter: true` (persistent `FormatArbiter`), per-user `BudgetGuard` (`429`, with `Retry-After` when the window resets, once a user's token allowance is used up; see `[budget]`), the concurrency limit, circuit breaker and time limiter (`[resilience]`), provider retries, and durable step recording. |
| `POST /v1/mcp` | JSON-RPC 2.0 MCP tool server (`initialize`, `tools/list`, `tools/call`). |
| `GET /admin/errors` | Bounded O(1) `RecentErrorsRing` snapshot and observed `rate_per_second`. |
| `GET /admin/arbiter`, `POST /admin/arbiter/preview`, `POST /admin/arbiter/toggle` | Live `FormatArbiter` state (`toon_disabled`, `cache_size`, `cache_hit_ratio`, `network_healthy`, `auth_store_ready`), a dry-run conversion that calls no model, and the `toon_disabled` kill switch. |
| `GET /admin/overview`, `GET /admin/network`, `GET /admin/browsers` | Sanitized status of every subsystem; the outbound transports (`healthy`, `unrouted`); a fixed `chromium_pool_ready: false` (the gateway does not use `nexus-browser`). |
| `GET /admin/acp/receipts`, `GET /admin/acp/violations`, `POST /admin/acp/receipts/verify`, `GET /admin/acp/correlation` | Signed ACP receipts and whether each is valid, governance violations, receipt verification, and trace correlation rows. |
| `GET /admin/acp-hub/agents`, `POST /admin/acp-hub/agents/{id}/toggle`, `POST /admin/acp-hub/agents/{id}/mode`, `POST /admin/acp-hub/agents/{id}/install` | The ACP Hub catalog of coding agents, and enabling, switching mode of or installing one. |
| `GET /admin/acp-hub/config`, `PUT /admin/acp-hub/config`, `POST /admin/acp-hub/presets`, `POST /admin/acp-hub/sync` | Read or replace `acp.json`, apply a policy preset, and refresh the registry. |

The ACP endpoints read and write the ACP state directory; see [docs/deployment/self-hosted.md](docs/deployment/self-hosted.md) sections 9 to 11.

---

## Configuration

Load configuration from TOML (e.g. `config/nexus-zt.toml`). Environment variables are expanded via `${VAR_NAME}`, or `${VAR_NAME:-default}` to fall back to a default when the variable is unset or empty:

```toml
[gateway]
host = "127.0.0.1"
port = 3002
token = "${NEXUS_ZT_TOKEN}" # the one required variable; the gateway will not start without it
max_concurrent_requests = 100 # chat requests at once; the next gets 503 + Retry-After
request_timeout_secs = 120

[browser]
ephemeral = true
max_contexts_per_user = 5

[[browser.chromium_instances]]
port = 9222
providers = ["deepseek-web", "kimi-web"]

[browser.firefox_sidecar]
endpoint = "ws://127.0.0.1:9224/bidi"
providers = ["gemini-web", "grok-web"]

[auth]
db_path = "~/.nexus-zt/sessions.db"
master_key_source = "Keyring"

# Optional: token allowances (these are the defaults).
[budget]
max_tokens_per_user = 1000000 # prompt + reply tokens per user and window
max_tokens_total = 0          # all users together; 0 = no limit (a `user` is only a label)
window_secs = 86400           # 0 = never reset (until restart)
max_tracked_users = 10000

# Optional: overload protection for POST /v1/chat/completions (these are the
# defaults). /health, /ready, /metrics, /admin/* and /ui are never held back.
[resilience]
circuit_breaker_enabled = true
failure_rate_percent = 50 # pause the model when this share of the recent calls failed ...
sliding_window_size = 10  # ... once the window holds this many calls ...
window_secs = 60          # ... where "recent" means the last this many seconds
timeout_secs = 120        # a call that takes longer is cut off (504) and counts as failed
retry_max_attempts = 3    # provider calls: network errors and upstream 408/425/429/5xx only
```

---

## TOON Context Optimization & `toon-lab` (53 Patterns)

`nexus-context` implements 53 audited patterns across 4 layers, all toggleable and measurable via `toon-lab`:

- **Block A (`A1..A14`) — Zero-Copy Parser & Builder:** `Document<'a>` with byte `Span`s, iterative 8-state FSM (`FrameState`), generational `NodeHandle`, canonical SHA-256 `content_hash`, `ToonBuilder` FSM with `LengthMismatch` & LIFO arena, `NumberNode` exact integer parsing (`as_i128_exact`), `ToonLimits::{agent, desk, batch}`, granular `ArbiterError` with `line_column`, `ToonFragment`, `const assert!`, strict UTF-8, and duplicate-key rejection.
- **Block B (`B1..B12`) — Cache, Envelope & Observability:** `TtlCache` with lazy eviction, `get_or_set`, `touch`, composite `(block_id, format)` keys, `format_of`, `ToonEnvelope`, `CacheMetrics` (Prometheus), startup `self_test` with safe degradation, lazy `OnceCell` buckets, validated `BlockId`, `to_flat_frame`, and ephemeral `persist() -> Ok(false)`.
- **Block C (`C1..C12`) — Operational Layer:** Multiplicative `ArbiterDecision::compose`, `sanitize_factor`, exposed `ArbiterFactors`, 60s deduplicating `AuditLog`, exhaustive `RecoveryAction`, `RecentErrorsRing`, `RotatingAuditLog`, `AuditSinks` bitflags, `toon_err!` origin macro, `ChangeDetector` (SHA-256), multi-stage `detect_format`, and `Document::reparse` invalidation.
- **Block D (`D1..D15`) — Quality & Verification Layer:** `run_parity_corpus`, anti-ridge `StrictPolicy`, fixed-count `GoldenHarness`, `black_box` sink + control, `BenchmarkResult` instrument-cost subtraction, `BatchedBench`, isolated `probe_corpus`, `run_refutation_suite`, `Provenance`, `check_monotonicity`, `check_scale_invariance`, independent recursive `reference_decode`, `EmptyBlock` rejection, one-shot dedup verification, and multi-tenant instance isolation.

### Measured `toon-lab` Highlights

- **Mixed structured corpus (`default_corpus`, 25,497 tokens):**
  - `53/53` (`100.0%` effectiveness), **`55.16%` token savings** preserved (`25,497 -> 11,432` tokens), `p50` latency **`-40.7%`** (`1.52 ms -> 0.90 ms`), `p99` **`-45.1%`** (`125.32 ms -> 68.74 ms`), `cache_hit = 1.000`.
- **Large real-world JSON corpus (`5.70 MB`, 1,390,734 tokens across 4 heterogeneous files):**
  - `53/53` (`100.0%` effectiveness), `FormatArbiter` correctly detects `unif = 0.000` and preserves original JSON with `0` token regressions, while cutting multi-turn `p50` latency by **`-58.7%`** (`18.72 ms -> 7.73 ms`) and `p99` by **`-59.5%`** (`37.18 ms -> 15.06 ms`) at `+472 B` cache overhead.

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for full technical details.

---

## Build, Test & Benchmark

```bash
# Check formatting and lints across the whole workspace (what CI runs)
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings

# Run the full workspace test suite
cargo test --workspace --locked

# Run the Control Center (ui/) tests: plain Node, nothing to install
node --test tests/ui/*.test.mjs

# Rebuild the committed WebAssembly module (ui/wasm/) after changing nexus-context
# (rustup target add wasm32-unknown-unknown); --check only compares
scripts/build-wasm.sh

# Dependency rules and known vulnerabilities (cargo install cargo-deny --locked);
# what is ignored and why: docs/security/dependencies.md
cargo deny check bans sources
cargo deny check advisories

# Boot the real binary against every shipped config and check /health + auth
cargo build --locked -p nexus-gateway --bin nexus-gateway
scripts/ci/smoke-boot.sh target/debug/nexus-gateway

# Run TOON experimental benchmark on default corpus
cargo run --release -p nexus-context --bin toon-lab -- --out ./lab-out

# Run TOON benchmark on custom JSON/YAML/TOON files
cargo run --release -p nexus-context --bin toon-lab -- --out ./lab-out \
  --file path/to/data1.json --file path/to/data2.json
```

### Continuous integration

- `.github/workflows/ci.yml` runs on every pull request and every push to `main`: `cargo fmt --check`, clippy with `-D warnings` and the test suite on Linux and Windows, the Control Center tests, a rebuild of the WebAssembly module from source (the dashboard tests run against the fresh build, and a warning says when the committed `ui/wasm` module is not what the source builds), the dependency rules (`cargo deny check bans sources`), and a smoke boot of the shipped configs.
- `.github/workflows/audit.yml` checks the dependencies against the RustSec advisory database every day and whenever a `Cargo.toml`, `Cargo.lock` or `deny.toml` changes. It is separate from `ci.yml` so that a newly published advisory does not block a release; `.github/dependabot.yml` opens the weekly update pull requests.
- `.github/workflows/release.yml` runs on `vX.Y.Z` tags. It publishes only after the tag matches the workspace version (`scripts/ci/check_release_tag.py`) and `ci.yml` passes, and only the publishing job has write access.
- `.github/workflows/nightly-acp.yml` runs the ACP conformance gate and the upstream drift tripwire.
- The Rust toolchain is pinned in `rust-toolchain.toml`; bump it deliberately rather than tracking `stable`. Third-party actions are pinned to commit SHAs.

---

## License

Each crate declares its license in its manifest. The workspace default is `MIT` (`[workspace.package]` in the root `Cargo.toml`); the three ACP crates, `nexus-acp`, `nexus-acp-wire` and `nexus-acp-nexus`, declare `Apache-2.0`. The repository does not contain the license texts yet (no `LICENSE-MIT` or `LICENSE-APACHE`): they carry the copyright holder's name, so the owner has to add them before binaries are distributed or a crate is published.
