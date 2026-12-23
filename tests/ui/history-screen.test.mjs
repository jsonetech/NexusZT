// S5 Historial and S6 Detalle (DESIGN.md §13, §24) as views of the shell: the
// full-view history (title row, filters, the §11.6 table, the §10.4 Chain,
// export), the detail of one record (Seal md, grouped full hash, prev hash,
// payload by schema, Chain context with each node's state, copy and export),
// the five states of §11.11 in both, and the keyboard path row -> detail ->
// back. Runs in the mini DOM: no browser, no network, no gateway.
//
// The table, the hash element and the data mapping are the history.table
// widget's (ui/widgets/history.table/view.js); this suite proves the screen
// composes them and the dialog keeps them green (receipt-views.test.mjs).

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { groupHash } from "../../ui/design/format.js";
import { SEAL_TEXT } from "../../ui/design/seal.js";
import { createHistory, payloadFields, schemaForPayload } from "../../ui/layout/history.js";
import { mountWidgetHome } from "../../ui/layout/home.js";
import { clearRegistryCache, setRegistry } from "../../ui/layout/registry.js";
import { createVocab } from "../../ui/shell/vocabulary.js";
import { createWidgetRenderers } from "../../ui/widgets/renderers.js";

import { createDocument } from "./helpers/mini-dom.mjs";

const REGISTRY = JSON.parse(readFileSync(new URL("../../ui/registry.json", import.meta.url), "utf8"));
const tick = () => new Promise((resolve) => setTimeout(resolve, 0));

// ---------------------------------------------------------------- fixtures

const PROFILE = {
  id: "haccp",
  name: "HACCP / professional kitchen",
  version: 1,
  capabilities: { items: ["attestation.seal", "attestation.history", "bundle.export"] },
  ui: {
    primary_schema: "haccp.temperature.v1",
    nav: [{ capability: "attestation.history", label_key: "nav.history" }],
    home: ["history.table"],
  },
  vocabulary: {},
  payload_schemas: [
    {
      id: "haccp.temperature.v1",
      kind_code: 7,
      fields: [
        { name: "milli_celsius", type: "int", required: true, unit: "mC" },
        { name: "sensor_id", type: "string", required: true, max_len: 64 },
        { name: "stage", type: "enum", required: true, values: ["storage", "cooking", "chilling"] },
        { name: "done", type: "bool", required: true },
      ],
    },
    {
      id: "haccp.cleaning.v1",
      kind_code: 7,
      fields: [
        { name: "area", type: "string", required: true },
        { name: "agent", type: "string", required: true },
      ],
    },
  ],
};

const signed = (seq, overrides = {}) => ({
  valid: true,
  selfConsistent: true,
  signedByTrustedKey: true,
  error: null,
  kid: "abcd1234abcd1234",
  alg: "Ed25519",
  payloadSha256: `a3f9${String(seq).padStart(4, "0")}c2e90ab77b0`,
  publicKeyHex: "00ff",
  signatureHex: "cafe",
  receipt: { kind: "decision", ts: "2026-12-22T09:30:00Z", sessionId: "s1", seq, prevHash: "1111", ruleId: "K1.allow" },
  ...overrides,
});

const answer = (entries) => ({ available: true, count: entries.length, receipts: entries });

/** The gateway envelope of a receipts answer (`gwRequest` shape). */
const receiptsAnswer = (entries) => ({ ok: true, status: 200, json: answer(entries), text: "" });

/** A record carrying an attested payload and its commitment. */
const withPayload = (seq, payload) =>
  signed(seq, {
    receipt: {
      kind: "domain_attestation",
      ts: "2026-12-22T09:30:00Z",
      sessionId: "s1",
      seq,
      prevHash: "1111",
      ruleId: "V0.sealed_attestation",
      payload,
      finalOutcome: { kindCode: 7, attestationCommitment: "deadbeefdeadbeefdeadbeefdeadbeef" },
    },
  });

// ---------------------------------------------------------------- harness

function find(node, className) {
  if (node.nodeType === 1 && node.classList?.contains(className)) return node;
  for (const child of node.childNodes ?? []) {
    const found = find(child, className);
    if (found) return found;
  }
  return null;
}

