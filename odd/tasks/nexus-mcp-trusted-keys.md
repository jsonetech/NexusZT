# ODD Feature Doc: nexus-mcp trusted keys

## Objective
Fix nexus-mcp `verify_attestation` and `verify_checkpoint` so verification is fail-closed with respect to server-configured trust keys/policy, instead of trusting the key/policy that arrives inside the request.

## Problem
- `verify_attestation` calls `nexus_acp::verify_receipt_strict`, which verifies the signature against the public key *embedded in the receipt itself*. Anyone can mint a receipt with their own key and it passes as `valid: true`. No authenticity check against server-trusted keys.
- `verify_checkpoint` accepts a `VerifyPolicy` JSON from the caller. A caller can supply a permissive policy (trust all algorithms, min_signatures=1) and get an `Accept` verdict. The policy must come from the server.
- Without trusted keys configured: `integrity_ok: true`, `authenticity: "unverified"`.

## Why
MCP tools are consumed by AI models that read `valid: true` and conclude "authenticated approval". This is a critical gap: a forged receipt passes as authentic. The fix makes trust explicit via server-configured keys/policy.

## Scope (authorized)
- `crates/nexus-mcp/src/verify.rs` — add `integrity_ok` + `authenticity` to `AttestationVerdict`; modify `verify_attestation` to accept trusted keys; modify `verify_checkpoint` to accept `&VerifyPolicy`
- `crates/nexus-mcp/src/lib.rs` — add `trusted_keys: Vec<[u8; 32]>` and `trusted_policy: Option<VerifyPolicy>` to `NexusMcp`; wire into handlers
- `crates/nexus-mcp/src/main.rs` — add `--trusted-key HEX` (repeatable) and `--trusted-policy PATH` CLI args
- Tests: negative tests (forged key, no trusted keys, missing trusted policy)

## Out of scope
- Loading keys from disk/env file (CLI args only for now)
- `verify_inclusion`, `verify_consistency`, `get_evidence_correlation_check` (no key/policy trust issue)
- NexusZT gateway integration; ZeroTrust MCP server (separate issue)

## Constraints
- `#![forbid(unsafe_code)]` must remain
- `deny(missing_docs)` — all new public items need docs
- CRLF checkout: `cargo fmt -p nexus-mcp -- --config newline_style=Windows` (never plain `cargo fmt`)
- No new dependencies
- No AI attribution in commits

## Acceptance criteria
1. `verify_attestation` with no trusted keys: `integrity_ok: true`, `authenticity: "unverified"` (signature structurally valid, not authenticated)
2. `verify_attestation` with trusted keys matching receipt key: `authenticity: "verified"`
3. `verify_attestation` with trusted keys NOT matching: `authenticity: "unverified"` (key rejected)
4. `verify_attestation` with tampered signature: `integrity_ok: false`, `valid: false`
5. `verify_checkpoint` with no trusted policy configured: error (cannot verify without server policy)
6. `verify_checkpoint` with trusted policy: uses server policy, ignores caller policy
7. All gates green: `cargo test -p nexus-mcp`, `cargo clippy -p nexus-mcp --all-targets --locked -- -D warnings`, `cargo fmt -p nexus-mcp -- --config newline_style=Windows --check`

## Checks
- `cargo test -p nexus-mcp --locked`
- `cargo clippy -p nexus-mcp --all-targets --locked -- -D warnings`
- `cargo fmt -p nexus-mcp -- --config newline_style=Windows --check`

## Delivery
Ask-on-risk, ~150 lines, single PR. Conventional Commit, no AI attribution.

## Progress
- [x] NexusMcp gains `trusted_keys` + `trusted_policy` fields
- [x] `AttestationVerdict` gains `integrity_ok` + `authenticity`
- [x] `verify_attestation` checks receipt key against trusted keys
- [x] `verify_checkpoint` uses server-side trusted policy
- [x] CLI args `--trusted-key` / `--trusted-policy` in main.rs
- [x] Negative tests pass (forged key rejected, missing policy errors)
- [x] Gates green (27 passed, 0 failed; clippy clean; fmt clean)

## Rationale
Server-configured trust is the only sound model for an MCP verification service: the tool must not trust keys or policies supplied by the very party being verified.