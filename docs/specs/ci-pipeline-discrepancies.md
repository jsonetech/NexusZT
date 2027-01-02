# CI pipeline discrepancy resolution (Bloque 1 / T1.3)

Authoritative source: `docs/spec/NexusZT Enfoque API y Adopción.md` (12,555 lines).
Line numbers below are 1-based lines in that spec.

## Resolution chosen

**Correct the reporting/documentation to match the authoritative declarations.** No 15th phase was added, because the spec does not define one. The staged `tools/ci/phases.py`, `tools/ci/pipeline.py`, `tools/ci/doctor.py`, `justfile`, and `Makefile` remain unmaterialized except for the regression test described below; their declared logic is already internally consistent.

## Discrepancy 1 — 14 declared phases vs "15 phases" prose

- Authoritative declaration: `tools/ci/phases.py` (spec L11901–L12054) contains exactly 14 `Phase(...)` calls, spec L11949–L12044:
  `arch-af`, `contracts`, `invariants-core`, `invariants-mandate`, `export-merkle`, `adapters`, `e2e-doubles`, `kani`, `loom`, `oracle`, `d2wire`, `synthetic`, `verify-seven`, `real-wiring`. `BY_ID` at spec L12053 therefore has 14 keys, and `doctor.py` prints `{len(ready)}/{len(PHASES)}` (spec L12408), i.e. out of 14.
- Inconsistent prose: spec L12486 (`"✗ 15 fase(s) no ejecutada(s)"`), L12488 (`RESUMEN ... MISSING=9 BLOCKED=4 SKIP=2` → 15), L12539 (`"9 de 15 fases reportarán MISSING hoy"`), and L12555 (`"los 15 pasos que faltan"`).
- Corrected reporting: **14 declared phases**; the sample summary in L12488 must sum to 14 (e.g. `MISSING=9 BLOCKED=3 SKIP=2`, or another split totaling 14), and L12486/L12539/L12555 must say 14. No additional `Phase(...)` exists or is defined anywhere in the spec's `justfile` (L11800–L11895), `Makefile` (L12433–L12447), or `CLAIMS` table (L11912–L11929).

## Discrepancy 2 — Kani/loom `BLOCKED` vs `SKIP` precedence

- Authoritative rule: `tools/ci/pipeline.py::run_phase` (spec L12116–L12136) evaluates in strict order:
  1. `needs` → `BLOCKED` (L12120–L12122),
  2. `requires_files` → `MISSING` (L12124–L12128),
  3. `requires_tools` → `SKIP` (L12130–L12133),
  4. `deferred` → `DEFERRED` (L12135–L12136).
- `kani` and `loom` both declare `needs=["invariants-core"]` and `optional=True` (spec L11995–L12008). Because `invariants-core` needs `arch-af` PASS (L11961–L11965), when `arch-af` is `MISSING` both `kani` and `loom` report **`BLOCKED`**, never `SKIP`, even when `cargo-kani` is absent. They report `SKIP` only after `invariants-core` is `PASS`, their required test files exist, and `cargo-kani` / loom toolchain is missing.
- Inconsistent reporting: sample output L12467–L12468 shows `kani ... SKIP / toolchain ausente: cargo-kani` while `invariants-core` is `BLOCKED` (L12464–L12465). Note `doctor.py` (spec L12391–L12410) is a separate diagnostic that reports missing files/tools (`blocked` list) without the `BLOCKED` dependency state; it must not be read as pipeline precedence.
- Corrected reporting: with `arch-af` `MISSING`, `kani` and `loom` are `BLOCKED` (`requiere PASS en: invariants-core`). Spec L12543 (`optional=True`, absence does not block L1) remains accurate for the `SKIP` case once dependencies pass.

## Regression test

`tools/ci/test_discrepancies.py` (stdlib only) extracts `phases.py` and `pipeline.py` from the source spec, asserts exactly 14 `Phase(...)` calls / 14 `BY_ID` entries with the expected IDs, and calls the extracted `run_phase` to assert `BLOCKED` wins over `SKIP` (and `MISSING`) when `needs` is unmet, and `SKIP` occurs only when `needs` is `PASS`, files exist, and toolchain is absent.
