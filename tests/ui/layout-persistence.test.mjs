// Layout persistence (blueprint UI §2.2): the versioned document sent to the
// gateway and the error shapes the toolbar shows.

import assert from "node:assert/strict";
import { test } from "node:test";

import {
  describeLayoutError,
  fromLayoutDocument,
  parseLayoutDocument,
  toLayoutDocument,
} from "../../ui/layout/persistence.js";

const widgets = [
  { id: "history.table", widgetId: "history.table", x: 0, y: 0, w: 8, h: 6, config: { pageSize: 50 }, locked: true, required: true, minW: 4, minH: 3 },
  { id: "kpi.counter", widgetId: "kpi.counter", x: 8, y: 0, w: 3, h: 2, config: null, locked: false, required: false, minW: 2, minH: 2 },
];

test("a desktop document keeps the grid position and the config, never the governance flags", () => {
  assert.deepEqual(toLayoutDocument(widgets, "desktop"), {
    layoutVersion: 1,
    breakpoint: "desktop",
    widgets: [
      { widgetId: "history.table", config: { pageSize: 50 }, x: 0, y: 0, w: 8, h: 6 },
      { widgetId: "kpi.counter", x: 8, y: 0, w: 3, h: 2 },
    ],
  });
});

test("a tablet or mobile document keeps only the order", () => {
  for (const breakpoint of ["tablet", "mobile"]) {
    const document = toLayoutDocument(widgets, breakpoint);
    assert.equal(document.breakpoint, breakpoint);
    assert.deepEqual(document.widgets.map((entry) => entry.widgetId), ["history.table", "kpi.counter"]);
    for (const entry of document.widgets) {
      assert.deepEqual(Object.keys(entry).filter((key) => ["x", "y", "w", "h"].includes(key)), []);
    }
  }
});

test("a document round-trips through fromLayoutDocument", () => {
  const document = toLayoutDocument(widgets, "desktop");
  const normalized = fromLayoutDocument(document);
  assert.deepEqual(
    normalized.widgets.map(({ widgetId, x, y, w, h, config }) => ({ widgetId, x, y, w, h, config })),
    [
      { widgetId: "history.table", x: 0, y: 0, w: 8, h: 6, config: { pageSize: 50 } },
      { widgetId: "kpi.counter", x: 8, y: 0, w: 3, h: 2, config: null },
    ],
  );
});

test("parseLayoutDocument accepts one JSON object and rejects broken or non-object JSON", () => {
  assert.deepEqual(parseLayoutDocument('{"layoutVersion":1}'), { ok: true, document: { layoutVersion: 1 } });
  assert.deepEqual(parseLayoutDocument("{ broken"), { ok: false });
  assert.deepEqual(parseLayoutDocument("[]"), { ok: false });
  assert.deepEqual(parseLayoutDocument("null"), { ok: false });
});

test("describeLayoutError reports the blueprint code with its field or reason", () => {
  assert.equal(
    describeLayoutError({ error: "LAYOUT_INVALID", field: "widgets[2].config.pageSize", code: "maximum" }),
    "LAYOUT_INVALID widgets[2].config.pageSize (maximum)",
  );
  assert.equal(
    describeLayoutError({ error: "WIDGET_NOT_ALLOWED", widgetId: "seal.form", reason: "role_not_admitted" }),
    "WIDGET_NOT_ALLOWED seal.form (role_not_admitted)",
  );
  assert.equal(describeLayoutError({ error: "profile_required" }), "profile_required - this tenant has no active profile.");
  assert.equal(describeLayoutError({ error: "unauthorized" }), "unauthorized");
  assert.equal(describeLayoutError(null), "LAYOUT_REQUEST_FAILED");
});
