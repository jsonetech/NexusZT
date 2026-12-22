// Breakpoint classes of the layout (blueprint UI §2.2): desktop >= 1200px,
// tablet 768-1199px, mobile below 768px.

import assert from "node:assert/strict";
import { test } from "node:test";

import { BREAKPOINT_CLASSES, breakpointFor, columnsFor, storesPositions } from "../../ui/grid/breakpoints.js";

test("breakpointFor maps widths to the three classes at the documented boundaries", () => {
  assert.equal(breakpointFor(0), "mobile");
  assert.equal(breakpointFor(767), "mobile");
  assert.equal(breakpointFor(768), "tablet");
  assert.equal(breakpointFor(1199), "tablet");
  assert.equal(breakpointFor(1200), "desktop");
  assert.equal(breakpointFor(3840), "desktop");
  assert.equal(breakpointFor(Number.NaN), "mobile");
  assert.equal(breakpointFor("900"), "tablet", "a numeric string counts");
});

test("the column count per class is 12 / 6 / 1", () => {
  assert.deepEqual(BREAKPOINT_CLASSES, ["mobile", "tablet", "desktop"]);
  assert.equal(columnsFor("desktop"), 12);
  assert.equal(columnsFor("tablet"), 6);
  assert.equal(columnsFor("mobile"), 1);
  assert.equal(columnsFor("watch"), 12, "an unknown class falls back to desktop");
});

test("only the desktop class stores exact positions", () => {
  assert.equal(storesPositions("desktop"), true);
  assert.equal(storesPositions("tablet"), false);
  assert.equal(storesPositions("mobile"), false);
});
