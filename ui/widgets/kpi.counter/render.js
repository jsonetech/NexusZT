// The KPI counter widget (capability attestation.history): the Telemetry HUD
// tiles of the Control Center, migrated out of ui/index.html in M2.
//
// Renderer contract: see ui/widgets/seal.form/render.js - `mount(container,
// ctx) -> { destroy() }`, container-scoped references only, DOM identical to
// the inline section (checked against the M2 snapshot baseline).

const DEFAULT_VOCAB = (key, fallback) => fallback ?? key;

/**
 * The HUD tiles: `key` names the tile for the mount handle, the ids are the
 * ones the legacy HUD uses (the two paths coexist during the migration).
 */
export const KPI_TILES = Object.freeze([
  Object.freeze({
    key: "tokens",
    labelKey: "kpi.tokens_saved",
    label: "TOKENS SAVED",
    valueId: "hud-tokens",
    noteId: "hud-tokens-note",
    dotId: "hud-tokens-dot",
  }),
  Object.freeze({
    key: "hits",
    labelKey: "kpi.cache_hits",
    label: "CACHE HITS",
    valueId: "hud-hits",
    noteId: "hud-hits-note",
    dotId: "hud-hits-dot",
  }),
  Object.freeze({
    key: "ratio",
    labelKey: "kpi.hit_ratio",
    label: "HIT RATIO",
    valueId: "hud-ratio",
    noteId: "hud-ratio-note",
    dotId: "hud-ratio-dot",
  }),
  Object.freeze({
    key: "o3",
    labelKey: "kpi.o3_violations",
    label: "O3 VIOLATIONS",
    valueId: "hud-o3",
    noteId: "hud-o3-note",
    dotId: "hud-o3-dot",
  }),
]);

/**
 * Paints one KPI value and its note: a missing or non-numeric value renders an
 * explicit "No data" state that is visually distinct from a measured zero
 * (T11). Shared by the widget and the legacy HUD so the two cannot drift.
 */
export function applyKpiValue(valueEl, noteEl, value, format = (v) => String(v)) {
  if (!valueEl) return;
  const hasData = value !== null && value !== undefined && Number.isFinite(Number(value));
  valueEl.classList.toggle("is-empty", !hasData);
  if (hasData) {
    const formatted = format(Number(value));
    valueEl.textContent = formatted;
    valueEl.title = `Measured: ${formatted}`;
  } else {
    valueEl.textContent = "No data";
    valueEl.title = "No data reported yet";
  }
  if (noteEl) {
    noteEl.hidden = hasData;
    if (!hasData) noteEl.textContent = "No data yet";
  }
}

export function mount(container, ctx = {}) {
  const document = container.ownerDocument;
  const vocab = ctx.vocab ?? DEFAULT_VOCAB;

  const bento = document.createElement("div");
  bento.className = "nx-rune-bento";

  const tiles = new Map();
  for (const tile of KPI_TILES) {
    const element = document.createElement("div");
    element.className = "nx-rune-tile";

    const label = document.createElement("span");
    label.className = "nx-rune-tile__label";
    const text = document.createElement("span");
    text.textContent = vocab(tile.labelKey, tile.label);
    const dot = document.createElement("span");
    dot.className = "nx-led-dot";
    dot.setAttribute("id", tile.dotId);
    dot.setAttribute("aria-hidden", "true");
    label.append(text, dot);

    const value = document.createElement("span");
    value.className = "nx-rune-tile__val";
    value.setAttribute("id", tile.valueId);
    value.textContent = "--";

    const note = document.createElement("span");
    note.className = "nx-rune-tile__note";
    note.setAttribute("id", tile.noteId);
    note.hidden = true;
    note.textContent = "No data yet";

    element.append(label, value, note);
    bento.appendChild(element);
    tiles.set(tile.key, { value, note });
  }

  container.appendChild(bento);

  return {
    tiles,
    /** Paints one tile by `key`, e.g. `set("tokens", 42)`. */
    set(key, value, format) {
      const tile = tiles.get(key);
      if (tile) applyKpiValue(tile.value, tile.note, value, format);
    },
    destroy() {
      container.replaceChildren();
    },
  };
}
