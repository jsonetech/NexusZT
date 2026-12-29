# ODD feature doc — strands-evals Phase 2 (async tests, judge evaluators, Experiment runner, CLI subset)

## Objective

Implement the four work units the user approved as Phase 2 of the `strands-evals` crate — the remainder of the plan's "MVP Fase 1 (run+judge+gate)" (plan section 3, line 79):

- WU1: async `evaluate()` tests with a tokio dev-dependency.
- WU2: judge evaluators behind an own `Judge` trait (rubric-driven `OutputEvaluator` + versioned judge-metric pattern).
- WU3: `Experiment` runner (bounded concurrency, error isolation, retry, result cache).
- WU4: CLI parity subset (`run`/`report`/`validate` + exit codes 0/1/2/3/130).

## Problem

Phase 1 (commit `877c833`) delivered the wire-compatible skeleton: core types, `experiment.json` serialization, own `Evaluator` trait, deterministic `Equals`/`Contains`. The crate still cannot run experiments, judge outputs, or be driven from a CLI. The plan requires these before the E0 lineage work.

## Why now

User approval (Dec 30 2026): "Seguimos con la fase 2 Siguientes work units (sección 7 del plan): tests evaluate() async (+ tokio dev-dep), evaluadores judge (OutputEvaluator et al.), el runner de Experiment y el subset de CLI."

## Scope

In scope:

- WU1: `tokio` dev-dependency; `#[tokio::test]` async tests for `Evaluator::evaluate` (`Equals`/`Contains`, case-sensitive/insensitive and non-string paths).
- WU2: own async `Judge` trait (portable; NO strands dependency — the NexusZT downstream crate adapts `strands::Model`); rubric-driven `OutputEvaluator`; versioned judge-metric evaluator pattern (e.g. Helpfulness 7-pt / Correctness 3-pt) with wire-compatible `to_wire`; mock-judge unit tests.
- WU3: `Experiment` runner: bounded concurrency (semaphore), error isolation (evaluator `Err` → row `{test_pass: false, score: 0, reason}`, never panic), retry with exponential backoff (Python parity: 6 attempts, 4s → 240s, configurable for tests), optional result cache; assembles `EvaluationReport` with `mean_scorable` exclusion and `NOT_APPLICABLE` semantics.
- WU4: CLI binary subcommands `run`/`report`/`validate`; exit codes 0 OK / 1 failures / 2 bad input / 3 runtime / 130 interrupted.

Out of scope (later phases per plan section 3): versioned metrics beyond the pattern, Trajectory/Interactions evaluators, detectors, generators, fetch, simulators, red-teaming, chaos; attestation layer lives in the downstream NexusZT crate (plan section 5.2 — upstream stays clean).

## Constraints

- NO strands dependency (zero 0.1.0 churn exposure); judges behind own traits.
- Wire compatibility with Python `strands-agents/evals` v1.14.0 is the contract; ground-truth clone at local temp path `strands-evals-py`.
- Code + docs in English; Apache-2.0; SPDX headers on new files.
- NEVER plain `cargo fmt` — always `cargo fmt -p strands-evals -- --config newline_style=Windows` (`--` separator required).
- Work-unit commits, Conventional Commit, no AI attribution; push/PR/merge are user-owned.
- Verify every git step (fabricated-output history in this environment).

## Checklist

- [x] SP2-1 (WU1): tokio dev-dep; async `evaluate()` tests for Equals/Contains; crate gates green; work-unit commit.
- [ ] SP2-2 (WU2): `Judge` trait + `OutputEvaluator` + versioned metric evaluator(s); wire `to_wire`; mock-judge tests; gates green; commit.
- [ ] SP2-3 (WU3): `Experiment` runner (bounded concurrency / error isolation / retry / cache) + report assembly; tests; gates green; commit.
- [ ] SP2-4 (WU4): CLI `run`/`report`/`validate` + exit codes; tests; gates green; commit.
- [ ] SP2-5: final workspace gates (`xtask arch` + `cargo deny`) green; feature doc + Engram mirror synced.

## Acceptance criteria

- All crate tests pass (existing 12 wire_compat tests + new async/judge/runner/CLI tests).
- Runner: evaluator errors never panic the run; failing rows recorded per plan semantics; NOT_APPLICABLE rows excluded from means.
- CLI exit codes match the plan (0/1/2/3/130).
- Workspace arch + deny gates stay green.

## Checks

- `cargo test -p strands-evals` (fall back to `--offline` if `--locked` lockfile issues).
- `cargo clippy -p strands-evals --all-targets -- -D warnings`.
- `cargo fmt -p strands-evals -- --config newline_style=Windows` (apply, then `--check`).
- `cargo run -p xtask -- arch`; `cargo deny check bans sources licenses`.

## Progress

- SP2-1 COMPLETE (Dec 30 2026): `tokio = { workspace = true, features = ["macros", "rt"] }` added to `[dev-dependencies]` (explicit features for robustness; workspace tokio already full-featured in lock). New `tests/async_evaluate.rs` with 10 `#[tokio::test]` cases: `equals_passes_on_exact_match`, `equals_fails_on_mismatch_with_reason`, `equals_case_insensitive_match`, `equals_case_sensitive_rejects_case_diff`, `equals_compares_non_string_values_structurally`, `contains_string_substring`, `contains_case_insensitive_substring`, `contains_fails_when_absent`, `contains_array_membership`, `evaluator_runs_concurrently_under_shared_arc`. Crate gates green: FMT-APPLY=0, TEST=0 (full suite incl. 10 async tests), CLIPPY=0, FMT-CHECK=0.
- (pending) SP2-2..SP2-5.