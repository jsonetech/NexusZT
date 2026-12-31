# Fase 6: Optimización e invariantes formales — Performance Audit Report

**Scope:** `crates/nexus-acp/src/receipt.rs`, `crates/nexus-acp/src/merkle.rs`, `crates/nexus-gateway/src/state.rs`, `crates/nexus-gateway/src/middleware_auth.rs`, `crates/nexus-gateway/src/otel.rs`, `crates/nexus-gateway/src/response_cache.rs`, `crates/nexus-gateway/src/routes/`, `crates/strands-evals/src/runner.rs`.

**Method:** read-only source review against the eight checks in the tasking. No files were modified. Line numbers refer to the checked-out tree at `C:\Users\sonet\Documents\GitHub\NexusZT`.

---

## Executive summary

The code is correct-by-construction (canonical receipts, RFC 9162 Merkle, constant-time token compare, fail-closed auth) but the hot paths are **not** built for 100x throughput. The dominant constraints are:

1. **One global `tokio::sync::Mutex<NexusAgent>` serializes every agent/model invocation**, and the guard is held across the entire `invoke(...).await` (chat.rs:215-217). The model route can process exactly one agent request at a time.
2. **Sync Ed25519 `verify_strict` runs directly on the Tokio runtime** in async receipt-handling paths (receipts.rs:725, records.rs:454, admin.rs:467, a2a.rs:63 → receipt_verify.rs:88) with **no `spawn_blocking`** anywhere in those call sites, blocking worker threads per verification.
3. **`canonical_strict` re-allocates the whole JSON tree per call** (BTreeMap per object, Vec per array, cloned leaves, then `serde_json::to_vec`) and the receipt is canonicalized **twice to three times per signature** (lenient `requestHash` at build time, strict `payload_sha256` at sign time, strict again at verify time). The `requestHash` hot path is **not allocation-free**.
4. **One SQLite connection behind one `Mutex<Connection>` serializes every response-cache lookup/insert** (response_cache.rs:46, 171), including a semantic scan of up to 200 rows with per-comparison `HashMap` allocations.
5. **Auth store `Mutex<AuthStore>` is held across blocking rusqlite calls inside async functions** (middleware_auth.rs:82, 110), blocking both the lock queue and the Tokio thread.
6. **Runner spawns one Tokio task per case with per-case deep clones** (runner.rs:206-219) and clones the whole case object once per evaluator row (runner.rs:245).

Estimated order of impact: agent-mutex removal > sync-crypto-offload > canonicalization dedup > cache/auth mutex sharding > runner batching. None of these require protocol changes; all are implementation-level.

---

## 1. Hot path identification

| Function | File:line | Role on critical path | Per-request cost today |
|---|---|---|---|
| `canonical_strict` | receipt.rs:369 | Receipt signing & verification payload canonicalization | Full JSON-tree re-allocation + `to_vec` |
| `sort_and_check_value_at` | receipt.rs:487 | Recursive sorted canonicalization used by `canonical_strict` | `BTreeMap`/`Vec`/clones per node |
| `canonical` (lenient) | receipt.rs:473 | `requestHash` computation at build time | Full sorted tree + `to_vec` of `params` |
| `sign_with_spi` | receipt.rs:966 | Receipt signing (every signed receipt) | 2nd canonicalization + domain-bytes Vec + hex allocs |
| `verify_receipt_strict` | receipt.rs:1051 | Receipt verification (every verified receipt) | 3rd canonicalization + 2× `decode_hex` + domain-bytes Vec |
| `verify_ed25519_signature` | receipt.rs:1158 | Ed25519 `verify_strict` primitive | CPU-bound modular arithmetic on Tokio thread |
| `merkle_root` | merkle.rs:66 | Checkpoint root commitment | Allocation-free; O(log n) recursion — acceptable |
| `inclusion_proof` / `audit_path` | merkle.rs:84 / 231 | Inclusion proof construction | `Vec<[u8;32]>` of O(log n) without capacity hint |
| `verify_inclusion` | merkle.rs:109 | Proof verification | Allocation-free O(log n) — acceptable |
| `auth_middleware` | middleware_auth.rs:122 | Per-request bearer auth | `AuthStore` mutex + blocking sqlite |
| `session_token_valid` / `api_key_token_valid` | middleware_auth.rs:67 / 95 | Session/API-key validation | `store.lock().await` then blocking rusqlite |
| `handler` (chat) | routes/chat.rs:388 | Model route (`/v1/chat/completions`) | `AppState`/`Config` clone, cache mutex, agent mutex |
| `invoke_agent_with_retry` | routes/chat.rs:204 | Agent invocation | `agent.lock().await` held across `invoke(...).await` |
| `ResponseCache::lookup` / `insert` | response_cache.rs:171 / 232 | Exact + semantic cache | Single `Mutex<Connection>` for all callers |
| `Runner::run` | runner.rs:197 | Eval case execution | `tokio::spawn` per case + clones per case |

