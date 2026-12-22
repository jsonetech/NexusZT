// Pure grid geometry (blueprint UI §2.2): clamping to the 12 columns, minimum
// sizes, packing, push-down collision resolution and the keyboard math.

import assert from "node:assert/strict";
import { test } from "node:test";

import {
  GRID_COLUMNS,
  clampRect,
  cloneWidgets,
  describePosition,
  findWidget,
  gridArea,
  hasOverlap,
  keyboardIntent,
  moveWidget,
  overlaps,
  packWidgets,
  placeWidget,
  pushDown,
  resizeWidget,
} from "../../ui/grid/geometry.js";

const widget = (id, x, y, w, h, extra = {}) => ({ id, widgetId: id, x, y, w, h, ...extra });

test("the grid is 12 columns", () => {
  assert.equal(GRID_COLUMNS, 12);
});

test("clampRect keeps a widget inside the grid and above its minimum size", () => {
  assert.deepEqual(clampRect(widget("a", 0, 0, 20, 2)), widget("a", 0, 0, 12, 2));
  // Too far right: pulled back to the last column the width allows.
  assert.deepEqual(clampRect(widget("a", 10, 0, 5, 2)), widget("a", 7, 0, 5, 2));
  // Negative position: pinned to the origin.
  assert.deepEqual(clampRect(widget("a", -3, -4, 4, 4)), widget("a", 0, 0, 4, 4));
  // Minimum size from the manifest.
  assert.deepEqual(clampRect(widget("a", 0, 0, 1, 1, { minW: 4, minH: 3 })), widget("a", 0, 0, 4, 3, { minW: 4, minH: 3 }));
  // On a one-column breakpoint even a widget with a wider minimum fits.
  assert.equal(clampRect(widget("a", 0, 0, 8, 6, { minW: 4 }), { columns: 1 }).w, 1);
  // Fractional or missing values are rounded, not trusted.
  assert.deepEqual(clampRect({ id: "a", x: 2.6, y: 1.2, w: 3.4, h: 2.5 }), { id: "a", x: 3, y: 1, w: 3, h: 3 });
});

test("overlaps only counts real shared cells", () => {
  const a = widget("a", 0, 0, 4, 4);
  assert.equal(overlaps(a, widget("b", 3, 3, 2, 2)), true);
  assert.equal(overlaps(a, widget("b", 4, 0, 4, 4)), false, "touching edges do not overlap");
  assert.equal(overlaps(a, widget("b", 0, 4, 4, 4)), false);
  assert.equal(hasOverlap([a, widget("b", 4, 0, 4, 4)]), false);
  assert.equal(hasOverlap([a, widget("b", 2, 2, 4, 4)]), true);
});

test("gridArea and describePosition translate a rectangle", () => {
  const rect = widget("a", 2, 3, 5, 4);
  assert.deepEqual(gridArea(rect), { gridColumn: "3 / span 5", gridRow: "4 / span 4" });
  assert.equal(describePosition(rect), "column 3, row 4, 5 by 4");
});

test("packWidgets places in order without overlap, wrapping at the grid width", () => {
  const widgets = [widget("a", 0, 0, 8, 3), widget("b", 0, 0, 4, 2), widget("c", 0, 0, 6, 2)];
  const packed = packWidgets(widgets, { columns: 12 });
  assert.deepEqual(packed.map((w) => w.id), ["a", "b", "c"], "order is preserved");
  assert.equal(hasOverlap(packed), false);
  assert.deepEqual([packed[0].x, packed[0].y], [0, 0]);
  assert.deepEqual([packed[1].x, packed[1].y], [8, 0], "b fills the gap right of a");
  assert.deepEqual([packed[2].x, packed[2].y], [0, 3], "c moves below when the row is full");
});

test("packWidgets stacks full-width widgets on one column", () => {
  const packed = packWidgets([widget("a", null, null, null, 3), widget("b", null, null, null, 2)], { columns: 1 });
  assert.deepEqual(packed.map(({ x, y, w }) => ({ x, y, w })), [
    { x: 0, y: 0, w: 1 },
    { x: 0, y: 3, w: 1 },
  ]);
});

test("packWidgets keeps a locked widget at its explicit position", () => {
  const packed = packWidgets([widget("a", 4, 2, 4, 2, { locked: true }), widget("b", 0, 0, 4, 2)], { columns: 12 });
  assert.deepEqual([packed[0].x, packed[0].y], [4, 2]);
  assert.deepEqual([packed[1].x, packed[1].y], [0, 0], "b packs into the free space, not over the lock");
});

