// S3 Registrar and S4 Resultado (DESIGN.md §13, §24): the schema-driven
// capture form generated from the active profile's payload schema, the §11.2
// field table (all seven controls), the no-floats rule, the §10.3 sealing
// sequence with its failure path (data kept), and the five states of §11.11
// for the form and the result regions. Runs in the mini DOM: no browser, no
// network, no gateway.

import assert from "node:assert/strict";
import { test } from "node:test";

import {
  CONTROL,
  QUEUE_STORAGE_KEY,
  controlFor,
  createRegistrar,
  formatBytes,
  hasFloat,
  parseInteger,
  schemaView,
} from "../../ui/layout/registrar.js";
import { createVocab } from "../../ui/shell/vocabulary.js";
import { mount as mountSealForm } from "../../ui/widgets/seal.form/render.js";

import { createDocument } from "./helpers/mini-dom.mjs";

const tick = () => new Promise((resolve) => setTimeout(resolve, 0));

// ---------------------------------------------------------------- fixtures

const SCHEMA = {
  id: "fixture.capture.v1",
  kind_code: 7,
  fields: [
    { name: "milli_celsius", type: "int", required: true, unit: "mC" },
    { name: "sensor_id", type: "string", required: true, max_len: 10 },
    { name: "lot", type: "string", required: false, max_len: 10 },
    { name: "stage", type: "enum", required: true, values: ["storage", "cooking", "chilling"] },
    { name: "region", type: "enum", required: true, values: ["a", "b", "c", "d", "e"] },
    { name: "done", type: "bool", required: true },
    { name: "captured_on", type: "date", required: false },
    { name: "attachment", type: "file", required: false },
  ],
};

const PROFILE = {
  id: "fixture",
  name: "Fixture profile",
  version: 1,
  ui: { primary_schema: SCHEMA.id },
  payload_schemas: [SCHEMA],
  vocabulary: {},
};

const profileAnswer = (profile = PROFILE) => ({
  ok: true,
  status: 200,
  json: { profileId: profile.id, profile },
  text: "",
});

// ---------------------------------------------------------------- harness

function mountRegistrar({ api = {}, profile = PROFILE, schemaId = SCHEMA.id, vocab = createVocab({}), sessionToken } = {}) {
  const document = createDocument();
  const host = document.createElement("div");
  document.body.appendChild(host);
  const registrar = createRegistrar({ host, document, vocab, api, profile, schemaId, sessionToken });
  return { document, host, registrar };
}

/**
 * Installs a Map-backed localStorage for one test (the mini DOM has none) and
 * returns it with a restore. Node's own experimental localStorage is a getter,
 * so it is replaced through a property descriptor, never assigned.
 */
function withLocalStorage() {
  const descriptor = Object.getOwnPropertyDescriptor(globalThis, "localStorage");
  const store = new Map();
  Object.defineProperty(globalThis, "localStorage", {
    configurable: true,
    value: {
      getItem: (key) => (store.has(key) ? store.get(key) : null),
      setItem: (key, value) => store.set(key, String(value)),
      removeItem: (key) => store.delete(key),
    },
  });
  return {
    store,
    restore() {
      if (descriptor) Object.defineProperty(globalThis, "localStorage", descriptor);
      else delete globalThis.localStorage;
    },
  };
}

/** The session token the queue's integrity check is keyed with. */
const SESSION = "nxs_session_for_the_test";

/** Mounts a Registrar over the current localStorage, online as `api` says. */
function remount(api) {
  return ready({ api, sessionToken: SESSION });
}

async function ready(options = {}) {
  const api = { getProfile: async () => profileAnswer(), ...options.api };
  const mounted = mountRegistrar({ ...options, api });
  await mounted.registrar.refresh();
  await tick();
  return mounted;
}

function findAll(node, predicate, out = []) {
  if (node.nodeType === 1 && predicate(node)) out.push(node);
  for (const child of node.childNodes ?? []) {
    if (child.nodeType === 1) findAll(child, predicate, out);
  }
  return out;
}

