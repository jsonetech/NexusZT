// M2 migration snapshot (blueprint UI section 12, F1-M2): every remaining
// dashboard section migrated to a widget must render exactly the DOM of the
// inline section it replaces. The baseline was captured from ui/index.html
// before the migration by tests/ui/helpers/capture-legacy-home.mjs and is
// committed; this test also proves the fixture still matches the page it was
// captured from.

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { LEGACY_HOME_WIDGETS, legacyLayoutWidgets } from "../../ui/layout/home.js";
import { createVocab } from "../../ui/shell/vocabulary.js";
import { mount as mountAdminUsers } from "../../ui/widgets/admin.users/render.js";
import { mount as mountAnchorStatus } from "../../ui/widgets/anchor.status/render.js";
import { mount as mountKpiCounter } from "../../ui/widgets/kpi.counter/render.js";
import { mount as mountQuickNav } from "../../ui/widgets/nav.quick/render.js";
import { createWidgetRenderers } from "../../ui/widgets/renderers.js";
import { loadTenantKey, mount as mountTenantKeys } from "../../ui/widgets/tenant.keys/render.js";

import {
  BASELINE,
  MIGRATED_SECTIONS_BASELINE,
  captureMigratedSections,
  parseBaselineSections,
} from "./helpers/capture-legacy-home.mjs";
import { createDocument, serializeChildren } from "./helpers/mini-dom.mjs";

const asLf = (text) => String(text).replace(/\r\n/g, "\n");
const baselineText = asLf(readFileSync(MIGRATED_SECTIONS_BASELINE, "utf8"));
const baseline = parseBaselineSections(baselineText);

const RENDERERS = [
  ["kpi.counter", mountKpiCounter],
  ["anchor.status", mountAnchorStatus],
  ["tenant.keys", mountTenantKeys],
  ["admin.users", mountAdminUsers],
  ["nav.quick", mountQuickNav],
];

const tick = () => new Promise((resolve) => setTimeout(resolve, 0));

/** A widget context with the real no-profile vocabulary and a stub gateway. */
function widgetContext(widgetId, overrides = {}) {
  return {
    widgetId,
    widget: null,
    config: {},
    vocab: createVocab({}),
    api: {
      gwRequest: async () => ({ ok: true, status: 200, json: {}, text: "" }),
      getTenantKeys: async () => ({ ok: true, status: 200, json: {}, text: "" }),
      listTenantUsers: async () => ({ ok: true, status: 200, json: [], text: "" }),
      revokeTenantUserSessions: async () => ({ ok: true, status: 200, json: { revoked: 0 }, text: "" }),
      updateTenantUser: async () => ({ ok: true, status: 200, json: {}, text: "" }),
    },
    perms: { role: "Owner", canSeal: true, canExport: true, canAdmin: true, canViewPii: true },
    actions: {},
    navigate() {},
    telemetry: { emit() {} },
    ...overrides,
  };
}

function mountInMiniDom(render, widgetId, overrides = {}) {
  const document = createDocument();
  const container = document.createElement("div");
  document.body.appendChild(container);
  const handle = render(container, widgetContext(widgetId, overrides));
  return { document, container, handle };
}

// ------------------------------------------------------------- baseline

test("the M2 inline sections are gone from ui/index.html (the frozen fixture is the guard)", () => {
  // M3 removed the inline path: the extractor finds no M2 section anymore.
  assert.deepEqual([...parseBaselineSections(captureMigratedSections()).keys()], []);
  assert.deepEqual(
    [...baseline.keys()].sort(),
    ["admin.users", "anchor.status", "kpi.counter", "nav.quick", "tenant.keys"],
    "the committed baseline still covers the five M2 widgets",
  );
});

test("the two baselines cover exactly the renderers and the legacy home", () => {
  const m1 = parseBaselineSections(asLf(readFileSync(BASELINE, "utf8")));
  const captured = [...m1.keys(), ...baseline.keys()].sort();
  assert.deepEqual(captured, [...createWidgetRenderers().keys()].sort());
  assert.deepEqual(captured, [...LEGACY_HOME_WIDGETS].sort());
});

// ------------------------------------------------------------- snapshots

for (const [widgetId, render] of RENDERERS) {
  test(`${widgetId} renders exactly the M2 legacy baseline`, () => {
    const { container } = mountInMiniDom(render, widgetId);
    assert.ok(baseline.has(widgetId), `the baseline has a ${widgetId} section`);
    assert.equal(serializeChildren(container), baseline.get(widgetId));
  });
}

// ------------------------------------------------------------- behavior

test("kpi.counter paints a measured zero and an explicit no-data state", () => {
  const { document, handle } = mountInMiniDom(mountKpiCounter, "kpi.counter");
  const value = document.getElementById("hud-tokens");
  const note = document.getElementById("hud-tokens-note");

  handle.set("tokens", 0);
  assert.equal(value.textContent, "0", "a measured zero is not 'no data'");
  assert.equal(value.title, "Measured: 0");
  assert.equal(note.hidden, true);

  handle.set("tokens", null);
  assert.equal(value.textContent, "No data");
  assert.equal(note.hidden, false);
  assert.equal(note.textContent, "No data yet");

  handle.set("ratio", 50, (v) => `${v.toFixed(1)}%`);
  assert.equal(document.getElementById("hud-ratio").textContent, "50.0%");
});

