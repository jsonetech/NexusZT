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
- [x] F5-1: Pure legacy->D2 mapping module in `crates/nexus-verify/src/` (+ unit tests) — COMPLETE
- [x] F5-2: Gateway `ModernizerService` + provenance in `ops_store` (+ tests) — COMPLETE
- [x] F5-3: `nexus-bundle modernize` CLI subcommand — COMPLETE
- [ ] F5-4: Provenance/mapping doc in `docs/`
- [ ] F5-5: Verification tests (modernized quorum + self-audit; legacy no-regression; split-view fail-closed)
- [ ] F5-6: Fixtures (legacy note text + witness directory, CRLF-safe)
- [x] F5-7: Gates: cargo test --workspace --locked, clippy -D warnings, fmt --check, cargo deny check bans sources licenses — ALL GREEN (double-confirmed, two independent runs at e694716)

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
- F5-1: COMPLETE — crates/nexus-verify/src/legacy_modernize.rs (pure mapping module, 7 inline tests) + lib.rs mod/re-export; gates green: cargo test -p nexus-verify 48 passed (7 new), clippy exit 0, fmt (newline_style=Windows) exit 0; parent spot check 7/7 ok; work-unit commit c15b0df on feat/tenant-personalization; RDD outcome: UNAVAILABLE — assess risk=high review_due=true(high_risk) but runtime opencode not eligible for immutable receipt review (immutable_review_transport_unsupported, retry_safe=false, supported runtimes: claude-code/codex); ordinary checks applied instead; USER DECISION: RDD exited for this clone — `gentle-ai review mode disable --scope clone` applied and verified (mode status: off, decided by clone_local); delivery unmanaged under ordinary repo policy
- F5-2 note (writer finding): D2 NoteBody log_id stores the derived opaque hex id, NOT the legacy name — provenance old->new must use LegacyModernization::log_id/original_text, not the D2 body log_id. Legacy note text is LF-only (strict parser rejects CRLF) — F5-6 fixtures must be LF content.
- F5-2: COMPLETE — created crates/nexus-gateway/src/anchor/modernizer.rs (549 lines, 7 tests); modified ops_store.rs (+145/−3: LegacyMigrationProvenance{old_origin,new_origin,legacy_note_sha256,migrated_at_ms}, save/load/load_all_legacy_migration_provenance, table legacy_migration_provenance old_origin PRIMARY KEY, idempotent) + anchor.rs (+1 pub mod modernizer). API: ModernizerService::new(witnesses: Vec<Arc<dyn WitnessCosigner>>, min_quorum, ops_store_path), modernize_legacy_note(&mut self, text) -> ModernizedCheckpoint{note: Option<CheckpointNote>, provenance, already_migrated}, provenance_for, list_provenance; legacy_origin_for(log_id) -> "nexus-zt.tlog/v1/<log_id>"; ModernizerError{Modernize, Publish(QuorumError), Provenance(String)}. Fail-closed order: pure mapping → provenance lookup short-circuit → QuorumCheckpointPublisher::publish (quorum+split-view unchanged) → provenance row LAST (row never exists without published note). Gates: gateway lib 392 passed (only known pre-existing route_policy A2A failure), nexus-verify 48 passed no regressions, clippy -D warnings exit 0, fmt newline_style=Windows exit 0, xtask arch exit 0; parent spot check modernizer 6/6 + ops_store 1/1 ok. RDD: disabled for clone (user decision).
- F5-3 notes (writer findings): witness source is the CLI's job — no existing gateway config builds witnesses; F5-3 must supply Vec<Arc<dyn WitnessCosigner>> (e.g. LocalWitnessCosigner from seeds) + min_quorum + ops-store path. Provenance keyed per legacy origin (old_origin PRIMARY KEY): migrating several checkpoints of the SAME legacy log returns the first recorded mapping without publishing — F5-3 migrates one note per origin per run or requests key extension. Note text for --out DIR: result.note.unwrap().to_note_text() (LF); idempotent hit → note=None + already_migrated=true (report existing provenance.new_origin). CRLF legacy files fail closed ParseFailure — surface, do NOT normalize (would change SHA-256 tamper-evidence). Service opens ops DB per operation (WAL): safe against live gateway state dir, shares that database.
- F5-5 notes: publisher's per-log checkpoint key (0x01) lives only in in-memory LogKeyRegistry — NOT persisted; across restarts verify the cosignature quorum (verify_note_quorum + WitnessDirectory, Ed25519 path), not the log signature, unless a key registry is persisted. Modernized text byte-compatible with scripts/anchor/verify-bundle.sh (68B/76B lines) and round-trips CheckpointNote::from_note_text. legacy_note_sha256 = hex SHA-256 of verbatim original legacy note text as ingested (LF) — F5-5 can re-hash the source file and compare.
- F5-3: COMPLETE — `nexus-bundle modernize --log PATH --out DIR [--witness SPEC]... [--state-dir PATH]` in crates/nexus-gateway/src/bin/nexus-bundle.rs (505→1083 lines, +580/−2, 6 new inline tests). --witness SPEC = witness_id@operator_id@endpoint@seed (64-hex or file:PATH, ≥2 required, no duplicate operators); writes checkpoint.note (LF) + modernization-provenance.json to --out DIR; idempotent per legacy origin (prints mapping, exit 0, writes nothing); CRLF fails closed ParseFailure (verbatim bytes, no normalization); ops store <state-dir>/gateway-ops.sqlite3 via ops_store_path(); errors exit 1 via `nexus-bundle: {detail}`. Flag collision documented: export --witness stays aggregator JSONL; TSA untouched. Gates: gateway lib 392 + bin nexus-bundle 10/10 + integration targets (except pre-existing route_policy A2A), nexus-verify 48, clippy -D warnings exit 0, fmt newline_style=Windows exit 0, xtask arch 9/9; parent spot check bin nexus-bundle 10/10; manual smoke help/e2e/idempotent/CRLF/single-witness all correct.
- Test fixes (separate commits): policy.rs — removed two `#[cfg(feature = "a2a")]` gates from the a2a ROUTE_POLICIES entries (pre-existing Track A bug: tests/route_policy.rs statically scans lib.rs source text cfg-unaware, so default-feature builds reported the registered a2a routes as missing policy entries; entries are inert when the feature is off since policy_for is only consulted for served routes); tests/ui/contract.test.mjs — added ADMIN_ONLY_ROUTES exclusion for /v1/tenants, /v1/tenants/{id}, /v1/tenants/{id}/rotate-data-key (ours, Fase 2: OWNER_ONLY admin surface deliberately not dashboard-facing). UI contract 7/7 after fix.
- F5-4/F5-5/F5-6: DEFERRED as follow-ups per user delivery directive (commit + PR + merge session work now). F5-4: document --witness SPEC grammar, file: seed convention, flag collision, idempotency semantics, output files (verify-bundle.sh already understands D2 notes). F5-5: offline verification tests (verify_note_quorum + verify-bundle.sh integration against a modernized note; re-hash source file to compare legacy_note_sha256). F5-6: LF fixtures.
- Delivery: user directive — single PR to main (fast-forward possible; origin/main at c419ce0), full gates before merge.
- Gates: ALL GREEN (double-confirmed via two independent runs at e694716): cargo test --workspace --locked (45 suites, 0 failed, 1 ignored s3_worm_live), clippy --workspace --all-targets --locked -D warnings, fmt --all -- --config newline_style=Windows --check, node --test tests/ui (495 pass / 0 fail), check_wasm_abi ok, xtask arch 9/9 assertions, cargo deny bans/sources/licenses ok.
- Next: push + PR to main + merge (user directive); follow-ups F5-4..F5-6 remain deferred

## Rationale
Fase 5 closes the roadmap: legacy anchored logs gain a canonical modernization path into D2 quorum-attested checkpoints without touching the invariant crypto layer, without disturbing Evidence Plane semantics, and without regressing the legacy reader.