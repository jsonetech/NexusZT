// Layout persistence (blueprint UI §2.2): converts the grid's widget list to
// and from the versioned layout document the gateway stores, and wraps the
// five layout endpoints of api.js with the error shapes the toolbar shows.

import { exportUiLayout, importUiLayout, resetUiLayout, saveUiLayout } from "../api.js";
import { normalizeLayoutAnswer } from "./resolver.js";

/**
 * The versioned document sent to `PUT /v1/ui/layout`: desktop keeps the grid
 * position, tablet/mobile keep only the order. Governance flags (`locked`,
 * `required`) are Owner-declared and never sent in a user document.
 */
export function toLayoutDocument(widgets, breakpoint) {
  const positioned = breakpoint === "desktop";
  const entries = widgets.map((widget) => {
    const entry = { widgetId: widget.widgetId ?? widget.id };
    if (widget.config !== undefined && widget.config !== null) entry.config = widget.config;
    if (positioned) {
      entry.x = widget.x;
      entry.y = widget.y;
      entry.w = widget.w;
      entry.h = widget.h;
    }
    return entry;
  });
  return { layoutVersion: 1, breakpoint, widgets: entries };
}

/** The grid's widget list from a stored or imported document. */
export function fromLayoutDocument(document, { registry = null, breakpoint } = {}) {
  return normalizeLayoutAnswer(
    {
      profileId: null,
      legacy: false,
      breakpoint: document?.breakpoint ?? breakpoint ?? "desktop",
      source: "user",
      layout: document,
      hidden: [],
    },
    { registry, breakpoint },
  );
}

/** Parses an imported file; `{ ok: true, document }` or `{ ok: false }`. */
export function parseLayoutDocument(text) {
  try {
    const document = JSON.parse(String(text));
    if (!document || typeof document !== "object" || Array.isArray(document)) return { ok: false };
    return { ok: true, document };
  } catch {
    return { ok: false };
  }
}

/** Saves the layout as the caller's own (the gateway validates it). */
export async function saveLayout(widgets, breakpoint) {
  return saveUiLayout(toLayoutDocument(widgets, breakpoint));
}

/** Drops the caller's saved layout so the role/profile layout applies again. */
export async function resetLayout(breakpoint) {
  return resetUiLayout(breakpoint);
}

/** The resolved layout as a portable, versioned document. */
export async function exportLayout(breakpoint) {
  return exportUiLayout(breakpoint);
}

/** Imports an exported layout; the gateway re-validates it for this user. */
export async function importLayoutDocument(document) {
  return importUiLayout(document);
}

/**
 * A short, stable message for a gateway layout error body: the blueprint code
 * plus the field and reason the server reported.
 */
export function describeLayoutError(answer) {
  if (!answer) return "LAYOUT_REQUEST_FAILED";
  if (answer.error === "LAYOUT_INVALID") {
    return `LAYOUT_INVALID ${answer.field ?? ""} (${answer.code ?? "invalid"})`.trim();
  }
  if (answer.error === "WIDGET_NOT_ALLOWED") {
    return `WIDGET_NOT_ALLOWED ${answer.widgetId ?? ""} (${answer.reason ?? "not allowed"})`.trim();
  }
  if (answer.error === "profile_required") {
    return "profile_required - this tenant has no active profile.";
  }
  return String(answer.error ?? "LAYOUT_REQUEST_FAILED");
}
