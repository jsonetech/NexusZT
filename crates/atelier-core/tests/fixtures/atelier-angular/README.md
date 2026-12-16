# Atelier Angular static parity fixtures

Static JSON snapshots of the Atelier Angular data modules and freelancer service defaults, used as migration oracles for `atelier-core`. They are extracted from TypeScript source, not captured from a running app.

## Quick path

1. Read the counts table below to know what each file contains.
2. Load a fixture with `serde_json` and compare it against the Rust port.
3. If a count changes, the fixture and the TypeScript source have drifted: re-extract from the paths listed here instead of editing values by hand.

## Provenance

- Source repository: `tmp/Atelier-Digital` (migration oracle only; never modified).
- Extraction date: `2026-12-16`.
- Extraction method: each exported TypeScript literal was evaluated with Node after stripping its type annotation, then serialized to JSON with `JSON.stringify(value, null, 2)`. No value was normalized or rewritten.
- Runtime goldens: **pending**. `tmp/Atelier-Digital` has no `node_modules`, so the Angular app cannot run and no runtime output goldens exist yet. These fixtures are static evidence only.

### Source paths

| Fixture | Source |
|---------|--------|
| `products.json` | `tmp/Atelier-Digital/src/app/data/products.data.ts` |
| `styles.json` | `tmp/Atelier-Digital/src/app/data/styles.data.ts` |
| `compatibility.json` | `tmp/Atelier-Digital/src/app/data/compatibility.data.ts` |
| `bundles.json` | `tmp/Atelier-Digital/src/app/data/bundles.data.ts` |
| `vector-library.json` | `tmp/Atelier-Digital/src/app/data/vector-library.data.ts` |
| `freelancer-starter.json` | `tmp/Atelier-Digital/src/app/services/freelancer-service.ts` (`loadCrm`, `loadKanban`, `loadHabits`, `loadCalendar` defaults) |

Shape references (no values extracted): `tmp/Atelier-Digital/src/app/models/studio.models.ts` and `tmp/Atelier-Digital/src/app/models/freelancer.models.ts`.

## Counts

| Fixture | Export / section | Count |
|---------|------------------|-------|
| `products.json` | `INFOPRODUCT_CATALOG` | 150 |
| `products.json` | `LICENSE_TIERS` | 5 |
| `products.json` | `QA_CHECKLIST` | 20 |
| `styles.json` | `VISUAL_STYLES` | 183 |
| `compatibility.json` | `COMPATIBILITY_MATRIX` | 120 |
| `bundles.json` | `STRATEGIC_BUNDLES` | 26 |
| `bundles.json` | `INDUSTRY_ECOSYSTEMS` | 10 |
| `bundles.json` | `PACKAGING_TIERS` | 3 |
| `vector-library.json` | `VECTOR_ASSETS` | 20 |
| `vector-library.json` | `TEXT_EFFECT_PRESETS` | 6 |
| `vector-library.json` | `FONT_FOUNDRY_COLLECTIONS` | 6 |
| `vector-library.json` | `MARKETING_SUBFORMATS` | 6 |
| `vector-library.json` | `AI_FLOW_PRESETS` | 5 |
| `freelancer-starter.json` | `clients` | 3 |
| `freelancer-starter.json` | `tasks` | 3 |
| `freelancer-starter.json` | `habits` | 3 |
| `freelancer-starter.json` | `calendarEvents` | 3 |

## Details

| Topic | Decision |
|-------|----------|
| File shape | Each data fixture mirrors its source module as an object keyed by the exported constant name, so every export has a home and nothing is dropped. `freelancer-starter.json` mirrors the four service signals. |
| Key order | Follows declaration order in the TypeScript source. |
| Values | Copied exactly, including Spanish copy, emoji, and punctuation. Numeric literals were checked to already be in canonical JS form, so JSON serialization did not change them. |
| Dynamic dates | `freelancer-service.ts` computes `today` at load time with `new Date().toISOString().slice(0, 10)`. The fixture records the sentinel `{{today}}` in those positions (`hab-1`, `hab-2`, `cal-1`). It is a documented placeholder, not a captured date. |
| Runtime state | `localStorage` overrides and user-created records are not fixtures; only the first-run defaults are captured. |

## Checklist

- [ ] Counts match the table above.
- [ ] No fixture was edited by hand; changes come from re-extraction.
- [ ] Runtime goldens are still marked pending until a Node/Angular environment exists.
