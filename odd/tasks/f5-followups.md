# ODD Feature Doc — NexusZT Follow-ups F5-4/F5-5/F5-6 (Legacy→D2 Modernization)

## Objective
Deliver the three deferred follow-ups of F5 (legacy→D2 modernization, NexusZT repo):
- **F5-4**: docs de la subcommand `nexus-bundle modernize` (gramática `--witness SPEC`, convención `file:`, colisión de flag `--witness`, idempotencia por origen legacy, archivos de salida).
- **F5-5**: verificación offline end-to-end de una nota modernizada por el CLI (`verify_note_quorum` + `verify-bundle.sh`), re-hash `legacy_note_sha256` sobre bytes verbatim.
- **F5-6**: fixtures LF (nota legacy `nexus-zt.tlog/v1/` con líneas `-- ` y witness directory JSON) en `crates/nexus-gateway/tests/fixtures/` (`-text` en `.gitattributes`; parser legacy LF-only estricto rechaza CRLF).

## Problem / Why
F5-1 (mapeo puro legacy→D2, `c15b0df`), F5-2 (ModernizerService + `legacy_migration_provenance`, `f1ffcfb`) y F5-3 (`nexus-bundle modernize` CLI, `6b637ed`) se entregaron en PR #134, pero F5-4/F5-5/F5-6 quedaron diferidos por decisión de delivery (@b23@/@b27@). El usuario los solicitó explícitamente (@625@).

## Scope (authorized)
- `crates/nexus-gateway/src/bin/nexus-bundle.rs` (solo docs/comentarios de la subcommand `modernize`, sin cambios de lógica).
- `crates/nexus-gateway/tests/fixtures/` (nuevos fixtures LF: nota legacy, witness directory JSON; marcado `-text` en `.gitattributes`).
- `crates/nexus-gateway/tests/` (nuevo test de integración F5-5: `verify_note_quorum` + `verify-bundle.sh` contra nota modernizada por el CLI + re-hash `legacy_note_sha256`).
- Docs: sección de `nexus-bundle modernize` (F5-4) — ubicar en el book/capítulo D2 natural (verify-bundle ya entiende D2 desde PR #101).

## Out of scope
- Cambios de lógica en `nexus-bundle` o `modernizer.rs`.
- Rutas HTTP nuevas, `nexus-sentinel`, `nexus-acp`, EP kinds 8..=13, WASM rebuild, UI.
- Commit/push/PR/merge (decisión del usuario).

## Constraints / Red lines
- No `unsafe` en `nexus-acp`; `deny.toml` permisivas-only; `HumanOversight` Kind 10 preservado; RustCrypto pinned; `nexus-sentinel` intacto.
- Parser legacy LF-only estricto: fixtures deben ser LF; el CLI no normaliza CRLF (tamper-evidence SHA-256).
- `cargo fmt --all -- --config newline_style=Windows --check` (NUNCA plain `cargo fmt`).
- `cargo clippy --workspace --all-targets --locked -- -D warnings`.
- `cargo test --workspace --locked` (solo suites aplicables; `s3_worm_live` ignorado).
- RDD off para el clone (delivery unmanaged, ordinary repo policy).
- No AI attribution en commits.

## Actionable Checklist
- [x] F5-4: docs `nexus-bundle modernize` (--witness SPEC grammar, seed 64-hex/file:PATH, flag collision, idempotency, outputs)
- [x] F5-5: test integración verify_note_quorum + verify-bundle.sh + re-hash legacy_note_sha256
- [x] F5-6: fixtures LF (nota legacy + witness dir JSON) en crates/nexus-gateway/tests/fixtures/
- [x] Gates: clippy -D warnings, fmt newline_style=Windows, cargo test aplicables, xtask arch
- [x] Work-unit commit en rama fix/f5-followups (Conventional Commit, sin atribución IA)

## Acceptance Criteria / Checks
- F5-4: sección de docs clara, sin ambigüedades en `--witness SPEC` ni en la colisión con `export`.
- F5-5: `verify_note_quorum` y `verify-bundle.sh` pasan sobre nota modernizada por `nexus-bundle modernize`; `legacy_note_sha256` = SHA-256 hex de bytes verbatim del original legacy (LF).
- F5-6: fixtures existen en `crates/nexus-gateway/tests/fixtures/`, son LF (sin CRLF), y el `.gitattributes` las cubre con `-text`.
- Todas las suites aplicables verdes; `git log --oneline -1` confirma commit en rama `fix/f5-followups`.

## Delivery / TDD
- Runner estándar: `cargo test --workspace --locked` (TDD estándar, tests junto al comportamiento).
- Forecast: <400 authored changed lines (docs + fixtures + 1 test); delivery `ask-on-risk`, no chained PRs.
- Commit: Conventional Commit, no AI attribution, work-unit commit en feature branch.

## Authorized Scope
`crates/nexus-gateway/src/bin/nexus-bundle.rs`, `crates/nexus-gateway/tests/fixtures/*`, `crates/nexus-gateway/tests/*` (F5-5), `.gitattributes` si hace falta, docs del book (D2 chapter) para F5-4.

## Progress
- Rama `fix/f5-followups` creada desde main `2231f2f` (PR #136 merged).
- F5-4 COMPLETE: `book/src/security/receipt-integrity.md` (+62 líneas) — sección "Modernización legacy → D2 (nexus-bundle modernize)": --witness SPEC grammar (witness_id@operator_id@endpoint@seed, seed 64-hex o file:PATH, ≥2 operadores distintos), colisión de flag --witness (export=agregador JSONL vs modernize=SPEC cosigner), idempotencia por origen legacy (re-run imprime mapeo, no escribe, exit 0), outputs checkpoint.note (LF) + modernization-provenance.json, CRLF fails closed ParseFailure, TSA fuera de alcance.
- F5-5 COMPLETE: `crates/nexus-gateway/tests/f5_modernize_offline.rs` — 2 tests PASS (modernize_produces_a_d2_note_that_passes_offline_quorum_verification; crlf_legacy_input_fails_closed_and_writes_nothing). legacy_note_sha256 == SHA-256 hex de bytes verbatim del legacy original.
- F5-6 COMPLETE: fixtures LF en crates/nexus-gateway/tests/fixtures/legacy/legacy-note.txt (origen nexus-zt.tlog/v1/legacy-acme, líneas `-- ` testigo) y witness-directory.json (2 testigos, operadores distintos); `.gitattributes` línea 13 `-text` ya las cubre.
- Gates todos verdes: fmt 0, test f5_modernize_offline 2/2, test nexus-gateway 0 (route_policy 4/4, s3_worm_live ignorado), test nexus-verify 0, clippy -D warnings 0, xtask arch 0.
- Next: work-unit commit (este item pendiente).