const byClass = (root, name) => findAll(root, (el) => el.classList?.contains(name));
const byField = (root, name) => findAll(root, (el) => el.dataset?.field === name)[0] ?? null;
const byControl = (root, type) => findAll(root, (el) => el.dataset?.control === type);
const stateBlock = (root) => byClass(root, "nx-state")[0] ?? null;
const sealState = (root) => findAll(root, (el) => el.classList?.contains("nx-seal"))[0] ?? null;
const inputOf = (fieldRoot) => findAll(fieldRoot, (el) => el.localName === "input")[0] ?? null;
const selectOf = (fieldRoot) => findAll(fieldRoot, (el) => el.localName === "select")[0] ?? null;
const buttonOf = (fieldRoot) => findAll(fieldRoot, (el) => el.localName === "button");

function formOf(host) {
  return byClass(host, "nx-registrar__form")[0];
}

function documentOf(node) {
  return node.ownerDocument;
}

async function submit(mounted) {
  formOf(mounted.host).dispatchEvent({ type: "submit" });
  await tick();
}

function setInput(element, value) {
  element.value = value;
  element.dispatchEvent({ type: "input" });
}

/** Fills every required field with a valid value. */
function fillRequired(mounted) {
  setInput(inputOf(byField(mounted.host, "milli_celsius")), "3500");
  setInput(inputOf(byField(mounted.host, "sensor_id")), "S-1");
  buttonOf(byField(mounted.host, "stage"))[0].click();
  selectOf(byField(mounted.host, "region")).value = "c";
}

// ---------------------------------------------------------------- field table

test("controlFor is the §11.2 table: one control per schema type", () => {
  assert.equal(controlFor({ type: "int", unit: "mC" }), CONTROL.NUMBER);
  assert.equal(controlFor({ type: "string" }), CONTROL.TEXT);
  assert.equal(controlFor({ type: "enum", values: ["a", "b", "c", "d"] }), CONTROL.SEGMENTED);
  assert.equal(controlFor({ type: "enum", values: ["a", "b", "c", "d", "e"] }), CONTROL.SELECT);
  assert.equal(controlFor({ type: "bool" }), CONTROL.CHECKBOX);
  assert.equal(controlFor({ type: "date" }), CONTROL.DATETIME);
  assert.equal(controlFor({ type: "time" }), CONTROL.DATETIME);
  assert.equal(controlFor({ type: "file" }), CONTROL.FILE);
  assert.equal(controlFor({ type: "unknown" }), CONTROL.UNSUPPORTED);
});

test("the form is generated from the schema: all seven controls, in field order", async () => {
  const { host, registrar } = await ready();
  try {
    assert.deepEqual(
      byControl(host, CONTROL.NUMBER).concat(byControl(host, CONTROL.TEXT)).map((el) => el.dataset.field),
      ["milli_celsius", "sensor_id", "lot"],
    );
    assert.equal(byControl(host, CONTROL.SEGMENTED)[0].dataset.field, "stage");
    assert.equal(byControl(host, CONTROL.SELECT)[0].dataset.field, "region");
    assert.equal(byControl(host, CONTROL.CHECKBOX)[0].dataset.field, "done");
    assert.equal(byControl(host, CONTROL.DATETIME)[0].dataset.field, "captured_on");
    assert.equal(byControl(host, CONTROL.FILE)[0].dataset.field, "attachment");

    // int con unidad: numeric input with the unit suffix and inputmode=decimal.
    const number = inputOf(byField(host, "milli_celsius"));
    assert.equal(number.localName, "input");
    assert.equal(number.getAttribute("inputmode"), "decimal");
    assert.equal(byClass(byField(host, "milli_celsius"), "nx-field__unit")[0].textContent, "mC");

    // enum <= 4: segmented buttons inside a real radiogroup.
    const group = byClass(byField(host, "stage"), "nx-segmented")[0];
    assert.equal(group.getAttribute("role"), "radiogroup");
    assert.deepEqual(buttonOf(byField(host, "stage")).map((button) => button.getAttribute("role")), ["radio", "radio", "radio"]);

    // enum > 4: select with one option per value (plus the placeholder).
    const select = selectOf(byField(host, "region"));
    assert.deepEqual(select.children.map((option) => option.value), ["", "a", "b", "c", "d", "e"]);

    // bool: affirmative checkbox.
    const checkbox = inputOf(byField(host, "done"));
    assert.equal(checkbox.type, "checkbox");
    assert.match(byField(host, "done").textContent, /Done/);

    // fecha: native input and the timezone written beside it.
    const date = inputOf(byField(host, "captured_on"));
    assert.equal(date.type, "date");
    assert.match(byField(host, "captured_on").textContent, /Time zone: /);
  } finally {
    registrar.destroy();
  }
});

