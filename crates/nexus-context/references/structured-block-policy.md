# Structured-block compression policy (F11)

This note records the design policy for `nexus-context` so future changes keep
the guarantees intact.

## What gets compressed

Only **embedded structured JSON blocks** inside a user prompt:

1. Fenced code blocks whose info string is exactly `json` (```` ```json … ``` ````).
   The block region spans the opening fence line through the closing fence line.
2. A maximal run of consecutive non-blank lines whose first trimmed character is
   `{` or `[` and which parses as a single JSON value.

Everything else is **prose** and is preserved byte-for-byte. `scan_segments`
tiles the input exactly: concatenating every `Segment::Prose` slice and
`Segment::JsonBlock` string reproduces the original prompt.

## When a block is converted

A block is converted to TOON only when **all** hold:

- Its raw JSON payload is at least `min_block_size` bytes.
- It is *beneficial*: an array of at least `min_array_len` uniform objects, or an
  object containing such an array. Small arrays (<5–10 uniform objects) rarely
  benefit and are skipped.
- It survives the mandatory round-trip (see below).

Otherwise the original block text is kept unchanged.

## Round-trip guarantee (neutralizes upstream #56/#61)

Every candidate value goes through `ToonEncoder`, which:

1. Encodes the value to TOON with `toon-format` 0.7.0.
2. Decodes it back.
3. Emits TOON **only if** `decode(encode(v)) == v`.

On any mismatch — or any encode/decode error, e.g. the 256-level nesting limit or
a lossy float normalization such as `100000.0` decoding back as an integer — the
encoder falls back to compact JSON, and the preprocessor keeps the **original**
JSON block. The fallback is silent: no error is surfaced to the caller.

Upstream parser bugs are **not** patched locally. Async decode / WASM remain
upstream improvements; a caller that needs them can wrap the work in
`spawn_blocking`.

## Token accounting

`TokenSavingsEstimator` reports `before` / `after` / `saved`. The default build
uses a char/4 heuristic (`heuristic_token_count`). Real tokenizers are opt-in
cargo features (`tiktoken` for OpenAI `o200k_base`, `tokenizers` for a local
open-weight `tokenizer.json`). A tokenizer that cannot be loaded is a typed
`ContextError::TokenizerUnavailable` from `try_new`, or the heuristic via
`or_heuristic` — never a panic.

## Non-goals

- Patching `toon-format`.
- Compressing prose or free-form text.
- Changing gateway request handling in this phase (opt-in header wiring is a
  follow-up; default OFF).