---

## 2. Allocation hotspots (function:line)

### 2.1 `crates/nexus-acp/src/receipt.rs` — receipt canonicalization (signing hot path)

**`canonical_strict` (receipt.rs:369)**
```rust
pub fn canonical_strict(v: &Value) -> Result<Vec<u8>, ReceiptError> {
    let sorted = sort_and_check_value(v)?;   // builds a NEW sorted Value (allocates)
    Ok(serde_json::to_vec(&sorted)?)         // second allocation: the output Vec
}
```
It never writes bytes directly; it materializes a fully re-sorted `serde_json::Value` and then serializes it.

**`sort_and_check_value_at` (receipt.rs:487)** — per recursive call:
- L498: `Ok(Value::Number(n.clone()))` — clone at every number leaf.
- L502-504: per object, a `BTreeMap::new()` + `k.clone()` for every key + a new `serde_json::Map`.
- L512-515: per array, `Vec::with_capacity` + cloned items.
- L518: `other => Ok(other.clone())` — clones strings/bools/null at every leaf.

**`check_no_duplicate_keys` (receipt.rs:387)** — strict-str entry path:
- L406: `BTreeSet::new()` per object.
- L451: `serde_json::from_str(key_slice)` — a **full JSON parse of every object key**, per object, per strict parse.

**`canonical` / `sort_value_lenient` (receipt.rs:473/522)** — `requestHash` path:
- L524: `return v.clone();` past depth limit.
- L530: `k.clone()` per key; L543: `other.clone()` at leaves.
- Then `serde_json::to_vec(&sorted).unwrap_or_default()` (L475) — another heap Vec.

**`build_v1_1` / `build_v1_2` (receipt.rs:920 / 739):**
- L946 / L803: `requestHash: sha256_hex(&canonical(input.base.params))` — `params` is canonicalized with the **lenient** path (allocating tree + Vec) purely to hash it.

**`sign_with_spi` (receipt.rs:966):**
- L971: `canonical_strict(&receipt)?` — the **strict** canonicalization of the whole receipt (a second full tree build + `to_vec`).
- L973-975: `domain_bytes` Vec; L985-988: `encode_hex` ×2 + `"Ed25519".to_owned()`.

**`verify_receipt_strict` (receipt.rs:1051):**
- L1112: `canonical_strict(&signed.receipt)?` — a **third** full canonicalization of the same receipt (after build's `requestHash` lenient pass and sign's strict pass).
- L1120-1126 / L1132-1138: `decode_hex` allocates a `Vec<u8>` for the public key and signature.
- L1140-1142: second `domain_bytes` Vec; L1127: `compute_kid` (Sha256 + `encode_hex`).

