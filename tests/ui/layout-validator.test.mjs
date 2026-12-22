// Client-side layout validation (blueprint UI §2.2/§7): one test per error
// code, mirroring the gateway's LAYOUT_INVALID / WIDGET_NOT_ALLOWED contract.

import assert from "node:assert/strict";
import { test } from "node:test";

import {
  LAYOUT_INVALID,
  WIDGET_NOT_ALLOWED,
  describeValidation,
  validateLayoutDocument,
} from "../../ui/layout/validator.js";

const registry = {
  widgets: {
    "history.table": {
      id: "history.table",
      capability: "attestation.history",
      roles: ["Owner", "Operator", "Verifier", "Auditor"],
      minSize: { w: 4, h: 3 },
    },
    "seal.form": {
      id: "seal.form",
      capability: "attestation.seal",
      roles: ["Owner", "Operator"],
      minSize: { w: 4, h: 6 },
    },
  },
};

const context = {
  registry,
  capabilities: ["attestation.history", "attestation.seal"],
  role: "Operator",
};

const document = (widgets, extra = {}) => ({
  layoutVersion: 1,
  breakpoint: "desktop",
  widgets,
  ...extra,
});

const placed = (widgetId, extra = {}) => ({ widgetId, x: 0, y: 0, w: 4, h: 6, ...extra });

const reasonOf = (result) => {
  assert.equal(result.ok, false);
  return result.reason;
};

test("a well-formed document is accepted", () => {
  assert.deepEqual(validateLayoutDocument(document([placed("history.table"), placed("seal.form", { x: 4 })]), context), { ok: true });
});

test("LAYOUT_INVALID: shape and version", () => {
  assert.equal(reasonOf(validateLayoutDocument(null, context)), "type");
  assert.equal(reasonOf(validateLayoutDocument(document([], { layoutVersion: 2 }), context)), "version");
  assert.equal(reasonOf(validateLayoutDocument(document([], { breakpoint: "watch" }), context)), "breakpoint");
  assert.equal(reasonOf(validateLayoutDocument(document([], { widgets: "nope" }), context)), "type");
});

test("LAYOUT_INVALID: a widget entry", () => {
  assert.equal(reasonOf(validateLayoutDocument(document([{}]), context)), "required");
  assert.equal(reasonOf(validateLayoutDocument(document([placed("nope.widget")]), context)), "unknown_widget");
  assert.equal(reasonOf(validateLayoutDocument(document([placed("history.table"), placed("history.table")]), context)), "duplicate");
  assert.equal(reasonOf(validateLayoutDocument(document([placed("history.table", { config: [] })]), context)), "type");
});

test("LAYOUT_INVALID: grid bounds and minimum size", () => {
  assert.equal(reasonOf(validateLayoutDocument(document([{ widgetId: "history.table" }]), context)), "required");
  assert.equal(reasonOf(validateLayoutDocument(document([placed("history.table", { w: 3 })]), context)), "min_size");
  assert.equal(reasonOf(validateLayoutDocument(document([placed("seal.form", { h: 2 })]), context)), "min_size");
  assert.equal(reasonOf(validateLayoutDocument(document([placed("history.table", { x: 10 })]), context)), "columns");
  assert.equal(reasonOf(validateLayoutDocument(document([placed("history.table", { x: -1 })]), context)), "type");
});

test("LAYOUT_INVALID: tablet and mobile carry no grid fields, and a user document no governance", () => {
  assert.equal(reasonOf(validateLayoutDocument(document([{ widgetId: "history.table", x: 0 }], { breakpoint: "tablet" }), context)), "breakpoint");
  assert.deepEqual(
    validateLayoutDocument(document([{ widgetId: "history.table" }], { breakpoint: "mobile" }), context),
    { ok: true },
    "order-only entries are valid",
  );
  assert.equal(reasonOf(validateLayoutDocument(document([], { allowedWidgets: ["history.table"] }), context)), "forbidden");
});

test("WIDGET_NOT_ALLOWED: capability, role and the Owner's allowed subset", () => {
  const capability = validateLayoutDocument(document([placed("seal.form")]), { ...context, capabilities: ["attestation.history"] });
  assert.deepEqual(capability, {
    ok: false,
    code: WIDGET_NOT_ALLOWED,
    field: "widgets[0].widgetId",
    widgetId: "seal.form",
    reason: "capability_not_enabled",
  });

  const role = validateLayoutDocument(document([placed("seal.form")]), { ...context, role: "Auditor" });
  assert.equal(role.code, WIDGET_NOT_ALLOWED);
  assert.equal(role.reason, "role_not_admitted");

  const allowed = validateLayoutDocument(document([placed("seal.form")]), { ...context, allowedWidgets: ["history.table"] });
  assert.equal(allowed.code, WIDGET_NOT_ALLOWED);
  assert.equal(allowed.reason, "not_in_allowed_widgets");

  // The role check is case-insensitive, like the gateway's.
  assert.deepEqual(validateLayoutDocument(document([placed("seal.form")]), { ...context, role: "operator" }), { ok: true });
});

test("describeValidation renders the code with its field or reason", () => {
  assert.equal(describeValidation({ ok: true }), "");
  assert.equal(
    describeValidation({ ok: false, code: LAYOUT_INVALID, field: "widgets[1].w", reason: "columns" }),
    "LAYOUT_INVALID widgets[1].w (columns)",
  );
  assert.equal(
    describeValidation({ ok: false, code: WIDGET_NOT_ALLOWED, widgetId: "seal.form", reason: "role_not_admitted" }),
    "WIDGET_NOT_ALLOWED seal.form (role_not_admitted)",
  );
});
