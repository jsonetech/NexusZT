// The receipt views (DESIGN.md §13 S4 Resultado, S5 Historial, S6 Detalle) and
// the tenant-admin widgets (S9), migrated to the design contract in step 7b-2:
// the table of §11.6, the hash of §11.13, the five states of §11.11 and the
// Chain of §10.4, over the existing gateway calls and handlers.

import assert from "node:assert/strict";
import { test } from "node:test";

import { SEAL_TEXT } from "../../ui/design/seal.js";
import { createVocab } from "../../ui/shell/vocabulary.js";
import {
  abbreviateHash,
  mount as mountHistory,
  receiptRow,
  receiptState,
  receiptsFrom,
} from "../../ui/widgets/history.table/render.js";
import { loadTenantKey, mount as mountTenantKeys } from "../../ui/widgets/tenant.keys/render.js";

import { createDocument, serializeChildren } from "./helpers/mini-dom.mjs";

const tick = () => new Promise((resolve) => setTimeout(resolve, 0));

function mountIn(render, overrides = {}) {
  const document = createDocument();
  const container = document.createElement("div");
  document.body.appendChild(container);
  const handle = render(container, {
    widgetId: "history.table",
    widget: null,
    config: {},
    vocab: createVocab({}),
    api: {},
    perms: { role: "Owner", canExport: true },
    actions: {},
    navigate() {},
    telemetry: { emit() {} },
    ...overrides,
  });
  return { document, container, handle };
}

/** The first descendant element with `className`, depth first. */
function find(node, className) {
  if (node.nodeType === 1 && node.classList?.contains(className)) return node;
  for (const child of node.childNodes ?? []) {
    const found = find(child, className);
    if (found) return found;
  }
  return null;
}

/** Every descendant element with `className`. */
function findAll(node, className, out = []) {
  if (node.nodeType === 1 && node.classList?.contains(className)) out.push(node);
  for (const child of node.childNodes ?? []) findAll(child, className, out);
  return out;
}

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

async function openWith(api) {
  const mounted = mountIn(mountHistory, { api });
  mounted.document.getElementById("acp-receipts-btn").click();
  await tick();
  return mounted;
}

// ---------------------------------------------------------------- the data

test("receiptsFrom accepts the gateway envelope and a bare array", () => {
  assert.deepEqual(receiptsFrom(answer([1, 2])), [1, 2]);
  assert.deepEqual(receiptsFrom([1]), [1]);
  assert.deepEqual(receiptsFrom(null), []);
  assert.deepEqual(receiptsFrom({ receipts: "no" }), []);
});

test("receiptRow reads the signed entry and never invents a field", () => {
  const row = receiptRow(signed(4));
  assert.equal(row.id, "a3f90004c2e90ab77b0");
  assert.equal(row.seq, 4);
  assert.equal(row.kind, "decision");
  assert.equal(row.rule, "K1.allow");
  assert.equal(row.session, "s1");
  assert.equal(row.prevHash, "1111");
  assert.equal(row.trusted, true);
  assert.equal(row.problem, "");
  const bare = receiptRow({ id: "r1" });
  assert.equal(bare.hash, "r1");
  assert.equal(bare.kind, "");
  assert.equal(bare.trusted, null);
});

test("receiptState: verified only with both checks, unknown issuer, invalid, draft", () => {
  assert.equal(receiptState(receiptRow(signed(1))), "verified");
  assert.equal(receiptState(receiptRow(signed(1, { signedByTrustedKey: false }))), "unknown_issuer");
  assert.equal(receiptState(receiptRow(signed(1, { selfConsistent: false, valid: false }))), "invalid");
  assert.equal(receiptState(receiptRow(signed(1, { valid: false, signedByTrustedKey: false }))), "unknown_issuer");
  assert.equal(receiptState(receiptRow({ id: "r1" })), "draft");
});

test("abbreviateHash keeps 4 + 4 and never cuts a short value", () => {
  assert.equal(abbreviateHash("a3f91c2e90ab77b0"), "a3f9…77b0");
  assert.equal(abbreviateHash("abcd"), "abcd");
  assert.equal(abbreviateHash(""), "");
});