function findAll(node, className, out = []) {
  if (node.nodeType === 1 && node.classList?.contains(className)) out.push(node);
  for (const child of node.childNodes ?? []) findAll(child, className, out);
  return out;
}

/**
 * Mounts the screen and shows it. `responder` is what the gateway call
 * answers; every field of the screen options can be overridden.
 */
async function openScreen(overrides = {}) {
  const document = createDocument();
  const downloads = [];
  const screen = createHistory({
    document,
    vocab: createVocab({}),
    profile: PROFILE,
    api: { listTenantReceipts: async () => receiptsAnswer([signed(2), signed(1)]) },
    perms: { canExport: true },
    download: (filename, data) => downloads.push([filename, data]),
    ...overrides,
  });
  document.body.appendChild(screen.element);
  screen.setActive(true);
  await tick();
  return { document, screen, downloads };
}

/** The visible table rows, in table order. */
const tableRows = (screen) => findAll(screen.element, "nx-table")[0]?.children[2]?.children ?? [];

/** The S6 region of the screen. */
const recordOf = (screen) => find(screen.element, "nx-history__record");

// ---------------------------------------------------------------- S5 screen

test("S5: the title row, the filter, the count, the table, the Chain and the export", async () => {
  const { document, screen } = await openScreen();
  assert.equal(screen.element.dataset.testid, "history-screen");
  assert.equal(screen.element.hidden, false, "the shell showed it");

  const title = findAll(screen.element, "nx-history__title")[0];
  assert.equal(title.localName, "h1", "one h1 for the view");
  assert.equal(title.textContent, "History");

  assert.ok(document.getElementById("nx-history-filter"), "the filter field exists");
  assert.equal(find(screen.element, "nx-stat__value").textContent, "2", "the count figure");
  assert.equal(find(screen.element, "nx-stat__label").textContent, "receipts");

  const rows = tableRows(screen);
  assert.equal(rows.length, 2);
  const header = find(screen.element, "nx-table").children[1].children[0];
  assert.equal(header.children[0].getAttribute("aria-sort"), "descending", "newest first by default");
  for (const row of rows) {
    assert.equal(row.getAttribute("tabindex"), "0", "the whole row is a keyboard target");
    for (const cell of row.children) assert.ok(cell.getAttribute("data-label"), "every cell carries its label");
  }

  assert.ok(find(screen.element, "nx-chain"), "the Chain is the history spine");
  const exportButton = find(screen.element, "nx-history__actions").children[0];
  assert.equal(exportButton.textContent, "Export");
  assert.equal(exportButton.dataset.variant, "primary", "the region's primary action");
});

test("S5: sorting toggles aria-sort and the row order", async () => {
  const { screen } = await openScreen();
  find(screen.element, "nx-table__sort").click();
  const header = find(screen.element, "nx-table").children[1].children[0];
  assert.equal(header.children[0].getAttribute("aria-sort"), "ascending");
  assert.deepEqual(tableRows(screen).map((row) => row.children[0].textContent), ["1", "2"]);
});

test("S5: the filter narrows the rows and the Chain becomes loose dots", async () => {
  const { document, screen } = await openScreen();
  const filter = document.getElementById("nx-history-filter");
  filter.value = "a3f90002";
  filter.dispatchEvent({ type: "input" });
  assert.equal(tableRows(screen).length, 1);
  assert.equal(find(screen.element, "nx-chain").hasAttribute("data-filtered"), true);
  assert.equal(find(screen.element, "nx-stat__value").textContent, "1");
});

test("S5 export downloads the loaded answer, S6 export downloads the record", async () => {
  const { screen, downloads } = await openScreen();
  find(screen.element, "nx-history__actions").children[0].click();
  assert.equal(downloads.length, 1);
  assert.equal(downloads[0][0], "nexus-receipts.json");
  assert.equal(downloads[0][1].receipts.length, 2);

  tableRows(screen)[0].dispatchEvent({ type: "keydown", key: "Enter", preventDefault() {} });
  find(screen.element, "nx-history__actions").children[0].click();
  assert.equal(downloads.length, 2);
  assert.equal(downloads[1][0], "nexus-receipt.json");
  assert.equal(downloads[1][1].receipt.seq, 2);
});

