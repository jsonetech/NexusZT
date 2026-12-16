# Paged Media document fixtures

Byte goldens for the `atelier-core` Paged Media shell (`src/paged/document.rs`),
generated from the real Atelier Angular templates.

## Files

| File | Content |
|------|---------|
| `input.json` | Fixed render input, minus `product` (injected from `../atelier-angular/products.json`, first catalog entry). The oracle overrides `subMode`/`paper` per mode: editorial `A4`, interactive `Letter`, pattern `landscape`. |
| `editorial.html` | Full document, `subMode: editorial-doc`, paper `A4`. |
| `interactive.html` | Full document, `subMode: interactive-css`, paper `Letter`. |
| `pattern.html` | Full document, `subMode: pattern-showcase`, paper `landscape`. |
| `sanitizer-goldens.json` | Input/expected pairs for `sanitize_snippet_html`. |
| `oracle.mjs` | Regeneration script. |

## Provenance

- TS source: `tmp/Atelier-Digital/src/app/services/design-system-resources.ts`
  (`buildSystemDocHtml`, `buildEditorialDocBody`, `buildInteractiveModeBody`,
  `buildPatternModeBody`, `sanitizeSnippetHtml`, `esc`).
- Generation date: `2026-12-16`.
- Method: `oracle.mjs` slices the pure method bodies out of the TypeScript
  source with string slicing and evaluates them in Node with the pattern markup
  stubbed to `''`. The template literals are therefore the original bytes, not a
  retyped copy. Node normalizes CRLF line terminators inside template literals to
  LF, which is what the compiled app emits as well.
- Regenerate from the repository root with:

  ```sh
  node crates/atelier-core/tests/fixtures/system-doc/oracle.mjs
  ```

## Pattern markup is stubbed

P1-8a ships the document shell only. `patternMarkup` is `''` in these goldens,
matching the `build_pattern_markup` stub in `src/paged/pattern.rs`. When P1-8b
lands the sixteen pattern markups and the generic diagram fallback, the three
HTML goldens and the stub must change together.

## Oracle status

Pure-function oracle: **confirmed** with plain Node (no `node_modules` needed),
which is how these goldens were produced. Full Angular runtime oracle:
**pending** - `tmp/Atelier-Digital` has no `node_modules`, so the app itself
cannot run.