// ---------------------------------------------------------------- S5 table

test("the dialog renders one table row per receipt, with labeled cells and aria-sort", async () => {
  const { document } = await openWith({
    listReceipts: async () => ({ ok: true, status: 200, json: answer([signed(2), signed(1)]), text: "" }),
  });
  const table = find(document.getElementById("acp-receipts-dialog"), "nx-table");
  assert.ok(table, "the receipts dialog holds the table");
  const header = table.children[1].children[0];
  assert.equal(header.children[0].getAttribute("aria-sort"), "descending");
  const rows = table.children[2].children;
  assert.equal(rows.length, 2);
  for (const row of rows) {
    assert.equal(row.getAttribute("tabindex"), "0", "the whole row is a keyboard target");
    for (const cell of row.children) assert.ok(cell.getAttribute("data-label"), "every cell carries its label");
  }
  // Newest first by default, sequence right-aligned and tabular.
  assert.deepEqual(rows.map((row) => row.children[0].textContent), ["2", "1"]);
  assert.ok(rows[0].children[0].hasAttribute("data-num"));
  // The Chain is the history spine.
  const chain = find(document.getElementById("acp-receipts-dialog"), "nx-chain");
  assert.ok(chain);
});

test("sorting toggles aria-sort and the row order", async () => {
  const { document } = await openWith({
    listReceipts: async () => ({ ok: true, status: 200, json: answer([signed(2), signed(1)]), text: "" }),
  });
  const dialog = document.getElementById("acp-receipts-dialog");
  const table = find(dialog, "nx-table");
  find(table, "nx-table__sort").click();
  const header = find(dialog, "nx-table").children[1].children[0];
  assert.equal(header.children[0].getAttribute("aria-sort"), "ascending");
  const rows = find(dialog, "nx-table").children[2].children;
  assert.deepEqual(rows.map((row) => row.children[0].textContent), ["1", "2"]);
});

test("Enter on a row selects it and fills the detail with the Seal and the data", async () => {
  const { document } = await openWith({
    listReceipts: async () => ({ ok: true, status: 200, json: answer([signed(3)]), text: "" }),
  });
  const dialog = document.getElementById("acp-receipts-dialog");
  const row = find(dialog, "nx-table").children[2].children[0];
  row.dispatchEvent({ type: "keydown", key: "Enter", preventDefault() {} });
  assert.equal(row.getAttribute("aria-current"), "true");
  const detail = find(dialog, "nx-receipt-detail");
  const seal = find(detail, "nx-seal");
  assert.equal(seal.dataset.state, "verified");
  assert.equal(find(seal, "nx-seal__verdict").textContent, SEAL_TEXT.verified);
  assert.equal(find(seal, "nx-seal__hash").textContent, "a3f9…77b0");
  const terms = findAll(detail, "nx-session")[0].children.map((entry) => entry.children[0].textContent);
  assert.ok(terms.includes("Payload hash"));
  assert.ok(terms.includes("Previous hash"));
});

test("the filter narrows the rows and turns the Chain into loose dots", async () => {
  const { document } = await openWith({
    listReceipts: async () => ({ ok: true, status: 200, json: answer([signed(2), signed(1)]), text: "" }),
  });
  const dialog = document.getElementById("acp-receipts-dialog");
  const filter = document.getElementById("acp-receipts-filter");
  filter.value = "a3f90002";
  filter.dispatchEvent({ type: "input" });
  const rows = find(dialog, "nx-table").children[2].children;
  assert.equal(rows.length, 1);
  assert.equal(find(dialog, "nx-chain").hasAttribute("data-filtered"), true);
});

test("copy confirms on the button; without a clipboard it says it could not copy", async () => {
  const { document } = await openWith({
    listReceipts: async () => ({ ok: true, status: 200, json: answer([signed(1)]), text: "" }),
  });
  const dialog = document.getElementById("acp-receipts-dialog");
  const copy = find(dialog, "nx-hash__copy");
  copy.click();
  await tick();
  // node has no clipboard API, so the honest answer is the failure
  assert.equal(copy.dataset.copied, "false");
  assert.equal(copy.textContent, "Could not copy");
});

