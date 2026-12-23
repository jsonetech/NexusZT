// S7 Compartir and S8 Verificador público (DESIGN.md §13, §17, §24):
//
// S7 is one record as something to hand out: what is shared and what stays
// hidden, why no link is created on an installation without a share-link
// endpoint, and only real actions - copy fingerPrint/full hash/prev hash,
// export the receipt, print the §17 certificate. The certificate is a print
// view (body-level, hidden on screen) with the record number, the data table,
// the author and both dates, the Seal's state at print time with the check
// date, the full hash in groups of 4, the two claim lists and the footer.
//
// S8 is verification without an account: the drop zone, the five states of
// §11.11, and the verdict rendered per check with the proof limits. The Seal
// never says `verified`: a bundle proves consistency against the key it
// embeds, not who issued it.
//
// Runs in the mini DOM: no browser, no network, no gateway.

import assert from "node:assert/strict";
import { test } from "node:test";

import { groupHash } from "../../ui/design/format.js";
import { formatReceiptTime } from "../../ui/widgets/history.table/view.js";
import { createHistory } from "../../ui/layout/history.js";
import { createPublicVerifier } from "../../ui/layout/verify.js";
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
  receipt: {
    kind: "decision",
    ts: "2026-12-22T09:30:00Z",
    sessionId: "s1",
    seq,
    prevHash: "1111",
    ruleId: "K1.allow",
  },
  ...overrides,
});

const answer = (entries) => ({ available: true, count: entries.length, receipts: entries });
const receiptsAnswer = (entries) => ({ ok: true, status: 200, json: answer(entries), text: "" });

const VERDICT = {
  valid: true,
  checks: [
    { id: "receipt_signature", status: "ok", detail: "the signature matches the embedded key" },
    { id: "chain_prev_hash", status: "not_checked", detail: "no predecessor in the bundle" },
    { id: "merkle_inclusion", status: "ok", detail: "leaf 4 of 8 follows the proof" },
    { id: "checkpoint_root", status: "ok", detail: "the proof rebuilds the declared root" },
    { id: "tsa_token", status: "not_present", detail: "no timestamp token in the bundle" },
  ],
  proves: ["The receipt is signed by the key it embeds."],
  doesNotProve: ["That the attested fact is true."],
};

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

/** Mounts the History screen, opens the newest record and enters S7. */
async function openShare(overrides = {}) {
  const document = createDocument();
  const downloads = [];
  const prints = [];
  const screen = createHistory({
    document,
    vocab: createVocab({}),
    profile: { payload_schemas: [] },
    api: { listTenantReceipts: async () => receiptsAnswer([signed(2), signed(1)]) },
    perms: { canExport: true },
    download: (filename, data) => downloads.push([filename, data]),
    print: () => prints.push(true),
    ...overrides,
  });
  document.body.appendChild(screen.element);
  screen.setActive(true);
  await tick();
  const rows = findAll(screen.element, "nx-table")[0].children[2].children;
  rows[0].dispatchEvent({ type: "keydown", key: "Enter", preventDefault() {} });
  const shareButton = findAll(screen.element, "nx-button").find((node) => node.dataset.testid === "share-record");
  shareButton.click();
  const certificate = document.body.children.find((node) => node.classList.contains("nx-certificate"));
  return { document, screen, downloads, prints, shareButton, certificate };
}

function installClipboard() {
  const written = [];
  const saved = Object.getOwnPropertyDescriptor(globalThis, "navigator");
  Object.defineProperty(globalThis, "navigator", {
    configurable: true,
    value: { clipboard: { writeText: async (value) => written.push(value) } },
  });
  return {
    written,
    restore() {
      if (saved) Object.defineProperty(globalThis, "navigator", saved);
      else delete globalThis.navigator;
    },
  };
}

// ---------------------------------------------------------------- S7

