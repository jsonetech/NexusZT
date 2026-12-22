// The registry contract of blueprint UI §2.3, checked over the generated
// ui/registry.json: the file is exactly what the generator produces and keeps
// the 1:1:1 invariants between widgets, capabilities and the mandatory states.

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import {
  CAPABILITIES,
  CLOSED_BY_VERSION,
  REGISTRY_FILE,
  REQUIRED_STATES,
  buildRegistry,
} from "../../scripts/ui/build-registry.mjs";

const text = readFileSync(REGISTRY_FILE, "utf8");
const registry = JSON.parse(text);
const widgets = registry.widgets ?? {};

test("ui/registry.json is exactly what build-registry.mjs generates", () => {
  // A Windows checkout may hand the file CRLF (core.autocrlf); the generator emits LF.
  const normalized = text.replace(/\r\n/g, "\n");
  assert.equal(normalized, buildRegistry().json, "run `node scripts/ui/build-registry.mjs`");
});

test("every capability has at least one widget or is closed by version", () => {
  const covered = new Set(Object.values(widgets).map((manifest) => manifest.capability));
  for (const capability of CAPABILITIES) {
    const hasWidget = covered.has(capability);
    const closed = capability in CLOSED_BY_VERSION;
    assert.ok(hasWidget !== closed, `${capability}: hasWidget=${hasWidget} closed=${closed}`);
  }
  for (const capability of covered) {
    assert.ok(CAPABILITIES.includes(capability), `widget references unknown capability ${capability}`);
    assert.ok(!(capability in CLOSED_BY_VERSION), `${capability} is closed by version but has a widget`);
  }
});

test("every widget has a unique id and belongs to exactly one capability", () => {
  const ids = Object.keys(widgets);
  assert.deepEqual(ids, [...new Set(ids)].sort(), "the widget ids are unique and sorted");
  assert.equal(
    new Set(Object.values(widgets).map((manifest) => manifest.id)).size,
    ids.length,
    "no two manifests share an id",
  );
  for (const [id, manifest] of Object.entries(widgets)) {
    assert.equal(manifest.id, id, "the map key repeats the manifest id");
    assert.equal(typeof manifest.capability, "string", `${id}: capability is a single id`);
    assert.ok(CAPABILITIES.includes(manifest.capability), `${id}: ${manifest.capability}`);
  }
});

test("every widget declares the four mandatory render states", () => {
  for (const [id, manifest] of Object.entries(widgets)) {
    assert.deepEqual([...manifest.states].sort(), [...REQUIRED_STATES].sort(), id);
  }
});