test("the string counter appears from 80% of max_len (§11.2)", async () => {
  const { host, registrar } = await ready();
  try {
    const field = byField(host, "sensor_id");
    const input = inputOf(field);
    const counter = byClass(field, "nx-registrar__counter")[0];
    assert.equal(counter.hidden, true);
    setInput(input, "1234567");
    assert.equal(counter.hidden, true, "7/10 is below 80%");
    setInput(input, "12345678");
    assert.equal(counter.hidden, false);
    assert.equal(counter.textContent, "8/10");
  } finally {
    registrar.destroy();
  }
});

test("the optional fields are marked and the required ones are not (§11.2)", async () => {
  const { host, registrar } = await ready();
  try {
    assert.match(byField(host, "lot").textContent, /\(optional\)/);
    assert.doesNotMatch(byField(host, "sensor_id").textContent, /\(optional\)/);
  } finally {
    registrar.destroy();
  }
});

test("the file field shows the name, the size and the hash (§11.2, §22)", async () => {
  const { host, registrar } = await ready();
  try {
    const field = byField(host, "attachment");
    const input = inputOf(field);
    const file = { name: "evidence.pdf", size: 12400, sha256: "abcdef0123456789abcdef0123456789" };
    input.files = [file];
    input.dispatchEvent({ type: "change" });
    const info = byClass(field, "nx-registrar__file")[0];
    assert.match(info.textContent, /evidence\.pdf/);
    assert.ok(info.textContent.includes(formatBytes(12400)), `size in binary units: ${info.textContent}`);
    assert.match(info.textContent, /KiB/);
    assert.match(info.textContent, /abcd…6789/);
    assert.equal(
      info.title,
      "abcdef0123456789abcdef0123456789",
      "the full hash is available, abbreviated only on screen",
    );
    assert.equal(formatBytes(0), "0 B");
  } finally {
    registrar.destroy();
  }
});

// ---------------------------------------------------------------- no floats

test("an int field refuses decimals and submits the integer (§11.2)", () => {
  assert.deepEqual(parseInteger("3500"), { ok: true, value: 3500, reason: "" });
  assert.equal(parseInteger("3.5").ok, false);
  assert.equal(parseInteger("3,5").ok, false);
  assert.equal(parseInteger("1e3").ok, false);
  assert.equal(parseInteger("").ok, false);
  assert.equal(hasFloat({ a: 1 }), false);
  assert.equal(hasFloat({ a: 1.5 }), true);
  assert.equal(hasFloat({ a: { b: [2, 3.25] } }), true);
});

test("a decimal in the int field blocks the seal and is explained", async () => {
  const calls = [];
  const { host, registrar } = await ready({
    api: {
      sealReceipt: async (...args) => {
        calls.push(args);
        return { ok: true, status: 200, json: { receiptId: "a3f91c2e90ab77b0" }, text: "" };
      },
    },
  });
  try {
    fillRequired({ host });
    setInput(inputOf(byField(host, "milli_celsius")), "3.5");
    await submit({ host });
    assert.equal(calls.length, 0, "nothing reaches the gateway");
    assert.match(byField(host, "milli_celsius").textContent, /no decimals/);
    assert.equal(inputOf(byField(host, "milli_celsius")).getAttribute("aria-invalid"), "true");
    setInput(inputOf(byField(host, "milli_celsius")), "3500");
    await submit({ host });
    assert.equal(calls.length, 1);
    assert.equal(calls[0][1].milli_celsius, 3500);
    assert.equal(Number.isInteger(calls[0][1].milli_celsius), true);
  } finally {
    registrar.destroy();
  }
});

