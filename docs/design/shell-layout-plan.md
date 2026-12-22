# Plan: shell structural layout (reference: wireframe 1200x750)

The wireframe is used ONLY as an object-distribution reference. The visual style stays the current one
(`--ds-*` tokens, carbon/graphite surfaces, cobalt action, hardware chrome, Orbitron only for the brand).

## 1. Structure implied by the reference

```
+----------------------------------------------------------------------+
| rail |                      main canvas                 |  aside   |
|      |  [title]           [a][b][c][d]                  |  (tall)  |
| [i]  |                                                  |  row ... |
| [i]  |                                                  |  row ... |
| [i]  |                                                  |  row ... |
| [i]  |                                                  |  [switch]|
| [i]  |                                                  |  row ... |
|  -   |  [footer status pill]                    [tick]   |  [footer]|
| [i]  |                                                  |          |
| [i]  +----------------------+--------------+------------+          |
|  o   |  wide panel          |  middle      |  narrow    |          |
|      |  [progress]          |  [list][sw]  |  [o o o]   |          |
+----------------------------------------------------------------------+
```

- **Rail** (fixed ~64-72 px): brand at the top, icon-only navigation, a divider, secondary actions, a
  status LED at the bottom.
- **Main canvas** (largest): header with a title on the left and 4 actions on the right, a free content
  area, a footer with a long status pill and a small right-aligned indicator.
- **Aside** (tall, narrow): a list of rows (avatar/icon + two lines of text + a meta dot), one row
  emphasized (selected), one control (toggle), a footer action.
- **Bottom band**: three panels - wide (with a footer progress), middle (list + toggle), narrow
  (toggle + segmented dots).

## 2. Mapping to NexusZT (real content, current style)

| Wireframe object | NexusZT widget / element | Source |
|---|---|---|
| Rail icons | Capability nav from the active profile (`nav.quick` + `[ui].nav`), icon-only with tooltip + aria-label | `ui/shell/app-shell.js`, `ui/widgets/nav.quick` |
| Rail bottom LED | Gateway link state (ok/warn/danger) | `ui/shell/app-shell.js` state pill |
| Main header title | Active view name + tenant/workspace breadcrumb | `ui/app.js` views |
| Main header actions | Refresh, Save layout, Command palette (Ctrl/Cmd+K), Settings | existing buttons |
| Main content | The active view (Hoy / Registrar / Historial / Verificar or the profile home grid) | `ui/layout/home.js`, `ui/grid/*` |
| Main footer pill | Last event + link status ("Conectado - ultimo sello 12:04:11") | new `status.strip` |
| Aside rows | Live activity feed: seal, verify, anchor pending, review item - each row opens the record detail | new `activity.feed` (data from receipts) |
| Aside emphasized row | The selected event (detail panel) | `history.table` detail |
| Aside toggle | Pause/resume the live feed | new `activity.feed` |
| Bottom wide panel | Anchoring status with a progress bar (anchored / pending) | `anchor.status` |
| Bottom middle panel | KPI list (sealed today, verified, pending) + auto-refresh toggle | `kpi.counter`, `sync.status` |
| Bottom narrow panel | Offline queue with segmented pages | `offline.queue` |

## 3. Implementation plan (phased, each its own PR)

1. **Layout skeleton**: extend `ui/shell/app-shell.js` with named areas
   (`data-area="rail|main|aside|band-wide|band-mid|band-narrow"`) and a 12-column CSS grid
   (`ui/styles.css`, tokens only). Responsive by breakpoint (matching `ui/grid/breakpoints.js`):
   - desktop (>=1200): `rail 72px | main 1fr | aside 340px`, band = 3 cards (6/3/3 cols).
   - tablet (768-1199): rail + main, aside and band stacked under main (2 cards per row).
   - mobile (<768): top bar with a hamburger that opens the rail as a drawer; one column; the band
     becomes a horizontal scroll strip.
