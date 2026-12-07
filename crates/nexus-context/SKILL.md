---
name: nexus-context
description: Structured-block prompt preprocessing and format-agnostic conversion for the NEXUS-ZT gateway. Compresses only embedded JSON blocks to TOON (prose untouched) with a mandatory round-trip guarantee, plus an AgentSafe encoder, per-provider token-savings estimation, and a FormatArbiter that detects/parses JSON, YAML and TOON and converts to TOON only when an auditable, round-trip-safe decision allows it. Use when working on prompt compression, TOON conversion, format detection, or token accounting.
---

# nexus-context

F11/F12 crate for the NEXUS-ZT v5.0 self-hosted gateway. It implements the
"TOON for reading, JSON for writing" policy on top of the F10 round-trip
guarantee.

## Policy

- **Compress only embedded structured blocks, never prose.** A user prompt is
  scanned; fenced ```json blocks and standalone `{`/`[` JSON runs are the only
  candidates. All prose is preserved byte-for-byte.
- **TOON for reading, JSON for writing.** TOON is a compact *read* format for the
  model; JSON stays the authoritative *write* format because its round-trip is
  exact.
- **Round-trip guarantee.** A block becomes TOON only when
  `decode(encode(v)) == v`. On any mismatch or encode/decode error (upstream
  toon-rust issues #56/#61) the **original JSON block is kept** — a silent
  fallback, never a surfaced error.

## Components

- `PromptPreprocessor` — `preprocess(&str) -> PreprocessedPrompt { text,
  blocks_converted, tokens_saved_estimate }`. Thresholds: `min_block_size`
  (raw JSON bytes) and `min_array_len` (uniform objects). `scan_segments`
  returns `Segment::Prose(&str)` / `Segment::JsonBlock(String)` that tile the
  input exactly.
- `ToonEncoder` — reusable encoder-level primitive: `encode(&Value) ->
  EncodedBlock { representation, text }`, auto JSON fallback on any
  mismatch/error. Reinforces F10.
- `TokenSavingsEstimator` — `estimate(before, after) -> TokenEstimate`. Default
  build = char/4 heuristic. Real tokenizers are opt-in.
- `FormatArbiter` (F12) — format-agnostic, round-trip-safe converter.
  `arbitrate(block_id, &str) -> Result<Arc<ArbiterOutput>, ArbiterError>` (and
  `arbitrate_bytes` / infallible `arbitrate_or_original`). It detects the input
  format (`detect_format`: TOON marker → JSON → XML → YAML → CSV →
  PlainText/Unknown), parses safely under a `ToonLimits` profile
  (`agent`/`desk`/`batch`), estimates per-provider token savings, runs the
  **mandatory** `decode(encode(v)) == v` round-trip, and produces an auditable,
  multiplicative `ArbiterDecision` (exposes every sub-factor + blockers;
  `should_convert(threshold)`). On any mismatch, error, or limit violation the
  **original bytes are returned unchanged** — never a panic. XML/CSV are
  detected and typed but not parsed/converted. Numbers can be parsed exactly
  without `f64` (`exact_integer`). A small lazy TTL cache (`TtlCache`, composite
  `CacheKey { block_id, format }`) and a window-deduplicating `AuditLog`
  (inline FNV-1a) back the arbiter; both are bounded and O(1) on the hot path.

## Cargo features (default build stays light)

- `default = []` — heuristic only.
- `tiktoken` — OpenAI `o200k_base` via `tiktoken-rs`.
- `tokenizers` — open-weight tokenizer from a local `tokenizer.json`.
- `full` — both.

The heavy tokenizer crates are resolved into the lockfile but only compiled when
a feature is enabled, so `cargo check/test/clippy` on the default workspace never
links them.

## Gateway wiring (opt-in, not enabled here)

The gateway may call `PromptPreprocessor::preprocess` behind an opt-in request
header such as `X-Preprocess-Structured: true`. Default OFF; existing request
handling and tests are unchanged. Wiring is a follow-up; F11 is self-contained.

## Invariants

- Typed errors (`ContextError`); no production `unwrap`/`expect`/`panic`/`unsafe`.
- `#![forbid(unsafe_code)]` + `#![deny(missing_docs)]`.
- No network / broker / Chrome needed for tests.