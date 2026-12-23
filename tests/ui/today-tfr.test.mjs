// TFR (time to first render) of the Today screen, measured in the mini-DOM
// harness (F1 KPI: TFR < 1 s; DESIGN.md §7.8 "TFR escritorio < 1 s").
//
// What is measured: from `createToday` to the end of the first `refresh()` that
// painted real data - construction of the title row, the four figures, the
// recent-records Chain and the quick actions, with the receipts, the landmark
// and the profile all resolved. That is the first paint's whole CPU path in
// this harness. What is NOT measured: browser style/layout/paint, network
// latency and font loading - the harness has no CSS, no layout and no network
// (tests/ui/helpers/mini-dom.mjs), so the browser's own TFR is out of reach here
// and stays a manual §19.2 capture.
//
// The budget is a hard assertion: a regression that pushes the first render
// past 1 s fails the suite instead of being noticed in a browser later.

import assert from "node:assert/strict";
import { test } from "node:test";

import { createToday } from "../../ui/layout/today.js";

import { createDocument } from "./helpers/mini-dom.mjs";

/** The documented budget for the Today screen's first render. */
export const TFR_BUDGET_MS = 1000;

/** How many receipts the measurement paints (a realistic first page). */
export const TFR_RECEIPTS = 50;

const signed = (seq) => ({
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
});

const PROFILE = {
  id: "example",
  name: "Example profile",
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

test("TFR: the Today screen's first render stays under 1 s", async (t) => {
  const document = createDocument();
  // The shell's icon helper reads the global document (as in the browser).
  const saved = globalThis.document;
  globalThis.document = document;
  try {
    const api = {
    listTenantReceipts: async () => ({
      ok: true,
      status: 200,
      json: { count: TFR_RECEIPTS, receipts: Array.from({ length: TFR_RECEIPTS }, (_, index) => signed(index + 1)) },
      text: "",
    }),
    getProfile: async () => ({ ok: true, status: 200, json: { profileId: PROFILE.id, profile: PROFILE }, text: "" }),
    gwRequest: async () => ({
      ok: true,
      status: 200,
      json: { landmark: { tree_size: 1024, fetched_at: "2026-12-22T09:30:00Z" } },
      text: "",
    }),
  };

  const started = performance.now();
  const today = createToday({
    document,
    vocab: (key, fallback) => fallback ?? key,
    profile: PROFILE,
    identity: { role: "owner", tenantName: "Tenant" },
    api,
  });
  document.body.appendChild(today.element);
  await today.refresh();
  const elapsed = performance.now() - started;

  t.diagnostic(
    `TFR (mini DOM, ${TFR_RECEIPTS} receipts + landmark + profile): ${elapsed.toFixed(1)} ms (budget ${TFR_BUDGET_MS} ms)`,
  );
  assert.ok(elapsed < TFR_BUDGET_MS, `the first render took ${elapsed.toFixed(1)} ms`);

  // The measured render is the real one: the figures carry painted values.
  assert.equal(today.figures.get("pending").value.textContent, "0");
  assert.equal(today.figures.get("deviations").value.textContent, "0");
  assert.equal(today.figures.get("anchor").value.textContent, "1024");
  today.destroy();
  } finally {
    if (saved === undefined) delete globalThis.document;
    else globalThis.document = saved;
  }
});