2. **Slot system**: each area is a slot; the profile's `[ui] home` entries gain an optional
   `slot` field (`main`, `aside`, `band.wide`, `band.mid`, `band.narrow`), defaulting to `main` so
   existing profiles keep working. Validation: one widget per band slot, `main` and `aside` accept N.
3. **New widgets** (manifests + renderers): `activity.feed` (aside), `status.strip` (main footer).
   Reuse existing renderers for the band (`anchor.status`, `kpi.counter`, `sync.status`,
   `offline.queue`) - they gain a `compact` container-query mode (they already work at minSize).
4. **Rail**: extract the current nav into an icon rail component with tooltips, aria-labels,
   `aria-current`, keyboard roving tabindex; the LED reuses the link-status state.
5. **Tests**: pure grid geometry tests (area placement per breakpoint), mini-DOM snapshot of the shell
   per breakpoint (desktop/tablet/mobile), a11y checks (every rail icon has an accessible name, focus
   order rail -> main -> aside -> band), the existing route/metrics/no-sink contracts stay green, and
   the legacy home snapshot is updated only with a justified diff (governance DESIGN.md 19.4).

## 4. Decision-log / architecture view (from the attached .js files)

Both bundles were mapped (see the session reports). Nothing is copied: the Kimi publish widget has no
decision model - only Volcengine telemetry injected from a CDN - and the React explainer has the
architecture-view pattern but no edges, no verification and no attestation. We recreate the pattern
and redesign the model around our receipts.

### 4.1 Recreated pattern (from `App-1T3ywB-a.js`)

- A node registry where each node is `{id, kind, label, shape, note, link}`, with a builder that
  emits, per event, its own node plus a derived node (the explainer's `ie()` produces an op node plus
  an "Add & Norm" node per sublayer).
- An ordered hop path with a restartable replay (a nonce counter restarts the animation) and an
  inspector showing the selected node's payload.
- Cue-based highlight sets that dim everything else.

### 4.2 Redesigned model (NexusZT)

```js
// one node per receipt, plus synthetic proof nodes
{
  id,        // receiptId (payload sha256) or "root:<tree_size>" / "anchor:<checkpoint>"
  kind,      // ReceiptKind 1..7, or "merkle_root" | "anchor" | "tool_call"
  label,     // verb phrase from the vocabulary (Sellado, Verificado, Anclado...)
  shape,     // payload summary, e.g. "3 campos · 128 B"
  note,      // human explanation
  seq, prev, // chain link - THE EDGE SOURCE (derived, never hard-coded)
  verified,  // "ok" | "invalid" | "unanchored" | "unknown"
  links      // cross-links to other receipts or views
}
```

- **Edges are derived**, never hard-coded: from `prev` (the JSONL chain) and from the Merkle
  inclusion path of the selected receipt (proof siblings linked to the root). Layout is a layered DAG
  by `seq`.
- **Nodes the reference lacks**: the Merkle root, the RFC 3161 anchor (`TsaAnchor`) with its verified
  timestamp, and a per-node verification status (`verify_receipt_strict` + `verify_checkpoint` via the
  FFI/WASM surface).
- **Replay** = walking the hop path: each hop is one chained receipt; the inspector shows the
  canonical payload, the signature status and the checkpoint. The terminal node is the signed
  attestation - the replay ends exactly at the sealed attestation.

### 4.3 Data exposure and telemetry

- **Data source**: `GET /v1/acp/receipts` (tenant-scoped, already exists); the aside feed and this
  view read it. No third-party scripts and no CDN code injection (the Kimi seed's `data-*` passthrough
  and the Volcengine collector are explicitly not recreated).
- **Telemetry = receipted events**: if the UI is instrumented, its events become Observation/AuditGap
  receipts themselves (auditable and replayable), first-party and opt-in - never a hardcoded app_id
  and a 180-day cookie.
- **Deep links**: `#evidence/<receipt-id>` focuses a node (the `#reader` idea, recreated with
  validated typed parameters).
- **Share/replay links**: a shared link carries the chain segment + checkpoint signature + inclusion
  proof and is verified client-side - never an unauthenticated fetch of a showcase object from a
  third-party service.
