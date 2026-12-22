// The 12-column grid engine (blueprint UI §2.2): one card per layout widget,
// positioned on a CSS grid, with pointer drag/resize and keyboard editing.
// Geometry lives in geometry.js; this module owns only the DOM and the state.

import {
  GRID_COLUMNS,
  clampRect,
  cloneWidgets,
  describePosition,
  findWidget,
  gridArea,
  keyboardIntent,
  moveWidget,
  placeWidget,
  resizeWidget,
} from "./geometry.js";
import { bindCardDragResize } from "./drag-resize.js";
import { icon } from "../design/icons.js";

function defaultMount(widget, container) {
  const empty = document.createElement("p");
  empty.className = "nx-widget-empty";
  empty.textContent = widget.widgetId;
  container.appendChild(empty);
}

/**
 * Creates the grid.
 *
 * Options: `widgets` (normalized layout entries), `mode` (`view`/`edit`),
 * `columns`, `positions` (whether the breakpoint stores positions), `vocab`,
 * `mountWidget(widget, container)` (wraps the widget in its error boundary),
 * `onChange(widgets)`, `onCommit(widgets)`, `onCancel()`.
 */
export function createGrid(options = {}) {
  const vocab = options.vocab ?? ((key, fallback) => fallback ?? key);
  const mountWidget = options.mountWidget ?? defaultMount;

  const element = document.createElement("div");
  element.className = "nx-grid";
  element.setAttribute("role", "group");
  element.setAttribute("aria-label", vocab("grid.label", "Dashboard"));

  const live = document.createElement("p");
  live.className = "nx-grid__live";
  live.setAttribute("aria-live", "polite");
  live.setAttribute("aria-atomic", "true");

  let columns = options.columns ?? GRID_COLUMNS;
  let positions = options.positions !== false;
  let widgets = (options.widgets ?? []).map((widget) => clampRect(widget, { columns }));
  let mode = options.mode === "edit" ? "edit" : "view";
  let cards = new Map();
  let editSnapshot = null;
  let gestureSnapshot = null;

  function titleOf(widget) {
    if (!widget) return "";
    if (widget.title) return widget.title;
    if (widget.titleKey) return vocab(widget.titleKey, widget.widgetId);
    return widget.widgetId;
  }

  function announce(message) {
    live.textContent = "";
    live.textContent = message;
  }

  function metrics() {
    const rect = element.getBoundingClientRect();
    const style = getComputedStyle(element);
    const rowHeight = parseFloat(style.getPropertyValue("--nx-grid-row-height")) || 24;
    const gap = parseFloat(style.getPropertyValue("--nx-grid-gap")) || 8;
    return {
      cellWidth: (rect.width || columns * 64) / columns,
      rowHeight: rowHeight + gap,
    };
  }

  function flagPill(text) {
    const pill = document.createElement("span");
    pill.className = "pill pill-muted";
    pill.textContent = text;
    return pill;
  }

  function renderCard(widget) {
    const entry = cards.get(widget.id);
    if (!entry) return;
    const area = gridArea(widget);
    entry.card.style.gridColumn = area.gridColumn;
    entry.card.style.gridRow = area.gridRow;
    entry.card.dataset.x = String(widget.x);
    entry.card.dataset.y = String(widget.y);
    entry.card.dataset.w = String(widget.w);
    entry.card.dataset.h = String(widget.h);
    entry.card.classList.toggle("nx-grid-card--locked", Boolean(widget.locked));
    entry.card.classList.toggle("nx-grid-card--required", Boolean(widget.required));
    entry.card.setAttribute(
      "aria-label",
      `${titleOf(widget)}: ${describePosition(widget)}`,
    );
    entry.card.setAttribute(
      "aria-readonly",
      mode === "edit" && !widget.locked && positions ? "false" : "true",
    );
    entry.flags.replaceChildren();
    if (widget.locked) entry.flags.appendChild(flagPill(vocab("grid.locked", "Locked")));
    if (widget.required) entry.flags.appendChild(flagPill(vocab("grid.required", "Required")));
    entry.handle.hidden = mode !== "edit" || Boolean(widget.locked) || !positions;
    entry.resize.hidden = mode !== "edit" || Boolean(widget.locked) || !positions;
  }

  function buildCard(widget) {
    const card = document.createElement("article");
    card.className = "nx-grid-card";
    card.dataset.widgetId = widget.widgetId;
    card.tabIndex = 0;
    card.setAttribute("role", "group");
    card.setAttribute("aria-roledescription", vocab("grid.widget", "widget"));

    const head = document.createElement("header");
    head.className = "nx-grid-card__head";
    const title = document.createElement("h3");
    title.className = "nx-grid-card__title";
    title.textContent = titleOf(widget);
    const flags = document.createElement("span");
    flags.className = "nx-grid-card__flags";

    const handle = document.createElement("button");
    handle.type = "button";
    handle.className = "nx-grid-card__handle";
    handle.dataset.dragHandle = "";
    handle.append(icon("grip"));
    handle.setAttribute("aria-label", `${vocab("grid.move", "Move")} ${title.textContent}`);

    const body = document.createElement("div");
    body.className = "nx-grid-card__body";

    const resize = document.createElement("button");
    resize.type = "button";
    resize.className = "nx-grid-card__resize";
    resize.dataset.resizeHandle = "";
    resize.append(icon("resize"));
    resize.setAttribute("aria-label", `${vocab("grid.resize", "Resize")} ${title.textContent}`);

    head.append(title, flags, handle);
    card.append(head, body, resize);

    const interaction = bindCardDragResize({
      card,
      handle,
      resizeHandle: resize,
      editable: () => mode === "edit" && positions,
      getWidget: () => findWidget(widgets, widget.id),
      getMetrics: metrics,
      preview: (rect) => previewRect(widget.id, rect),
      finish: (result) => finishGesture(widget.id, result),
    });

    card.addEventListener("keydown", (event) => onCardKeydown(event, widget.id));
    const mounted = mountWidget(widget, body);

    return {
      card,
      flags,
      handle,
      resize,
      destroy() {
        interaction.destroy();
        mounted?.destroy?.();
        card.remove();
      },
    };
  }

  function rebuild() {
    for (const entry of cards.values()) entry.destroy();
    cards = new Map();
    const fragment = document.createDocumentFragment();
    for (const widget of widgets) {
      const entry = buildCard(widget);
      cards.set(widget.id, entry);
      fragment.appendChild(entry.card);
    }
    element.replaceChildren(fragment, live);
    for (const widget of widgets) renderCard(widget);
  }

  function render() {
    const ids = widgets.map((widget) => widget.id);
    const current = [...cards.keys()];
    const same = ids.length === current.length && ids.every((id, index) => id === current[index]);
    if (same) {
      for (const widget of widgets) renderCard(widget);
    } else {
      rebuild();
    }
    element.dataset.count = String(widgets.length);
    element.dataset.mode = mode;
  }

  function previewRect(id, rect) {
    if (!gestureSnapshot) gestureSnapshot = cloneWidgets(widgets);
    const next = placeWidget(widgets, id, rect, { columns });
    if (!next) return null;
    widgets = next;
    render();
    return findWidget(widgets, id);
  }

  function finishGesture(id, result = {}) {
    if (!gestureSnapshot) return;
    const snapshot = gestureSnapshot;
    gestureSnapshot = null;
    if (result.cancelled || !result.moved) {
      widgets = snapshot;
      render();
      announce(vocab("grid.cancelled", "Changes discarded."));
      return;
    }
    const widget = findWidget(widgets, id);
    announce(`${titleOf(widget)}: ${describePosition(widget)}`);
    options.onChange?.(cloneWidgets(widgets));
  }

  function applyLayout(next) {
    widgets = next;
    render();
    options.onChange?.(cloneWidgets(widgets));
  }

  function onCardKeydown(event, id) {
    const intent = keyboardIntent(event);
    if (!intent) return;
    event.preventDefault();
    if (intent.type === "commit") {
      commit();
      return;
    }
    if (intent.type === "cancel") {
      cancel();
      return;
    }
    if (mode !== "edit") {
      announce(vocab("grid.readonly", "The layout is read-only; use Edit layout to move widgets."));
      return;
    }
    if (!positions) {
      announce(vocab("grid.desktop_only", "Positions are edited on the desktop breakpoint."));
      return;
    }
    const current = findWidget(widgets, id);
    if (!current || current.locked) {
      announce(vocab("grid.blocked", "Blocked by a locked widget."));
      return;
    }
    const next =
      intent.type === "move"
        ? moveWidget(widgets, id, intent.dx, intent.dy, { columns })
        : resizeWidget(widgets, id, intent.dw, intent.dh, { columns });
    if (!next) {
      announce(vocab("grid.blocked", "Blocked by a locked widget."));
      return;
    }
    applyLayout(next);
    announce(`${titleOf(current)}: ${describePosition(findWidget(widgets, id))}`);
  }

  function commit() {
    if (mode !== "edit") {
      announce(vocab("grid.no_changes", "No pending changes."));
      return;
    }
    options.onCommit?.(cloneWidgets(widgets));
  }

  function cancel() {
    if (gestureSnapshot) {
      widgets = gestureSnapshot;
      gestureSnapshot = null;
    }
    if (editSnapshot) {
      widgets = cloneWidgets(editSnapshot);
      editSnapshot = null;
    }
    render();
    setMode("view");
    announce(vocab("grid.cancelled", "Changes discarded."));
    options.onCancel?.();
  }

  function setMode(next) {
    mode = next === "edit" ? "edit" : "view";
    editSnapshot = mode === "edit" ? cloneWidgets(widgets) : null;
    gestureSnapshot = null;
    element.classList.toggle("nx-grid--edit", mode === "edit");
    for (const widget of widgets) renderCard(widget);
    element.dataset.mode = mode;
  }

  function setWidgets(next) {
    widgets = (next ?? []).map((widget) => clampRect(widget, { columns }));
    render();
  }

  function setColumns(next, storesPositions = positions) {
    columns = Math.max(1, next);
    positions = storesPositions !== false;
    widgets = widgets.map((widget) => clampRect(widget, { columns }));
    render();
  }

  function isDirty() {
    if (!editSnapshot) return false;
    return JSON.stringify(editSnapshot) !== JSON.stringify(widgets);
  }

  render();

  return {
    element,
    announce,
    getWidgets: () => cloneWidgets(widgets),
    getMode: () => mode,
    isDirty,
    setWidgets,
    setMode,
    setColumns,
    commit,
    cancel,
    focusWidget(id) {
      cards.get(id)?.card.focus();
    },
    destroy() {
      for (const entry of cards.values()) entry.destroy();
      cards = new Map();
      element.replaceChildren();
    },
  };
}
