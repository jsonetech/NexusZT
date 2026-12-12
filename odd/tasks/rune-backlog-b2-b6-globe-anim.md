# Rune Backlog B2–B6 + Globe Animation

## Objective
Finish every remaining item from the web-inspiration backlog extracted in
`research/web-inspiration/site-1..6.md`, plus real interactive animation on
the additive rune globe panel shipped in PR #12: device matrix (site-2),
heatmap calendar (site-3), bottleneck verdict line (site-1), field inference
+ detail table (site-5), reader+stage (site-6), and globe spin/drag/zoom.

## Constraints
- Everything additive: served UI (`ui/index.html`, `ui/app.js`, `ui/styles.css`),
  the rune HUD view/spec, and `gfx.rs` stay byte-untouched. Only the globe
  module's own code changes (its header text and shape-builder signature are
  ours to evolve).
- Sample data stays honestly labeled (ILLUSTRATIVE). No fabricated live data,
  no fake animation: canvas updates only when rotation/zoom state changes
  (drag, wheel, pinch, rotate gesture) via `LiveRev` + `tx.live_only()`.
- No new dependencies. Pure logic helpers unit-tested; each panel mirrors the
  HUD test pattern (Runtime a11y smoke).
- `research/**` stays untracked and out of every commit.

## Tasks
- [x] A1 Globe animation: `canvas_with_live` + `LiveRev`, `on_drag` rotate,
  `on_wheel` zoom/pan, `on_magnify` pinch zoom, `on_rotate` twist → lon.
  Pure helpers `drag_rotate` / `apply_zoom` / `apply_wheel` unit-tested
  (signs, ±80° lat clamp, lon wrap, zoom clamp 0.5..3.0, non-finite guard).
  Auto-spin: no verified frame hook on `AppSpec` — stays documented backlog
  (never faked with threads). Runtime two-finger pinch test asserts zoom up.
- [x] B2 `ops_matrix.rs`: assets M-101..M-132, 4 lines × 8, statuses
  Running 27 / Watch 2 / Alert 1 / Offline 2 with counts, overdue-first
  sample work orders. Labeled ILLUSTRATIVE SAMPLE.
- [x] B3 `heatmap.rs`: deterministic seeded (LCG) 52×7 calendar, site-3 heat
  ladder in oklch, hover-inspect readout via `on_pointer_move_local`.
- [x] B4 `verdict.rs`: pure `verdict_line(...)` with site-1 branch logic
  (warmup <15min / util >0.86 bottleneck / queue>=3 variability / clear) +
  panel with sample pipeline (Review at 98%). All 4 branches unit-tested.
- [x] B5 `datapreview.rs`: `infer_fields(...)` (Number/Date/Category/Text) +
  built-in deterministic 316-row sample dataset + capped table
  ("SHOWING 8 / 316 ROWS"). Sorting: no verified press handler → backlog.
- [x] B6 `reader.rs`: two-column reader+stage panel; step advanced via
  `on_step` keyboard (clamped `advance()`), progress bar, current step
  highlighted.
- [x] V Verify: `cargo check` in `crates/nexus-rune-ui` exit 0;
  `cargo test` 30/30 passed (incl. pre-existing HUD a11y test);
  `cargo check --workspace` exit 0. One test-bug fixed (drag_rotate clamp
  expectation), code was correct.
- [x] Ship: branch `feat/rune-backlog-b2-b6-globe-anim`, conventional commits
  (explicit pathspecs), PR via `gh`, merge asked via question tool
  ("Mergear ahora").

## Route
Inline in parent (delegated subagents exhausted free quota this session;
ODD documented fallback). One writer = parent, per-step verification.

## Checks
- `cargo check` in `crates/nexus-rune-ui` — expect Finished, exit 0.
- `cargo test` in `crates/nexus-rune-ui` — expect all pass.
- `cargo check --workspace` — expect exit 0.
- `git status --porcelain` — only intended paths; no `target/**`, no `research/**`.

## Status
- Branch `feat/rune-backlog-b2-b6-globe-anim` created from `main` (d642299).
- Rune gesture/live APIs verified in the cargo checkout (see implementation notes).
- A1, B2–B6, V complete and verified (30/30 crate tests, workspace check exit 0).
  HUD view/spec and `gfx.rs` byte-untouched; served UI untouched.
- Remaining: Ship (commits + PR; merge asked via question tool).
- Backlog (honest, documented): globe auto-spin (no verified frame hook),
  data-preview column sorting (no verified press handler), matrix asset
  click-through (no verified press handler).

## Shipped
- PR #13 merged (squash `e2632a1`): "feat(rune-ui): B2-B6 panels +
  interactive globe animation". Commits on branch: `410c833` docs(odd),
  `46ac160` globe animation, `63ce81d` B2-B6 panels. Branch deleted.
- Close-out: this doc update committed direct on `main` and pushed.
- Backlog carried forward (documented, not faked): globe auto-spin,
  data-preview sorting, matrix click-through — all blocked on unverified
  rune API surface (frame hook / press handler), verified in the cargo checkout.