**Answer to the tasking question:** Is the hot path (`requestHash`) allocation-free? **No.** `requestHash` at receipt.rs:803 and 946 runs `sha256_hex(&canonical(input.base.params))`, which allocates a complete sorted value tree plus a `Vec<u8>` via `sort_value_lenient` + `serde_json::to_vec`. It is called on every signed receipt, immediately followed by another strict canonicalization in `sign_with_spi`.

### 2.2 `crates/nexus-acp/src/merkle.rs`

- `merkle_root` (merkle.rs:66): **allocation-free** (slices only), recursion depth O(log n) — acceptable, no change needed.
- `inclusion_proof` (merkle.rs:84) → `audit_path` (merkle.rs:231): returns `Vec<[u8; 32]>` of length O(log n), but `path.push(...)` runs without `Vec::with_capacity`, so up to O(log n) reallocations per proof. Minor.
- `verify_inclusion` (merkle.rs:109): **allocation-free O(log n)** — proof verification is already logarithmic, not O(n).
- `consistency_proof` (merkle.rs:145) → `subproof` (merkle.rs:248): `Vec` allocations per recursion level; recursion depth O(log n).
- Test-only clones at merkle.rs:363, 388, 475 — not on any hot path.

### 2.3 `crates/nexus-gateway/src/state.rs`

- `AppState` derives `Clone` (state.rs:69). Axum extracts `State<AppState>` by cloning the whole state per request, which clones `Config` (config.rs:92, ~15 nested sub-configs containing `String`s, `Option`s, `Vec`s) on every handler invocation.
- L181: `compliance_maps = config.gateway.compliance_maps.clone()` — boot-time only, not per-request.

### 2.4 `crates/nexus-gateway/src/routes/chat.rs` (model route)

- `normalize_request` (chat.rs:102): `Vec<ChatMessage>` allocation per request; `content.clone()` at L122; `req.prompt.clone().unwrap_or_default()` at L127.
- `context_digest` (chat.rs:150): `Sha256` + hex `String` allocation on every request with history.
- `agent_prompt` (chat.rs:182): `String` built by push_str per request.
- `cache_scope` / `coalesce_key` (chat.rs:443-446, 468): `format!` string allocations per request.
- L548: `let recorded = body.clone();` — clones the entire response JSON for the durable step.

### 2.5 `crates/nexus-gateway/src/response_cache.rs`

- `normalize_prompt` (L62-67): `collect::<Vec<_>>()` + `join` + `to_ascii_lowercase` — allocations on every lookup.
- `sha256_key` (L69-81): `String` allocation per lookup.
- `trigram_counts` (L83-94): `HashMap<[u8;3], f64>` allocation **per call**; `trigram_cosine` calls it twice per comparison (L100-101).
- `lookup` (L199-206): semantic branch fetches up to 200 rows and computes `HashMap`-based cosine for each, all while holding `self.conn.lock()`.

### 2.6 `crates/nexus-gateway/src/routes/` clone sweep (grep results)

`admin.rs:707-715` (per-row field clones in receipt listing), `receipts.rs:984` (`field.name.clone()`), `records.rs:219/236/268/272/291` (`value.clone()` in schema validation), `records.rs:772` (`record.fields.clone()`), `chat.rs:122/127/416/548`. Mostly cold listing/validation paths; low priority.

### 2.7 `crates/strands-evals/src/runner.rs`

- `run` (runner.rs:206-219): per case — `task.clone()` (Arc, cheap), `evaluators.clone()` (`Vec<Arc>` allocation), `semaphore.clone()`, `options.clone()`, **`case.clone()`** (deep clone of `Case<Value, Value>`), then `tokio::spawn`.
- `run_case` (runner.rs:282): `serde_json::to_value(case)` allocation.
- Report assembly (runner.rs:243-267): **`rows.case_value.as_object().cloned().unwrap_or_default()` at L245 clones the whole case object once per evaluator row**, plus `actual_output.clone()`/`actual_trajectory.clone()` per row and `evaluator_type().to_string()` allocations.
- `failure_rows` (runner.rs:283-295): builds a `Vec<EvaluatorRow>` per failed case.

