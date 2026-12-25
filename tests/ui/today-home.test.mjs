// S2 Hoy (DESIGN.md §13): the profile home screen - title row with the
// org ▸ space context, the four key figures of §11.12 (pending, deviations,
// last sealed, anchoring), the recent records and the quick actions, each data
// region with the five states of §11.11 - plus the two widgets it mounts:
// history.timeline (§12: the Chain grouped by day) and profile.summary
// (§12: profile, version, capabilities). Runs in the mini DOM: no browser, no
// network, no gateway.

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { FIGURES, MAX_FIGURES_PER_ROW, createToday } from "../../ui/layout/today.js";
import { mountWidgetHome } from "../../ui/layout/home.js";
import { clearRegistryCache, setRegistry } from "../../ui/layout/registry.js";
import { createVocab } from "../../ui/shell/vocabulary.js";
import { mount as mountTimeline, groupByDay, receiptsView } from "../../ui/widgets/history.timeline/render.js";
import {
  capabilitiesOf,
  mount as mountSummary,
  profileView,
} from "../../ui/widgets/profile.summary/render.js";
import { createWidgetRenderers } from "../../ui/widgets/renderers.js";

import { createDocument } from "./helpers/mini-dom.mjs";

const REGISTRY = JSON.parse(readFileSync(new URL("../../ui/registry.json", import.meta.url), "utf8"));
const tick = () => new Promise((resolve) => setTimeout(resolve, 0));

// ---------------------------------------------------------------- harness