// ---------------------------------------------------------------- five states

test("loading: a skeleton with the shape of the final answer", async () => {
  let settle;
  const pending = new Promise((resolve) => {
    settle = resolve;
  });
  const mounted = mountIn(mountHistory, { api: { listReceipts: () => pending } });
  mounted.document.getElementById("acp-receipts-btn").click();
  const state = find(mounted.document.getElementById("acp-receipts-dialog"), "nx-state");
  assert.equal(state.dataset.state, "loading");
  assert.equal(findAll(state, "nx-skeleton").length, 3);
  settle({ ok: true, status: 200, json: answer([]), text: "" });
  await tick();
});

test("empty: what will appear here and one action", async () => {
  const { document } = await openWith({
    listReceipts: async () => ({ ok: true, status: 200, json: answer([]), text: "" }),
  });
  const state = find(document.getElementById("acp-receipts-dialog"), "nx-state");
  assert.equal(state.dataset.state, "empty");
  assert.match(state.textContent, /Your sealed records appear here/);
  assert.equal(find(state, "nx-button").textContent, "Refresh");
});

test("error: what happened, a retry and a copyable code", async () => {
  const { document } = await openWith({
    listReceipts: async () => ({ ok: false, status: 500, json: null, text: "boom" }),
  });
  const state = find(document.getElementById("acp-receipts-dialog"), "nx-state");
  assert.equal(state.dataset.state, "error");
  assert.match(state.textContent, /could not be loaded/);
  const code = find(state, "nx-hash");
  assert.equal(find(code, "nx-hash__text").textContent, "HTTP 500: boom");
  assert.equal(find(state, "nx-button").textContent, "Refresh");
});

test("no permission: says who can grant it", async () => {
  const { document } = await openWith({
    listReceipts: async () => ({ ok: false, status: 403, json: null, text: "forbidden" }),
  });
  const state = find(document.getElementById("acp-receipts-dialog"), "nx-state");
  assert.equal(state.dataset.state, "forbidden");
  assert.match(state.textContent, /Ask an Owner/);
});

test("offline: the last loaded copy stays visible and the reason is written", async () => {
  let online = true;
  const mounted = mountIn(mountHistory, {
    api: {
      listReceipts: async () => {
        if (!online) throw new Error("network down");
        return { ok: true, status: 200, json: answer([signed(1)]), text: "" };
      },
    },
  });
  const button = mounted.document.getElementById("acp-receipts-btn");
  button.click();
  await tick();
  online = false;
  button.click();
  await tick();
  const dialog = mounted.document.getElementById("acp-receipts-dialog");
  const state = find(dialog, "nx-state");
  assert.equal(state.dataset.state, "offline");
  assert.match(state.textContent, /last loaded copy stays visible/);
  assert.equal(find(dialog, "nx-table").children[2].children.length, 1, "the copy is painted again");
});

// ---------------------------------------------------------------- S9

test("tenant.keys shows a copy button only once a value exists", async () => {
  const { document, handle } = mountIn(mountTenantKeys, { widgetId: "tenant.keys" });
  assert.equal(handle.elements.kid.copy.hidden, true, "nothing to copy at mount");
  await loadTenantKey(handle.elements, {
    getTenantKeys: async () => ({ ok: true, status: 200, json: { kid: "k1", fingerprint: "ab:cd" }, text: "" }),
  });
  assert.equal(document.getElementById("admin-key-kid").textContent, "k1");
  assert.equal(handle.elements.kid.copy.hidden, false);
  assert.equal(handle.elements.kid.copy.textContent, "Copy");
});

test("the receipts dialog keeps its raw answer as the technical detail", async () => {
  const response = answer([signed(1)]);
  const { document } = await openWith({
    listReceipts: async () => ({ ok: true, status: 200, json: response, text: "" }),
  });
  const pre = document.getElementById("acp-receipts-pre");
  assert.equal(pre.textContent, JSON.stringify(response, null, 2));
  assert.ok(serializeChildren(pre.parentNode).includes("acp-receipts-pre"));
});
