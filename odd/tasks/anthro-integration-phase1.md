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
- (pending) T1-saphyr
- (pending) T2-buffa
- (pending) T3-rayon
- (pending) T4-raft

## Next step
Start T1-saphyr: read nexus-context YAML parsing sites (prompt_preprocessor.rs, lab/runner.rs, format_arbiter/mod.rs) and design the saphyr replacement.
