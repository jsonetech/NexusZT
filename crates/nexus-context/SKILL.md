---
name: nexus-context
description: Structured-block prompt preprocessing for the NEXUS-ZT gateway. Compresses only embedded JSON blocks in a user prompt to TOON (prose untouched) with a mandatory round-trip guarantee, plus an AgentSafe encoder and per-provider token-savings estimation. Use when working on prompt compression, TOON conversion of embedded data, or token accounting.
---

# nexus-context

F11 crate for the NEXUS-ZT v5.0 self-hosted gateway. It implements the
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