// Client-side layout validation (blueprint UI §2.2/§7): the same rules the
// gateway enforces, checked before a layout is sent so the user sees the field
// and the reason instead of a bare HTTP status. The server stays authoritative.

/** The layout document version this build writes and accepts. */
export const LAYOUT_VERSION = 1;

/** Blueprint code of a malformed or over-limit document. */
export const LAYOUT_INVALID = "LAYOUT_INVALID";

/** Blueprint code of a widget the tenant or role may not use. */
export const WIDGET_NOT_ALLOWED = "WIDGET_NOT_ALLOWED";

const BREAKPOINTS = ["desktop", "tablet", "mobile"];

function invalid(field, reason) {
  return { ok: false, code: LAYOUT_INVALID, field, reason };
}

function notAllowed(field, widgetId, reason) {
  return { ok: false, code: WIDGET_NOT_ALLOWED, field, widgetId, reason };
}

function isWholeNumber(value) {
  return Number.isInteger(value) && value >= 0;
}

function validateGrid(widget, manifest, field, breakpoint, columns) {
  const position = ["x", "y", "w", "h"];
  if (breakpoint !== "desktop") {
    for (const name of position) {
      if (widget[name] !== undefined) return invalid(`${field}.${name}`, "breakpoint");
    }
    return null;
  }
  for (const name of position) {
    if (!isWholeNumber(widget[name])) {
      return invalid(`${field}.${name}`, widget[name] === undefined ? "required" : "type");
    }
  }
  const min = manifest.minSize ?? { w: 1, h: 1 };
  if (widget.w < min.w) return invalid(`${field}.w`, "min_size");
  if (widget.h < min.h) return invalid(`${field}.h`, "min_size");
  if (widget.x + widget.w > columns) return invalid(`${field}.w`, "columns");
  return null;
}

/**
 * Validates one layout document against the widget registry, the active
 * profile's capabilities, the caller's role and the Owner's allowed subset.
 *
 * Returns `{ ok: true }` or `{ ok: false, code, field, reason }` where `code`
 * is `LAYOUT_INVALID` or `WIDGET_NOT_ALLOWED`.
 */
export function validateLayoutDocument(document, context = {}) {
  const registry = context.registry?.widgets ?? context.widgets ?? {};
  const capabilities = Array.isArray(context.capabilities) ? new Set(context.capabilities) : null;
  const allowed = Array.isArray(context.allowedWidgets) ? new Set(context.allowedWidgets) : null;
  const role = context.role ? String(context.role) : null;
  const columns = Number.isInteger(context.columns) ? context.columns : 12;

  if (!document || typeof document !== "object" || Array.isArray(document)) {
    return invalid("layout", "type");
  }
  if (document.layoutVersion !== LAYOUT_VERSION) return invalid("layoutVersion", "version");
  if (!BREAKPOINTS.includes(document.breakpoint)) return invalid("breakpoint", "breakpoint");
  if (document.allowedWidgets !== undefined) return invalid("allowedWidgets", "forbidden");
  if (!Array.isArray(document.widgets)) return invalid("widgets", "type");

  const seen = new Set();
  for (let index = 0; index < document.widgets.length; index += 1) {
    const widget = document.widgets[index];
    const field = `widgets[${index}]`;
    if (!widget || typeof widget !== "object" || Array.isArray(widget)) return invalid(field, "type");
    const widgetId = widget.widgetId;
    if (typeof widgetId !== "string" || widgetId.length === 0) {
      return invalid(`${field}.widgetId`, "required");
    }
    if (seen.has(widgetId)) return invalid(`${field}.widgetId`, "duplicate");
    seen.add(widgetId);

    const manifest = registry[widgetId];
    if (!manifest) return invalid(`${field}.widgetId`, "unknown_widget");
    if (capabilities && !capabilities.has(manifest.capability)) {
      return notAllowed(`${field}.widgetId`, widgetId, "capability_not_enabled");
    }
    if (
      role &&
      Array.isArray(manifest.roles) &&
      manifest.roles.length > 0 &&
      !manifest.roles.some((admitted) => String(admitted).toLowerCase() === role.toLowerCase())
    ) {
      return notAllowed(`${field}.widgetId`, widgetId, "role_not_admitted");
    }
    if (allowed && !allowed.has(widgetId)) {
      return notAllowed(`${field}.widgetId`, widgetId, "not_in_allowed_widgets");
    }
    if (
      widget.config !== undefined &&
      widget.config !== null &&
      (typeof widget.config !== "object" || Array.isArray(widget.config))
    ) {
      return invalid(`${field}.config`, "type");
    }
    const grid = validateGrid(widget, manifest, field, document.breakpoint, columns);
    if (grid) return grid;
  }
  return { ok: true };
}

/** A one-line message for a validator result or a gateway error body. */
export function describeValidation(result) {
  if (!result || result.ok) return "";
  if (result.code === WIDGET_NOT_ALLOWED) {
    return `${WIDGET_NOT_ALLOWED} ${result.widgetId ?? ""} (${result.reason ?? "not allowed"})`.trim();
  }
  return `${LAYOUT_INVALID} ${result.field ?? ""} (${result.reason ?? "invalid"})`.trim();
}