test("pushDown moves colliding widgets below the moved one, cascading", () => {
  const layout = [widget("a", 0, 0, 4, 4), widget("b", 0, 2, 4, 4), widget("c", 0, 4, 4, 4)];
  const next = pushDown(layout, "a");
  assert.equal(hasOverlap(next), false);
  assert.equal(next[0].y, 0);
  assert.equal(next[1].y, 4, "b starts below a");
  assert.equal(next[2].y, 8, "c is pushed below b");
  assert.equal(layout[1].y, 2, "the input layout is not mutated");
});

test("pushDown refuses to displace a locked widget", () => {
  const layout = [widget("a", 0, 0, 4, 4), widget("b", 0, 2, 4, 4, { locked: true })];
  assert.equal(pushDown(layout, "a"), null);
});

test("placeWidget clamps the target and resolves the collisions", () => {
  const layout = [widget("a", 0, 0, 4, 4), widget("b", 4, 0, 4, 4)];
  const next = placeWidget(layout, "a", { x: 4, y: 0 }, { columns: 12 });
  assert.equal(hasOverlap(next), false);
  assert.equal(findWidget(next, "b").y, 4, "b is pushed below the moved a");
  // Out of bounds is clamped, not rejected.
  const clamped = placeWidget(layout, "a", { x: 20, y: 0 }, { columns: 12 });
  assert.equal(findWidget(clamped, "a").x, 8);
  // A locked widget cannot be placed.
  const locked = [widget("a", 0, 0, 4, 4, { locked: true })];
  assert.equal(placeWidget(locked, "a", { x: 2, y: 0 }), null);
});

test("moveWidget clamps at the edges and keeps the layout overlap-free", () => {
  const layout = [widget("a", 10, 0, 2, 2), widget("b", 0, 0, 2, 2)];
  const right = moveWidget(layout, "a", 5, 0, { columns: 12 });
  assert.equal(findWidget(right, "a").x, 10, "cannot leave the grid");
  const left = moveWidget(layout, "a", -4, 0, { columns: 12 });
  assert.equal(findWidget(left, "a").x, 6);
  assert.equal(hasOverlap(left), false);
  const up = moveWidget(layout, "a", 0, -3, { columns: 12 });
  assert.equal(findWidget(up, "a").y, 0);
});

test("resizeWidget never shrinks below the minimum size or past the grid", () => {
  const layout = [widget("a", 0, 0, 4, 4, { minW: 3, minH: 2 }), widget("b", 0, 6, 4, 2)];
  const shrink = resizeWidget(layout, "a", -10, -10, { columns: 12 });
  assert.deepEqual([findWidget(shrink, "a").w, findWidget(shrink, "a").h], [3, 2]);
  const grow = resizeWidget(layout, "a", 20, 2, { columns: 12 });
  assert.equal(findWidget(grow, "a").w, 12);
  assert.equal(hasOverlap(grow), false);
});

test("the keyboard matrix: arrows move, Shift+arrows resize, Enter commits, Escape cancels", () => {
  assert.deepEqual(keyboardIntent({ key: "ArrowRight" }), { type: "move", dx: 1, dy: 0 });
  assert.deepEqual(keyboardIntent({ key: "ArrowUp" }), { type: "move", dx: 0, dy: -1 });
  assert.deepEqual(keyboardIntent({ key: "ArrowDown", shiftKey: true }), { type: "resize", dw: 0, dh: 1 });
  assert.deepEqual(keyboardIntent({ key: "ArrowLeft", shiftKey: true }), { type: "resize", dw: -1, dh: 0 });
  assert.deepEqual(keyboardIntent({ key: "Enter" }), { type: "commit" });
  assert.deepEqual(keyboardIntent({ key: "Escape" }), { type: "cancel" });
  assert.equal(keyboardIntent({ key: "ArrowRight", ctrlKey: true }), null, "browser shortcuts stay theirs");
  assert.equal(keyboardIntent({ key: "a" }), null);
});

test("cloneWidgets copies the entries, not the array only", () => {
  const layout = [widget("a", 0, 0, 4, 4)];
  const copy = cloneWidgets(layout);
  copy[0].x = 5;
  assert.equal(layout[0].x, 0);
});
