# NEXUS-ZT / `nexus-acp` — Receipt Integrity Specification v1 (Schemas v1.1 & v1.2)

## 1. Canonicalization & Hashing

1. Parse JSON strictly via `canonical_strict_str` (rejects duplicate keys and all floating-point numbers).
2. Sort all object keys lexicographically without whitespace.
3. `payload_sha256` = lowercase hex SHA-256 of canonical UTF-8 bytes.

## 2. Domain Separation (Dual Dispatch on `receipt["v"]`)

| Version | Domain Prefix (exact bytes) | Purpose |
|---|---|---|
| `"1.1"` | `b"nexus-acp/receipt/v1.1\0"` | Decision receipts (13 frozen regression vectors) |
| `"1.2"` | `b"nexus-acp/receipt/v1.2\0"` | Adds `kind`, `decisionRef`, `decidedBy: "agent"`, `audit_gap` |

A receipt signed under one version's domain **MUST** fail `verify_strict` under the other.

## 3. v1.2 Field Semantics

- `kind`: `"decision"` | `"observation"` | `"audit_gap"`
- `decisionRef`: `{ "seq": u64, "requestHash": "<hex64>" }` or `null`
- `decidedBy`: `"policy"` | `"human"` | `"protocol"` | `"agent"`
  - `kind == "observation"` **MUST** carry `decidedBy == "agent"` and `finalOutcome.outcome == "observed"`.
- `redaction`: `"hash-only"` default for observations and `audit_gap`.
- `gap` (present when `kind == "audit_gap"`): `{ "fromSeq": u64, "toSeq": u64, "lostCount": u64 }`.
