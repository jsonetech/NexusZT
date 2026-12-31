# NexusZT Dead-Code Audit — Fase 6: Optimización e invariantes formales

**Scope:** root Cargo workspace (`crates/*`, `libs/nx-receipt-format`, `xtask`). `apps/nexus-desktop/` is a separate Tauri workspace and is reported only where a tool surfaced it.
**Rule observed:** architecture boundaries were NOT weakened to resolve anything — this is a read-only audit; no files were modified.

---

## 1. cargo machete results (unused dependencies)

Run: `cargo machete` from `C:\Users\sonet\Documents\GitHub\NexusZT` (cargo-machete installed at `C:\Users\sonet\.cargo\bin`). Output (verbatim summary):

```
nexus-desktop -- .\apps\nexus-desktop\Cargo.toml:
    serde_json
nx-runtime -- .\crates\nx-runtime\Cargo.toml:
    thiserror
nx-signer-service -- .\crates\nx-signer-service\Cargo.toml:
    thiserror
```

| Crate | Manifest | Unused dep | Corroboration |
|---|---|---|---|
| `nexus-desktop` | `apps/nexus-desktop/Cargo.toml` | `serde_json` | Separate Tauri workspace; root `--workspace` commands don't touch it. Reported for info only. |
| `nx-runtime` | `crates/nx-runtime/Cargo.toml` | `thiserror` | Confirmed: no `thiserror`/`ThisError` anywhere in `crates/nx-runtime/src`. |
| `nx-signer-service` | `crates/nx-signer-service/Cargo.toml` | `thiserror` | Confirmed: no `thiserror`/`ThisError` anywhere in `crates/nx-signer-service/src`. |

Secondary observation (machete does not flag these because they *are* referenced in source — but only by dead code):
- `crates/nexus-gateway/Cargo.toml` lines 50-51: `raft` and `hex` are referenced **only** by `crates/nexus-gateway/src/raft_storage.rs` (see §2.1). If that module is removed, both become unused.

---

## 2. Dead-code candidates

### 2.1 `crates/nexus-gateway/src/raft_storage.rs` — entire prototype module (314 lines)

