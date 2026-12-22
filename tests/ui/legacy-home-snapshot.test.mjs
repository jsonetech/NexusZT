// M1 migration snapshot (blueprint UI section 12, F1-M1): the seal.form and
// history.table widgets must render exactly the DOM of the inline sections they
// replace. The baseline was captured from ui/index.html before the migration by
// tests/ui/helpers/capture-legacy-home.mjs and is committed; this test also
// proves the fixture still matches the page it was captured from.

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { createVocab } from "../../ui/shell/vocabulary.js";
import { hasOverlap } from "../../ui/grid/geometry.js";
import { LEGACY_HOME_WIDGETS, legacyLayoutWidgets } from "../../ui/layout/home.js";
import { createWidgetRenderers } from "../../ui/widgets/renderers.js";
import { mount as mountHistoryTable } from "../../ui/widgets/history.table/render.js";
import { RECEIPT_KINDS, mount as mountSealForm } from "../../ui/widgets/seal.form/render.js";

import { BASELINE, captureLegacyHome } from "./helpers/capture-legacy-home.mjs";
import { createDocument, serialize, serializeChildren } from "./helpers/mini-dom.mjs";

const asLf = (text) => String(text).replace(/\r\n/g, "\n");
const baselineText = asLf(readFileSync(BASELINE, "utf8"));

/** The `[widgetId]` sections of the baseline fixture. */
function baselineSections(text) {
  const sections = new Map();
  let current = null;
  for (const line of text.split("\n")) {
    const header = /^\[([a-z0-9.]+)\]$/.exec(line);
    if (header) {
      current = header[1];
      sections.set(current, []);
      continue;
    }
    if (!current || line.startsWith("#")) continue;
    sections.get(current).push(line);
  }
  return new Map([...sections].map(([id, lines]) => [id, lines.join("\n").trimEnd()]));
}

const baseline = baselineSections(baselineText);

/** A widget context with the real no-profile vocabulary and a stub gateway. */
function widgetContext(overrides = {}) {
  return {
    widgetId: "seal.form",
    widget: null,
    config: {},
    vocab: createVocab({}),
    api: {
      sealReceipt: async () => ({ ok: true, status: 200, json: {}, text: "" }),
      listReceipts: async () => ({ ok: true, status: 200, json: [], text: "" }),
    },
    perms: { role: "Owner", canSeal: true, canExport: true, canAdmin: true, canViewPii: true },
    actions: {},
    navigate() {},
    telemetry: { emit() {} },
    ...overrides,
  };
}

function mountInMiniDom(render, overrides = {}) {
  const document = createDocument();
  const container = document.createElement("div");
  document.body.appendChild(container);
  const handle = render(container, widgetContext(overrides));
  return { document, container, handle };
}

const tick = () => new Promise((resolve) => setTimeout(resolve, 0));

// ------------------------------------------------------------- mini-dom

test("mini-dom serializes attributes in order, collapses text and resolves ids", () => {
  const document = createDocument();
  const box = document.createElement("div");
  box.setAttribute("id", "box");
  box.setAttribute("class", "a b");
  box.classList.add("c");
  box.classList.toggle("b");
  const label = document.createElement("label");
  const strong = document.createElement("strong");
  label.append("Hello ", strong);
  strong.textContent = "world";
  box.append(label, " tail");
  document.body.appendChild(box);

  assert.equal(document.getElementById("box"), box);
  assert.equal(document.getElementById("missing"), null);
  assert.equal(
    serialize(box),
    [
      '<div id="box" class="a c">',
      "  <label>",
      "    Hello",
      "    <strong>world</strong>",
      "  </label>",
      "  tail",
      "</div>",
    ].join("\n"),
  );
});

test("mini-dom textContent reads and writes text, and the serializer escapes it", () => {
  const document = createDocument();
  const paragraph = document.createElement("p");
  paragraph.textContent = "a < b & c";
  assert.equal(paragraph.textContent, "a < b & c");
  assert.equal(serialize(paragraph), "<p>a &lt; b &amp; c</p>");
  paragraph.textContent = "";
  assert.equal(paragraph.childNodes.length, 0);
});

// ------------------------------------------------------------- baseline

test("the committed baseline still matches ui/index.html", () => {
  assert.equal(baselineText, asLf(captureLegacyHome()));
});

// ------------------------------------------------------------- snapshots

for (const [widgetId, render] of [
  ["seal.form", mountSealForm],
  ["history.table", mountHistoryTable],
]) {
  test(`${widgetId} renders exactly the legacy baseline`, () => {
    const { container } = mountInMiniDom(render, { widgetId });
    assert.ok(baseline.has(widgetId), `the baseline has a ${widgetId} section`);
    assert.equal(serializeChildren(container), baseline.get(widgetId));
  });
}

