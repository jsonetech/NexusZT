# Widgets and Industry Profiles

The UI is composed from data. `ui/registry.json` is generated from
`ui/widgets/*/manifest.json` by `scripts/ui/build-registry.mjs`; an industry
profile (`config/profiles/<id>.toml`) declares the widgets of its home, the
capabilities it enables and the vocabulary it substitutes. The gateway validates
every profile cross-reference against the same generated registry the browser
reads, and the grid mounts a widget through `mount(container, ctx) ->
{ destroy() }`.

Three rules keep the composition honest:

1. **No announced widget without a renderer.** A manifest in the registry is a
   promise that the widget renders. `ui/widgets/renderers.js` is the only
   renderer map, and `tests/ui/widget-registry.test.mjs` asserts that the
   registry ids and the renderer ids are the same set - a new manifest without a
   renderer fails, and so does a renderer for an unregistered widget. A widget
   that is not composed by a shipped profile and has no renderer is withdrawn
   from the registry until both exist.
2. **No industry in the code.** Industry text lives in `config/` only: a
   profile changes vocabulary, schemas and home composition, never a branch.
   `tests/ui/industry-strings.test.mjs` scans `ui/**/*.js` and the production
   parts of `crates/**/src/**/*.rs` for the industry markers of the shipped
   profiles and fails on any hit outside `config/`. Rust test modules
   (`#[cfg(test)]` to the end of the file) are excluded, as is a reference to a
   file under `config/profiles/` - the compiled-in catalog has to name what it
   embeds.
3. **A new profile is configuration only.** `config/profiles/field-notes.toml`
   is the example: `tests/ui/example-profile.test.mjs` loads it, composes its
   home through the registry and asserts that no source file in `ui/` or
   `crates/` mentions its id.

## Registration wizard

`ui/wizard/profile-mapping.js` maps the wizard's answers to exactly one profile
and one role: each answer scores 1 for a profile that offers it alone and 1/N
for a choice shared by N profiles, the highest total wins, and a tie keeps every
candidate (the first in catalog order is preselected and the UI shows the list).
The role of a registration is always Owner; the answers never grant roles.
`tests/ui/profile-mapping.test.mjs` drives the full cross product of the shipped
choices plus the tie, hint and fallback branches.

## Measured gates

| Gate | Command | Result (F1) |
|---|---|---|
| UI suite | `node --test tests/ui/*.test.mjs` | 498 tests, 0 failed |
| Registry | `node scripts/ui/build-registry.mjs --check` | 19 widgets, up to date (incl. `artex.tasks`) |
| TFR | `node --test tests/ui/today-tfr.test.mjs` | 16.9 ms in the mini-DOM harness (budget 1000 ms) |

The TFR is the CPU path of the Today screen's first paint (title row, four
figures, recent-records Chain, quick actions, with 50 receipts, a landmark and
the profile). Browser style, layout, paint and network latency are not
measurable in the harness and remain a manual capture (DESIGN.md §19.2).