test("anchor.status fetches the latest landmark and shows the answer", async () => {
  const calls = [];
  const api = {
    gwRequest: async (path) => {
      calls.push(path);
      return { ok: true, status: 200, json: { tree_size: 7 }, text: "" };
    },
  };
  const { document } = mountInMiniDom(mountAnchorStatus, "anchor.status", { api });
  const output = document.getElementById("landmark-pre");

  document.getElementById("landmark-btn").click();
  assert.equal(output.textContent, "Fetching the latest landmark...");
  await tick();
  assert.deepEqual(calls, ["/v1/landmarks/latest"]);
  assert.equal(output.textContent, JSON.stringify({ tree_size: 7 }, null, 2));
  assert.equal(document.getElementById("landmark-sum-status").textContent, "ok");
  assert.equal(document.getElementById("landmark-sum-size").textContent, "7");
});

test("anchor.status asks for the tree size, encodes it and reports an HTTP error", async () => {
  const calls = [];
  const api = {
    gwRequest: async (path) => {
      calls.push(path);
      return { ok: false, status: 404, json: null, text: "not found" };
    },
  };
  const { document } = mountInMiniDom(mountAnchorStatus, "anchor.status", { api });
  const output = document.getElementById("landmark-pre");

  document.getElementById("landmark-size-btn").click();
  await tick();
  assert.deepEqual(calls, []);
  assert.equal(output.textContent, "Enter a tree size first.");

  document.getElementById("landmark-tree-size").value = "7/9";
  document.getElementById("landmark-size-btn").click();
  await tick();
  assert.deepEqual(calls, ["/v1/landmarks/7%2F9"]);
  assert.equal(output.textContent, "HTTP 404: not found");
});

test("nav.quick navigates to the linked view", () => {
  const navigated = [];
  const { container } = mountInMiniDom(mountQuickNav, "nav.quick", {
    navigate: (view, label) => navigated.push([view, label]),
  });
  const rack = container.children[0];
  assert.equal(rack.children.length, 4);
  rack.children[1].click();
  assert.deepEqual(navigated, [["toon", "TOON"]]);
});

test("admin.users renders rows and runs the role change through the shared section", async () => {
  const calls = [];
  const api = {
    listTenantUsers: async () => ({
      ok: true,
      status: 200,
      json: [{ id: "u1", email: "owner@example.com", role: "owner" }],
      text: "",
    }),
    updateTenantUser: async (id, body) => {
      calls.push([id, body]);
      return { ok: true, status: 200, json: { role: "auditor" }, text: "" };
    },
    revokeTenantUserSessions: async () => ({ ok: true, status: 200, json: { revoked: 2 }, text: "" }),
  };
  const { document } = mountInMiniDom(mountAdminUsers, "admin.users", { api, perms: { role: "owner" } });

  document.getElementById("admin-refresh-btn").click();
  await tick();
  const list = document.getElementById("admin-users-list");
  assert.equal(list.children.length, 1);
  const row = list.children[0];
  assert.equal(row.className, "nx-admin-user");
  assert.equal(document.getElementById("admin-status").textContent, "Loaded.");

  const controls = row.children[1];
  controls.children[0].value = "auditor";
  controls.children[1].click();
  await tick();
  assert.deepEqual(calls, [["u1", { role: "auditor" }]]);
  assert.equal(document.getElementById("admin-status").textContent, "Role changed to auditor.");
});

test("admin.users refuses the reload to a non-owner without calling the gateway", async () => {
  let called = false;
  const api = {
    listTenantUsers: async () => {
      called = true;
      return { ok: true, status: 200, json: [], text: "" };
    },
  };
  const { document } = mountInMiniDom(mountAdminUsers, "admin.users", { api, perms: { role: "operator" } });

  document.getElementById("admin-refresh-btn").click();
  await tick();
  assert.equal(called, false);
  assert.equal(document.getElementById("admin-error").hidden, false);
  assert.equal(
    document.getElementById("admin-error").textContent,
    "FORBIDDEN - only the Owner can manage users.",
  );
});

test("tenant.keys paints the key answer and explains a 404", async () => {
  const { document, handle } = mountInMiniDom(mountTenantKeys, "tenant.keys");

  await loadTenantKey(handle.elements, {
    getTenantKeys: async () => ({
      ok: true,
      status: 200,
      json: { kid: "k1", fingerprint: "ab:cd", scope: "tenant", publicKey: "00ff" },
      text: "",
    }),
  });
  assert.equal(document.getElementById("admin-key-kid").textContent, "k1");
  assert.equal(document.getElementById("admin-key-fingerprint").textContent, "ab:cd");
  assert.equal(document.getElementById("admin-key-scope").textContent, "tenant");
  const publicKey = document.getElementById("admin-key-public");
  assert.equal(publicKey.hidden, false);
  assert.equal(publicKey.textContent, "publicKey (hex)\n00ff");

  await loadTenantKey(handle.elements, {
    getTenantKeys: async () => ({ ok: false, status: 404, json: null, text: "" }),
  });
  assert.equal(
    document.getElementById("admin-key-kid").textContent,
    "NO_SIGNING_KEY - run `nexus-gateway --setup`",
  );
});

// ------------------------------------------------------------- composition

test("the legacy home admits only the widgets the role may see", () => {
  const registry = JSON.parse(
    readFileSync(new URL("../../ui/registry.json", import.meta.url), "utf8"),
  );
  assert.deepEqual(
    legacyLayoutWidgets(registry, "desktop", { role: "owner" }).map((widget) => widget.widgetId),
    [...LEGACY_HOME_WIDGETS],
  );
  const operator = legacyLayoutWidgets(registry, "desktop", { role: "operator" });
  assert.ok(!operator.some((widget) => widget.widgetId === "admin.users"));
  assert.ok(!operator.some((widget) => widget.widgetId === "tenant.keys"));
  assert.ok(operator.some((widget) => widget.widgetId === "kpi.counter"));
});
