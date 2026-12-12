# Feature: TS purge + additive rune globe

## Objective
1. Delete all dead TypeScript under `ui/app/**` and any file not used by the served UI.
2. Make rune (`crates/nexus-rune-ui`) able to render an interactive globe imported from the
   reference sites' inspiration (site-4 global-ops globe), extracting potential features and
   business logic from `research/web-inspiration/site-1..6.md`.
3. The current visual design of the served UI (`ui/index.html`/`app.js`/`styles.css`) stays
   EXACTLY as implemented. Everything added is ADDITIVE.

## Constraints
- Additive only: no edits to existing served-UI files, no edits to existing rune HUD
  `view`/`gfx.rs`. New code lives in new modules / new public functions.
- Keep every file `crates/nexus-gateway/src/routes/ui.rs` includes via
  `include_str!`/`include_bytes!` (tracked CSS under `ui/app/core/design-system/**`,
  fonts, textures, PNGs, wasm). Deleting one breaks fresh-clone builds.
- Backup untracked TS to a ZIP OUTSIDE the repo before deleting (untracked deletion is
  irreversible). Repo tree ends clean regardless.
- No AI attribution in commits. Conventional commits, English.

## Audit (done before writing)
- Tracked under `ui/app/`: only 9 CSS files, all embedded by `ui.rs` -> KEEP.
- Untracked under `ui/app/`: 316 files (the broken TS port) -> backup + delete.
- All other tracked `ui/` files are in the `ui.rs` include list -> keep.

## Tasks
- [x] P1 Backup ZIP of untracked `ui/app/**` outside repo; delete untracked TS; tracked CSS untouched — backup `ui-app-ts-backup-2026-12-12.zip` (1,551,677 B) in `%LOCALAPPDATA%\Temp\opencode`; `git clean -fd ui/app` after dry-run; `ui/app` now holds only the 9 tracked CSS files embedded by `routes/ui.rs`
- [x] P2 Verify: `git status`, `cargo check --workspace` still green after purge — `cargo check --workspace` Finished OK; status showed only this doc + `research/` untracked
- [x] G1 Land data: Natural Earth 110m -> sampled (lat, lon) point set generated to a Rust consts file in nexus-rune-ui — `world-atlas@2/land-110m.json` TopoJSON delta-decoded + even-odd point-in-polygon sampled (1.6° grid) to `LAND_POINTS` (4,719 pts) in `crates/nexus-rune-ui/src/land_data.rs`; sanity scan PASS (NYC/Sydney/Madrid/Sahara present, mid-Pacific/mid-Atlantic absent)
- [x] G2 `src/globe.rs`: orthographic rotation/projection, land points, hub markers + great-circle arcs, site-4 globe palette adapted to current dark UI tokens — `project()` + `build_globe_shape()` (one `Shape`: sea disc, graticule, depth-dimmed land dots via single `triangles` op, slerp arcs, hub dot+ring); 10 illustrative hubs / 6 arcs, honestly labeled
- [x] G3 Additive wiring: new `globe_view`/`globe_spec` in rune-ui (existing HUD spec/view byte-untouched) — only additive lines in `lib.rs` (`pub mod globe; pub mod land_data;` + re-export); `gfx.rs` untouched; header reads "STATIC VIEW" (spin/drag = backlog, no fake animation)
- [x] G4 Verify: `cargo check` + `cargo test` in crates/nexus-rune-ui; `cargo check --workspace` — crate: 5/5 tests pass (4 new globe tests + existing a11y-tree test); workspace check exit 0
- [x] B-backlog (document only, do not build this round): candidate additive features from site analyses — documented below (B1 built here; B2-B6 backlog)

## Backlog candidates extracted from the six site analyses (additive, ranked)
- B1 (site-4): globe hubs/arcs/alerts feed -> rune ops globe (THIS feature)
- B2 (site-2): device matrix asset x line with status counts -> rune ops panel pattern
- B3 (site-3): density heatmap calendar + click-to-inspect day -> activity heat strip
- B4 (site-1): queueing sim verdict line ("Bottleneck: X at N%") -> honest load verdict copy pattern
- B5 (site-5): field inference + capped sortable detail table -> data preview pattern
- B6 (site-6): two-column reader+stage with step scrubber -> docs/spec viewer pattern

## Checks
- `git status --porcelain` after purge (only intended exclusions remain)
- `cargo check --workspace`
- `cargo test` inside `crates/nexus-rune-ui` (includes existing a11y-tree test + new projection test)

## Route
Inline execution in parent session. Delegated writer unavailable in practice: four subagent
deaths this session from free-profile quota/output limits (documented in session history);
inline bounded steps with verification after each, same fallback already used successfully
for the DevTools analyses and the kill-switch fix.

## Status
- P1 DONE, P2 DONE, G1 DONE, G2 DONE, G3 DONE, G4 DONE (evidence per task above).
- Ship: branch `feat/rune-globe-ts-purge` from `main`; commits `docs(odd): ...` (this doc) + `feat(rune-ui): add additive orthographic globe panel` (globe.rs, land_data.rs, lib.rs mod lines). The purge itself touched only untracked files, so it has no commit. `research/` stays untracked (excluded).

## Shipped
- PR #12 squash-merged to `main` as `ae7f8c3` (2026-12-12), feature branch deleted local+remote. Merge explicitly authorized by the user after PR creation.
- Backlog B2–B6 + globe spin/drag remain open candidates; nothing else was built this round.
