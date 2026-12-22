// Client side of the layout resolver (blueprint UI §2.2): normalizing the
// gateway's resolved answer for the grid and translating source/reason labels.

import assert from "node:assert/strict";
import { test } from "node:test";

import {
  hiddenReasonLabel,
  isLegacyAnswer,
  normalizeLayoutAnswer,
  sourceLabel,
} from "../../ui/layout/resolver.js";

const registry = {
  widgets: {
    "history.table": {
      id: "history.table",
      capability: "attestation.history",
      titleKey: "widget.history.title",
      defaultSize: { w: 8, h: 6 },
      minSize: { w: 4, h: 3 },
    },
    "kpi.counter": {
      id: "kpi.counter",
      capability: "attestation.history",
      titleKey: "widget.kpi.title",
      defaultSize: { w: 3, h: 2 },
      minSize: { w: 2, h: 2 },
    },
  },
};

const answer = (widgets, extra = {}) => ({
  profileId: "demo",
  legacy: false,
  breakpoint: "desktop",
  source: "role",
  layout: { layoutVersion: 1, breakpoint: "desktop", widgets },
  hidden: [],
  ...extra,
});

test("a legacy answer stays legacy and renders nothing", () => {
  const legacy = { profileId: null, legacy: true, breakpoint: "desktop", source: null, layout: null, hidden: [] };
  assert.equal(isLegacyAnswer(legacy), true);
  assert.equal(isLegacyAnswer(answer([])), false);
  assert.equal(isLegacyAnswer(null), true);
  assert.deepEqual(normalizeLayoutAnswer(legacy, { registry }), {
    legacy: true,
    profileId: null,
    breakpoint: "desktop",
    source: null,
    widgets: [],
    hidden: [],
  });
});

test("desktop entries keep their position and gain the manifest size, title and governance", () => {
  const normalized = normalizeLayoutAnswer(
    answer([
      { widgetId: "history.table", x: 0, y: 0, w: 8, h: 6, locked: true, config: { pageSize: 50 } },
      { widgetId: "kpi.counter", x: 8, y: 0, w: 3, h: 2, required: true },
    ]),
    { registry },
  );
  assert.equal(normalized.legacy, false);
  assert.equal(normalized.source, "role");
  const [history, kpi] = normalized.widgets;
  assert.deepEqual(
    { id: history.id, x: history.x, y: history.y, w: history.w, h: history.h, minW: history.minW, minH: history.minH },
    { id: "history.table", x: 0, y: 0, w: 8, h: 6, minW: 4, minH: 3 },
  );
  assert.equal(history.titleKey, "widget.history.title");
  assert.equal(history.capability, "attestation.history");
  assert.equal(history.locked, true);
  assert.equal(kpi.required, true);
  assert.deepEqual(kpi.config, null);
});

test("order-only breakpoints are packed at full width in order", () => {
  const normalized = normalizeLayoutAnswer(
    answer(
      [{ widgetId: "history.table" }, { widgetId: "kpi.counter" }],
      { breakpoint: "tablet", layout: { layoutVersion: 1, breakpoint: "tablet", widgets: [{ widgetId: "history.table" }, { widgetId: "kpi.counter" }] } },
    ),
    { registry },
  );
  assert.deepEqual(
    normalized.widgets.map(({ x, y, w, h }) => ({ x, y, w, h })),
    [
      { x: 0, y: 0, w: 6, h: 6 },
      { x: 0, y: 6, w: 6, h: 2 },
    ],
    "full width, stacked, manifest default heights",
  );
});

test("desktop entries a stored layout left without coordinates are packed, not dropped", () => {
  const normalized = normalizeLayoutAnswer(
    answer([{ widgetId: "history.table" }, { widgetId: "kpi.counter" }]),
    { registry },
  );
  assert.equal(normalized.widgets.length, 2);
  assert.deepEqual([normalized.widgets[0].x, normalized.widgets[0].y], [0, 0]);
  assert.deepEqual(
    [normalized.widgets[1].x, normalized.widgets[1].y],
    [8, 0],
    "the next widget packs beside the first at its manifest width",
  );
});

test("the hidden list is kept as the gateway sent it", () => {
  const hidden = [{ widgetId: "audit.export", reason: "capability_not_enabled" }];
  assert.deepEqual(normalizeLayoutAnswer(answer([], { hidden }), { registry }).hidden, hidden);
});

test("sourceLabel and hiddenReasonLabel go through the vocabulary when it has the key", () => {
  assert.equal(sourceLabel("user"), "Your layout");
  assert.equal(sourceLabel("profile"), "Profile layout");
  assert.equal(sourceLabel("watch"), "Layout");
  assert.equal(sourceLabel("role", (key, fallback) => (key === "layout.source.role" ? "Rol" : fallback)), "Rol");

  assert.equal(hiddenReasonLabel("role_not_admitted"), "not available for your role");
  assert.equal(hiddenReasonLabel("unknown"), "unavailable");
  assert.equal(
    hiddenReasonLabel("capability_not_enabled", (key, fallback) => (key.endsWith("capability_not_enabled") ? "sin capacidad" : fallback)),
    "sin capacidad",
  );
});