test("a missing required field focuses the first one and summarizes it (§20)", async () => {
  const { host, registrar } = await ready();
  try {
    await submit({ host });
    const summary = byClass(host, "nx-registrar__summary")[0];
    assert.equal(summary.hidden, false);
    const links = byClass(host, "nx-registrar__summary-link");
    assert.ok(links.length >= 1);
    assert.match(links[0].textContent, /Milli celsius/);
    assert.equal(documentOf(host).activeElement, inputOf(byField(host, "milli_celsius")));
  } finally {
    registrar.destroy();
  }
});

// ---------------------------------------------------------------- sealing

function deferred() {
  let resolve;
  const promise = new Promise((settle) => {
    resolve = settle;
  });
  return { promise, resolve };
}

test("the sealing sequence: Sealing -> turning face -> seated with the hash -> live announcement", async () => {
  const pending = deferred();
  const { host, registrar } = await ready({ api: { sealReceipt: () => pending.promise } });
  try {
    fillRequired({ host });
    formOf(host).dispatchEvent({ type: "submit" });
    const button = findAll(host, (el) => el.dataset?.action === "seal")[0];
    assert.equal(button.textContent, "Sealing");
    assert.equal(button.getAttribute("aria-busy"), "true");
    assert.equal(sealState(host).dataset.state, "sealing");
    const live = byClass(host, "nx-registrar__live")[0];
    assert.equal(live.getAttribute("aria-live"), "polite");
    assert.equal(live.textContent, "");

    pending.resolve({ ok: true, status: 200, json: { receiptId: "a3f91c2e90ab77b0" }, text: "" });
    await tick();
    assert.equal(button.textContent, "Seal record");
    assert.equal(button.hasAttribute("aria-busy"), false);
    assert.equal(sealState(host).dataset.state, "sealed");
    assert.equal(byClass(host, "nx-seal__hash")[0].textContent, "a3f9…77b0");
    assert.equal(live.textContent, "Record sealed");
    // S4 Resultado: the hash with copy and the next step.
    const result = byClass(host, "nx-registrar__result")[0];
    assert.equal(result.dataset.state, "data");
    assert.equal(byClass(host, "nx-hash__text")[0].textContent, "a3f9…77b0");
    assert.equal(byClass(host, "nx-hash__text")[0].title, "a3f91c2e90ab77b0");
    assert.equal(findAll(result, (el) => el.dataset?.variant === "primary")[0].textContent, "Seal another");
  } finally {
    registrar.destroy();
  }
});

test("the sealing sequence speaks the active vocabulary (§14)", async () => {
  const vocab = createVocab({
    "seal.done": "Registro sellado",
    "state.sealed": "Sellado, sin verificar",
  });
  const { host, registrar } = await ready({
    vocab,
    api: { sealReceipt: async () => ({ ok: true, status: 200, json: { receiptId: "ab" }, text: "" }) },
  });
  try {
    fillRequired({ host });
    await submit({ host });
    assert.equal(byClass(host, "nx-registrar__live")[0].textContent, "Registro sellado");
    assert.equal(byClass(sealState(host), "nx-seal__verdict")[0].textContent, "Sellado, sin verificar");
  } finally {
    registrar.destroy();
  }
});

test("a failed seal does not turn closed: the face breaks, the error is written, the data stays", async () => {  const { host, registrar } = await ready({
    api: { sealReceipt: async () => ({ ok: false, status: 500, json: null, text: "boom" }) },
  });
  try {
    fillRequired({ host });
    const before = inputOf(byField(host, "milli_celsius")).value;
    await submit({ host });
    const seal = sealState(host);
    assert.equal(seal.dataset.state, "invalid");
    assert.equal(byClass(seal, "nx-seal__verdict")[0].textContent, "Does not match");
    assert.equal(byClass(seal, "nx-seal__meta")[0].textContent, "HTTP 500: boom");
    assert.equal(byClass(host, "nx-registrar__result")[0].dataset.state, "error");
    assert.equal(byClass(host, "nx-hash__text")[0].textContent, "HTTP 500: boom");
    assert.equal(inputOf(byField(host, "milli_celsius")).value, before, "the data stays in the form");
    assert.equal(byClass(host, "nx-registrar__live")[0].textContent, "", "no sealed announcement");
  } finally {
    registrar.destroy();
  }
});

