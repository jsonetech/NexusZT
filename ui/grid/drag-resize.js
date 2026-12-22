// Pointer drag-move and drag-resize for one grid card (blueprint UI §2.2).
// The cell math lives in geometry.js; this module only tracks the pointer
// gesture and asks the grid to preview a rectangle.

/**
 * Binds move/resize gestures to a card.
 *
 * Options:
 * - `card`, `handle`, `resizeHandle`: the elements
 * - `editable()`: whether editing is on
 * - `getWidget()`: the card's current widget `{ id, x, y, w, h, locked }`
 * - `getMetrics()`: `{ cellWidth, rowHeight }` in pixels
 * - `preview(rect)`: the grid applies a rectangle, returns the applied widget or null
 * - `finish({ moved, cancelled, kind })`: the gesture ended
 */
export function bindCardDragResize(options) {
  const { card, handle, resizeHandle, editable, getWidget, getMetrics, preview, finish } = options;
  let gesture = null;

  function onPointerDown(kind) {
    return (event) => {
      if (event.pointerType === "mouse" && event.button !== 0) return;
      if (!editable()) return;
      const widget = getWidget();
      if (!widget || widget.locked) return;
      event.preventDefault();
      gesture = {
        kind,
        pointerId: event.pointerId,
        startX: event.clientX,
        startY: event.clientY,
        origin: { x: widget.x, y: widget.y, w: widget.w, h: widget.h },
        metrics: getMetrics(),
        moved: false,
      };
      card.classList.add("nx-grid-card--dragging");
      document.addEventListener("pointermove", onPointerMove);
      document.addEventListener("pointerup", onPointerUp);
      document.addEventListener("pointercancel", onPointerCancel);
      document.addEventListener("keydown", onKeyDown);
    };
  }

  function onPointerMove(event) {
    if (!gesture || event.pointerId !== gesture.pointerId) return;
    const { cellWidth, rowHeight } = gesture.metrics;
    const dx = Math.round((event.clientX - gesture.startX) / Math.max(1, cellWidth));
    const dy = Math.round((event.clientY - gesture.startY) / Math.max(1, rowHeight));
    if (dx === 0 && dy === 0 && !gesture.moved) return;
    const rect =
      gesture.kind === "move"
        ? { ...gesture.origin, x: gesture.origin.x + dx, y: gesture.origin.y + dy }
        : { ...gesture.origin, w: gesture.origin.w + dx, h: gesture.origin.h + dy };
    const applied = preview(rect);
    if (applied) {
      gesture.moved = true;
      event.preventDefault();
    }
  }

  function onPointerUp(event) {
    if (!gesture || event.pointerId !== gesture.pointerId) return;
    const ended = gesture;
    cleanup();
    finish({ moved: ended.moved, cancelled: false, kind: ended.kind });
  }

  function onPointerCancel() {
    if (!gesture) return;
    const ended = gesture;
    cleanup();
    finish({ moved: ended.moved, cancelled: true, kind: ended.kind });
  }

  function onKeyDown(event) {
    if (!gesture || event.key !== "Escape") return;
    event.preventDefault();
    const ended = gesture;
    cleanup();
    finish({ moved: ended.moved, cancelled: true, kind: ended.kind });
  }

  function cleanup() {
    gesture = null;
    card.classList.remove("nx-grid-card--dragging");
    document.removeEventListener("pointermove", onPointerMove);
    document.removeEventListener("pointerup", onPointerUp);
    document.removeEventListener("pointercancel", onPointerCancel);
    document.removeEventListener("keydown", onKeyDown);
  }

  const onHandleDown = onPointerDown("move");
  const onResizeDown = onPointerDown("resize");
  handle?.addEventListener("pointerdown", onHandleDown);
  resizeHandle?.addEventListener("pointerdown", onResizeDown);

  return {
    isDragging: () => Boolean(gesture),
    destroy() {
      cleanup();
      handle?.removeEventListener("pointerdown", onHandleDown);
      resizeHandle?.removeEventListener("pointerdown", onResizeDown);
    },
  };
}
