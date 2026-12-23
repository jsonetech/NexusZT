// Registry truth (F1 exit criterion): a widget is announced only when this
// build ships its renderer. ui/registry.json is the generated catalog the
// gateway validates profiles against and the UI composes from; announcing a
// widget with no renderer would promise a card that can only show the empty
// placeholder (DESIGN.md §12: "Un widget sin renderer NO DEBE aparecer en la
// galería").
//
// The rule is enforced as one equality - registry ids = renderer ids - so
// neither side can drift alone: a new manifest without a renderer fails, and a
// renderer for an unregistered widget fails too.

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { createAllRenderers } from "../../ui/widgets/renderers.js";

import { readProfile } from "./helpers/profile-toml.mjs";

const REGISTRY = JSON.parse(
  readFileSync(new URL("../../ui/registry.json", import.meta.url), "utf8"),
);

test("every registered widget has a renderer and every renderer is registered", () => {
  assert.deepEqual(
    [...createAllRenderers().keys()].sort(),
    Object.keys(REGISTRY.widgets).sort(),
  );
});

test("the catalog is not empty, so the equality above is not vacuous", () => {
  assert.ok(Object.keys(REGISTRY.widgets).length >= 10);
  assert.ok(createAllRenderers().size >= 10);
});

test("every widget a shipped profile composes is registered with a renderer", () => {
  const renderers = createAllRenderers();
  for (const profileId of ["haccp", "ai-act"]) {
    const profile = readProfile(profileId);
    for (const entry of profile.home) {
      const widgetId = typeof entry === "string" ? entry : entry.widget;
      assert.ok(REGISTRY.widgets[widgetId], `${profileId}: ${widgetId} is in the registry`);
      assert.ok(renderers.has(widgetId), `${profileId}: ${widgetId} has a renderer`);
    }
  }
});

test("the widgets withdrawn in F1 stay out until their renderer exists", () => {
  // The F1 decision per widget: these six were registered with no renderer and
  // are not composed by a shipped profile, so they were removed from the
  // catalog (no announced widget without renderer). Re-adding one means
  // writing its renderer, its contract and a11y tests, and dropping it here.
  const withdrawn = [
    "admin.profile",
    "chart.series",
    "help.panel",
    "info.claim",
    "sync.status",
    "verify.result",
  ];
  for (const id of withdrawn) {
    assert.equal(REGISTRY.widgets[id], undefined, `${id} is not announced`);
    assert.equal(createAllRenderers().has(id), false, `${id} has no renderer`);
  }
});

test("every registered widget declares the single capability it renders", () => {
  for (const [id, manifest] of Object.entries(REGISTRY.widgets)) {
    assert.equal(typeof manifest.capability, "string", id);
    assert.ok(manifest.capability.length > 0, id);
  }
});
