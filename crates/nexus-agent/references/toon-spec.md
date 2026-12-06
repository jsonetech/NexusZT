# TOON Format — Integration Reference

Token-Oriented Object Notation (TOON) is a compact, human-readable data format
for passing structured data to large language models with reduced token usage.
This reference covers the parts of TOON v4.4 relevant to the NEXUS-ZT gateway
F10 integration. It is not the full specification; see
<https://toonformat.dev> and the upstream spec for the complete definition.

## Data model

TOON shares JSON's data model: objects (string-keyed maps), arrays, strings,
numbers, booleans, and null. The difference is the *encoding*: TOON is
line-oriented and indentation-based, with CSV-like tabular arrays.

## Example

JSON:

```json
{
  "users": [
    { "id": 1, "name": "Alice", "role": "admin" },
    { "id": 2, "name": "Bob", "role": "user" }
  ]
}
```

TOON (default options):

```text
users[2]{id,name,role}:
  1,Alice,admin
  2,Bob,user
```

The header `users[2]{id,name,role}:` declares an array of 2 objects with the
given fields; the following indented rows are the values. This tabular form is
what yields the token savings on uniform arrays.

## Delimiters and indentation

- The document delimiter is declared in the header. `Delimiter::Comma` (`,`)
  is the default; `Delimiter::Tab` and `Delimiter::Pipe` (`|`) are also
  available. A non-comma delimiter appears in the header metadata, e.g.
  `items[2|]: a|b`.
- Indentation is spaces only (`Indent::Spaces(n)`, default 2).

## Numbers and type fidelity

- Integral tokens preserve full `i64`/`u64` precision.
- An integer token outside the `i64`/`u64` domain decodes as `f64` when it is
  that float's canonical spelling, and as a string otherwise.
- Fractional and exponent forms parse as `f64`, with integer-valued results
  normalized to integers (so `-1E+03` decodes as `-1000`).
- A non-finite `f64` token decodes as a string.

This normalization is the most common source of round-trip mismatch (for
example `100000.0` encodes to an integer token and decodes back as an integer).
The gateway's round-trip check catches this and falls back to JSON.

## Depth limit

Encoding and decoding recurse over nesting and impose a documented limit of
**256 levels**, including nested field groups in headers. Exceeding it is
reported as an error, not a stack overflow. The gateway adds a stricter,
configurable server-side `max_depth` (default 64) on top of this.

## Round-trip safety in the gateway

The gateway never trusts TOON blindly:

1. Encode the value with `toon_format::encode`.
2. Decode it back with `toon_format::decode`.
3. Compare the decoded value to the original.
4. Emit TOON only on an exact match; otherwise emit compact JSON.

This makes the "TOON for reading, JSON for writing" policy concrete: the model
reads TOON when it is lossless, and the gateway writes JSON whenever TOON would
corrupt the payload. Upstream parser bugs (#56/#61) are therefore neutralized at
the integration boundary rather than patched in the dependency.

## What 0.7.0 does NOT expose

The published `toon-format` 0.7.0 crate is intentionally narrow:

- `EncodeOptions` has only `delimiter` and `indent`.
- `DecodeOptions` has only `strict` and `indent`.
- There is **no** `KeyFoldingMode` and **no** `PathExpansionMode`.

Do not write code that references those symbols; it will not compile against
0.7.0.