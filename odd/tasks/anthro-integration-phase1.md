# Feature: Anthropic 13-repo integration — Phase 1

## Objective
Integrate the highest-value, lowest-risk potentials from the 13-repo Anthropic report into NexusZT before roadmap steps SP2-4/SP2-5 etc. Phase 1 covers direct adoptions from crates.io (no forks): serde-saphyr, buffa, rayon, raft-rs.

## Problem
The Anthropic report identified serde-saphyr (hardened YAML), buffa (protobuf editions codec), rayon (data parallelism), and raft-rs (Raft consensus) as useful for NexusZT. None are currently wired in; they need evaluation and selective adoption.

## Why
- serde-saphyr replaces serde_yaml with fail-closed budgeted parsing for config + evidence manifests (alias-bomb resistance, DuplicateKeyPolicy::Error, RequireIndent).
- buffa offers zero-copy protobuf views with unknown-field preservation and no_std support for receipts/C2SP payloads.
- rayon parallelizes CPU-bound verification batches (RFC 9162 inclusion proofs, ML-DSA/Ed25519, Merkle hashing) separate from Tokio.
- raft-rs replicates the append-only evidence/Merkle log head across gateway replicas via the Storage trait over SQLite/Postgres.

## Scope (Phase 1, authorized)
- T1: serde-saphyr — replace serde_yaml usage in nexus-context YAML parsing sites with hardened saphyr (Budget + DuplicateKeyPolicy::Error + RequireIndent).
- T2: buffa — evaluate as codec for receipts/C2SP payloads (read libs/nx-receipt-format + anchor/checkpoint_note.rs; decide adopt vs reference).
- T3: rayon — add rayon to workspace.dependencies and parallelize a verification hot loop in strands-evals or nexus-verify.
- T4: raft-rs — add raft-rs to workspace.dependencies and prototype replication of evidence log head via Storage trait over SQLite/Postgres.

## Out of scope (Phase 1)
- Forks of tokio/rayon/raft-rs (use crates.io versions only).
- riegeli-rs / honeytokens spikes (Phase 2).
- crypto-notes reference review (read-only, no code).
- claudes-c-compiler (do not use), leptos-chartistry (MPL-2.0 blocked by deny.toml), rattle (ideas only).

## Constraints
- Code/docs in English; Apache-2.0; SPDX headers on new files.
- NEVER bare `cargo fmt` — always `cargo fmt -p <crate> -- --config newline_style=Windows` (CRLF checkout).
- cargo --offline only; verify every git step with own commands.
- Conventional commits, no AI attribution, work-unit commits on feature branch.
- deny.toml permissive-only (no MPL-2.0/AGPL/MPL); CBOM baseline updated deliberately if adding crypto deps.
- Roadmap doc `docs/spec/NexusZT Eval — Roadmap de ejecución para agente de código.md` stays LOCAL/untracked — never stage/commit/push.

## Acceptance criteria
- All crate tests pass (`cargo test --workspace --locked` or per-crate).
- serde-saphyr parsing is fail-closed (budget + duplicate-key error + require-indent).
- buffa evaluation documented with adopt/reference decision.
- rayon used in at least one verification hot loop.
- raft-rs Storage prototype compiles and round-trips over SQLite/Postgres.
- Gates green: fmt --check, clippy -D warnings, xtask arch, cargo deny bans sources licenses.

## Tasks (stable IDs)
- T1-saphyr: serde-saphyr adoption in nexus-context YAML parsing
- T2-buffa: buffa codec evaluation for receipts/C2SP
- T3-rayon: rayon parallel verification batches
- T4-raft: raft-rs evidence log replication prototype

## Progress
- (done) T1-saphyr — commit a36354e 'feat(nexus-context): replace serde_yaml with hardened serde-saphyr in YAML parsing sites (T1-saphyr)'. 78 tests pass, clippy -D warnings and fmt --check green (offline). serde-saphyr added to workspace.dependencies and nexus-context/Cargo.toml; 4 serde_yaml call sites replaced with serde_saphyr (Budget + DuplicateKeyPolicy::Error + RequireIndent::Even).
- (documented) T2-buffa — evaluated, NOT adopted in Phase 1. buffa is not applicable to any signed/committed serialization site (canonical_strict, Merkle leaf hashes, canonical_text, to_note_text/from_note_text are Ed25519-signed + Merkle-committed; changing them invalidates all receipts/checkpoints/proofs). No protobuf exists in workspace (confirmed by grep). Realistic candidates are additive only: serde JSON envelope/transport of checkpoint_note types in nexus-verify, and gateway↔witness HTTP JSON in anchor/checkpoint_note.rs (requires coordinating both ends). Decision: document as additive candidate for a future phase, not adopted now.
- (documented) T3-rayon — evaluated, NOT adopted in Phase 1. Workspace-wide grep confirmed zero rayon/crossbeam/par_iter usage. Map of verification hot loops (merkle.rs, verify.rs, checkpoint_note.rs, bundle_verify.rs, strands-evals runner) shows no existing hot loop that benefits from rayon: Merkle path walks are sequential folds; merkle_root recursion needs both children; key/redaction/tsa roots loops are tiny; TSA chain verification is inherently sequential; strands-evals runner is already async-concurrent via tokio Semaphore (LLM-bound, not CPU-bound). Best rayon target (batch verification of many independent bundles) does not exist as an API today. Decision: document as candidate for future batch-verify API, not adopted now.
- (blocked) T4-raft — ... (bloqueado, texto anterior). Además: cualquier compilación de `nexus-gateway` activa `raft` → `prost-build`/`basil-proto`, que sin `protoc` no compila. El redirect de `TEMP`/`TMP` al workspace resuelve el `PermissionDenied` (verificado: con redirect queda solo el error "could not find protoc"), pero `protoc` no está instalado ni instalable (choco denegado, sin winget/scoop). Por tanto **los tests de integración de `nexus-gateway` (gateway.rs, f5_trust_anchoring.rs, a2a_executor.rs, evidence_plane.rs, anchor_chaos.rs, postgres_ha_live.rs, s3_worm_live.rs, etc.) no son ejecutables localmente en este entorno**; quedan escritos y listos para correr cuando el entorno disponga de `protoc`. Los tests de `nexus-acp`, `nx-crypto-ct`, `nexus-verify`, `nx-runtime`, `nx-platform`, `nexus-mcp`, `nexus-acp-wire`, `nexus-acp-nexus`, `nexus-acp-ffi` y `strands-evals` sí son ejecutables.

## Next step
None (T4 blocked by environment). After T4 unblocks: compile raft_storage.rs, add round-trip test, run gates (fmt/clippy/deny), commit work-unit, update feature doc T4 done. In the meantime, proceed with Annex C eval-elevation phases 1-5 (no protoc required).