test("S7: the share screen offers only real actions and says why no link exists", async () => {
  const { screen } = await openShare();
  assert.equal(screen.view(), "share");
  assert.equal(screen.element.dataset.view, "share");
  const share = find(screen.element, "nx-history__share");
  assert.equal(share.hidden, false);
  assert.equal(find(screen.element, "nx-history__record").hidden, true, "S6 steps aside");

  const labels = findAll(share, "nx-button").map((button) => button.textContent);
  assert.deepEqual(labels, [
    "Copy fingerprint",
    "Copy hash",
    "Copy previous hash",
    "Export record",
    "Print certificate",
  ]);
  assert.ok(
    !labels.some((label) => /create link/i.test(label)),
    "no share-link endpoint exists, so no Create link control is offered",
  );
  assert.match(find(share, "nx-history__share-expiry").textContent, /no share-link endpoint/);
  assert.match(find(share, "nx-history__share-expiry").textContent, /nothing expires/);
  // What goes out and what stays hidden are both written.
  const blocks = findAll(share, "nx-history__share-block").map((block) => block.textContent);
  assert.ok(blocks.some((block) => block.includes("What is shared")));
  assert.ok(blocks.some((block) => block.includes("What stays hidden")));
  assert.ok(blocks.some((block) => block.includes("attested payload")));

  // The head export hides in S7 (it is repeated by the share actions) and the
  // back action returns to S6, not to the list.
  const headExport = find(screen.element, "nx-history__actions");
  assert.equal(headExport.children[0].hidden, true);
  find(screen.element, "nx-history__share").dispatchEvent({ type: "keydown", key: "Escape", preventDefault() {} });
  assert.equal(screen.view(), "detail");
});

test("S7: the three copies write the fingerprint, the full hash and the previous hash", async () => {
  const clipboard = installClipboard();
  try {
    const { screen } = await openShare();
    const share = find(screen.element, "nx-history__share");
    const [fingerprint, full, previous] = findAll(share, "nx-button");
    fingerprint.click();
    full.click();
    previous.click();
    await tick();
    assert.deepEqual(clipboard.written, ["a3f9…77b0", "a3f90002c2e90ab77b0", "1111"]);
    assert.equal(fingerprint.textContent, "Copied");
  } finally {
    clipboard.restore();
  }
});

test("S7: export reuses the S5 receipt download", async () => {
  const { screen, downloads } = await openShare();
  const exportButton = findAll(find(screen.element, "nx-history__share"), "nx-button").find(
    (button) => button.textContent === "Export record",
  );
  exportButton.click();
  assert.equal(downloads.length, 1);
  assert.equal(downloads[0][0], "nexus-receipt.json");
  assert.equal(downloads[0][1].receipt.seq, 2, "the open record, exactly as loaded");
});

test("S7: a record without a previous hash offers no dead previous-copy control", async () => {
  const document = createDocument();
  const screen = createHistory({
    document,
    vocab: createVocab({}),
    profile: { payload_schemas: [] },
    api: {
      listTenantReceipts: async () =>
        receiptsAnswer([signed(1, { receipt: { ...signed(1).receipt, prevHash: "" } })]),
    },
  });
  document.body.appendChild(screen.element);
  screen.setActive(true);
  await tick();
  screen.open("a3f90001c2e90ab77b0");
  screen.openShare();
  const labels = findAll(find(screen.element, "nx-history__share"), "nx-button").map(
    (button) => button.textContent,
  );
  assert.ok(!labels.includes("Copy previous hash"), `unexpected control: ${labels}`);
});