function installGlobals() {
  const document = createDocument();
  const saved = { document: globalThis.document, window: globalThis.window };
  globalThis.document = document;
  globalThis.window = {
    innerWidth: 1280,
    addEventListener() {},
    removeEventListener() {},
  };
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

const PROFILE = {
  id: "haccp",
  name: "HACCP / professional kitchen",
  version: 1,
  capabilities: { items: ["attestation.seal", "attestation.history", "bundle.verify", "bundle.export"] },
  ui: {
    nav: [
      { capability: "attestation.seal", label_key: "nav.seal" },
      { capability: "attestation.history", label_key: "nav.history" },
    ],
    home: ["seal.form", "history.table"],
  },
  vocabulary: {},
};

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

/** The signed receipt entry shape `GET /v1/acp/receipts` returns. */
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

const receiptsAnswer = (entries) => ({ ok: true, status: 200, json: { count: entries.length, receipts: entries }, text: "" });

async function mountHome({ api = {}, home = ["seal.form", "history.table"], nav = PROFILE.ui.nav } = {}) {
  const globals = installGlobals();
  setRegistry(REGISTRY);
  const host = globals.document.createElement("section");
  globals.document.body.appendChild(host);
  const mounted = mountWidgetHome({
    host,
    legacy: false,
    profile: { ...PROFILE, ui: { ...PROFILE.ui, nav, home } },
    profileId: "haccp",
    identity: { role: "owner", email: "owner@example.com", tenantName: "Acme Foods" },
    renderers: createWidgetRenderers(),
    api,
    fetchLayout: async () => ({ ok: true, answer: layoutAnswer(home) }),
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

// ---------------------------------------------------------------- DOM helpers

function findAll(node, predicate, out = []) {
  if (node.nodeType === 1 && predicate(node)) out.push(node);
  for (const child of node.childNodes ?? []) {
    if (child.nodeType === 1) findAll(child, predicate, out);
  }
  return out;
}

const byClass = (root, name) => findAll(root, (el) => el.classList?.contains(name));
const byTestId = (root, id) => findAll(root, (el) => el.dataset?.testid === id)[0] ?? null;
const figureEl = (root, id) => findAll(root, (el) => el.dataset?.figure === id)[0] ?? null;
const figureValue = (root, id) => figureEl(root, id)?.children[0].textContent;
const figurePeriod = (root, id) => figureEl(root, id)?.children[2].textContent;

// ---------------------------------------------------------------- S2 structure

test("S2 Hoy: the title row carries the org ▸ space context and the Register action", async () => {
  const { mounted, cleanup } = await mountHome();
  try {
    const today = mounted.getToday();
    assert.ok(today, "a profile home has the S2 today screen");
    const title = byClass(today.element, "nx-today__title")[0];
    assert.equal(title.localName, "h1", "one h1 for the view");
    assert.equal(title.textContent, "Today");
    const context = byTestId(today.element, "today-context");
    assert.match(context.textContent, /Acme Foods/);
    assert.match(context.textContent, /HACCP \/ professional kitchen/);
    const register = findAll(today.element, (el) => el.dataset?.action === "register")[0];
    assert.equal(register.textContent, "Register");
    assert.equal(register.dataset.variant, "primary", "one primary action per region");
  } finally {
    cleanup();
  }
});

test("S2 Hoy: exactly the four S2 figures - pending, deviations, last sealed, anchoring", async () => {
  const { mounted, cleanup } = await mountHome();
  try {
    const today = mounted.getToday();
    assert.deepEqual([...today.figures.keys()], ["pending", "deviations", "last_sealed", "anchor"]);
    assert.deepEqual([...FIGURES], [...today.figures.keys()]);
    assert.ok(FIGURES.length <= MAX_FIGURES_PER_ROW, "§11.12: at most four per row");
    for (const id of FIGURES) {
      const figure = figureEl(today.element, id);
      assert.equal(figure.children.length, 3, `${id}: value, label and period`);
      assert.ok(figure.children[1].textContent.length > 0, `${id}: the label is written`);
    }
  } finally {
    cleanup();
  }
});

test("S2 Hoy: the figures read the tenant receipt log and the published landmark", async () => {
  const rows = [signed(3), signed(2, { signedByTrustedKey: false }), signed(1, { selfConsistent: false, valid: false })];
  const { mounted, cleanup } = await mountHome({
    api: {
      listTenantReceipts: async () => receiptsAnswer(rows),
      gwRequest: async (path) => {
        assert.equal(path, "/v1/landmarks/latest");
        return { ok: true, status: 200, json: { tree_size: 7, fetched_at: "2026-12-22T09:30:00Z" }, text: "" };
      },
    },
  });
  try {
    const today = mounted.getToday();
    // verified + unknown_issuer + invalid: two are not verified, one is a deviation.
    assert.equal(figureValue(today.element, "pending"), "2");
    assert.equal(figurePeriod(today.element, "pending"), "not verified");
    assert.equal(figureValue(today.element, "deviations"), "1");
    assert.equal(figurePeriod(today.element, "deviations"), "do not match");
    assert.notEqual(figureValue(today.element, "last_sealed"), "—");
    assert.notEqual(figurePeriod(today.element, "last_sealed"), "");
    assert.equal(figureValue(today.element, "anchor"), "7");
    assert.match(figurePeriod(today.element, "anchor"), /tree size/);
  } finally {
    cleanup();
  }
});

test("S2 Hoy: without data a figure is an em dash and a reason, never an invented zero", async () => {
  const { mounted, cleanup } = await mountHome({
    api: {
      listTenantReceipts: async () => receiptsAnswer([]),
      gwRequest: async () => ({ ok: false, status: 404, json: { error: "no landmark" }, text: "not found" }),
    },
  });
  try {
    const today = mounted.getToday();
    for (const id of FIGURES) {
      assert.equal(figureValue(today.element, id), "—", `${id}: an em dash, not 0`);
      assert.notEqual(figurePeriod(today.element, id), "", `${id}: the reason is written`);
      assert.equal(figureEl(today.element, id).children[0].dataset.empty, "true");
    }
    assert.equal(figurePeriod(today.element, "pending"), "no records yet");
    assert.equal(figurePeriod(today.element, "anchor"), "no landmark published yet");
  } finally {
    cleanup();
  }
});

test("S2 Hoy: a measured zero is shown as 0 once records exist", async () => {
  const { mounted, cleanup } = await mountHome({
    api: {
      listTenantReceipts: async () => receiptsAnswer([signed(1)]),
      gwRequest: async () => ({ ok: true, status: 200, json: { tree_size: 0 }, text: "" }),
    },
  });
  try {
    const today = mounted.getToday();
    assert.equal(figureValue(today.element, "pending"), "0");
    assert.equal(figureValue(today.element, "deviations"), "0");
    assert.equal(figureEl(today.element, "deviations").children[0].dataset.empty, undefined);
  } finally {
    cleanup();
  }
});

// ---------------------------------------------------------------- five states

test("S2 Hoy loading: skeletons with the shape of the final figures", async () => {
  let settle;
  const pending = new Promise((resolve) => {
    settle = resolve;
  });
  const { mounted, cleanup } = await mountHome({
    api: { listTenantReceipts: () => pending },
  });
  try {
    const today = mounted.getToday();
    assert.equal(byClass(today.element, "nx-today__skeleton").length >= 3, true);
    assert.equal(figurePeriod(today.element, "pending"), "loading");
    settle(receiptsAnswer([]));
    await tick();
  } finally {
    cleanup();
  }
});

test("S2 Hoy error: what happened, a retry and a copyable code", async () => {
  const { mounted, cleanup } = await mountHome({
    api: { listTenantReceipts: async () => ({ ok: false, status: 500, json: null, text: "boom" }) },
  });
  try {
    const today = mounted.getToday();
    const state = byClass(today.element, "nx-state")[0];
    assert.equal(state.dataset.state, "error");
    assert.match(state.textContent, /could not be loaded/);
    assert.equal(byClass(state, "nx-hash__text")[0].textContent, "HTTP 500: boom");
    assert.equal(byClass(state, "nx-button")[0].textContent, "Retry");
    assert.equal(figureValue(today.element, "pending"), "—");
    assert.equal(figurePeriod(today.element, "pending"), "could not load");
  } finally {
    cleanup();
  }
});

test("S2 Hoy no permission: says who can grant it", async () => {
  const { mounted, cleanup } = await mountHome({
    api: { listTenantReceipts: async () => ({ ok: false, status: 403, json: null, text: "forbidden" }) },
  });
  try {
    const today = mounted.getToday();
    const state = byClass(today.element, "nx-state")[0];
    assert.equal(state.dataset.state, "forbidden");
    assert.match(state.textContent, /Ask an Owner/);
    assert.equal(figurePeriod(today.element, "pending"), "no permission");
  } finally {
    cleanup();
  }
});

test("S2 Hoy offline: the last loaded copy stays and the reason is written", async () => {
  let online = true;
  const { mounted, cleanup } = await mountHome({
    api: {
      listTenantReceipts: async () => {
        if (!online) throw new Error("network down");
        return receiptsAnswer([signed(1)]);
      },
      gwRequest: async () => ({ ok: true, status: 200, json: { tree_size: 2 }, text: "" }),
    },
  });
  try {
    const today = mounted.getToday();
    assert.equal(figureValue(today.element, "pending"), "0");
    online = false;
    await mounted.getToday().refresh();
    assert.equal(figureValue(today.element, "pending"), "0", "the last copy stays");
    assert.match(figurePeriod(today.element, "pending"), /offline/);
    const state = byClass(today.element, "nx-state")[0];
    assert.equal(state.dataset.state, "offline");
    assert.match(state.textContent, /last loaded copy stays visible/);
    assert.equal(byClass(today.element, "nx-timeline__day").length > 0, true, "the chain is painted again");
  } finally {
    cleanup();
  }
});

test("S2 Hoy empty: what will appear here and one action", async () => {
  const { mounted, cleanup } = await mountHome({
    api: {
      listTenantReceipts: async () => receiptsAnswer([]),
      gwRequest: async () => ({ ok: false, status: 404, json: null, text: "" }),
    },
  });
  try {
    const today = mounted.getToday();
    const state = byClass(today.element, "nx-state")[0];
    assert.equal(state.dataset.state, "empty");
    assert.match(state.textContent, /Your sealed records appear here/);
    assert.equal(byClass(state, "nx-button")[0].textContent, "Refresh");
  } finally {
    cleanup();
  }
});

// ---------------------------------------------------------------- actions

test("S2 Hoy Register: narrows the layout to the sealing widget and focuses it", async () => {
  const { mounted, document, cleanup } = await mountHome();
  try {
    const register = findAll(mounted.getToday().element, (el) => el.dataset?.action === "register")[0];
    register.click();
    assert.deepEqual(
      mounted.getWidgets().map((widget) => widget.widgetId),
      ["seal.form"],
      "the grid shows the sealing widget",
    );
    assert.equal(document.activeElement?.dataset.widgetId, "seal.form", "and it has the focus");
  } finally {
    cleanup();
  }
});

test("S2 Hoy Register: a profile without a sealing widget explains it", async () => {
  const { mounted, host, cleanup } = await mountHome({ home: ["history.table"] });
  try {
    const register = findAll(mounted.getToday().element, (el) => el.dataset?.action === "register")[0];
    register.click();
    assert.deepEqual(
      mounted.getWidgets().map((widget) => widget.widgetId),
      ["history.table"],
      "the grid is not filtered to nothing",
    );
    assert.equal(byClass(host, "nx-home__status")[0].textContent, "This profile has no sealing widget.");
  } finally {
    cleanup();
  }
});

test("S2 Hoy quick actions: one per profile nav entry, and each filters the grid", async () => {
  const { mounted, cleanup } = await mountHome();
  try {
    const actions = findAll(mounted.getToday().element, (el) => el.classList?.contains("nx-today__action"));
    assert.deepEqual(
      actions.map((action) => action.dataset.capability),
      ["attestation.seal", "attestation.history"],
    );
    actions[1].click();
    assert.deepEqual(mounted.getWidgets().map((widget) => widget.widgetId), ["history.table"]);
  } finally {
    cleanup();
  }
});

test("S2 Hoy quick actions: a profile without nav says so", async () => {
  const { mounted, cleanup } = await mountHome({ nav: [] });
  try {
    const list = byClass(mounted.getToday().element, "nx-today__actions-list")[0];
    assert.equal(list.children.length, 1);
    assert.match(list.textContent, /declares no quick actions/);
  } finally {
    cleanup();
  }
});

// ---------------------------------------------------------------- history.timeline

function mountTimelineIn(document, ctx = {}) {
  const container = document.createElement("div");
  document.body.appendChild(container);
  const handle = mountTimeline(container, {
    widgetId: "history.timeline",
    vocab: createVocab({}),
    api: {},
    perms: { role: "Owner" },
    ...ctx,
  });
  return { container, handle };
}

test("history.timeline: receiptsView maps the answer to the five states", () => {
  assert.equal(receiptsView(null).state, "offline");
  assert.equal(receiptsView({ ok: false, status: 0 }).state, "offline");
  assert.equal(receiptsView({ ok: false, status: 403 }).state, "forbidden");
  assert.equal(receiptsView({ ok: false, status: 500, text: "boom" }).state, "error");
  assert.equal(receiptsView({ ok: false, status: 500, text: "boom" }).code, "HTTP 500: boom");
  assert.equal(receiptsView({ ok: true, json: { receipts: [] } }).state, "empty");
  assert.equal(receiptsView({ ok: true, json: { receipts: [signed(1)] } }).state, "data");
  assert.equal(receiptsView({ ok: true, json: { available: false, error: "unavailable" } }).state, "error");
});

test("history.timeline: the rows are grouped by day, oldest first", () => {
  const rows = [
    { seq: 2, ts: "2026-12-22T10:00:00Z" },
    { seq: 1, ts: "2026-12-21T09:00:00Z" },
    { seq: 3, ts: "2026-12-22T11:00:00Z" },
  ];
  const days = groupByDay(rows);
  assert.equal(days.length, 2);
  assert.deepEqual(days.map((day) => day.rows.map((row) => row.seq)), [[1], [2, 3]]);
  assert.ok(days[0].label.length > 0, "the day has its formatted date");
});

test("history.timeline: data paints one chain per day with the state and the time", async () => {
  const document = createDocument();
  const { container, handle } = mountTimelineIn(document);
  handle.paintView(receiptsView({ ok: true, json: { receipts: [signed(2), signed(1)] } }));
  const days = findAll(container, (el) => el.classList?.contains("nx-timeline__day"));
  assert.equal(days.length, 1);
  const records = findAll(days[0], (el) => el.classList?.contains("nx-chain__record"));
  assert.deepEqual(records.map((record) => record.textContent.split(" ")[0]), ["#1", "#2"]);
  const badges = findAll(days[0], (el) => el.classList?.contains("nx-badge"));
  assert.deepEqual(badges.map((badge) => badge.textContent), ["Verified", "Verified"]);
  assert.ok(findAll(days[0], (el) => el.classList?.contains("nx-timeline__time")).length === 2);
  handle.destroy();
  assert.equal(container.childNodes.length, 0);
});

test("history.timeline: it loads through ctx.api and keeps its last copy offline", async () => {
  const document = createDocument();
  let online = true;
  const { container, handle } = mountTimelineIn(document, {
    api: {
      listTenantReceipts: async () => {
        if (!online) throw new Error("network down");
        return receiptsAnswer([signed(1)]);
      },
    },
  });
  await handle.refresh();
  assert.equal(findAll(container, (el) => el.classList?.contains("nx-timeline__day")).length, 1);
  online = false;
  await handle.refresh();
  assert.equal(findAll(container, (el) => el.classList?.contains("nx-timeline__day")).length, 1, "the copy stays");
  const state = findAll(container, (el) => el.classList?.contains("nx-state"))[0];
  assert.equal(state.dataset.state, "offline");
  assert.match(state.textContent, /last loaded copy stays visible/);
  handle.destroy();
});

test("history.timeline: loading, error and no permission are written", () => {
  const document = createDocument();
  const { container, handle } = mountTimelineIn(document);
  handle.paintView({ state: "loading" });
  assert.equal(findAll(container, (el) => el.classList?.contains("nx-skeleton")).length, 3);
  handle.paintView({ state: "error", rows: [], code: "HTTP 500: boom" });
  assert.equal(findAll(container, (el) => el.classList?.contains("nx-state"))[0].dataset.state, "error");
  assert.equal(findAll(container, (el) => el.classList?.contains("nx-hash__text"))[0].textContent, "HTTP 500: boom");
  handle.paintView({ state: "forbidden", rows: [], code: "HTTP 403" });
  assert.match(findAll(container, (el) => el.classList?.contains("nx-state"))[0].textContent, /Ask an Owner/);
  handle.destroy();
});

// ---------------------------------------------------------------- profile.summary

function mountSummaryIn(document, ctx = {}) {
  const container = document.createElement("div");
  document.body.appendChild(container);
  const handle = mountSummary(container, { vocab: createVocab({}), api: {}, ...ctx });
  return { container, handle };
}

test("profile.summary: profileView reads both answer shapes and the failures", () => {
  assert.equal(profileView(null).state, "offline");
  assert.equal(profileView({ ok: false, status: 403 }).state, "forbidden");
  assert.equal(profileView({ ok: false, status: 500, text: "boom" }).code, "HTTP 500: boom");
  assert.equal(profileView({ ok: true, json: { profileId: null, legacy: true, profile: null } }).state, "empty");
  assert.equal(profileView({ ok: true, json: { profileId: "haccp", profile: { id: "haccp" } } }).state, "data");
});

test("profile.summary: paints the profile, its version and its capabilities", () => {
  const document = createDocument();
  const { container, handle } = mountSummaryIn(document, { profile: PROFILE });
  const name = findAll(container, (el) => el.classList?.contains("nx-profile-summary__name"))[0];
  const version = findAll(container, (el) => el.classList?.contains("nx-profile-summary__version"))[0];
  assert.equal(name.textContent, "HACCP / professional kitchen");
  assert.equal(version.textContent, "Version 1");
  assert.deepEqual(
    findAll(container, (el) => el.classList?.contains("nx-badge")).map((badge) => badge.textContent),
    PROFILE.capabilities.items,
  );
  assert.deepEqual(capabilitiesOf(PROFILE), PROFILE.capabilities.items);
  handle.destroy();
  assert.equal(container.childNodes.length, 0);
});

test("profile.summary: refresh loads GET /v1/profile and keeps the copy on failure", async () => {
  const document = createDocument();
  let fail = false;
  const { container, handle } = mountSummaryIn(document, {
    api: {
      getProfile: async () =>
        fail
          ? { ok: false, status: 0, json: null, text: "" }
          : { ok: true, status: 200, json: { profileId: "haccp", profile: PROFILE }, text: "" },
    },
  });
  await handle.refresh();
  const name = () => findAll(container, (el) => el.classList?.contains("nx-profile-summary__name"))[0].textContent;
  assert.equal(name(), "HACCP / professional kitchen");
  fail = true;
  await handle.refresh();
  assert.equal(name(), "HACCP / professional kitchen", "the loaded profile stays");
  const state = findAll(container, (el) => el.classList?.contains("nx-profile-summary__state"))[0];
  assert.match(state.textContent, /Offline/);
  handle.destroy();
});

test("profile.summary: no permission says who can grant it", async () => {
  const document = createDocument();
  const { container, handle } = mountSummaryIn(document, {
    api: { getProfile: async () => ({ ok: false, status: 403, json: null, text: "" }) },
  });
  await handle.refresh();
  const state = findAll(container, (el) => el.classList?.contains("nx-profile-summary__state"))[0];
  assert.match(state.textContent, /Ask an Owner/);
  handle.destroy();
});

// ---------------------------------------------------------------- composition entry

test("createToday mounts through the document it is given", () => {
  const { document, restore } = installGlobals();
  try {
    const today = createToday({
      document,
      vocab: createVocab({}),
      profile: PROFILE,
      identity: { role: "owner", tenantName: "Acme Foods" },
      api: {},
    });
    assert.equal(today.element.ownerDocument, document);
    assert.equal(today.figures.size, 4);
    today.destroy();
    assert.equal(today.element.childNodes.length, 0);
  } finally {
    restore();
  }
});

test("formatWhen treats Unix seconds as seconds instead of 1970 milliseconds", async () => {
  const { formatWhen } = await import("../../ui/layout/today.js");
  const unixSecs = 1_735_689_600; // 2025-01-01T00:00:00Z
  const formatted = formatWhen(unixSecs);
  assert.ok(formatted, "Unix seconds timestamp formats");
  assert.match(formatted.date, /2025|2024/, "year is 2024/2025, not 1970");
  assert.equal(formatWhen(null), null);
});

test("S2 Hoy treats HTTP 503 on /v1/landmarks/latest as empty (no landmark published yet)", async () => {
  const { mounted, cleanup } = await mountHome({
    api: {
      gwRequest: async (path) =>
        path === "/v1/landmarks/latest"
          ? { ok: false, status: 503, json: { error: "no_landmark" }, text: "" }
          : { ok: true, status: 200, json: {}, text: "" },
    },
  });
  try {
    await mounted.getToday().refresh();
    const anchor = mounted.getToday().figures.get("anchor");
    assert.match(anchor.period.textContent, /no landmark published yet/i);
  } finally {
    cleanup();
  }
});