// ---------------------------------------------------------------- S5 five states

test("S5 loading: six skeleton rows with the shape of the final table", async () => {
  let settle;
  const pending = new Promise((resolve) => {
    settle = resolve;
  });
  const document = createDocument();
  const screen = createHistory({ document, vocab: createVocab({}), profile: PROFILE, api: { listTenantReceipts: () => pending } });
  document.body.appendChild(screen.element);
  const loading = screen.refresh();
  const state = find(screen.element, "nx-state");
  assert.equal(state.dataset.state, "loading");
  assert.equal(findAll(state, "nx-skeleton").length, 6, "§24 S5: six skeleton rows");
  settle({ ok: true, status: 200, json: answer([]), text: "" });
  await loading;
});

test("S5 empty: what will appear here and the Register action", async () => {
  const navigated = [];
  const { screen } = await openScreen({
    api: { listTenantReceipts: async () => receiptsAnswer([]) },
    onNavigate: (capability) => navigated.push(capability),
  });
  const state = find(screen.element, "nx-state");
  assert.equal(state.dataset.state, "empty");
  assert.match(state.textContent, /Your sealed records appear here/);
  const action = find(state, "nx-button");
  assert.equal(action.textContent, "Register");
  action.click();
  assert.deepEqual(navigated, ["attestation.seal"]);
});

test("S5 error: what happened, a retry and a copyable code", async () => {
  const { screen } = await openScreen({
    api: { listTenantReceipts: async () => ({ ok: false, status: 500, json: null, text: "boom" }) },
  });
  const state = find(screen.element, "nx-state");
  assert.equal(state.dataset.state, "error");
  assert.match(state.textContent, /could not be loaded/);
  assert.equal(find(state, "nx-hash__text").textContent, "HTTP 500: boom");
  assert.equal(find(state, "nx-button").textContent, "Refresh");
});

test("S5 no permission: says who can grant it", async () => {
  const { screen } = await openScreen({
    api: { listTenantReceipts: async () => ({ ok: false, status: 403, json: null, text: "forbidden" }) },
  });
  const state = find(screen.element, "nx-state");
  assert.equal(state.dataset.state, "forbidden");
  assert.match(state.textContent, /Ask an Owner/);
});

test("S5 offline: the last copy stays visible and the reason is written", async () => {
  let online = true;
  const { screen } = await openScreen({
    api: {
      listTenantReceipts: async () => {
        if (!online) throw new Error("network down");
        return receiptsAnswer([signed(1)]);
      },
    },
  });
  assert.equal(tableRows(screen).length, 1);
  online = false;
  await screen.refresh();
  const state = find(screen.element, "nx-state");
  assert.equal(state.dataset.state, "offline");
  assert.match(state.textContent, /last loaded copy stays visible/);
  assert.equal(tableRows(screen).length, 1, "the copy is painted again");
});

// ---------------------------------------------------------------- S6 detail