---

## 3. Lock contention points

| Lock | File:line | Contended by | Severity |
|---|---|---|---|
| `Arc<Mutex<NexusAgent>>` (`state.agent`) | state.rs:75; chat.rs:215, 672, 697 | Every agent-model invocation; guard held across `invoke(...).await` | **Critical** — strictly serializes all agent traffic (1 concurrent request) |
| `Arc<Mutex<AuthStore>>` (`state.authn`) | state.rs:85; middleware_auth.rs:82, 110 | Every session/API-key authenticated request; blocking rusqlite inside the async fn while holding the tokio Mutex | **Critical** — serializes auth and blocks Tokio worker threads |
| `Mutex<Connection>` (`ResponseCache.conn`) | response_cache.rs:46; chat.rs:449-452, 508-510 | Every cache lookup/insert; semantic scan holds it longest | **High** — all cached requests serialize on one SQLite connection |
| `Mutex<HashMap<String, Window>>` (`VerifyRateLimiter.windows`) | rate_limit.rs:57, 88 | Every `/v1/verify` and `/v1/records/batch` request | Moderate (fixed-window, short critical section) |
| `Mutex<HashMap>` (`SessionQueueManager.semaphores`) + `StdMutex inflight` | session_queue.rs:60, 63, 81, 134 | Per-session acquire/coalesce registration | Moderate (short critical sections) |
| `Arc<RwLock<...>>` (`last_anchor`, `ha_status`) | state.rs:108, 118 | UI status reads, rare anchor writes | Low (read-mostly) |
| `Arc<FormatArbiter>` (`state.arbiter`) | state.rs:91; chat.rs:409 | Shared `TtlCache` mutated under internal locking on every arbiter-enabled request | Low (opt-in header) |

---

## 4. Sync-over-async violations (blocking crypto/IO on Tokio runtime)

**Confirmed: none of the receipt-verification call sites use `spawn_blocking`.** A workspace-wide grep for `spawn_blocking`/`block_in_place` shows usage only in `anchor.rs:153` (TSA publish), `admin.rs:289/384`, `evidence.rs:1190`, `landmark_scheduler.rs:36`, `pg_sync.rs:22`, and fuzz/tests — never around Ed25519 verification.

| Call site | File:line | Context | Blocking op |
|---|---|---|---|
| `verify_receipt_strict(&signed, None)` | receipts.rs:725 | `pub async fn list_receipts` (receipts.rs:705) | Ed25519 `verify_strict` + canonicalization |
| `nexus_acp::verify_receipt_strict(&signed, None)` | records.rs:454 | `find_cited_receipt`, called from `async fn seal_typed` (records.rs:508) at records.rs:543 | Ed25519 `verify_strict` |
| `nexus_acp::verify_receipt_strict(signed, None)` | admin.rs:467 | `judge_receipt`, called from async handlers (admin.rs:508, 555, 590, …) | Ed25519 `verify_strict` |
| `verify_evidence_receipt(&signed)` → `verify_ed25519_signature` | receipt_verify.rs:88 / 122 | `GatewayEvidenceBridge::verify_receipt` — `async fn` at a2a.rs:53, invoked at a2a.rs:63 | Ed25519 `verify_strict` + canonicalization |
| `verify_receipt_strict` | bundle.rs:272, bundle_verify.rs:404 | Async bundle verification paths | Ed25519 `verify_strict` |

Also: `session_token_valid` (middleware_auth.rs:67) and `api_key_token_valid` (middleware_auth.rs:95) perform **blocking rusqlite queries inside async functions while holding `state.authn.lock().await`** (middleware_auth.rs:82, 110) — a Tokio worker thread is blocked on disk I/O while holding the lock that every other authenticated request queues on.

---

## 5. Optimization recommendations (code sketches), priority = biggest win first