test("an offline seal is queued on the device and retried", async () => {
  let online = false;
  const { host, registrar } = await ready({
    api: {
      sealReceipt: async () => {
        if (!online) throw new Error("network down");
        return { ok: true, status: 200, json: { receiptId: "a3f91c2e90ab77b0" }, text: "" };
      },
    },
  });
  try {
    fillRequired({ host });
    await submit({ host });
    assert.equal(sealState(host).dataset.state, "queued");
    assert.equal(byClass(host, "nx-registrar__result")[0].dataset.state, "offline");
    assert.equal(registrar.pending(), 1);
    assert.match(byClass(host, "nx-state")[0].textContent, /Pending: 1/);
    assert.equal(inputOf(byField(host, "milli_celsius")).value, "3500", "the data stays");

    online = true;
    const retry = findAll(host, (el) => el.localName === "button" && el.textContent === "Retry")[0];
    retry.click();
    await tick();
    assert.equal(registrar.pending(), 0);
    assert.equal(byClass(host, "nx-registrar__result")[0].dataset.state, "data");
    assert.equal(sealState(host).dataset.state, "sealed");
  } finally {
    registrar.destroy();
  }
});

// ---------------------------------------------------------------- queue integrity

test("an altered queue element is QUEUE_TAMPERED and is never sealed", async () => {
  const storage = withLocalStorage();
  try {
    const first = await remount({
      sealReceipt: async () => {
        throw new Error("network down");
      },
    });
    fillRequired(first);
    await first.registrar.seal();
    assert.equal(first.registrar.pending(), 1);
    const stored = JSON.parse(storage.store.get(QUEUE_STORAGE_KEY));
    assert.equal(stored.count, 1);
    assert.ok(stored.mac, "the stored queue carries its envelope MAC");
    assert.ok(stored.items[0].mac, "each element carries its own MAC");
    first.registrar.destroy();

    // One field of the stored element is altered: its MAC no longer matches.
    stored.items[0].payload.milli_celsius = 1;
    storage.store.set(QUEUE_STORAGE_KEY, JSON.stringify(stored));

    const calls = [];
    const second = await remount({
      sealReceipt: async (...args) => {
        calls.push(args);
        return { ok: true, status: 200, json: { receiptId: "a3f91c2e90ab77b0" }, text: "" };
      },
    });
    await second.registrar.flush();
    await tick();
    assert.equal(calls.length, 0, "a tampered element is never sealed");
    assert.match(second.host.textContent, /QUEUE_TAMPERED/);
    assert.equal(second.registrar.pending(), 1, "nothing was dropped either");
    second.registrar.destroy();
  } finally {
    storage.restore();
  }
});

test("an altered queue count is QUEUE_TAMPERED even when every kept element is intact", async () => {
  const storage = withLocalStorage();
  try {
    const first = await remount({
      sealReceipt: async () => {
        throw new Error("network down");
      },
    });
    fillRequired(first);
    await first.registrar.seal();
    const stored = JSON.parse(storage.store.get(QUEUE_STORAGE_KEY));
    // An extra element appears and the count says it is genuine: the envelope
    // MAC covers the ordered element MACs, so it no longer matches.
    stored.items.push(JSON.parse(JSON.stringify(stored.items[0])));
    stored.count = stored.items.length;
    storage.store.set(QUEUE_STORAGE_KEY, JSON.stringify(stored));
    first.registrar.destroy();

    const calls = [];
    const second = await remount({
      sealReceipt: async (...args) => {
        calls.push(args);
        return { ok: true, status: 200, json: { receiptId: "a3f91c2e90ab77b0" }, text: "" };
      },
    });
    await second.registrar.flush();
    await tick();
    assert.equal(calls.length, 0, "a queue whose count was altered is never sealed");
    assert.match(second.host.textContent, /QUEUE_TAMPERED/);
    second.registrar.destroy();
  } finally {
    storage.restore();
  }
});

