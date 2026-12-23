// S11 Auditor (DESIGN.md §13): read-only receipt browsing with the range
// filter, the evidence package export (audit.export) and the bundle
// verification - plus the invariant the screen exists for: the rendered
// subtree carries no write control, for any role, in any state.
// Runs in the mini DOM: no browser, no network, no gateway.

import assert from "node:assert/strict";
import { test } from "node:test";

import {
  EVIDENCE_PACKAGE_VERSION,
  buildEvidencePackage,
  createAuditor,
  inRange,
} from "../../ui/layout/auditor.js";
import { createVocab } from "../../ui/shell/vocabulary.js";

import { createDocument } from "./helpers/mini-dom.mjs";

const tick = () => new Promise((resolve) => setTimeout(resolve, 0));

// ---------------------------------------------------------------- fixtures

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
  receipt: { kind: "decision", ts: "2026-06-15T12:00:00Z", sessionId: "s1", seq, prevHash: "1111", ruleId: "K1.allow" },
  ...overrides,
});

const receiptsAnswer = (entries) => ({ ok: true, status: 200, json: { count: entries.length, receipts: entries }, text: "" });

const VERDICT = {
  valid: true,
  checks: [
    { id: "receipt_signature", status: "ok", detail: "signature matches" },
    { id: "merkle_inclusion", status: "not_present", detail: "no proof in the bundle" },
  ],
  proves: ["The receipt is signed by the key it embeds"],
  doesNotProve: ["Who issued the key"],
};

// ---------------------------------------------------------------- DOM helpers

function findAll(node, predicate, out = []) {
  if (node.nodeType === 1 && predicate(node)) out.push(node);
  for (const child of node.childNodes ?? []) {
    if (child.nodeType === 1) findAll(child, predicate, out);
  }
  return out;
}

const byClass = (root, name) => findAll(root, (el) => el.classList?.contains(name));
const byAction = (root, action) => findAll(root, (el) => el.dataset?.action === action);
const byTestId = (root, id) => findAll(root, (el) => el.dataset?.testid === id)[0] ?? null;

const CONTROLS = new Set(["button", "input", "select", "textarea"]);
const controls = (root) => findAll(root, (el) => CONTROLS.has(el.localName));

/** The read-only allowlist: every control S11 may ever render, by data-action. */
const READ_ONLY_ACTIONS = new Set(["range", "refresh", "export", "verify"]);

function stateOf(root) {
  const block = byClass(root, "nx-state")[0] ?? null;
  return block ? { state: block.dataset.state, text: block.textContent } : { state: null, text: "" };
}

// ---------------------------------------------------------------- harness

async function mountAuditor({ identity = { role: "auditor", tenantName: "Acme Foods", tenantId: "t1" }, api = {}, activate = true, download } = {}) {
  const document = createDocument();
  const downloads = [];
  const screen = createAuditor({
    document,
    vocab: createVocab({}),
    profile: { id: "ai-act", name: "AI Act", version: 1 },
    identity,
    api: {
      listTenantReceipts: async () => receiptsAnswer([signed(2), signed(1, { receipt: { ...signed(1).receipt, ts: "2026-01-15T12:00:00Z" } })]),
      ...api,
    },
    download: download ?? ((filename, data) => downloads.push([filename, data])),
    now: "2026-12-23T00:00:00.000Z",
  });
  document.body.appendChild(screen.element);
  if (activate) {
    screen.setActive(true);
    await tick();
  }
  return { document, screen, downloads };
}

// ---------------------------------------------------------------- structure