test("S7: the printed certificate follows §17 and never says Verified without date and key", async () => {
  const { document, screen, prints, certificate } = await openShare();
  assert.equal(screen.view(), "share");
  assert.ok(certificate, "the certificate is the print view");
  assert.equal(certificate.localName, "article");
  assert.equal(certificate.dataset.state, "verified");

  // Brand and record number.
  assert.equal(find(certificate, "nx-certificate__brand-name").textContent, "NEXUS·ZT");
  assert.ok(find(certificate, "nx-certificate__brand").children[0], "the symbol precedes the brand");
  assert.equal(find(certificate, "nx-certificate__number").textContent, "Record no. 2");
  assert.equal(find(certificate, "nx-certificate__title").textContent, "Decision");

  // The data table keeps hash and previous hash, grouped by 4.
  const terms = findAll(certificate, "nx-certificate__table")[0].children[1].children.map(
    (row) => row.children[0].textContent,
  );
  for (const label of ["Payload hash", "Previous hash", "Kind", "Sequence", "Sealed at"]) {
    assert.ok(terms.includes(label), `the data table carries ${label}`);
  }

  // The author and both dates.
  const author = find(certificate, "nx-certificate__author");
  assert.equal(find(author, "nx-certificate__author-key").textContent, "abcd1234abcd1234");
  assert.match(author.textContent, /Local:/);
  assert.match(author.textContent, /UTC:/);
  assert.match(author.textContent, /UTC$|UTC /);

  // The Seal's state at print time carries the date and the key: "Verified"
  // alone is forbidden.
  const seal = find(certificate, "nx-certificate__seal");
  const printed = find(seal, "nx-certificate__seal-state").textContent;
  assert.match(printed, /Verified/);
  assert.ok(printed.includes(formatReceiptTime("2026-12-22T09:30:00Z")), `no date in: ${printed}`);
  assert.ok(printed.includes("abcd1234abcd1234"), `no verifier key in: ${printed}`);
  assert.match(find(seal, "nx-certificate__seal-date").textContent, /Checked:/);
  assert.ok(find(seal, "nx-seal__mark"), "the monochrome symbol is drawn");

  // The full hash in groups of 4, the two claim lists and the footer.
  const hash = find(certificate, "nx-certificate__hash-value").textContent;
  assert.equal(hash, groupHash("a3f90002c2e90ab77b0"));
  assert.ok(hash.includes(" "), "grouped, not one run");
  const claimHeads = findAll(certificate, "nx-certificate__claims")[0].children.map(
    (section) => section.children[0].textContent,
  );
  assert.deepEqual(claimHeads, ["What it proves", "What it does not prove"]);
  assert.equal(
    find(certificate, "nx-certificate__footer").textContent,
    "La fuente de verdad es el paquete verificable, no este papel",
  );

  findAll(find(screen.element, "nx-history__share"), "nx-button")
    .find((button) => button.textContent === "Print certificate")
    .click();
  assert.deepEqual(prints, [true], "the print action calls the print view once");

  // The certificate lives only while S7 is open.
  screen.closeShare();
  assert.equal(
    document.body.children.some((node) => node.classList?.contains("nx-certificate")),
    false,
  );
});

// ---------------------------------------------------------------- S8

function openVerifier(api, document = createDocument()) {
  const verifier = createPublicVerifier({ document, vocab: createVocab({}), api });
  document.body.appendChild(verifier.element);
  return { document, verifier };
}

const bundleFile = (bundle) => ({
  name: "bundle.json",
  text: async () => JSON.stringify(bundle),
});

test("S8 empty: the drop zone, the file action and the truthful privacy line", () => {
  const { verifier } = openVerifier({});
  assert.equal(verifier.state(), "empty");
  assert.equal(verifier.element.dataset.state, "empty");
  assert.ok(find(verifier.element, "nx-verify__drop"), "the drop zone is the empty state");
  assert.equal(find(verifier.element, "nx-button").textContent, "Choose file");
  const privacy = find(verifier.element, "nx-verify__privacy").textContent;
  assert.match(privacy, /sent to this gateway/);
  assert.doesNotMatch(privacy, /does not leave|stays? on (your|the) device/i);
});

test("S8 loading: the five checks appear one by one while the gateway decides", async () => {
  let settle;
  const pending = new Promise((resolve) => {
    settle = resolve;
  });
  const { verifier } = openVerifier({ verifyBundle: () => pending });
  const loading = verifier.verify({ receipt: {} });
  assert.equal(verifier.state(), "loading");
  const checks = findAll(verifier.element, "nx-verify__check");
  assert.deepEqual(
    checks.map((check) => check.dataset.check),
    ["receipt_signature", "chain_prev_hash", "merkle_inclusion", "checkpoint_root", "tsa_token"],
  );
  assert.ok(checks.every((check) => check.dataset.status === "pending"));
  settle({ ok: true, status: 200, json: VERDICT, text: "" });
  await loading;
  assert.equal(verifier.state(), "data");
});