### P0-1. Shard or replace the global agent mutex (model route; biggest throughput ceiling)

`chat.rs:215-217` holds `Arc<Mutex<NexusAgent>>` across the entire `invoke(...).await`. All agent traffic is serial; the model route cannot exceed 1 concurrent agent invocation regardless of cores.

Sketch — session-sharded locks:
```rust
// state.rs
pub struct AppState {
    // one mutex per session-shard instead of one global mutex
    pub agent: Option<Arc<[tokio::sync::Mutex<nexus_agent::NexusAgent>]>>,
    pub agent_shard_count: usize,
}

// chat.rs
fn agent_index(user_id: &str, n: usize) -> usize {
    let mut h = 0u64;
    for b in user_id.bytes() { h = h.wrapping_mul(31).wrapping_add(b as u64); }
    h as usize % n
}

let shard = &agent[agent_index(&user_id, agent.len())];
let mut guard = shard.lock().await;
guard.invoke(&prompt, &user_id).await;
```
Stronger alternative: an actor task per agent with an `mpsc` channel (no mutex at all; backpressure via channel capacity). Expected win: agent path goes from 1 concurrent request to N-shards — the single largest multiplier on the model route.

### P0-2. Run Ed25519 verification on `spawn_blocking` (receipt verification hot paths)

Wrap every sync verification in `tokio::task::spawn_blocking`, as is already done for TSA publish (anchor.rs:153) and admin DB calls (admin.rs:289/384):

```rust
// receipts.rs:725 (inside async list_receipts)
let signed = signed.clone(); // or Arc<SignedReceipt>
let consistency = tokio::task::spawn_blocking(move ||
    verify_receipt_strict(&signed, None)
).await??;
```
`verify_ed25519_signature` (receipt.rs:1158) performs `VerifyingKey::from_bytes` + `verify_strict` (modular arithmetic, ~ms-scale CPU). Running it directly on the runtime stalls a worker thread per verification; under burst load the Tokio thread pool saturates. Expected win: removes runtime stalls; latency tail collapses under concurrent receipt verification.

### P0-3. Single-pass canonical writer; dedupe the double/triple canonicalization

`receipt.rs:369` `canonical_strict` builds a sorted `Value` then serializes. Write bytes directly:

```rust
pub fn canonical_strict_to_writer(v: &Value, mut out: impl Write) -> Result<(), ReceiptError> {
    fn emit(w: &mut impl Write, v: &Value, depth: usize) -> Result<(), ReceiptError> {
        match v {
            Value::Object(map) => {
                let mut entries: Vec<(&String, &Value)> = map.iter().collect();
                entries.sort_by(|a, b| a.0.as_bytes(), b.0.as_bytes());
                w.write_all(b"{")?;
                for (i, (k, val)) in entries.iter().enumerate() {
                    if i > 0 { w.write_all(b",")?; }
                    // escape key, write, ':', recurse
                    write!(w, "\"{}\":", k)?;   // needs escaping for correctness
                    emit(w, val, depth + 1)?;
                }
                w.write_all(b"}")
            }
            // ... numbers (reject floats), arrays, strings, bool/null
        }
    }
    // depth guard, float rejection inside emit
    emit(&mut out, v, 0)?;
    Ok(())
}
```
This eliminates the intermediate sorted `Value` (BTreeMap + Map + Vec per node) and the second `to_vec` allocation.

Dedupe canonicalization passes:
- `build_v1_1`/`build_v1_2` compute `requestHash = sha256_hex(&canonical(params))` (lenient, receipt.rs:803/946). Compute `canonical(params)` **once**, reuse its bytes for both `requestHash` and (inside `sign_with_spi`) the payload — or at least pass the precomputed bytes into `sign_with_spi` so the full receipt is canonicalized strictly exactly once.
- `verify_receipt_strict` (receipt.rs:1051) canonicalizes the receipt again at L1112 after `sign_with_spi` already did at L971 — on the verify path this is unavoidable for untrusted input, but should be the **only** full pass.