test("S11: the title row, the read-only mark, the range, the table and the export", async () => {
  const { screen } = await mountAuditor();
  assert.equal(screen.element.dataset.testid, "auditor-screen");
  assert.equal(screen.element.hidden, false, "the shell showed it");
  const title = byClass(screen.element, "nx-auditor__title")[0];
  assert.equal(title.localName, "h1", "one h1 for the view");
  assert.equal(title.textContent, "Auditor");
  assert.equal(byClass(screen.element, "nx-badge")[0].textContent, "Read-only");
  assert.equal(byTestId(screen.element, "auditor-range").dataset.testid, "auditor-range");

  const dates = findAll(screen.element, (el) => el.localName === "input" && el.type === "date");
  assert.equal(dates.length, 2, "from and to");
  assert.deepEqual(dates.map((input) => input.id), ["nx-auditor-from", "nx-auditor-to"]);

  assert.ok(byTestId(screen.element, "auditor-table"), "the receipts table");
  assert.equal(byAction(screen.element, "export")[0].textContent, "Generate package");
});

// ---------------------------------------------------------------- range

test("S11 range: inRange reads a local day range, and an undated receipt is outside it", () => {
  const june = { ts: "2026-06-15T12:00:00Z" };
  assert.equal(inRange(june), true, "no range keeps everything");
  assert.equal(inRange(june, "2026-06-01", "2026-06-30"), true);
  assert.equal(inRange(june, "2026-07-01", ""), false);
  assert.equal(inRange(june, "", "2026-06-14"), false);
  assert.equal(inRange({ ts: "" }, "2026-06-01", "2026-06-30"), false, "no date is never kept silently");
});

test("S11 range: the filter narrows the table, the count and the chain", async () => {
  const { screen } = await mountAuditor();
  assert.equal(byClass(screen.element, "nx-stat__value")[0].textContent, "2");
  const rows = () => {
    const table = byTestId(screen.element, "auditor-table");
    return table ? findAll(table, (el) => el.localName === "tr").slice(1) : [];
  };
  assert.equal(rows().length, 2);

  const filtered = screen.applyRange("2026-06-01", "2026-06-30");
  assert.equal(filtered.length, 1);
  assert.equal(rows().length, 1);
  assert.equal(byClass(screen.element, "nx-stat__value")[0].textContent, "1");
  assert.equal(byClass(screen.element, "nx-stat__label")[0].textContent, "receipts (2)");
  assert.equal(byClass(screen.element, "nx-chain")[0].hasAttribute("data-filtered"), true);

  screen.applyRange("2027-01-01", "2027-01-02");
  assert.equal(byTestId(screen.element, "auditor-table"), null, "nothing in the range, no table");
  assert.match(screen.element.textContent, /No receipt in this range/);
});

// ---------------------------------------------------------------- export

test("S11 export: the package carries the range and the receipts exactly as returned", async () => {
  const { screen, downloads } = await mountAuditor();
  screen.applyRange("2026-06-01", "2026-06-30");
  await screen.exportPackage();
  assert.equal(downloads.length, 1);
  const [filename, packageDocument] = downloads[0];
  assert.equal(filename, "nexus-evidence-package.json");
  assert.equal(packageDocument.packageVersion, EVIDENCE_PACKAGE_VERSION);
  assert.deepEqual(packageDocument.range, { from: "2026-06-01", to: "2026-06-30" });
  assert.equal(packageDocument.tenantId, "t1");
  assert.equal(packageDocument.generatedAt, "2026-12-23T00:00:00.000Z");
  assert.equal(packageDocument.count, 1);
  assert.equal(packageDocument.receipts.length, 1);
  assert.equal(packageDocument.receipts[0].receipt.seq, 2, "the raw signed entry, not a summary");
  assert.equal(byTestId(screen.element, "export-result").dataset.state, "data");
});

test("S11 export: buildEvidencePackage is the package contract", () => {
  const rows = [{ raw: { a: 1 } }, { raw: { a: 2 } }];
  const built = buildEvidencePackage(rows, { from: "2026-01-01", to: "2026-01-31", tenantId: "t9", generatedAt: "2026-02-01T00:00:00Z" });
  assert.deepEqual(built, {
    packageVersion: EVIDENCE_PACKAGE_VERSION,
    generatedAt: "2026-02-01T00:00:00Z",
    tenantId: "t9",
    range: { from: "2026-01-01", to: "2026-01-31" },
    count: 2,
    receipts: [{ a: 1 }, { a: 2 }],
  });
});