test("a replayed queued seal is idempotent: one receipt, never two", async () => {
  const storage = withLocalStorage();
  try {
    const receipts = new Map();
    const calls = [];
    let seals = 0;
    const api = {
      createRecord: async (schemaId, payload, key) => {
        calls.push(key);
        if (!receipts.has(key)) {
          seals += 1;
          receipts.set(key, `r-${seals}`);
        }
        // The first answer is lost on the wire after the gateway sealed it.
        if (calls.length === 1) throw new Error("the answer was lost");
        return { ok: true, status: 200, json: { receiptId: receipts.get(key) }, text: "" };
      },
    };
    const mounted = await remount(api);
    fillRequired(mounted);
    await mounted.registrar.seal();
    assert.equal(mounted.registrar.pending(), 1);
    assert.equal(seals, 1, "the gateway sealed before the cut");

    await mounted.registrar.flush();
    await tick();
    assert.equal(calls.length, 2);
    assert.equal(calls[0], calls[1], "the replay carries the first attempt's key");
    assert.equal(seals, 1, "the replay did not seal a second receipt");
    assert.equal(mounted.registrar.pending(), 0);
    mounted.registrar.destroy();
  } finally {
    storage.restore();
  }
});

test("200 captures survive repeated cuts with 0 lost and 0 duplicated", async () => {
  const storage = withLocalStorage();
  try {
    const receipts = new Map();
    const deliveries = new Map();
    let calls = 0;
    let online = false;
    const api = {
      createRecord: async (schemaId, payload, key) => {
        calls += 1;
        if (!online) throw new Error("network down");
        if (!receipts.has(key)) receipts.set(key, `receipt-${String(receipts.size + 1).padStart(4, "0")}`);
        // A repeating cut: sometimes after the gateway sealed (the answer is
        // lost), sometimes before it answered at all.
        if (calls % 3 === 0 || calls % 7 === 0) throw new Error("the connection dropped");
        deliveries.set(key, (deliveries.get(key) ?? 0) + 1);
        return { ok: true, status: 200, json: { receiptId: receipts.get(key) }, text: "" };
      },
    };
    const mounted = await remount(api);
    for (let capture = 0; capture < 200; capture += 1) {
      fillRequired(mounted);
      await mounted.registrar.seal();
    }
    assert.equal(mounted.registrar.pending(), 200, "every capture waits in the queue");

    online = true;
    let rounds = 0;
    while (mounted.registrar.pending() > 0 && rounds < 1000) {
      rounds += 1;
      await mounted.registrar.flush();
      await tick();
    }
    assert.ok(calls > 200, "the cuts really happened");
    assert.equal(mounted.registrar.pending(), 0, "the queue drains");
    assert.equal(receipts.size, 200, "0 lost: one receipt per capture");
    assert.equal(new Set(receipts.values()).size, 200, "0 duplicated: no receipt is shared");
    for (const [key, count] of deliveries) {
      assert.equal(count, 1, `element ${key} was delivered ${count} times`);
    }
    mounted.registrar.destroy();
  } finally {
    storage.restore();
  }
});

test("a schema-bound seal posts to /v1/records (createRecord) with the schema id and the typed fields", async () => {
  const calls = [];
  const { host, registrar } = await ready({
    api: {
      createRecord: async (...args) => {
        calls.push(args);
        return { ok: true, status: 200, json: { receiptId: "a3f91c2e90ab77b0", schemaId: SCHEMA.id }, text: "" };
      },
      sealReceipt: async () => {
        throw new Error("the free-form path must not be used when the schema is bound");
      },
    },
  });
  try {
    fillRequired({ host });
    await submit({ host });
    assert.equal(calls.length, 1);
    assert.equal(calls[0][0], SCHEMA.id, "the schema id names the payload schema");
    assert.equal(calls[0][1].milli_celsius, 3500);
    assert.equal(calls[0][1].stage, "storage");
    assert.equal(calls[0][1].region, "c");
  } finally {
    registrar.destroy();
  }
});

test("without createRecord the schema-bound form keeps the free-form sealReceipt path", async () => {
  const calls = [];
  const { host, registrar } = await ready({
    api: {
      sealReceipt: async (...args) => {
        calls.push(args);
        return { ok: true, status: 200, json: { receiptId: "a3f91c2e90ab77b0" }, text: "" };
      },
    },
  });
  try {
    fillRequired({ host });
    await submit({ host });
    assert.equal(calls.length, 1);
    assert.equal(calls[0][0], SCHEMA.kind_code, "the schema's kind code is sealed");
  } finally {
    registrar.destroy();
  }
});