test("S6: one record in full - Seal md, grouped hash, kind, sequence, prev hash, payload by schema", async () => {
  const entry = withPayload(2, { milli_celsius: 3500, sensor_id: "sensor-1", stage: "cooking", done: true });
  const { screen } = await openScreen({ api: { listTenantReceipts: async () => receiptsAnswer([entry]) } });

  tableRows(screen)[0].dispatchEvent({ type: "keydown", key: "Enter", preventDefault() {} });
  assert.equal(screen.view(), "detail");
  assert.equal(find(screen.element, "nx-history__list").hidden, true, "S5 steps aside");
  const record = recordOf(screen);
  assert.equal(record.hidden, false);

  const seal = find(record, "nx-seal");
  assert.equal(seal.dataset.state, "verified");
  assert.equal(seal.dataset.size, "md", "S6 shows the Seal md");
  assert.equal(find(seal, "nx-seal__verdict").textContent, SEAL_TEXT.verified);

  const hashes = findAll(record, "nx-hash__text");
  assert.equal(hashes[0].textContent, groupHash(entry.payloadSha256), "the full hash in groups of 4");
  assert.equal(hashes[0].textContent.includes(" "), true);
  assert.equal(hashes[1].textContent, "1111", "the previous hash, also copyable");

  const terms = findAll(record, "nx-session")[0].children.map((node) => node.children[0].textContent);
  for (const label of ["Payload hash", "Previous hash", "Kind", "Sequence", "Sealed at", "Key id"]) {
    assert.ok(terms.includes(label), `the data list carries ${label}`);
  }
  assert.deepEqual(terms.slice(0, 2), ["Payload hash", "Previous hash"], "hash and prev hash lead (§13 S6)");

  const payload = find(record, "nx-history__payload");
  const fields = findAll(payload, "nx-session")[0].children;
  const labels = fields.map((node) => node.children[0].textContent);
  assert.deepEqual(labels, ["Milli celsius", "Sensor id", "Stage", "Done"]);
  const values = fields.map((node) => node.children[1].textContent);
  assert.equal(values[0], `${new Intl.NumberFormat().format(3500)} mC`, "the integer keeps its unit");
  assert.equal(values[1], "sensor-1");
  assert.equal(values[2], "Cooking", "the enum is written, not raw");
  assert.equal(values[3], "Yes");
  assert.equal(payload.textContent.includes('"milli_celsius"'), false, "no raw JSON as the primary view");

  const technical = find(record, "nx-code");
  assert.ok(technical, "the raw receipt is kept as the technical detail");
  assert.equal(technical.parentNode.localName, "details", "collapsed, never the primary view");
});

test("S6: the payload commitment is shown when the log carries no payload", async () => {
  const entry = signed(1, {
    receipt: {
      ...signed(1).receipt,
      finalOutcome: { kindCode: 7, attestationCommitment: "deadbeefdeadbeefdeadbeefdeadbeef" },
    },
  });
  const { screen } = await openScreen({ api: { listTenantReceipts: async () => receiptsAnswer([entry]) } });
  tableRows(screen)[0].dispatchEvent({ type: "keydown", key: "Enter", preventDefault() {} });
  const payload = find(recordOf(screen), "nx-history__payload");
  assert.match(payload.textContent, /only the payload commitment/);
  assert.ok(find(payload, "nx-hash"), "the commitment is a copyable hash");
});

test("S6: the Chain context shows before/after with each node's verification status", async () => {
  const entries = [
    signed(1),
    signed(2, { signedByTrustedKey: false }),
    signed(3, { selfConsistent: false, valid: false }),
  ];
  const { screen } = await openScreen({ api: { listTenantReceipts: async () => receiptsAnswer(entries) } });
  const rows = tableRows(screen);
  // Descending: #3, #2, #1; open #2.
  rows[1].dispatchEvent({ type: "keydown", key: "Enter", preventDefault() {} });
  const chain = find(recordOf(screen), "nx-chain");
  assert.ok(chain);
  const items = chain.children;
  assert.equal(items.length, 3, "one node before, the record, one after");
  assert.deepEqual(
    items.map((item) => item.children[0].textContent.split(" ")[0]),
    ["#1", "#2", "#3"],
  );
  assert.deepEqual(
    items.map((item) => find(item, "nx-badge").textContent),
    ["Verified", "Issuer not confirmed", "Does not match"],
  );
  assert.equal(items[1].getAttribute("aria-current"), "true", "the record is marked, and only it");
  assert.equal(items[0].getAttribute("aria-current"), null);
});

test("S6: the full hash copies its ungrouped value and confirms on the button", async () => {
  const written = [];
  const saved = Object.getOwnPropertyDescriptor(globalThis, "navigator");
  Object.defineProperty(globalThis, "navigator", {
    configurable: true,
    value: { clipboard: { writeText: async (value) => written.push(value) } },
  });
  try {
    const entry = signed(1);
    const { screen } = await openScreen({ api: { listTenantReceipts: async () => receiptsAnswer([entry]) } });
    tableRows(screen)[0].dispatchEvent({ type: "keydown", key: "Enter", preventDefault() {} });
    const copy = findAll(recordOf(screen), "nx-hash__copy")[0];
    copy.click();
    await tick();
    assert.deepEqual(written, [entry.payloadSha256], "the clipboard gets the full value, not the groups");
    assert.equal(copy.textContent, "Copied");
    assert.equal(copy.dataset.copied, "true");
  } finally {
    if (saved) Object.defineProperty(globalThis, "navigator", saved);
    else delete globalThis.navigator;
  }
});

