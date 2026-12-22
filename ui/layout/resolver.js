// Client side of the layout resolver (blueprint UI §2.2): reads the layout the
// gateway already resolved (user > role > profile), normalizes it for the grid
// and resolves the labels. Precedence itself is the gateway's job.

import { getUiLayout } from "../api.js";
import { columnsFor, storesPositions } from "../grid/breakpoints.js";
import { clampRect, packWidgets } from "../grid/geometry.js";
import { manifestFor } from "./registry.js";

/** Fetches the resolved layout; `{ ok, answer }` or `{ ok: false, status, error }`. */
export async function fetchResolvedLayout({ profileId, breakpoint } = {}) {
  const response = await getUiLayout({ profileId, breakpoint });
  if (!response.ok) {
    return {
      ok: false,
      status: response.status,
      error: response.json?.error ?? `HTTP_${response.status}`,
    };
  }
  return { ok: true, answer: response.json };
}

/** Whether an answer is the documented legacy shape (tenant without a profile). */
export function isLegacyAnswer(answer) {
  return !answer || answer.legacy === true || !answer.layout;
}

function normalizeWidget(entry, registry, breakpoint) {
  const manifest = manifestFor(registry, entry.widgetId);
  const min = manifest?.minSize ?? { w: 1, h: 1 };
  const size = manifest?.defaultSize ?? { w: 4, h: 4 };
  return {
    id: entry.widgetId,
    widgetId: entry.widgetId,
    config: entry.config ?? null,
    x: Number.isInteger(entry.x) ? entry.x : null,
    y: Number.isInteger(entry.y) ? entry.y : null,
    w: Number.isInteger(entry.w) ? entry.w : null,
    h: Number.isInteger(entry.h) ? entry.h : null,
    minW: min.w,
    minH: min.h,
    defaultW: size.w,
    defaultH: size.h,
    locked: entry.locked === true,
    required: entry.required === true,
    titleKey: manifest?.titleKey ?? null,
    capability: manifest?.capability ?? null,
    breakpoint,
  };
}

/**
 * Normalizes a `GET /v1/ui/layout` answer for the grid: manifest sizes and
 * titles per widget, governance flags kept, order-only breakpoints packed at
 * full width. A legacy answer comes back as `{ legacy: true }`.
 */
export function normalizeLayoutAnswer(answer, options = {}) {
  const registry = options.registry ?? null;
  const breakpoint = answer?.breakpoint ?? options.breakpoint ?? "desktop";
  if (isLegacyAnswer(answer)) {
    return { legacy: true, profileId: null, breakpoint, source: null, widgets: [], hidden: [] };
  }
  const widgets = (answer.layout.widgets ?? []).map((entry) =>
    normalizeWidget(entry, registry, breakpoint),
  );
  const columns = columnsFor(breakpoint);
  const positioned =
    storesPositions(breakpoint) &&
    widgets.every(
      (widget) =>
        Number.isInteger(widget.x) &&
        Number.isInteger(widget.y) &&
        Number.isInteger(widget.w) &&
        Number.isInteger(widget.h),
    );
  const placed = positioned
    ? widgets.map((widget) => clampRect(widget, { columns }))
    : packWidgets(
        widgets.map((widget) => ({
          ...widget,
          w: storesPositions(breakpoint) ? (widget.w ?? widget.defaultW) : columns,
          h: widget.h ?? widget.defaultH,
        })),
        { columns },
      );
  return {
    legacy: false,
    profileId: answer.profileId ?? null,
    breakpoint,
    source: answer.source ?? "profile",
    widgets: placed,
    hidden: Array.isArray(answer.hidden) ? answer.hidden : [],
  };
}

const SOURCE_LABELS = Object.freeze({
  user: "Your layout",
  role: "Role layout",
  profile: "Profile layout",
  legacy: "Legacy layout",
});

/** Label of the layer the layout came from, through the shell vocabulary. */
export function sourceLabel(source, translate = (key, fallback) => fallback) {
  const fallback = SOURCE_LABELS[source] ?? "Layout";
  return translate(`layout.source.${source}`, fallback);
}

const HIDDEN_REASONS = Object.freeze({
  capability_not_enabled: "not enabled by this profile",
  role_not_admitted: "not available for your role",
  unknown_widget: "not in the widget catalog",
});

/** Why a stored widget is hidden, through the shell vocabulary. */
export function hiddenReasonLabel(reason, translate = (key, fallback) => fallback) {
  const fallback = HIDDEN_REASONS[reason] ?? "unavailable";
  return translate(`layout.hidden.${reason}`, fallback);
}