test("S11 export: an empty range packages nothing and says so", async () => {
  const { screen, downloads } = await mountAuditor();
  screen.applyRange("2027-01-01", "2027-01-02");
  await screen.exportPackage();
  assert.equal(downloads.length, 0);
  assert.equal(byClass(screen.element, "nx-auditor__export")[0].textContent.includes("nothing to package"), true);
});

test("S11 export: a download that fails is the offline state, never a silent success", async () => {
  const { screen } = await mountAuditor({
    download: () => {
      throw new Error("no blob support");
    },
  });
  await screen.exportPackage();
  const state = stateOf(byTestId(screen.element, "auditor-export"));
  assert.equal(state.state, "offline");
  assert.match(state.text, /download did not complete/);
});

// ---------------------------------------------------------------- five states

test("S11 loading: six skeleton rows with the shape of the final table", async () => {
  let settle;
  const pending = new Promise((resolve) => {
    settle = resolve;
  });
  const { screen } = await mountAuditor({ api: { listTenantReceipts: () => pending }, activate: false });
  const loading = screen.refresh();
  const state = stateOf(screen.element);
  assert.equal(state.state, "loading");
  assert.equal(byClass(screen.element, "nx-skeleton").length, 6, "§24 S5: six skeleton rows");
  settle(receiptsAnswer([]));
  await loading;
});

test("S11 empty: what will appear here and the refresh action", async () => {
  const { screen } = await mountAuditor({ api: { listTenantReceipts: async () => receiptsAnswer([]) } });
  const state = stateOf(screen.element);
  assert.equal(state.state, "empty");
  assert.match(state.text, /No sealed record in this range/);
  assert.equal(byAction(screen.element, "refresh")[0].textContent, "Refresh");
});

test("S11 error: what happened, a retry and a copyable code", async () => {
  const { screen } = await mountAuditor({
    api: { listTenantReceipts: async () => ({ ok: false, status: 500, json: null, text: "boom" }) },
  });
  const state = stateOf(screen.element);
  assert.equal(state.state, "error");
  assert.match(state.text, /could not be loaded/);
  assert.match(state.text, /HTTP 500: boom/);
  assert.ok(byAction(screen.element, "refresh")[0]);
});

test("S11 no permission: says who can grant it", async () => {
  const { screen } = await mountAuditor({
    api: { listTenantReceipts: async () => ({ ok: false, status: 403, json: null, text: "forbidden" }) },
  });
  const state = stateOf(screen.element);
  assert.equal(state.state, "forbidden");
  assert.match(state.text, /Ask an Owner/);
});

test("S11 offline: the last loaded copy stays visible and the reason is written", async () => {
  let online = true;
  const { screen } = await mountAuditor({
    api: {
      listTenantReceipts: async () => {
        if (!online) throw new Error("network down");
        return receiptsAnswer([signed(1)]);
      },
    },
  });
  assert.ok(byTestId(screen.element, "auditor-table"));
  online = false;
  await screen.refresh();
  const state = stateOf(screen.element);
  assert.equal(state.state, "offline");
  assert.match(state.text, /last loaded copy stays visible/);
  assert.ok(byTestId(screen.element, "auditor-table"), "the copy is painted again");
});

// ---------------------------------------------------------------- verify

