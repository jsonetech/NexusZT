// Pure geometry for the 12-column layout grid (blueprint UI §2.2): clamping,
// packing, collision push-down and the keyboard move/resize math. Nothing here
// touches the DOM, so the whole module is unit-testable in Node.

/** The grid width, in logical columns (mirrors the gateway's `GRID_COLUMNS`). */
export const GRID_COLUMNS = 12;

// A push-down cascade only ever moves widgets downwards; this bound is a guard
// against a malformed layout, not an expected limit.
const MAX_PUSH_PASSES = 500;

function toInt(value, fallback) {
  if (value === null || value === undefined || value === "") return fallback;
  const number = Number(value);
  return Number.isFinite(number) ? Math.round(number) : fallback;
}

function clamp(value, min, max) {
  return Math.min(max, Math.max(min, value));
}

/** The minimum size a widget declares, defaulting to 1x1. */
export function minSizeOf(widget, fallback = { w: 1, h: 1 }) {
  return {
    w: Math.max(1, toInt(widget?.minW, fallback.w ?? 1)),
    h: Math.max(1, toInt(widget?.minH, fallback.h ?? 1)),
  };
}

/**
 * Clamps one rectangle inside the grid: at least its minimum size (or the
 * grid width when that is narrower), at most `columns` wide, never off the
 * edge, never at a negative position.
 */
export function clampRect(rect, options = {}) {
  const columns = Math.max(1, toInt(options.columns, GRID_COLUMNS));
  const min = minSizeOf(rect, options.minSize);
  const w = clamp(toInt(rect?.w, min.w), Math.min(min.w, columns), columns);
  const h = Math.max(min.h, toInt(rect?.h, min.h));
  const x = clamp(toInt(rect?.x, 0), 0, columns - w);
  const y = Math.max(0, toInt(rect?.y, 0));
  return { ...rect, x, y, w, h };
}

/** Whether two placed rectangles share a cell. */
export function overlaps(a, b) {
  return a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h;
}

/** The widget with `id`, or null. */
export function findWidget(widgets, id) {
  return widgets.find((widget) => widget.id === id) ?? null;
}

/** The first widget of `widgets` that `rect` overlaps, ignoring `ignoreId`. */
export function collides(widgets, rect, ignoreId = null) {
  return widgets.find((widget) => widget.id !== ignoreId && overlaps(rect, widget)) ?? null;
}

/** Whether any two widgets of the layout overlap. */
export function hasOverlap(widgets) {
  for (let index = 0; index < widgets.length; index += 1) {
    for (let other = index + 1; other < widgets.length; other += 1) {
      if (overlaps(widgets[index], widgets[other])) return true;
    }
  }
  return false;
}

/** A copy of the layout whose entries are independent objects. */
export function cloneWidgets(widgets) {
  return widgets.map((widget) => ({ ...widget }));
}

/** CSS grid placement of a rectangle. */
export function gridArea(rect) {
  return {
    gridColumn: `${rect.x + 1} / span ${rect.w}`,
    gridRow: `${rect.y + 1} / span ${rect.h}`,
  };
}

/** Human position for the ARIA label and the live announcement. */
export function describePosition(rect) {
  return `column ${rect.x + 1}, row ${rect.y + 1}, ${rect.w} by ${rect.h}`;
}

/**
 * Packs widgets in order with first-fit placement. Used for order-only
 * breakpoints (tablet, mobile) and for entries a stored layout left without
 * coordinates. A locked widget with an explicit position keeps it.
 */
export function packWidgets(widgets, options = {}) {
  const columns = Math.max(1, toInt(options.columns, GRID_COLUMNS));
  const placed = [];
  for (const widget of widgets) {
    const sized = clampRect(widget, { columns });
    let rect = sized;
    const keep = widget.locked && Number.isInteger(widget.x) && Number.isInteger(widget.y);
    if (!keep) {
      rect = null;
      for (let y = 0; rect === null; y += 1) {
        for (let x = 0; x + sized.w <= columns; x += 1) {
          const candidate = { ...sized, x, y };
          if (!collides(placed, candidate)) {
            rect = candidate;
            break;
          }
        }
      }
    }
    placed.push({ ...widget, ...rect });
  }
  return placed;
}

/**
 * Pushes every widget that overlaps the one with `movedId` downwards until the
 * layout has no overlap. Returns a new layout, or null when a locked widget
 * would have to move (the caller then keeps the previous layout).
 */
export function pushDown(widgets, movedId) {
  const layout = cloneWidgets(widgets);
  const byId = new Map(layout.map((widget) => [widget.id, widget]));
  if (!byId.has(movedId)) return layout;
  const queue = [movedId];
  let passes = 0;
  while (queue.length > 0) {
    passes += 1;
    if (passes > MAX_PUSH_PASSES) return null;
    const current = byId.get(queue.shift());
    for (const other of layout) {
      if (other === current || !overlaps(current, other)) continue;
      if (other.locked) return null;
      other.y = current.y + current.h;
      queue.push(other.id);
    }
  }
  return layout;
}

/**
 * Places widget `id` at `rect` (clamped to the grid), pushing colliding
 * widgets down. Returns the new layout, or null when the widget is locked or
 * the move would displace a locked widget.
 */
export function placeWidget(widgets, id, rect, options = {}) {
  const index = widgets.findIndex((widget) => widget.id === id);
  if (index < 0 || widgets[index].locked) return null;
  const next = cloneWidgets(widgets);
  next[index] = clampRect({ ...next[index], ...rect }, options);
  return pushDown(next, id);
}

/** Moves a widget by grid cells. */
export function moveWidget(widgets, id, dx, dy, options = {}) {
  const widget = findWidget(widgets, id);
  if (!widget) return null;
  return placeWidget(widgets, id, { x: widget.x + dx, y: widget.y + dy }, options);
}

/** Grows or shrinks a widget by grid cells, never below its minimum size. */
export function resizeWidget(widgets, id, dw, dh, options = {}) {
  const widget = findWidget(widgets, id);
  if (!widget) return null;
  return placeWidget(widgets, id, { w: widget.w + dw, h: widget.h + dh }, options);
}

const ARROW_DELTAS = Object.freeze({
  ArrowLeft: [-1, 0],
  ArrowRight: [1, 0],
  ArrowUp: [0, -1],
  ArrowDown: [0, 1],
});

/**
 * The keyboard intent of a key event on a focused widget: arrows move,
 * Shift+arrows resize, Enter commits, Escape cancels. Browser shortcuts
 * (Ctrl/Cmd+arrow) are left alone.
 */
export function keyboardIntent(event = {}) {
  const key = String(event.key ?? "");
  if (key === "Enter") return { type: "commit" };
  if (key === "Escape") return { type: "cancel" };
  const delta = ARROW_DELTAS[key];
  if (!delta || event.ctrlKey || event.metaKey) return null;
  if (event.shiftKey) return { type: "resize", dw: delta[0], dh: delta[1] };
  return { type: "move", dx: delta[0], dy: delta[1] };
}