Expected win: 2-3x fewer allocations and hashes per signed/verified receipt.

### P0-4. Shard the response cache SQLite connection (response_cache.rs:46)

One `Mutex<Connection>` serializes every cache lookup and insert; the semantic branch (L199-206) scans up to 200 rows with per-row `HashMap`-based cosine while holding the lock.

Sketch:
```rust
pub struct ResponseCache {
    shards: Vec<Mutex<Connection>>,  // shard = hash(prompt_hash) % N
    ...
}
pub fn lookup(&self, model: &str, prompt: &str) -> Option<CacheHit> {
    let norm = normalize_prompt(prompt);
    let key = sha256_key(model, &norm);
    let shard = &self.shards[shard_index(&key)];
    let guard = shard.lock().ok()?;
    // ... exact SELECT; if miss and semantic enabled, bounded scan
}
```
Also: precompute/trigram-count caching, skip semantic when `norm.len() < 8` (already done at L195), and consider `tokio::task::spawn_blocking` for SQLite so the Tokio thread is not blocked. Expected win: cached-request throughput scales with shard count; removes cache-induced tail latency on cache misses.

### P0-5. Offload the auth-store SQLite queries off the async lock (middleware_auth.rs:67-118)

`session_token_valid`/`api_key_token_valid` call blocking rusqlite inside async functions while holding `tokio::sync::Mutex<AuthStore>` (L82, L110).

Sketch:
```rust
async fn session_token_valid(state: &AppState, token: &str) -> bool {
    let token_hash = sessions::hash_token(token);   // cheap, outside lock
    let now = sessions::now_rfc3339();
    let store = match &state.authn { Some(s) => s.clone(), None => return false };
    let result = tokio::task::spawn_blocking(move || {
        let guard = store.lock().expect("auth store not poisoned");
        store.valid_session(&token_hash, &now)   // rusqlite: blocking
    }).await;
    match result { Ok(Ok(session)) => session.is_some(), _ => false }
}
```
Better: `RwLock<AuthStore>` (reads dominate) + `spawn_blocking` per query. Expected win: auth checks no longer block the Tokio thread or serialize behind one mutex; authenticated-request latency becomes independent of disk I/O on the auth DB.

### P1-6. Batch runner spawns and avoid per-row case clones (runner.rs:197-267)

```rust
// Today: tokio::spawn per case (unbounded spawn count; semaphore only bounds concurrency)
// Bounded: FuturesUnordered with a concurrency cap, or chunked try_join_all
// Clone `case` once per case, not per evaluator row:
//   let case_object = case_value.as_object().cloned().unwrap_or_default();  // once
//   for row in rows.rows { ... insert actual_output/trajectory into a clone of case_object ... }
```
Also `evaluators.clone()` allocates a `Vec<Arc>` per case; clone the `Vec` once outside the spawn loop or pass `&[Arc<dyn Evaluator>]`. Expected win: eval throughput (not the gateway hot path, but part of Fase 6 tooling).

### P1-7. Avoid cloning `Config` per request (state.rs:69 + chat.rs:389)

Axum clones `AppState` (and thus `Config`) on every `State<AppState>` extraction. Extract only what a handler needs (`State<Arc<Config>>` via `FromRef`, or pass individual `Arc` sub-configs), or make `Config` itself `Arc`ed. Low cost per clone but multiplied by every request.

### P1-8. Pre-allocate Merkle proof vectors (merkle.rs:231 / 248)

`audit_path`/`subproof` push O(log n) elements without `Vec::with_capacity`. Add `Vec::with_capacity(leaves.len().ilog2() as usize + 1)`. Minor win; proof verification is already O(log n) and allocation-free.

### P1-9. Clone sweep in `routes/` (cold paths)