// ---------------------------------------------------------------- S6 five states

test("S6 empty: a record that does not exist or is not visible says so", async () => {
  const { screen } = await openScreen();
  screen.open("not-a-record");
  const state = find(recordOf(screen), "nx-state");
  assert.equal(state.dataset.state, "empty");
  assert.match(state.textContent, /does not exist or you have no access/);
  assert.equal(find(state, "nx-button").textContent, "Back to history");
});

test("S6 error and no permission answer with a code and with who can grant access", async () => {
  let responder = async () => receiptsAnswer([signed(1)]);
  const { screen } = await openScreen({ api: { listTenantReceipts: () => responder() } });
  screen.open(tableRows(screen)[0].dataset.receipt);

  responder = async () => ({ ok: false, status: 500, json: null, text: "boom" });
  await screen.refresh();
  let state = find(recordOf(screen), "nx-state");
  assert.equal(state.dataset.state, "error");
  assert.equal(find(state, "nx-hash__text").textContent, "HTTP 500: boom");

  responder = async () => ({ ok: false, status: 403, json: null, text: "forbidden" });
  await screen.refresh();
  state = find(recordOf(screen), "nx-state");
  assert.equal(state.dataset.state, "forbidden");
  assert.match(state.textContent, /Ask an Owner/);
});

test("S6 offline keeps the record on screen and writes the reason", async () => {
  let online = true;
  const { screen } = await openScreen({
    api: {
      listTenantReceipts: async () => {
        if (!online) throw new Error("network down");
        return receiptsAnswer([signed(1)]);
      },
    },
  });
  screen.open(tableRows(screen)[0].dataset.receipt);
  assert.ok(find(recordOf(screen), "nx-seal"));
  online = false;
  await screen.refresh();
  assert.ok(find(recordOf(screen), "nx-seal"), "the last copy stays");
  assert.match(find(recordOf(screen), "nx-history__offline").textContent, /Offline/);
});

test("S6 loading: the Seal's skeleton while the record loads", async () => {
  let settle;
  const pending = new Promise((resolve) => {
    settle = resolve;
  });
  let responder = async () => receiptsAnswer([signed(1)]);
  const { screen } = await openScreen({ api: { listTenantReceipts: () => responder() } });
  screen.open(tableRows(screen)[0].dataset.receipt);
  responder = () => pending;
  const loading = screen.refresh();
  const state = find(recordOf(screen), "nx-state");
  assert.equal(state.dataset.state, "loading");
  assert.ok(findAll(state, "nx-skeleton").length >= 2, "the skeleton has the Seal's shape");
  settle({ ok: true, status: 200, json: answer([signed(1)]), text: "" });
  await loading;
});

// ---------------------------------------------------------------- keyboard

test("keyboard: ArrowDown moves between rows, Enter opens, Esc returns the focus", async () => {
  const { document, screen } = await openScreen();
  const rows = tableRows(screen);
  rows[0].dispatchEvent({ type: "keydown", key: "ArrowDown", preventDefault() {} });
  assert.equal(document.activeElement, rows[1], "↓ moves to the next row");
  rows[1].dispatchEvent({ type: "keydown", key: "ArrowUp", preventDefault() {} });
  assert.equal(document.activeElement, rows[0], "↑ goes back");

  rows[0].dispatchEvent({ type: "keydown", key: "Enter", preventDefault() {} });
  assert.equal(screen.view(), "detail");
  recordOf(screen).dispatchEvent({ type: "keydown", key: "Escape", preventDefault() {} });
  assert.equal(screen.view(), "list");
  assert.equal(document.activeElement, rows[0], "Esc returns the focus to the row it came from");
});

// ---------------------------------------------------------------- shell view

