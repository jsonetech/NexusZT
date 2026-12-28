# Feature: Fase 5 - Legacy Anchor Modernization (LegacyAnchorModernizer)

## Objective
Complete Fase 5 of the NexusZT roadmap: modernize legacy `nexus-zt.tlog/v1/` transparency-log checkpoints into D2 `nexus-zt.log/` checkpoint notes. Re-anchor a legacy log's current checkpoint via the existing DoubleSigner + witness quorum (>=2 distinct operators) + optional TSA RFC 3161, record old-origin-to-new-origin provenance, and preserve fail-closed semantics. Legacy notes must keep parsing and keep failing quorum as `LegacyNotWitnessed`/COHERENT (no regression).

## Problem
Legacy notes (origin `nexus-zt.tlog/v1/`, bare `-- ` Ed25519 cosig lines, no key id/timestamp, no log signature) are reader-only: `CheckpointNote::is_legacy` caps the verdict at COHERENT with `QuorumFailure::LegacyNotWitnessed`, and ZeroTrust rejects them with exit 17. There is no migration, re-anchor, or import tooling anywhere (`nexus-bundle` is export-only; `verify-bundle.sh` verifies both origins read-only). Operators with legacy anchored logs have no path to modern D2 quorum-attested checkpoints while preserving verifiable history.

## Why
Roadmap phase F5 ("modernizacion legacy"), mapping the "chop shop / pimp my ride" approach: modernize existing infrastructure into the D2 quorum model without discarding history. Re-anchoring through the canonical publisher path (no new crypto) keeps the invariant layer untouched.

## Scope
**In scope:**
1. F5-1: Pure migration mapping module in `nexus-verify` (legacy `(log_id, tree_size, root)` -> D2 `NoteBody` via `new_opaque_from_log`; no I/O, no crypto, fail-closed on malformed legacy bodies; old note text preserved verbatim for history)
2. F5-2: Gateway `ModernizerService` reusing `QuorumCheckpointPublisher::publish_at` (per-log DoubleSigner key, >=2 distinct-operator cosigs) + optional TSA; writes modernized `checkpoint.note` + provenance record (old origin <-> new origin) in `ops_store`
3. F5-3: CLI exposure: `nexus-bundle modernize --log PATH --out DIR` subcommand (operator tooling; `nexus-sentinel` untouched; no new gateway routes)
4. F5-4: Provenance/mapping doc in `docs/` (origin rewrite rule via `opaque_log_id`, key_id derivation, verdict migration COHERENT->WITNESSED only via new quorum, exit-17 legacy behavior preserved)
5. F5-5: Verification tests (modernized note passes `verify_cosignatures_with_mldsa` + `verify_receipt_self_audit`; old legacy notes still parse via `from_note_text` and still yield `LegacyNotWitnessed`/COHERENT; split-view on re-anchor fails closed)
6. F5-6: Fixtures: legacy note text + witness-directory fixtures under `crates/nexus-gateway/tests/fixtures/` (CRLF-safe: fixtures dir is `-text`)
7. F5-7: Gates (fmt/clippy/test workspace, cargo deny)

**Out of scope:**
- `nexus-acp` changes (red line: no crypto rewrite; RustCrypto pinned der 0.7/spki 0.7/x509-cert 0.2 + cms 0.2)
- Evidence Plane kinds 8..=13 / HumanOversight Kind 10 (untouched)
- WASM rebuild (change is additive, no ABI surface change)
- UI changes, new gateway HTTP routes, `nexus-sentinel` changes

## Constraints
- `nexus-verify` stays dependency-light/pure (the WASM verifier shares it): migration module is I/O-free
- No `unsafe`; `deny.toml` permissive licenses only; toolchain pinned 1.100.1, edition 2021
- Formatting: `cargo fmt --all -- --config newline_style=Windows --check` (CRLF checkout)
- Fail-closed everywhere: malformed legacy body -> error; split-view -> refuse; missing quorum -> refuse
- SPDX headers required only in nexus-acp/nexus-acp-wire/nexus-acp-nexus (untouched crates)

## Actionable Checklist (stable task IDs)
- [ ] F5-1: Pure legacy->D2 mapping module in `crates/nexus-verify/src/` (+ unit tests)
- [ ] F5-2: Gateway `ModernizerService` + provenance in `ops_store` (+ tests)
- [ ] F5-3: `nexus-bundle modernize` CLI subcommand
- [ ] F5-4: Provenance/mapping doc in `docs/`
- [ ] F5-5: Verification tests (modernized quorum + self-audit; legacy no-regression; split-view fail-closed)
- [ ] F5-6: Fixtures (legacy note text + witness directory, CRLF-safe)
- [ ] F5-7: Gates: cargo test --workspace --locked, clippy -D warnings, fmt --check, cargo deny check bans sources licenses

## Acceptance Criteria
- A modernized note passes `verify_cosignatures_with_mldsa` quorum (>=2 distinct operators) and `verify_receipt_self_audit`
- Old legacy notes still parse (`from_note_text`) and still yield `LegacyNotWitnessed`/COHERENT cap (exit-17 behavior preserved)
- Re-anchor with conflicting seen-root (split-view) fails closed
- All gates pass with no new regressions (pre-existing: route_policy A2A routes, UI contract test)

## Applicable Checks
- cargo test -p nexus-verify --locked
- cargo test -p nexus-gateway --locked
- cargo test --workspace --locked
- cargo clippy --workspace --all-targets --locked -- -D warnings
- cargo fmt --all -- --config newline_style=Windows --check
- cargo deny check bans sources licenses

## TDD
- Mode: standard (tests alongside behavior)
- Source: project convention (no strict_tdd record for this project)
- Runner: `cargo test --workspace --locked`

## Delivery
- Strategy: `ask-on-risk` (default). Forecast: ~600-800 authored changed lines across the feature (exceeds the ~400-line heuristic); PR shape (single vs chained, chain strategy) to be resolved at delivery time as the user's decision under ordinary repository policy.
- Work-unit commits on branch `feat/tenant-personalization`, Conventional Commits, no AI attribution.

## Authorized Scope
crates/nexus-verify/src/**, crates/nexus-gateway/src/anchor/**, crates/nexus-gateway/src/bin/nexus-bundle.rs, crates/nexus-gateway/src/ops_store.rs, crates/nexus-gateway/tests/**, docs/**, odd/tasks/fase5-modernizacion-legacy.md

## Progress
- Created: feature document (this file)
- Route per task: delegated (writer sub-agents) per Mandatory Delegation Triggers (multi-file writes)
- F5-1: COMPLETE — crates/nexus-verify/src/legacy_modernize.rs (pure mapping module, 7 inline tests) + lib.rs mod/re-export; gates green: cargo test -p nexus-verify 48 passed (7 new), clippy exit 0, fmt (newline_style=Windows) exit 0; parent spot check 7/7 ok; work-unit commit on feat/tenant-personalization; RDD: on (default), assessment recorded after commit
- F5-2 note (writer finding): D2 NoteBody log_id stores the derived opaque hex id, NOT the legacy name — provenance old->new must use LegacyModernization::log_id/original_text, not the D2 body log_id. Legacy note text is LF-only (strict parser rejects CRLF) — F5-6 fixtures must be LF content.
- Next: F5-2

## Rationale
Fase 5 closes the roadmap: legacy anchored logs gain a canonical modernization path into D2 quorum-attested checkpoints without touching the invariant crypto layer, without disturbing Evidence Plane semantics, and without regressing the legacy reader.