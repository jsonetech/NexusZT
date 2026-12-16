# Paged Media document fixtures

Byte goldens for the `atelier-core` Paged Media builder
(`src/paged/document.rs` and `src/paged/pattern.rs`), generated from the real
Atelier Angular templates.

## Files

| File | Content |
|------|---------|
| `input.json` | Fixed render input, minus `product` (injected from `../atelier-angular/products.json`, first catalog entry). The oracle overrides `subMode`/`paper` per mode: editorial `A4`, interactive `Letter`, pattern `landscape`. |
| `editorial.html` | Full document, `subMode: editorial-doc`, paper `A4`. |
| `interactive.html` | Full document, `subMode: interactive-css`, paper `Letter`. |
| `pattern.html` | Full document, `subMode: pattern-showcase`, paper `landscape`. |
| `pattern-<id>.html` | `buildPatternMarkup` output for each of the sixteen named patterns (`split`, `mondrian`, `golden-grid`, `isometric`, `comic-panels`, `print-marks`, `talmudic`, `telemetry`, `tokamak`, `chessboard`, `ticker-tape`, `vertical-cjk`, `spectrum-band`, `metaballs`, `peirce`, `radial-yantra`). |
| `pattern-generic.html` | `buildPatternMarkup` fallback for an unknown identifier (`constellation-generic`). |
| `sanitizer-goldens.json` | Input/expected pairs for `sanitize_snippet_html`. |
| `oracle.mjs` | Regeneration script. |

## Provenance

- TS source: `tmp/Atelier-Digital/src/app/services/design-system-resources.ts`
  (`buildSystemDocHtml`, `buildEditorialDocBody`, `buildInteractiveModeBody`,
  `buildPatternModeBody`, `buildPatternMarkup`, `buildGenericDiagramPattern`,
  `sanitizeSnippetHtml`, `esc`).
- Generation date: `2026-12-16`.
- Method: `oracle.mjs` slices the pure method bodies out of the TypeScript
  source with string slicing and evaluates them in Node. The template literals
  are therefore the original bytes, not a retyped copy. Node normalizes CRLF
  line terminators inside template literals to LF, which is what the compiled
  app emits as well.
- Regenerate from the repository root with:

  ```sh
  node crates/atelier-core/tests/fixtures/system-doc/oracle.mjs
  ```

## JavaScript semantics pinned by these goldens

- Escaping happens once per local: `brandName`, `headline`, `subheadline`,
  module titles and metric values are escaped before interpolation.
- Two interpolations stay raw, exactly like the source: `input.themeId` in
  `print-marks` and `input.author` in `talmudic`.
- `String.prototype.slice` counts UTF-16 code units, so the `vertical-cjk` seal
  (`brand.slice(0, 2).toUpperCase()`) and the generic headline clip
  (`headline.slice(0, 32)`) operate on UTF-16, not on Unicode scalar values.
  The Rust port drops a dangling surrogate when the boundary splits a pair,
  because a lone surrogate has no UTF-8 encoding; every other boundary matches
  the TypeScript output.

## Oracle status

Pure-function oracle: **confirmed** with plain Node (no `node_modules` needed),
which is how these goldens were produced. Full Angular runtime oracle:
**pending** - `tmp/Atelier-Digital` has no `node_modules`, so the app itself
cannot run.
