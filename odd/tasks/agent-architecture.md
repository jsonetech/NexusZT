# Agent architecture diagram (site-6 Figure 1 adaptation)

## Objective
Replicate the graphic function "The Complete Architecture" (site-6, Paper
Studio #reader, Figure 1) inside the app as a new additive rune panel
(`agentarch.rs`): a two-stack architecture diagram of the agent pipeline
where ALL decisions and operations of each agent are represented in the
same graphic form — left stack = agents with their operations, right
stack = per-agent decisions, cross arrows carry the task packet, and the
packet reports its state ("shape") at every stop, exactly like the
transformer packet in Figure 1.

## Source structure (extracted live via Chrome DevTools, 2026-12-12)
SVG figure 720×659: left stack "ENCODER × 6" (offset-rect layer blocks,
bottom-up: Inputs → Input Embedding → +Positional Encoding → Multi-Head
Attention → Add & Norm → Feed Forward → Add & Norm), right stack
"DECODER × 6" (Outputs → Output Embedding → +Positional → Masked
Multi-Head Attention → Add & Norm → Multi-Head Attention → Add & Norm →
Feed Forward → Add & Norm → Linear → Softmax → Output Probabilities),
one big cross arrow labelled "K, V", vertical residual arrows with "+"
circles, controls (Run flow / Step → / Stack depth N), and a right rail:
"Packet at this stage" card with counter `7/15`, component name, shape
(`m × 512`), description, plus a "Base model summary" card.

## Adaptation mapping (Transformer → nexus agents)
- Encoder stack → AGENTS stack ×5 (Planning, Research, Coding, Review,
  Delivery), bottom-up flow like the figure.
- Each agent block lists its OPERATIONS (2 chips per agent).
- Decoder stack → DECISIONS stack ×5, row-aligned with agents; each block
  shows that agent's DECISION for the current packet.
- Cross arrow "K, V" → per-row handoff arrow labelled by what the packet
  carries (PLAN / CONTEXT / PATCH / VERDICT / PR).
- Packet → one task (#4471) travelling stage by stage; 2 stops per stage
  (ARRIVE, DECIDE) = 10 stops. Right-rail packet card mirrors the site:
  "PACKET AT THIS STOP", counter `n/10`, component, shape string,
  description. Plus a "PIPELINE SUMMARY" card (site's model-summary analog).
- Stepping via `on_step` (arrow keys), same verified pattern as reader.rs.
  No press/click handler was verified in the rune API, so no fake buttons;
  auto "Run flow" stays documented backlog (no verified frame hook).

## Constraints
- Additive only: new module + additive lib.rs lines. Served UI design,
  rune HUD, globe, B2–B6 panels byte-untouched.
- Honest sample data, labelled "ILLUSTRATIVE SAMPLE" (decisions/ops are
  representative, not live agent telemetry).
- `rune::Shape` has no text API (verified by grep in the checkout), so
  blocks are real `El` text els; canvas is used only for arrows + packet
  dot. The figure's offset-rect ×N stack effect is canvas-only; blocks use
  accent borders for the current stop instead (documented simplification).
- Server on :3002 keeps running untouched; verify with crate-scoped
  `cargo check/test -p nexus-rune-ui` only (gateway binary locked by the
  running server).
- No new dependencies. No AI attribution in commits.

## Tasks
- [x] A1 Extract Figure 1 structure live (Chrome DevTools, page 5)
- [x] A2 Implement `src/agentarch.rs`: stages data, packet stepping,
  two-stack rows (agent ops | handoff arrow canvas | decision), packet
  rail card + pipeline summary, `agentarch_spec()`, tests
- [x] A3 Additive lib.rs wiring (`pub mod agentarch;` + re-export)
- [x] V Verify: `cargo check -p nexus-rune-ui`, `cargo test -p nexus-rune-ui`
  (existing 30 + new), `git status --porcelain` clean of target/research
- [x] Ship: branch `feat/agent-architecture-diagram`, docs + feat commits
  (explicit pathspecs), PR; merge only after asking the user

## Checks
- `cargo check -p nexus-rune-ui` exit 0
- `cargo test -p nexus-rune-ui` all green (pure logic: advance clamp,
  stop→stage/phase mapping, stage data completeness; a11y smoke:
  "COMPLETE AGENT ARCHITECTURE", "PACKET AT THIS STOP", counter)
- UIs untouched (git diff shows only crates/nexus-rune-ui/** + this doc)

## Route
INLINE in parent (subagent free quota exhausted this session; documented
fallback, same as PR #12/#13).

## Status
- A1 done (probe results above).
- A2 done: `src/agentarch.rs` — 5 stages bottom-up, 10 packet stops
  (ARRIVE/DECIDE), handoff canvas arrows carrying PLAN/CONTEXT/PATCH/
  VERDICT/PR, packet rail card + PIPELINE SUMMARY card, `on_step`
  keyboard stepping, `agentarch_spec()` (980×600). One fix during
  verify: missing `canvas` import (E0425), added to the rune import list.
- A3 done: additive lib.rs lines only (mod + re-export); HUD, `gfx.rs`,
  globe, B2–B6 byte-untouched.
- V done: `cargo check -p nexus-rune-ui` exit 0; `cargo test -p
  nexus-rune-ui` **34/34 passed** (30 prior incl. HUD a11y test + 4 new
  agentarch tests). Server on :3002 untouched (crate-scoped checks only).
- Backlog (honest, not faked): Run-flow auto-play, stack-depth control,
  click-to-jump on blocks (no verified press handler).

## Shipped
- PR #14 merged 2026-12-12 (squash `d5c9411`): panel commits `178958d`
  (docs), `debaa6a` (feat agentarch), plus `372eed6`
  `fix(core): expand tilde in default config paths` — the root-cause fix
  for the literal-`~/...` defaults (Auth/ResponseCache/Secrets/Durable)
  that bypassed `expand_tilde_paths` via `unwrap_or_default()` consumers
  and made sqlite open `<cwd>/~/.nexus-zt/v5/durable.db`.
- Verify at ship: `cargo test -p nexus-rune-ui` 34/34, `cargo test -p
  nexus-core` 14/14 (incl. new tilde regression test), `cargo check -p
  nexus-gateway` ok.
- Server note: the dev server on :3002 still runs the pre-fix binary and
  the literal `./~` workaround dir in the repo root. Restarting it with a
  build containing PR #14 makes the workaround obsolete (delete `./~`
  after restart; durable.db then lives under the real home dir).