test("S11 verify: loading checks one by one, then the verdict with its limits", async () => {
  let settle;
  const pending = new Promise((resolve) => {
    settle = resolve;
  });
  const { screen } = await mountAuditor({ api: { verifyBundle: () => pending } });
  const checking = screen.verify({ receipt: {}, leaf_index: 0 });
  const verifyPanel = byTestId(screen.element, "auditor-verify");
  const state = stateOf(verifyPanel);
  assert.equal(state.state, "loading");
  const pendingChecks = findAll(screen.element, (el) => el.dataset?.status === "pending");
  assert.equal(pendingChecks.length, 5, "the five checks are shown before the answer");

  settle({ ok: true, status: 200, json: VERDICT, text: "" });
  await checking;
  assert.equal(screen.verifyState(), "data");
  const seal = byClass(screen.element, "nx-seal")[0];
  assert.equal(seal.dataset.state, "unknown_issuer", "a passing bundle is never the green verified");
  assert.equal(seal.dataset.size, "lg");
  assert.deepEqual(
    findAll(byClass(screen.element, "nx-verify__checks")[0], (el) => el.classList?.contains("nx-badge")).map((badge) => badge.textContent),
    ["Passed", "Not in the bundle"],
  );
  assert.match(screen.element.textContent, /The receipt is signed by the key it embeds/);
  assert.match(screen.element.textContent, /Who issued the key/);
});

test("S11 verify: invalid JSON, a refused gateway and an offline verifier are states", async () => {
  const { screen } = await mountAuditor({ api: { verifyBundle: async () => ({ ok: false, status: 500, json: null, text: "boom" }) } });
  await screen.verify({ not: "a bundle" });
  assert.equal(screen.verifyState(), "error");
  assert.match(screen.element.textContent, /could not be checked/);

  const limited = await mountAuditor({ api: { verifyBundle: async () => ({ ok: false, status: 429, json: null, text: "" }) } });
  await limited.screen.verify({ not: "a bundle" });
  assert.equal(limited.screen.verifyState(), "forbidden");
  assert.match(limited.screen.element.textContent, /Too many attempts/);

  const offline = await mountAuditor({ api: { verifyBundle: async () => { throw new Error("network down"); } } });
  await offline.screen.verify({ not: "a bundle" });
  assert.equal(offline.screen.verifyState(), "offline");
  assert.match(offline.screen.element.textContent, /Offline/);
});

// ---------------------------------------------------------------- zero write controls

test("S11 read-only: every control of the rendered subtree is on the read-only allowlist", async () => {
  const check = (screen, label) => {
    for (const control of controls(screen.element)) {
      assert.ok(
        READ_ONLY_ACTIONS.has(control.dataset.action),
        `${label}: ${control.localName} with data-action=${control.dataset.action}`,
      );
    }
  };
  const { screen } = await mountAuditor();
  check(screen, "data");
  assert.ok(controls(screen.element).length > 0, "the screen does have its read-only controls");

  // Every state that adds something: the error's retry, the offline's retry,
  // the export and the verification.
  await screen.refresh(); // data
  screen.applyRange("2027-01-01", "2027-01-02");
  await screen.exportPackage(); // empty export
  await screen.verify({ not: "a bundle" }); // offline verdict with its retry
  check(screen, "after verify");

  const forbidden = await mountAuditor({
    api: { listTenantReceipts: async () => ({ ok: false, status: 403, json: null, text: "" }) },
  });
  assert.equal(stateOf(forbidden.screen.element).state, "forbidden");
  check(forbidden.screen, "forbidden");
});

test("S11 read-only: an Auditor can export, a role the manifest does not admit cannot", async () => {
  const auditor = await mountAuditor();
  assert.equal(byAction(auditor.screen.element, "export")[0].disabled, false);

  const operator = await mountAuditor({ identity: { role: "operator", tenantName: "Acme Foods", tenantId: "t1" } });
  const exportButton = byAction(operator.screen.element, "export")[0];
  assert.equal(exportButton.disabled, true, "§11.11 no permission, with a reason");
  assert.match(exportButton.title, /cannot export/);
  await operator.screen.exportPackage();
  assert.match(operator.screen.element.textContent, /An Owner or an Auditor can/);
});