test("field-level server errors land on their fields and are summarized (§11.2)", async () => {
  const { host, registrar } = await ready({
    api: {
      createRecord: async () => ({
        ok: false,
        status: 400,
        json: {
          error: "record_invalid",
          schemaId: SCHEMA.id,
          fields: [
            { field: "milli_celsius", code: "float_forbidden", detail: "whole numbers only: send 3500, not 35.5" },
            { field: "stage", code: "not_in_enum", detail: "must be one of: storage, cooking, chilling" },
          ],
        },
        text: "",
      }),
    },
  });
  try {
    fillRequired({ host });
    await submit({ host });
    assert.match(byField(host, "milli_celsius").textContent, /no decimals/);
    assert.equal(inputOf(byField(host, "milli_celsius")).getAttribute("aria-invalid"), "true");
    assert.match(byField(host, "stage").textContent, /listed values/);
    const summary = byClass(host, "nx-registrar__summary")[0];
    assert.equal(summary.hidden, false);
    assert.equal(byClass(host, "nx-registrar__summary-link").length, 2);
    assert.equal(documentOf(host).activeElement, inputOf(byField(host, "milli_celsius")));
    // The data stays in the form and nothing turned closed.
    assert.equal(inputOf(byField(host, "milli_celsius")).value, "3500");
    assert.equal(sealState(host).dataset.state, "invalid");
  } finally {
    registrar.destroy();
  }
});

// ---------------------------------------------------------------- five states

test("form region: loading is a skeleton with the shape of the fields", async () => {
  const pending = deferred();
  const mounted = mountRegistrar({ api: { getProfile: () => pending.promise } });
  try {
    void mounted.registrar.refresh();
    await tick();
    const state = stateBlock(mounted.host);
    assert.equal(state.dataset.state, "loading");
    assert.equal(byClass(state, "nx-skeleton").length, 3);
    pending.resolve(profileAnswer());
    await tick();
  } finally {
    mounted.registrar.destroy();
  }
});

test("form region: error says what happened, offers a retry and a copyable code", async () => {
  const { host, registrar } = await ready({
    api: { getProfile: async () => ({ ok: false, status: 500, json: null, text: "boom" }) },
  });
  try {
    const state = stateBlock(host);
    assert.equal(state.dataset.state, "error");
    assert.match(state.textContent, /could not be loaded/);
    assert.equal(byClass(state, "nx-hash__text")[0].textContent, "HTTP 500: boom");
    assert.equal(byClass(state, "nx-button")[0].textContent, "Retry");
  } finally {
    registrar.destroy();
  }
});

test("form region: no permission says who can grant it", async () => {
  const { host, registrar } = await ready({
    api: { getProfile: async () => ({ ok: false, status: 403, json: null, text: "forbidden" }) },
  });
  try {
    const state = stateBlock(host);
    assert.equal(state.dataset.state, "forbidden");
    assert.match(state.textContent, /Owner/);
  } finally {
    registrar.destroy();
  }
});

test("form region: offline keeps the last schema and says what still works", async () => {
  let online = true;
  const { host, registrar } = await ready({
    api: {
      getProfile: async () => {
        if (!online) throw new Error("network down");
        return profileAnswer();
      },
    },
  });
  try {
    assert.ok(byField(host, "milli_celsius"), "the schema painted");
    online = false;
    await registrar.refresh();
    const state = stateBlock(host);
    assert.equal(state.dataset.state, "offline");
    assert.match(state.textContent, /Offline/);
    assert.ok(byField(host, "milli_celsius"), "the last copy stays usable");
  } finally {
    registrar.destroy();
  }
});

test("form region: empty says what will appear here and offers one action", async () => {
  const bare = { ...PROFILE, payload_schemas: [], ui: {} };
  const { host, registrar } = await ready({ api: { getProfile: async () => profileAnswer(bare) } });
  try {
    const state = stateBlock(host);
    assert.equal(state.dataset.state, "empty");
    assert.match(state.textContent, /no capture schema/);
    assert.equal(byClass(state, "nx-button")[0].textContent, "Reload");
    assert.deepEqual(byControl(host, CONTROL.NUMBER), []);
  } finally {
    registrar.destroy();
  }
});

