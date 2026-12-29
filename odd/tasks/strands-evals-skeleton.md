# ODD feature doc — strands-evals skeleton + license re-verification

## Objective

Scaffold the Rust crate `strands-evals` (core types + wire-compatible `experiment.json` serialization behind an own trait) as step 2 of the NexusZT Eval development plan (section 7), and re-verify the licenses of the top-10 harvest repos at ingestion time (step 1).

## Problem

The consolidated plan (`docs/spec/NexusZT Eval — Plan de desarrollo.md`, sections 3 and 7) defines the dual-track crate decision: the same Apache-2.0 code lives as a harness-sdk workspace member (upstream, maintainers' preference) AND as a NexusZT-owned crate depending on strands. Step 1 of section 7 warns that some licenses from the harvest inventory were INFERRED, not VERIFIED (websearch billing-402 + GitHub API rate-limits during research).

## Why now

User directive (Dec 29 2026): execute steps 1-2 of section 7 — re-verify top-10 licenses and scaffold the crate skeleton behind an own trait, isolating Strands 0.1.0 API churn.

## Scope

- New crate `crates/strands-evals` (workspace member) in worktree `NexusZT-worktrees/strands-evals-skeleton`, branch `feat/strands-evals-skeleton` from main 5c5a9c9.
- Core types mirroring the Strands Evals Python data model: Case, EvaluationOutput, EvaluationReport, Experiment, Session/Trace (OTel-shaped, minimal).
- Wire-compatible `experiment.json` parse/serialize matching `strands-agents/evals` (PyPI `strands-agents-evals` v1.14.0) — golden round-trip tests.
- Own `Evaluator` async trait (isolation layer vs strands churn) + first deterministic evaluators (Equals, Contains).
- License re-verification digest for the top-10 harvest repos (read-only research task, output to temp dir, NOT committed).

## Out of scope

- No attestation/receipts in this crate (upstream stays clean; NexusZT Eval downstream adds the crypto layer later).
- No judge/LLM evaluators, runners with concurrency, CLI, detectors, red-teaming, simulators (plan phases 1-2, later work units).
- No changes to nexus-acp, EP kinds 8..=13, UI, nexus-sentinel, or the demo branch working tree.

## Constraints

- Red lines intact: no unsafe on crypto paths, RustCrypto pinned, HumanOversight Kind 10 untouched.
- Toolchain 1.100.1; edition 2021; Apache-2.0.
- English identifiers/code/docs; no AI attribution in commits.
- NEVER plain `cargo fmt` — always `--config newline_style=Windows` on this checkout.
- RDD off for clone; delivery unmanaged under ordinary repo policy; user owns push/PR/merge.
- Do NOT touch the pre-existing uncommitted demo work on branch `fix/strands-harness-demo-agents` (main working tree).

## Actionable checklist

- [x] SS-1: License re-verification digest for top-10 harvest repos (repo, commit SHA, SPDX, source URL, method, confidence) → temp digest file.
- [x] SS-2: Crate skeleton `crates/strands-evals` (Cargo.toml, lib.rs, workspace member wiring).
- [x] SS-3: Core types (Case, EvaluationOutput, EvaluationReport, Experiment, Session/Trace) + `experiment.json` wire compatibility with golden round-trip tests sourced from the real Python repo format.
- [x] SS-4: Own `Evaluator` async trait + deterministic evaluators Equals and Contains + unit tests.
- [x] SS-5: Gates — cargo test -p strands-evals --locked, clippy -p strands-evals --all-targets --locked -D warnings, fmt newline_style=Windows --check, xtask arch, cargo deny check bans sources licenses.
- [x] SS-6: Work-unit commit(s) on feat/strands-evals-skeleton (Conventional Commit, no AI attribution), feature doc updated.

## Acceptance criteria

- `cargo test -p strands-evals --locked` passes with golden wire-format round-trip tests.
- Clippy `-D warnings` clean; fmt clean with Windows newline style; xtask arch passes with the new member.
- License digest covers all top-10 entries with verified source URLs; inferred-only entries explicitly marked.
- The crate compiles without depending on the `strands` crate yet (types only; strands adapter comes in a later work unit) — zero churn exposure for the skeleton.

## Checks

- `cargo test -p strands-evals --locked`
- `cargo clippy -p strands-evals --all-targets --locked -- -D warnings`
- `cargo fmt -p strands-evals -- --config newline_style=Windows --check`
- `cargo run -p xtask -- arch`
- `cargo deny check bans sources licenses`

## TDD

Standard mode (tests alongside implementation). Runner: `cargo test -p strands-evals --locked`.

## Delivery

ask-on-risk; forecast < 400 changed lines (skeleton only). Work-unit commits on feature branch; push/PR/merge user-owned.

## Authorized scope

crates/strands-evals/**, root Cargo.toml (workspace members only if required), odd/tasks/strands-evals-skeleton.md. Read-only elsewhere. License digest writes ONLY to C:\Users\sonet\AppData\Local\Temp\opencode\license-reverify\.

## Route

Delegated (writer subagent for SS-2..SS-6; read-only research subagent for SS-1). Worktree: C:\Users\sonet\Documents\GitHub\NexusZT-worktrees\strands-evals-skeleton.

## Progress

- SS-1 COMPLETE (Dec 29-30 2026): 17/17 top-10 harvest repos re-verified at HEAD — zero INFERRED, zero UNRESOLVED. Digest (temp, not committed per scope): `C:\Users\sonet\AppData\Local\Temp\opencode\license-reverify\digest.md`. Resolutions: Agent Dojo renamed `ethz-spylab/agentdojo` (old URL dead); Terminal-Bench/Harbor canonical org `laude-institute`; SWE-bench `princeton-nlp` and `SWE-bench` orgs serve identical HEAD (org rename). Ingestion gotchas: InjecAgent uses `LICENCE` (British spelling); aider uses `LICENSE.txt`; promptfoo's LICENSE has no 'MIT License' title line but is verbatim MIT; dataset artifacts bundled inside repos may carry separate upstream terms.
- SS-2..SS-4 COMPLETE: crate `crates/strands-evals` — 7 source files (`error.rs`, `trace.rs`, `case.rs`, `report.rs`, `evaluator.rs`, `experiment.rs`, `lib.rs`) + `tests/wire_compat.rs` (12 tests). Workspace member added to root Cargo.toml; Cargo.lock regenerated. NO strands dependency (zero 0.1.0 churn exposure; strands adapter is a later work unit). Wire-compatible `experiment.json`: exactly two top-level keys `{cases, evaluators}`; Case dumps all 9 fields including nulls; `session_id` auto-UUID4 on load (`#[serde(default)]` + fill, mirroring pydantic `Field(default_factory=uuid4)`); flat evaluator wire form `{evaluator_type, ...kwargs}` with the 34-name `BUILTIN_EVALUATOR_TYPES` registry; strict JSON (2-space indent, no trailing newline, non-finite rejected); unknown top-level keys ignored; `MissingKey` when `cases`/`evaluators` absent. Own `#[async_trait] Evaluator` trait + deterministic `Equals`/`Contains`. `NOT_APPLICABLE`/`could_not_evaluate` helpers + `mean_scorable` exclusion semantics.
  - Note: 5 delegated writer sessions timed out on this task; the parent implemented inline (recovery pattern).
  - `session_id` serde fix: added `#[serde(default)]` to `Case.session_id` (Python's field is optional on load) — fixed 2 tests (`case_from_json_value_fills_empty_session_id`, `experiment_ignores_unknown_top_level_keys`).
- SS-5 COMPLETE — ALL GATES GREEN (Dec 30 2026): crate `FMT-APPLY=0`, `TEST=0` (12/12 wire_compat tests), `CLIPPY=0`, `FMT-CHECK=0` (fmt always with `--` separator + `--config newline_style=Windows`); workspace `ARCH=0` (xtask arch: all 8 purity assertions pass) and `DENY=0` (bans/licenses/sources ok; pre-existing unused-workspace-dependency warnings for tiktoken-rs/tokenizers are unrelated to this crate).
- SS-6: completed by this commit on `feat/strands-evals-skeleton`. Push/PR/merge remain user-owned.