// ------------------------------------------------------------- behavior

test("seal.form seals the selected kind and payload and shows the answer", async () => {
  const calls = [];
  const api = {
    sealReceipt: async (kindCode, payload) => {
      calls.push({ kindCode, payload });
      return { ok: true, status: 200, json: { receipt_id: "r1", position: 3 }, text: "" };
    },
  };
  const { document } = mountInMiniDom(mountSealForm, { api });

  const kind = document.getElementById("acp-receipt-kind");
  assert.deepEqual(
    kind.children.map((option) => [option.value, option.textContent]),
    RECEIPT_KINDS.map((entry) => [String(entry.code), `${entry.code} - ${entry.name}`]),
    "the kind select is fed from the receipt-kind table",
  );
  kind.value = "3";
  document.getElementById("acp-receipt-payload").value = '{"note":"reviewed"}';
  document.getElementById("acp-receipt-append-btn").click();
  await tick();

  assert.deepEqual(calls, [{ kindCode: 3, payload: { note: "reviewed" } }]);
  assert.equal(
    document.getElementById("acp-verify-pre").textContent,
    JSON.stringify({ receipt_id: "r1", position: 3 }, null, 2),
  );
});

test("seal.form refuses a payload that is not JSON and posts nothing", async () => {
  const calls = [];
  const api = {
    sealReceipt: async (...args) => {
      calls.push(args);
      return { ok: true, status: 200, json: {}, text: "" };
    },
  };
  const { document } = mountInMiniDom(mountSealForm, { api });
  document.getElementById("acp-receipt-payload").value = "{not json";
  document.getElementById("acp-receipt-append-btn").click();
  await tick();
  assert.equal(calls.length, 0);
  assert.equal(
    document.getElementById("acp-verify-pre").textContent,
    "Invalid JSON: the payload must be one JSON object.",
  );
});

test("history.table opens, loads the receipts and closes", async () => {
  const calls = [];
  const api = {
    listReceipts: async () => {
      calls.push("/admin/acp/receipts");
      return { ok: true, status: 200, json: [{ id: "r1" }], text: "" };
    },
  };
  const { document } = mountInMiniDom(mountHistoryTable, { widgetId: "history.table", api });
  const dialog = document.getElementById("acp-receipts-dialog");
  const output = document.getElementById("acp-receipts-pre");
  assert.equal(output.textContent, "Loading receipts...");

  document.getElementById("acp-receipts-btn").click();
  assert.equal(dialog.open, true);
  assert.equal(output.textContent, "Loading receipts...");
  await tick();
  assert.deepEqual(calls, ["/admin/acp/receipts"]);
  assert.equal(output.textContent, JSON.stringify([{ id: "r1" }], null, 2));

  document.getElementById("acp-receipts-close").click();
  assert.equal(dialog.open, false);
});

test("destroy empties the container of both widgets", () => {
  for (const render of [mountSealForm, mountHistoryTable]) {
    const { container, handle } = mountInMiniDom(render);
    assert.ok(container.childNodes.length > 0);
    handle.destroy();
    assert.equal(container.childNodes.length, 0);
  }
});

// ------------------------------------------------------------- composition

test("the renderer map wires exactly the migrated widgets", () => {
  const renderers = createWidgetRenderers();
  assert.deepEqual([...renderers.keys()].sort(), ["history.table", "seal.form"]);
  for (const render of renderers.values()) assert.equal(typeof render, "function");
});

test("the legacy home layout composes the migrated widgets from their manifests", () => {
  const registry = JSON.parse(
    readFileSync(new URL("../../ui/registry.json", import.meta.url), "utf8"),
  );
  const widgets = legacyLayoutWidgets(registry, "desktop");
  assert.deepEqual(
    widgets.map((widget) => widget.widgetId),
    [...LEGACY_HOME_WIDGETS],
  );
  for (const widget of widgets) {
    const manifest = registry.widgets[widget.widgetId];
    assert.equal(widget.w, manifest.defaultSize.w);
    assert.equal(widget.h, manifest.defaultSize.h);
    assert.equal(widget.capability, manifest.capability);
    assert.equal(widget.titleKey, manifest.titleKey);
  }
  assert.equal(hasOverlap(widgets), false, "packed widgets never overlap");
});

test("the legacy home layout is one column wide on mobile", () => {
  const registry = JSON.parse(
    readFileSync(new URL("../../ui/registry.json", import.meta.url), "utf8"),
  );
  const widgets = legacyLayoutWidgets(registry, "mobile");
  assert.equal(widgets.length, LEGACY_HOME_WIDGETS.length);
  for (const widget of widgets) {
    assert.equal(widget.w, 1);
    assert.equal(widget.x, 0);
  }
});