`admin.rs:707-715`, `receipts.rs:984`, `records.rs:219/236/268/272/291/772`, `chat.rs:122/127/416/548`. Replace clones with borrows where the value is not mutated. Low priority; these are listing/validation paths.

---

## 6. Answers to the specific tasking questions

1. **`canonical_strict` / `sort_and_check_value_at` — Vec allocations per recursive call, String cloning, `serde_json::to_vec` allocations?** Yes at every level: `BTreeMap` per object, `k.clone()` per key (receipt.rs:503), cloned array items (L514), leaf clones (L518), and a final `serde_json::to_vec` (L372). `canonical_strict_str` additionally parses every key with `serde_json::from_str` inside `check_no_duplicate_keys` (receipt.rs:451).
2. **Is the hot path (`requestHash`) allocation-free?** No — `requestHash` (receipt.rs:803, 946) canonicalizes `params` via `canonical` → `sort_value_lenient` + `serde_json::to_vec`, allocating a full tree and output Vec; then `sign_with_spi`/`verify_receipt_strict` canonicalize the whole receipt again strictly.
3. **`merkle_root` / `inclusion_proof` — Vec allocations, recursion depth, O(n) vs O(log n)?** `merkle_root` is allocation-free with O(log n) recursion depth (~21 levels for 2M leaves) — fine. `inclusion_proof` allocates one `Vec<[u8;32]>` of O(log n) without capacity pre-allocation. `verify_inclusion` is allocation-free O(log n) — proof verification is already logarithmic, not O(n).
4. **`AppState` / `SubsystemState` / `Readiness` — Arc cloning per request, Mutex contention, RwLock vs Mutex?** `AppState` is `Clone` and axum clones it per request (including `Config`). Per-request `Arc` clones are cheap, but the **locks** are the problem: `Mutex<NexusAgent>` serializes all agent traffic (guard held across await), `Mutex<AuthStore>` serializes auth and blocks on sqlite inside async, `Mutex<Connection>` in `ResponseCache` serializes every cache access. `RwLock` is used correctly for read-mostly state (`last_anchor`, `ha_status`).
5. **Auth middleware — synchronous Ed25519 verify on Tokio without `spawn_blocking`?** Auth middleware itself does token comparison only (constant-time, no crypto). **However**, Ed25519 `verify_strict` is invoked synchronously in async receipt paths (receipts.rs:725, records.rs:454, admin.rs:467, a2a.rs:63→receipt_verify.rs:88) with **zero `spawn_blocking`** usages in any of those call sites — a genuine sync-over-async violation.
6. **otel / response_cache — tracing overhead per request, cache lock contention?** `otel.rs` is opt-in via `NEXUS_ZT_OTLP_ENDPOINT`; with it unset there is no per-request tracing overhead. `ResponseCache` has severe lock contention: one `Mutex<Connection>` for all lookups/inserts (response_cache.rs:46), held across DELETE + SELECT + up-to-200-row semantic scan (L171-229).
7. **Runner — `Semaphore::new(options.max_concurrency.max(1))` and `tokio::spawn` per case?** Yes (runner.rs:204, 212). Unbounded spawn count (semaphore bounds concurrency, not spawns), per-case `Arc`/`case` clones (L207-211), semaphore acquire per case (L213), and the whole case object is cloned once per evaluator row at report assembly (L245).
8. **`.clone()` on Arc/String/Vec in hot paths?** Found across `routes/` (grep hits: chat.rs:122/127/416/548, admin.rs:707-715, receipts.rs:984, records.rs:219/236/268/272/291/772, plus many `pool.clone()` Arc clones which are cheap) and `nexus-acp/src/` (receipt.rs:452/498/503/518/524/530/543/824/858, merkle.rs test-only clones at 363/388/475). The allocation-significant ones are in `canonical_strict`/`sort_and_check_value_at`/`sort_value_lenient` and the per-request string allocs in `chat.rs`.

