import assert from "node:assert/strict";
import test from "node:test";

import { ALL_OPS_WIDGETS } from "../../ui/harness/dock.js";
import { SlotRuntime } from "../../ui/harness/slots.js";

test("ALL_OPS_WIDGETS exposes all 13 unified Operations widgets without duplicates", () => {
  assert.equal(ALL_OPS_WIDGETS.length, 13);
  const ids = new Set(ALL_OPS_WIDGETS.map((w) => w.id));
  assert.equal(ids.size, 13);
  assert.ok(ids.has("agent.chat"));
  assert.ok(ids.has("system.terminal"));
  assert.ok(ids.has("harness.inspector"));
  assert.ok(ids.has("aiguard.scan"));
  assert.ok(ids.has("scope.scans"));
  assert.ok(ids.has("artex.tasks"));
});

test("SlotRuntime tears down previous occupant cleanly before remounting", () => {
  let destroyed = 0;
  const fakeDoc = {
    createElement: () => ({ className: "", textContent: "" }),
  };
  const container = {
    ownerDocument: fakeDoc,
    children: [],
    replaceChildren(...nodes) {
      this.children = nodes;
    },
  };
  const renderers = new Map([
    ["w1", () => ({ destroy: () => { destroyed += 1; } })],
    ["w2", () => ({ destroy: () => { destroyed += 10; } })],
  ]);
  const rt = new SlotRuntime(renderers);
  assert.equal(rt.mountInto("s1", "w1", container), true);
  assert.equal(rt.mountInto("s1", "w2", container), true);
  assert.equal(destroyed, 1);
  rt.destroyAll();
  assert.equal(destroyed, 11);
  assert.equal(rt.mountInto("s1", "missing", container), false);
});