test("S8 data: the verdict is rendered per check under a Seal that is never 'verified'", async () => {
  const { verifier } = openVerifier({
    verifyBundle: async () => ({ ok: true, status: 200, json: VERDICT, text: "" }),
  });
  await verifier.load(bundleFile({ receipt: {} }));

  const seal = find(verifier.element, "nx-seal");
  assert.equal(seal.dataset.state, "unknown_issuer", "the embedded key does not confirm the issuer");
  assert.notEqual(seal.dataset.state, "verified");
  assert.equal(seal.dataset.size, "lg", "S8 shows the Seal lg");
  assert.equal(find(seal, "nx-seal__verdict").textContent, "Issuer not confirmed");
  assert.match(find(seal, "nx-seal__meta").textContent, /3\/5 checks passed/);

  const checks = findAll(verifier.element, "nx-verify__check");
  assert.equal(checks.length, 5);
  assert.deepEqual(
    checks.map((check) => check.dataset.status),
    ["ok", "not_checked", "ok", "ok", "not_present"],
  );
  assert.equal(checks[0].children[0].textContent, "Receipt signature");
  assert.equal(checks[0].children[1].textContent, "Passed");
  assert.equal(checks[2].children[1].textContent, "Passed");
  assert.equal(checks[4].children[1].textContent, "Not in the bundle");
  assert.equal(checks[1].children[1].textContent, "Not checked");

  // The proof limits: both lists, from the gateway's verdict.
  const claims = findAll(verifier.element, "nx-verify__claim").map((claim) => claim.dataset.claim);
  assert.deepEqual(claims, ["proves", "not-proves"]);
  assert.match(find(verifier.element, "nx-verify__claims").textContent, /signed by the key it embeds/);
  assert.match(find(verifier.element, "nx-verify__claims").textContent, /attested fact is true/);
});

test("S8 data: a failing check is written as Failed and the Seal is invalid", async () => {
  const failed = {
    ...VERDICT,
    valid: false,
    checks: VERDICT.checks.map((check) =>
      check.id === "merkle_inclusion" ? { ...check, status: "failed", detail: "does not follow the proof" } : check,
    ),
  };
  const { verifier } = openVerifier({
    verifyBundle: async () => ({ ok: true, status: 200, json: failed, text: "" }),
  });
  await verifier.load(bundleFile({ receipt: {} }));
  assert.equal(find(verifier.element, "nx-seal").dataset.state, "invalid");
  assert.equal(find(verifier.element, "nx-seal__verdict").textContent, "Does not match");
  const inclusion = findAll(verifier.element, "nx-verify__check").find(
    (check) => check.dataset.check === "merkle_inclusion",
  );
  assert.equal(inclusion.dataset.status, "failed");
  assert.equal(inclusion.children[1].textContent, "Failed");
  assert.match(inclusion.textContent, /does not follow the proof/);
});

test("S8 error: an invalid file and a gateway refusal name the concrete reason", async () => {
  const document = createDocument();
  const { verifier } = openVerifier(
    { verifyBundle: async () => ({ ok: false, status: 400, json: { error: "invalid_request", detail: "the body is not an evidence bundle" }, text: "" }) },
    document,
  );
  const badJson = { name: "notes.json", text: async () => "not json" };
  assert.equal(await verifier.load(badJson), "error");
  assert.match(find(verifier.element, "nx-state").textContent, /not a JSON evidence bundle/);

  assert.equal(await verifier.load(bundleFile({ receipt: {} })), "error");
  const state = find(verifier.element, "nx-state");
  assert.match(state.textContent, /not an evidence bundle/);
  assert.equal(find(state, "nx-verify__code").textContent, "HTTP 400");
  assert.ok(find(state, "nx-button"), "a retry stays available");
});

test("S8 no permission: the rate limit says to wait, with the retry window", async () => {
  const { verifier } = openVerifier({
    verifyBundle: async () => ({
      ok: false,
      status: 429,
      json: { error: "too many attempts" },
      text: "",
      headers: { get: (name) => (name === "Retry-After" ? "150" : null) },
    }),
  });
  await verifier.load(bundleFile({ receipt: {} }));
  assert.equal(verifier.state(), "forbidden");
  const state = find(verifier.element, "nx-state");
  assert.match(state.textContent, /Too many attempts/);
  assert.match(state.textContent, /150s/);
});

test("S8 offline: no answer is never cached as a verdict", async () => {
  const { verifier } = openVerifier({
    verifyBundle: async () => {
      throw new Error("network down");
    },
  });
  await verifier.load(bundleFile({ receipt: {} }));
  assert.equal(verifier.state(), "offline");
  assert.match(find(verifier.element, "nx-state").textContent, /needs the gateway/);
  assert.equal(find(verifier.element, "nx-seal"), null, "no verdict is painted offline");
});