---

## 7. Priority order (biggest win first)

| Priority | Change | File | Expected impact |
|---|---|---|---|
| P0-1 | Remove global agent mutex (shard by session or actor channel); do not hold lock across `invoke(...).await` | chat.rs:215, state.rs:75 | **Largest** — model route currently serializes all agent invocations |
| P0-2 | `spawn_blocking` around `verify_ed25519_signature` / `verify_receipt_strict` in async handlers | receipts.rs:725, records.rs:454, admin.rs:467, receipt_verify.rs:88, a2a.rs:63 | Prevents Tokio worker-thread stalls per receipt verification |
| P0-3 | Single-pass canonical writer; dedupe `requestHash`/payload canonicalization (canonicalize `params` once) | receipt.rs:369, 473, 487, 739, 920, 966 | Cuts per-receipt allocations 2-3x |
| P0-4 | Shard `ResponseCache` SQLite connection (+ optional `spawn_blocking` for sqlite) | response_cache.rs:46 | Removes serialization of all cached requests |
| P0-5 | `spawn_blocking` + `RwLock` for auth-store queries | middleware_auth.rs:67-118, state.rs:85 | Auth latency independent of disk I/O; no lock convoy |
| P1-6 | Bounded runner concurrency without `spawn` per case; clone case once; avoid per-row case clone | runner.rs:197-267 | Eval throughput |
| P1-7 | Avoid `Config` clone per request (extract needed sub-state or `Arc<Config>`) | state.rs:69, chat.rs:389 | Small per-request saving |
| P1-8 | `Vec::with_capacity` in Merkle `audit_path`/`subproof` | merkle.rs:231, 248 | Minor |
| P1-9 | Clone sweep in `routes/` | routes/*.rs | Minor, mostly cold paths |

Combined, P0-1 through P0-5 target the gateway's per-request critical path (auth → cache → model agent → receipt signing/verification) and are the plausible route toward the 100x throughput goal; P1 items are refinements.

---

## Evidence index (key snippets)

- Agent mutex held across await: `crates/nexus-gateway/src/routes/chat.rs:204-225` (`invoke_agent_with_retry`, `agent.lock().await` at L215, `guard.invoke(...).await` at L217).
- Auth lock over blocking sqlite: `crates/nexus-gateway/src/middleware_auth.rs:67-90` (`store.lock().await` at L82 followed by rusqlite `store.valid_session` at L83).
- Cache mutex: `crates/nexus-gateway/src/response_cache.rs:46` (`conn: Mutex<Connection>`), `lookup` holds it from L177 through L228.
- Sync verify in async handler: `crates/nexus-gateway/src/routes/receipts.rs:705-725` (`pub async fn list_receipts`, `verify_receipt_strict(&signed, None)` at L725) and `crates/nexus-gateway/src/evidence/receipt_verify.rs:82-126` called from `crates/nexus-gateway/src/routes/a2a.rs:53-63` (async).
- No `spawn_blocking` around any receipt verification (workspace grep: only anchor.rs:153, admin.rs:289/384, evidence.rs:1190, landmark_scheduler.rs:36, pg_sync.rs:22, plus tests).
- `canonical_strict` allocations: `crates/nexus-acp/src/receipt.rs:369-372`, `sort_and_check_value_at` at 487-520, `canonical`/`sort_value_lenient` at 473-476/522-545, `sign_with_spi` at 966-992, `verify_receipt_strict` at 1051-1145.
- Merkle: `crates/nexus-acp/src/merkle.rs:66-78` (`merkle_root`), 84-90 (`inclusion_proof`), 109-136 (`verify_inclusion`), 231-245 (`audit_path`).
- Runner: `crates/strands-evals/src/runner.rs:197-271` (`run`), 276-346 (`run_case`, per-row `case_value.as_object().cloned()` at L245).

No source files were modified during this audit. The report above is the complete deliverable.