test("result region: empty, loading, data, error, offline and forbidden are all designed", async () => {
  const answers = [
    { ok: true, status: 200, json: { receiptId: "a3f91c2e90ab77b0" }, text: "" },
    { ok: false, status: 403, json: null, text: "forbidden" },
    { ok: false, status: 500, json: null, text: "boom" },
    () => {
      throw new Error("network down");
    },
  ];
  let answer = answers[0];
  const { host, registrar } = await ready({
    api: {
      sealReceipt: async () => (typeof answer === "function" ? answer() : answer),
    },
  });
  try {
    const result = () => byClass(host, "nx-registrar__result")[0];
    assert.equal(result().dataset.state, "empty");
    assert.match(result().textContent, /No record sealed yet/);

    fillRequired({ host });
    const pending = deferred();
    const original = answer;
    answer = () => pending.promise;
    formOf(host).dispatchEvent({ type: "submit" });
    assert.equal(result().dataset.state, "loading");
    pending.resolve(original);
    await tick();
    assert.equal(result().dataset.state, "data");

    answer = answers[1];
    await submit({ host });
    assert.equal(result().dataset.state, "forbidden");

    answer = answers[2];
    await submit({ host });
    assert.equal(result().dataset.state, "error");
    assert.equal(byClass(result(), "nx-hash__text")[0].textContent, "HTTP 500: boom");

    answer = answers[3];
    await submit({ host });
    assert.equal(result().dataset.state, "offline");
  } finally {
    registrar.destroy();
  }
});

// ---------------------------------------------------------------- schema view

test("schemaView maps a GET /v1/profile answer to the five states", () => {
  assert.equal(schemaView(null).state, "offline");
  assert.equal(schemaView({ ok: false, status: 0 }).state, "offline");
  assert.equal(schemaView({ ok: false, status: 403 }).state, "forbidden");
  assert.equal(schemaView({ ok: false, status: 500, text: "boom" }).code, "HTTP 500: boom");
  assert.equal(schemaView({ ok: true, json: { legacy: true, profile: null } }).state, "empty");
  const data = schemaView(profileAnswer(), SCHEMA.id);
  assert.equal(data.state, "data");
  assert.equal(data.schema.id, SCHEMA.id);
  // The binding wins over the primary schema; a missing id is the empty state.
  assert.equal(schemaView(profileAnswer(), "missing.v1").state, "empty");
  const second = { ...SCHEMA, id: "fixture.second.v1" };
  const profile = { ...PROFILE, payload_schemas: [SCHEMA, second], ui: { primary_schema: SCHEMA.id } };
  assert.equal(schemaView(profileAnswer(profile), second.id).schema.id, second.id);
});

test("destroy empties the Registrar", async () => {
  const { host, registrar } = await ready();
  registrar.destroy();
  assert.equal(host.childNodes.length, 0);
});

// ---------------------------------------------------------------- wiring

test("the seal widget becomes the Registrar when a schema is bound, and keeps the legacy form without one", async () => {
  const document = createDocument();
  const container = document.createElement("div");
  document.body.appendChild(container);
  const ctx = {
    widgetId: "seal.form",
    config: { schemaId: SCHEMA.id },
    vocab: createVocab({}),
    api: { getProfile: async () => profileAnswer() },
    perms: { canSeal: true },
  };
  const handle = mountSealForm(container, ctx);
  await tick();
  await tick();
  assert.equal(byClass(container, "nx-registrar").length, 1);
  assert.equal(document.getElementById("acp-receipt-append-btn"), null);
  handle.destroy();
  assert.equal(container.childNodes.length, 0);

  // No profile binding: the legacy JSON form is untouched.
  const legacyContainer = document.createElement("div");
  document.body.appendChild(legacyContainer);
  const legacy = mountSealForm(legacyContainer, {
    widgetId: "seal.form",
    config: {},
    vocab: createVocab({}),
    api: {},
    perms: {},
  });
  assert.equal(byClass(legacyContainer, "nx-registrar").length, 0);
  assert.ok(document.getElementById("acp-receipt-append-btn"));
  legacy.destroy();
});
