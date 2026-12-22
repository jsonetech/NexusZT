// Step 4 of the registration wizard: a miniature, kiosk-mode preview of the
// home a profile composes. It shows the structure - widget order and grid
// spans from the real manifests - and never mounts a widget: no controls, no
// pointer or keyboard handlers (blueprint UI §2.2 `kiosk`, §8.1).

import { columnsFor } from "../grid/breakpoints.js";
import { packWidgets } from "../grid/geometry.js";
import { admitsRole } from "../layout/home.js";
import { manifestFor } from "../layout/registry.js";

/** The only preview mode: structure only, without editing or widget actions. */
export const PREVIEW_MODE = "kiosk";

/** The widget id of one `[ui] home` entry, plain or schema-bound. */
function homeEntryWidget(entry) {
  return typeof entry === "string" ? entry : (entry?.widget ?? null);
}

/** The schema a `[ui] home` entry binds, if any. */
function homeEntrySchema(entry) {
  return typeof entry === "string" ? null : (entry?.schema_id ?? null);
}

/**
 * The home entries of `profile` as preview tiles, packed in profile order:
 * `[{ id, widgetId, schemaId, w, h, titleKey, capability }]`. Widgets the role
 * is not admitted to are left out (the real resolver hides them too); a
 * widget missing from the registry is skipped - the gateway rejects such a
 * profile when it loads it.
 */
export function previewHomeEntries(profile, registry, { role = null, breakpoint = "desktop" } = {}) {
  const entries = [];
  for (const entry of profile?.ui?.home ?? []) {
    const widgetId = homeEntryWidget(entry);
    const manifest = manifestFor(registry, widgetId);
    if (!manifest) continue;
    if (!admitsRole(manifest, role)) continue;
    const size = manifest.defaultSize ?? { w: 4, h: 4 };
    entries.push({
      id: widgetId,
      widgetId,
      schemaId: homeEntrySchema(entry),
      w: size.w,
      h: size.h,
      titleKey: manifest.titleKey ?? null,
      capability: manifest.capability ?? null,
    });
  }
  return packWidgets(entries, { columns: columnsFor(breakpoint) });
}

/**
 * Renders the kiosk preview into `container` and returns the root element.
 *
 * Options: `profile`, `registry`, `vocab(key, fallback)`, `role`, `breakpoint`.
 * The result is inert by construction: every node is built with
 * `createElement`/`textContent`, no listener is attached and no focusable
 * control is created - the kiosk mode exists so a preview can never act.
 */
export function renderHomePreview(container, options = {}) {
  const { profile, registry, role = null, breakpoint = "desktop" } = options;
  const vocab = options.vocab ?? ((key, fallback) => fallback ?? key);

  const root = document.createElement("div");
  root.className = "nx-home-preview";
  root.dataset.previewMode = PREVIEW_MODE;
  root.setAttribute("role", "group");
  root.setAttribute("aria-label", vocab("wizard.preview", "Home preview (structure only)"));

  const grid = document.createElement("div");
  grid.className = "nx-home-preview__grid";

  const entries = previewHomeEntries(profile, registry, { role, breakpoint });
  if (entries.length === 0) {
    const empty = document.createElement("p");
    empty.className = "muted nx-home-preview__empty";
    empty.textContent = vocab("wizard.preview_empty", "This profile composes no widget for this role.");
    root.appendChild(empty);
  }
  for (const entry of entries) {
    const tile = document.createElement("article");
    tile.className = "nx-home-preview__tile";
    tile.dataset.widgetId = entry.widgetId;
    tile.style.gridColumn = `span ${entry.w}`;
    tile.style.gridRow = `span ${Math.max(1, Math.ceil(entry.h / 2))}`;

    const title = document.createElement("span");
    title.className = "nx-home-preview__title";
    title.textContent = vocab(entry.titleKey, entry.widgetId);
    tile.appendChild(title);

    const meta = document.createElement("span");
    meta.className = "nx-home-preview__meta";
    meta.textContent = entry.schemaId
      ? `${entry.capability ?? entry.widgetId} · ${entry.schemaId}`
      : (entry.capability ?? entry.widgetId);
    tile.appendChild(meta);

    grid.appendChild(tile);
  }
  root.appendChild(grid);
  container?.replaceChildren(root);
  return root;
}