function installGlobals() {
  const document = createDocument();
  const saved = { document: globalThis.document, window: globalThis.window };
  globalThis.document = document;
  globalThis.window = { innerWidth: 1280, addEventListener() {}, removeEventListener() {} };
  return {
    document,
    restore() {
      if (saved.document === undefined) delete globalThis.document;
      else globalThis.document = saved.document;
      if (saved.window === undefined) delete globalThis.window;
      else globalThis.window = saved.window;
    },
  };
}

function layoutAnswer(widgetIds) {
  return {
    profileId: "haccp",
    legacy: false,
    breakpoint: "desktop",
    source: "profile",
    layout: {
      layoutVersion: 1,
      breakpoint: "desktop",
      widgets: widgetIds.map((widgetId, index) => ({ widgetId, x: index * 6, y: 0, w: 4, h: 4 })),
    },
    hidden: [],
  };
}

async function mountHome({ legacy = false } = {}) {
  const globals = installGlobals();
  setRegistry(REGISTRY);
  const host = globals.document.createElement("section");
  globals.document.body.appendChild(host);
  const mounted = mountWidgetHome({
    host,
    legacy,
    profile: legacy ? null : PROFILE,
    profileId: legacy ? null : "haccp",
    identity: { role: "owner", email: "owner@example.com", tenantName: "Acme Foods" },
    renderers: createWidgetRenderers(),
    api: {},
    fetchLayout: async () => ({ ok: true, answer: layoutAnswer(["history.table"]) }),
  });
  await mounted.refresh();
  await tick();
  return {
    document: globals.document,
    host,
    mounted,
    cleanup() {
      mounted.destroy();
      globals.restore();
      clearRegistryCache();
    },
  };
}

test("the shell's history nav shows S5, and clicking it again returns to the home", async () => {
  const { host, mounted, cleanup } = await mountHome();
  try {
    assert.ok(mounted.getHistory(), "a profile home has the History screen");
    assert.equal(mounted.getHistory().element.hidden, true, "hidden until its nav entry is chosen");
    const navItem = findAll(host, "nx-nav__item").find((node) => node.dataset.capability === "attestation.history");
    assert.ok(navItem, "the profile nav declares attestation.history");
    navItem.click();
    assert.equal(mounted.getHistory().element.hidden, false);
    assert.equal(mounted.getToday().element.hidden, true, "the History screen is the view");
    navItem.click();
    assert.equal(mounted.getHistory().element.hidden, true);
    assert.equal(mounted.getToday().element.hidden, false, "the home comes back");
  } finally {
    cleanup();
  }
});

test("a legacy tenant keeps its home: no History screen is mounted", async () => {
  const { host, mounted, cleanup } = await mountHome({ legacy: true });
  try {
    assert.equal(mounted.getHistory(), null);
    let found = null;
    const walk = (node) => {
      if (node.nodeType === 1 && node.dataset?.testid === "history-screen") found = node;
      for (const child of node.childNodes ?? []) walk(child);
    };
    walk(host);
    assert.equal(found, null, "the legacy home has no S5 screen");
    assert.ok(mounted.getWidgets().length > 0, "and it still composes its legacy widgets");
  } finally {
    cleanup();
  }
});

// ---------------------------------------------------------------- payload

test("payloadFields: the tightest schema covers the payload, extras stay readable", () => {
  const payload = { area: "kitchen", agent: "bleach", note: "weekly" };
  assert.equal(schemaForPayload(PROFILE, payload).id, "haccp.cleaning.v1");
  const { schemaId, rows } = payloadFields(PROFILE, payload);
  assert.equal(schemaId, "haccp.cleaning.v1");
  assert.deepEqual(
    rows.map((row) => row.label),
    ["Area", "Agent", "Note"],
  );
  assert.equal(rows[2].value, "weekly", "a key the schema does not declare is still shown");

  const temperature = payloadFields(PROFILE, { milli_celsius: 1200, stage: "storage" });
  assert.equal(temperature.schemaId, "haccp.temperature.v1", "declared fields beat a partial cover");
  assert.equal(temperature.rows[0].value, `${new Intl.NumberFormat().format(1200)} mC`);
  assert.equal(temperature.rows[1].value, "Storage");
  assert.equal(schemaForPayload(PROFILE, null).id, "haccp.temperature.v1", "without a payload: the primary schema");
});