- Declared unconditionally as `pub mod raft_storage;` at `crates/nexus-gateway/src/lib.rs:25`.
- `SqliteStorage` is never referenced anywhere outside `raft_storage.rs` itself (symbol search across the workspace matches only `lib.rs:25` and the file's own code + its inline test).
- It is the T4-raft prototype: a SQLite-backed `raft-rs` `Storage` that "does not yet handle snapshots, compaction, or multi-replica networking" and is "not yet wired into the gateway" (file doc comment, lines 1-6).
- The three write methods carry `#[allow(dead_code)]` precisely because production code never calls them:
  - `save_hard_state` — line 92
  - `save_entry` — line 139
  - `delete_entries_from` — line 162
- They are exercised only by the crate-internal test `sqlite_storage_round_trip` (lines 259-313).
- Compile weight: pulls `raft`, `rusqlite`, `bytes`, `hex`, `serde` into the gateway build.

**Recommendation:** delete the file and `pub mod raft_storage;` in `lib.rs:25`, then re-run machete to drop `raft`/`hex` if they turn unused. If T4 work is expected to resume, move the file to an attic/docs location instead of deleting.

### 2.2 `crates/strands-evals/src/trace.rs:311-316` — explicitly dead helper

```rust
// Keep the standalone content constructors available for callers that
// build message parts by hand (they are not part of the wire format).
#[allow(dead_code)]
fn _unused(text: &str) -> TextContent {
    TextContent::new(text)
}
```

Named `_unused`, annotated `#[allow(dead_code)]`; nothing calls it. Low-risk deletion (with the `#[allow]` attribute).

### 2.3 `crates/nexus-acp/src/anchor.rs:109-119` — redundant Merkle wrapper

`pub fn merkle_root_rfc6962(leaves: &[[u8; 32]]) -> [u8; 32]` — a compatibility wrapper over `crate::merkle::merkle_root`. Its own doc says "Kept for callers of the original API; new code should use [`crate::merkle`]." A workspace-wide symbol search shows it is used **only by its own two inline tests** (lines 129-141); there are zero production callers in the repo. Deletion candidate (it is `pub`, so check external dependents before removing, or deprecate first).

### 2.4 `xtask/tests/` — five `#[allow(dead_code)]` test files (low priority)

`arch_cycles.rs`, `arch_binary_linkage.rs`, `arch_no_std.rs`, `arch_platform_claims.rs`, `arch_std_paths.rs` each carry `#[allow(dead_code)]` on line 1. These are test files; the annotations likely suppress lint on test-only imports/helpers. Verify before touching.

### 2.3.1 (note) `ha/` module is NOT dead code

`crates/nexus-gateway/src/ha/` (leader.rs, migrate.rs, mod.rs, pg_auth_store.rs, pg_ops_store.rs, pg_payload_store.rs, pg_sync.rs, postgres_store.rs) is declared `pub mod ha;` at `lib.rs:12` and is heavily used: `bootstrap.rs`, `anchor.rs`, `anchor/checkpoint_note.rs`, `authn/context.rs`, `landmark.rs`, `middleware_auth.rs`, `routes/{admin_authn,anchor,api_keys,authn,invitations,profile,records,salted,ui_layout}.rs`, `state.rs`, `main.rs`, plus tests `tests/ha_readyz.rs`, `tests/postgres_ha_live.rs`, `tests/postgres_stores_live.rs`. It is the Postgres-based active-passive HA layer — separate from the `raft`/`raft_storage` prototype. No deletion recommended.

---

## 3. Incomplete implementations (`todo!()` / `unimplemented!()`)

**None found.** A workspace-wide search for `todo!()`, `unimplemented!()` in non-test code found no macro invocations. The only hits are doc comments in `crates/nexus-agent/` describing historical placeholders that have already been replaced:
- `crates/nexus-agent/src/context.rs:5,12`
- `crates/nexus-agent/src/lib.rs:10`

`unreachable!()` appears in exhaustive match arms only — defensive fallbacks, not incomplete implementations:
- `crates/nexus-core/src/config.rs:2167, 2172`
- `crates/nx-assurance/src/posture.rs:71, 129`
- `crates/nx-assurance/src/kill.rs:348, 414`

No action required.

---

## 4. Redundant / duplicate implementations

### 4.1 Base64 — three hand-rolled implementations alongside the `base64` crate

The `base64` crate is already a dependency of `nexus-auth`, `nexus-network`, `nx-signer-service`, and `nexus-verify` (policy.rs), yet three custom RFC-4648 base64 implementations exist:

| Location | Function(s) | Visibility | Notes |
|---|---|---|---|
| `crates/nexus-verify/src/checkpoint_note.rs:242` | `b64_encode` | pub | "Strict standard base64 encoding (RFC 4648, with `=` padding), no new deps." |
| `crates/nexus-verify/src/checkpoint_note.rs:266` | `b64_decode` | pub | Strict decoder; ~40 lines. |
| `crates/nexus-gateway/src/bin/nexus-bundle.rs:621` | `base64_encode` | private fn | "Standard base64 with padding (the PEM body encoding; no dependency needed)." Used at lines 589, 605 of the same file. |
| `crates/nexus-gateway/src/bin/nexus-bundle.rs:644` | `base64_decode` | private fn | |
| `crates/nexus-gateway/src/anchor/worm.rs:334` | `base64_std_encode` | `pub(crate)` | Used by `crates/nexus-gateway/src/counter_reporter.rs:22,185,190`. |

**Recommendation:** consolidate onto the `base64` crate and delete the hand-rolled copies (verify callers of `base64_std_encode` in counter_reporter first).

### 4.2 `CHECK_MERKLE_INCLUSION` check-id constant defined twice

- `crates/nexus-verify/src/verdict.rs:11` — `pub const CHECK_MERKLE_INCLUSION: &str = "merkle_inclusion";` (canonical; re-exported via `nexus-verify/src/lib.rs`, used by `nexus-verify/src/verify.rs`).
- `crates/nexus-gateway/src/bundle_verify.rs:30` — identical `pub const CHECK_MERKLE_INCLUSION: &str = "merkle_inclusion";`.

`nexus-gateway` already depends on `nexus-verify` (`Cargo.toml:16`), yet `bundle_verify.rs` does not import from `nexus_verify` at all (symbol search for `nexus_verify|verdict::` in bundle_verify.rs: no matches). Sibling constants `CHECK_RECEIPT_SIGNATURE`, `CHECK_CHAIN_PREV_HASH`, `CHECK_CHECKPOINT_ROOT`, `CHECK_TSA_TOKEN` are likewise duplicated between `verdict.rs:7-15` and `bundle_verify.rs:26-35`.

**Recommendation:** import the check ids from `nexus_verify::verdict` in `bundle_verify.rs` (and `bundle.rs` if it redefines any) instead of redefining them.

### 4.3 Hex / SHA-256 micro-helpers (minor)

- `crates/nexus-acp/src/receipt.rs:549` `pub fn sha256_hex` and `:1607` `pub fn encode_hex` — used in production (receipt.rs:803, 946, 972, 1113, 985, 986). Canonical location.
- `crates/nexus-acp/src/salted_commitment.rs:38` `hex_encode`, `:46` `hex_decode` — private duplicates.
- `crates/nx-signer-service/src/backend.rs:21` `pub(crate) fn encode_hex` — used only in `nx-signer-service/src/lib.rs:275` (a test).
- `crates/nexus-gateway/src/anchor/modernizer.rs:96` `fn sha256_hex(text: &str)` — private; hashes the UTF-8 bytes of a string (different signature from receipt's, same name).

**Recommendation:** route all callers through `nexus_acp::receipt::{encode_hex, sha256_hex}` and delete the private copies.

### 4.4 Merkle — NO duplication found (single source of truth)

Only one Merkle implementation exists: `crates/nexus-acp/src/merkle.rs` (`nexus_acp::merkle`: `merkle_root`, `leaf_hash`, `leaf_hash_bytes`, `node_hash`, `inclusion_proof`, `consistency_proof`, `verify_inclusion`, `verify_consistency`). It is used by `nexus-gateway` (bundle.rs, bundle_verify.rs, landmark_scheduler.rs, routes/anchor.rs), `nexus-verify`, `nexus-mcp`, `nexus-acp-ffi`, `nexus-agent`, plus tests in all of those. No competing Merkle root implementation was found anywhere in the workspace — this is **not** a deletion candidate; the redundant wrapper is `merkle_root_rfc6962` (§2.3).

### 4.5 JSON canonicalization — NOT duplicated

Single path: `crates/nexus-acp/src/receipt.rs` — `pub fn canonical_strict` (line 369) and the lossy `pub fn canonical` (line 473, "best-effort ... for internal cache keys"). Used by `merkle.rs`, `policy.rs`, `verify_policy.rs`, etc. No second JSON canonicalization path exists.

---

## 5. Specific deletion recommendations (edit targets; report only — no files modified)

| # | File to edit | Change | Evidence |
|---|---|---|---|
| 1 | `crates/nexus-gateway/src/lib.rs:25` + delete `crates/nexus-gateway/src/raft_storage.rs` | Remove `pub mod raft_storage;` and the whole prototype file. | SqliteStorage never referenced outside the file; only its own test calls `save_entry`/`save_hard_state`; 3 methods carry `#[allow(dead_code)]` (lines 92, 139, 162). |
| 1b | `crates/nexus-gateway/Cargo.toml` | After (1), re-run machete; drop `raft` (line 50) and `hex` (line 51) if now unused. | `raft::` and `hex::` appear only in raft_storage.rs (plus `bytes::Bytes` elsewhere, so keep `bytes`). |
| 2 | `crates/nx-runtime/Cargo.toml` | Remove `thiserror.workspace = true`. | machete flags it; zero `thiserror`/`ThisError` references in sources. |
| 3 | `crates/nx-signer-service/Cargo.toml` | Remove `thiserror.workspace = true`. | Same as above. |
| 4 | `apps/nexus-desktop/Cargo.toml` | Remove `serde_json` (separate workspace — handle there). | machete flag; root workspace commands don't touch this manifest. |
| 5 | `crates/strands-evals/src/trace.rs:311-316` | Delete `_unused` fn and its `#[allow(dead_code)]`. | Explicitly dead helper. |
| 6 | `crates/nexus-acp/src/anchor.rs:109-119` (+ tests :121-143) | Delete `merkle_root_rfc6962` (or deprecate); it has no production callers. | Doc says "new code should use crate::merkle"; symbol search shows only self-tests use it. |
| 7 | `crates/nexus-verify/src/checkpoint_note.rs:241-290+` | Delete `b64_encode`/`b64_decode`; use `base64` crate. | Hand-rolled RFC-4648 pair, "no new deps". |
| 8 | `crates/nexus-gateway/src/bin/nexus-bundle.rs:617-654+` | Delete `base64_encode`/`base64_decode`; use `base64` crate. | Hand-rolled pair in a binary target. |
| 9 | `crates/nexus-gateway/src/anchor/worm.rs:333-334` | Delete `base64_std_encode`; update `counter_reporter.rs` to use `base64`. | `pub(crate)` encoder with 3 call sites in counter_reporter.rs. |
| 10 | `crates/nexus-gateway/src/bundle_verify.rs:25-35` | Import check ids from `nexus_verify::verdict` instead of redefining. | `CHECK_MERKLE_INCLUSION` and siblings identical to `nexus-verify/src/verdict.rs:7-24`; `nexus-gateway` already depends on `nexus-verify`. |
| 11 | `crates/nexus-acp/src/salted_commitment.rs:38-46`, `crates/nx-signer-service/src/backend.rs:21`, `crates/nexus-gateway/src/anchor/modernizer.rs:96` | Consolidate hex/sha256 helpers onto `nexus_acp::receipt::{encode_hex, sha256_hex}` and delete private copies. | Three private duplicates of two pub helpers in receipt.rs (549, 1607). |

### Verification to run after any deletion (do not run now unless asked)

```
cargo machete
cargo clippy -p nexus-gateway -p nx-runtime -p nx-signer-service -p nexus-acp -p nexus-verify --all-targets --locked -- -D warnings
cargo test -p nexus-gateway -p nx-runtime -p nx-signer-service -p nexus-acp -p nexus-verify --locked
cargo run -p xtask -- arch          # architecture gate must stay green
cargo build --locked -p nexus-gateway --bin nexus-gateway
```

Note on Windows formatting: the checkout is CRLF while `.rustfmt.toml` sets `newline_style = "Unix"`, so use `cargo fmt --all -- --check --config newline_style=Windows` to see real diffs rather than repo-wide newline noise.
