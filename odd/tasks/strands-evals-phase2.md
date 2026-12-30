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
- [x] SP2-2 (WU2): `Judge` trait + `OutputEvaluator` + versioned metric evaluator(s); wire `to_wire`; mock-judge tests; gates green; commit.
- [x] SP2-3 (WU3): `Experiment` runner (bounded concurrency / error isolation / retry / cache) + report assembly; tests; gates green; commit.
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
- SP2-2 COMPLETE (Dec 30 2026): new `src/judge.rs` (own `#[async_trait] Judge` seam — `complete(system_prompt, user_prompt) -> Result<Value, EvalsError>` + `model_id()` default None; `DEFAULT_JUDGE_MODEL_ID = "global.anthropic.claude-sonnet-4-6"` wire parity; `parse_judge_output` lenient verdict key test_pass/pass, finite score, optional reason; NO strands dependency), `src/prompt.rs` (`JUDGE_OUTPUT_TEMPLATE` + `HELPFULNESS_V0_SYSTEM_PROMPT` faithful embedded copies of the Python v1.14.0 templates; `compose_test_prompt` with exact header line + section order + `<Rubric>` last + `MissingKey` on null actual_output; `helpfulness_user_prompt` conversation-history + assistant-response shape), `src/evaluators.rs` (`OutputEvaluator { rubric, system_prompt, include_inputs, name, judge: Arc<dyn Judge> }` — model_id sourced from `judge.model_id()` single source of truth, `uses_environment_state` dropped with documented rationale (EvaluationInputs carries no environment state yet); `HelpfulnessScore` 7-variant versioned metric with exact wire labels/scores 0.0..1.0; `HelpfulnessEvaluator` v0, pass threshold 0.5, label = category string), `tests/judge_evaluators.rs` (MockJudge + FailingJudge, 13 tests), `lib.rs` (3 new modules + re-exports + doc update). Gates Dec 30 2026: FMT-APPLY=0 / TEST=0 / CLIPPY=0 / FMT-CHECK=0.
- SP2-3 COMPLETE (Dec 30 2026): new `src/runner.rs` — `TaskOutcome { output, trajectory }`, `Task` trait (`Send + Sync` bounds for `tokio::spawn`), `is_retryable` (Throttling only), `RetryPolicy { max_attempts: 6, initial_delay: 4s, max_delay: 240s }` exponential backoff (Python v1.14.0 parity: tenacity `wait_exponential(multiplier=4, max=240)`; delay `4·2^(n-1)` capped at 240s), `RunnerOptions { max_concurrency: 10 }`, `Runner::run` with tokio Semaphore + per-case spawn, index-ordered results, error isolation (task Err → `An error occurred: {e}` row per evaluator; evaluator Err → `Evaluator error: {e}`; never panics), `resolve_evaluator` wire→concrete (Equals/Contains deterministic; judge types require Judge, missing → `InvalidDocument`; unknown → `UnknownEvaluatorType`), report assembled via `calculate_overall_score` (rows carry case JSON + actual_output + actual_trajectory + evaluator + evaluator_type). Result cache intentionally NOT implemented (final design spec supersedes roadmap `cache_dir`; documented deviation). `src/report.rs` E0308 fixed (deref `*i` in `.filter` closure of `calculate_overall_score`). `src/lib.rs` runner module + re-exports. New `tests/runner.rs` (14 tests): error isolation, evaluator error isolation, bounded concurrency (20 cases / max 3 via AtomicUsize), retry (throttling→success; exhaustion records failure row after exactly 6 attempts; non-retryable fails on attempt 1), NOT_APPLICABLE exclusion from mean, report shape/ordering, resolve_evaluator cases. Gates Dec 30 2026 (worktree feat/strands-evals-runner): FMT-APPLY=0 / TEST=0 (64 total: lib 14, runner 14, async_evaluate 10, judge_evaluators 14, wire_compat 12) / CLIPPY=0 / FMT-CHECK=0.
- (pending) SP2-4..SP2-5.