---
name: nexus-zt-toon-context
description: Use when working on TOON context formatting or injection in the NEXUS-ZT gateway (nexus-agent crate). Covers ToonContextFormatter, round-trip fallback, SessionInjector modes, server-side validation, and the "TOON for reading, JSON for writing" policy.
---

# NEXUS-ZT TOON Context Integration

This skill documents the F10 TOON (Token-Oriented Object Notation) base
integration in the `nexus-agent` crate. TOON is a compact, human-readable
alternative to JSON for passing structured context to large language models,
typically reducing token usage by 30–60% on uniform arrays of objects.

## Policy: TOON for reading, JSON for writing

- **TOON is a read format.** It is emitted to the model as a compact,
  human-readable representation of a context payload.
- **JSON is the write format.** It is the authoritative, exact-round-trip
  serialization. Any payload that TOON cannot round-trip losslessly is sent as
  compact JSON instead.
- **Never emit lossy TOON.** The gateway only emits TOON when
  `decode(encode(v)) == v`. This neutralizes upstream parser defects
  (toon-rust issues #56/#61) without patching the dependency.

## Components

### `ToonContextFormatter` (`crates/nexus-agent/src/toon.rs`)

Wraps the real `toon-format` 0.7.0 API (`encode`, `decode`, `EncodeOptions`,
`DecodeOptions`).

- `format(&Value)` — encode, decode back, compare; returns
  [`FormattedContext`] with `Representation::Toon` on an exact round-trip, or
  `Representation::Json` (compact JSON) on mismatch.
- `format_toon(&Value)` — unconditional TOON (the `ToonAlways` building block;
  no round-trip check, no JSON fallback).

### `SessionInjector` (`crates/nexus-agent/src/session_injector.rs`)

Builds an optional [`Injection`] for a provider session under one of three
modes:

| Mode                | Behavior                                                   |
| ------------------- | ---------------------------------------------------------- |
| `Off`               | Never inject.                                              |
| `ToonAlways`        | Always emit TOON, no round-trip check.                     |
| `ToonSafeRoundTrip` | Emit TOON only on exact round-trip; else compact JSON.     |

Server-side validation runs before any text is produced:

- **Max depth** (`InjectionLimits::max_depth`, default 64) — rejects
  pathologically nested payloads with `InjectionError::DepthExceeded`.
- **Max characters** (`max_chars`, default 64 KiB) — `LengthExceeded`.
- **Byte cap** (`max_bytes`, default 64 KiB) — `SizeExceeded`.

Injection can be disabled per provider with `disable_provider(..)`.

The injector only *builds* text; wiring an `Injection` into a concrete agent
session is the caller's responsibility. This keeps the component independent of
the Strands agent loop and does not change F1–F9 behavior.

## Real toon-format 0.7.0 API (verified against the vendored crate source)

```rust
use toon_format::{encode, decode, EncodeOptions, DecodeOptions, Delimiter, Indent, ToonError};

let toon = encode(&value, &EncodeOptions::default())?;          // -> String
let back: serde_json::Value = decode(&toon, &DecodeOptions::default())?;
```

- `EncodeOptions` fields: `delimiter: Delimiter`, `indent: Indent`.
  Builders: `new`, `with_delimiter`, `with_indent`, `with_spaces`.
- `DecodeOptions` fields: `strict: bool`, `indent: Indent`.
  Builders: `new`, `with_strict`, `with_indent`.
- `Delimiter`: `Comma` (default), `Tab`, `Pipe`.
- Nesting depth limit: **256** levels (encode and decode).
- `KeyFoldingMode` and `PathExpansionMode` **do not exist** in 0.7.0. Do not
  reference them.

See `references/toon-spec.md` for the format-level details.

## Constraints

- No `unwrap`/`expect`/`panic!`/`unsafe` in production paths; the crate is
  `#![forbid(unsafe_code)]` and `#![deny(missing_docs)]`.
- Errors are typed via `thiserror` (`ToonFormatError`, `InjectionError`).
- Do not patch toon-rust locally; the round-trip fallback is the mitigation.