// Behavioral tests for the 4 Evidence Plane widgets (EP-4):
// - evidence.inventory: Art. 6(3) badge ("Exempt 6(3)"), stack protocols, Blocked status
// - evidence.oversight: two-step anti-anchoring (recommendation hidden before /ack, rationale required)
// - evidence.timeline: unified correlation trace rendering with parent link and trace id
// - evidence.annex4: out-of-envelope drift alert banner + RetentionSeal export call

import assert from "node:assert/strict";
import { test } from "node:test";

import { mount as mountAnnex4 } from "../../ui/widgets/evidence.annex4/render.js";
import { mount as mountInventory } from "../../ui/widgets/evidence.inventory/render.js";
import { mount as mountOversight } from "../../ui/widgets/evidence.oversight/render.js";
import { mount as mountTimeline } from "../../ui/widgets/evidence.timeline/render.js";

import { createDocument } from "./helpers/mini-dom.mjs";

function makeCtx(gwRequest) {
  return {
    vocab: (_key, fallback) => fallback,
    api: { gwRequest },
  };
}

function textOf(node) {
  if (!node) return "";
  if (node.nodeType === 3) return node.nodeValue ?? "";
  const children = (node.childNodes ?? []).map(textOf).join(" ");
  return children || (node.textContent ?? "");
}

test("evidence.inventory renders Art. 6(3) badges, stack protocols, and blocked deploy state", async () => {
  const document = createDocument();
  const container = document.createElement("div");
  document.body.appendChild(container);
  const calls = [];
  const handle = mountInventory(
    container,
    makeCtx(async (path) => {
      calls.push(path);
      return {
        ok: true,
        status: 200,
        text: "{}",
        json: {
          systems: [
            {
              systemId: "sys-exempt",
              name: "Helper Bot",
              version: "1.0.0",
              role: "provider",
              riskTier: "high_risk_annex_iii",
              assessment6_3: { performsProfiling: false, exemption: "narrow_procedural_task6_3a" },
              components: [{ protocol: "mcp" }, { protocol: "a2a" }],
              blockedDeploy: false,
            },
            {
              systemId: "sys-banned",
              name: "Banned Scorer",
              version: "2.0.0",
              role: "deployer",
              riskTier: "prohibited",
              components: [],
              blockedDeploy: true,
            },
          ],
        },
      };
    }),
  );

  await handle.load();
  const rendered = textOf(handle.elements.tbody);
  assert.deepEqual(calls, ["/v1/evidence/systems"]);
  assert.match(rendered, /Exempt 6\(3\)/);
  assert.match(rendered, /2 \(mcp, a2a\)/);
  assert.match(rendered, /Prohibited/);
  assert.match(rendered, /Blocked/);
  handle.destroy();
});

test("evidence.oversight enforces two-step anti-anchoring and mandatory reject rationale", async () => {
  const document = createDocument();
  const container = document.createElement("div");
  document.body.appendChild(container);
  const calls = [];
  const handle = mountOversight(
    container,
    makeCtx(async (path, opts) => {
      calls.push({ path, method: opts?.method ?? "GET", body: opts?.body ? JSON.parse(opts.body) : null });
      if (path === "/v1/evidence/oversight/queue") {
        return {
          ok: true,
          status: 200,
          text: "{}",
          json: {
            items: [
              {
                interruptId: "int-42",
                systemId: "sys-credit",
                state: "pending",
                requiresDualControl: true,
                expiresAtUnix: Date.now() / 1000 + 3600,
              },
            ],
          },
        };
      }
      if (path === "/v1/evidence/oversight/int-42/ack") {
        return {
          ok: true,
          status: 200,
          text: "{}",
          json: { acknowledged: true, id: "int-42", policyVerdict: "ask", ruleId: "P0.biometric", agentRationale: "Low score" },
        };
      }
      return { ok: true, status: 200, text: "{}", json: { recorded: true } };
    }),
  );

  assert.match(handle.elements.recBox.textContent, /withheld until Step 1/i);
  handle.elements.refreshBtn.dispatchEvent({ type: "click" });
  await new Promise((r) => setTimeout(r, 10));

  const itemBtn = handle.elements.list.childNodes[0].childNodes[0];
  assert.match(itemBtn.textContent, /Dual control \(Art\. 14\(5\)\)/);
  itemBtn.dispatchEvent({ type: "click" });

  // Empty note cannot ack
  handle.elements.ackBtn.dispatchEvent({ type: "click" });
  await new Promise((r) => setTimeout(r, 10));
  assert.equal(calls.filter((c) => c.path.endsWith("/ack")).length, 0);

  // Valid note reveals recommendation
  handle.elements.noteInput.value = "Reviewed applicant income independently";
  handle.elements.ackBtn.dispatchEvent({ type: "click" });
  await new Promise((r) => setTimeout(r, 10));
  assert.match(handle.elements.recBox.textContent, /P0\.biometric/);

  // Reject without justification is blocked client-side
  handle.elements.choiceSelect.value = "reject";
  handle.elements.rationaleInput.value = "  ";
  handle.elements.decideBtn.dispatchEvent({ type: "click" });
  await new Promise((r) => setTimeout(r, 10));
  assert.equal(calls.filter((c) => c.path.endsWith("/decide")).length, 0);

  // Reject with justification succeeds
  handle.elements.rationaleInput.value = "Missing verification documents";
  handle.elements.decideBtn.dispatchEvent({ type: "click" });
  await new Promise((r) => setTimeout(r, 10));
  const decideCall = calls.find((c) => c.path.endsWith("/decide"));
  assert.ok(decideCall);
  assert.deepEqual(decideCall.body.choice, { Reject: { reason: "Missing verification documents" } });
  handle.destroy();
});

test("evidence.timeline renders correlated protocol events with parent and trace ids", async () => {
  const document = createDocument();
  const container = document.createElement("div");
  document.body.appendChild(container);
  const handle = mountTimeline(
    container,
    makeCtx(async (path) => {
      assert.equal(path, "/v1/evidence/correlations/corr-99");
      return {
        ok: true,
        status: 200,
        text: "{}",
        json: {
          events: [
            { protocol: "ag_ui", eventType: "run_started", outcome: "ok", receiptId: "r1", traceId: "tr-1" },
            { protocol: "mcp", eventType: "tool_call", outcome: "ok", receiptId: "r2", parentEventId: "r1" },
          ],
        },
      };
    }),
  );

  handle.elements.input.value = "corr-99";
  handle.elements.searchBtn.dispatchEvent({ type: "click" });
  await new Promise((r) => setTimeout(r, 10));

  const rendered = textOf(handle.elements.listEl);
  assert.match(rendered, /\[AG_UI\] run_started \(ok\) · receipt r1 · trace tr-1/);
  assert.match(rendered, /\[MCP\] tool_call \(ok\) · receipt r2 <- r1/);
  handle.destroy();
});

test("evidence.annex4 surfaces Art. 3(23) drift banner and exports evidence pack", async () => {
  const document = createDocument();
  const container = document.createElement("div");
  document.body.appendChild(container);
  const calls = [];
  const handle = mountAnnex4(
    container,
    makeCtx(async (path, opts) => {
      calls.push({ path, method: opts?.method ?? "GET" });
      if (path.startsWith("/v1/evidence/changes")) {
        return {
          ok: true,
          status: 200,
          text: "{}",
          json: { envelopes: [{ payload: { envelopeId: "env-1", baselineMetricBps: 9000, allowedMetricDeltaBps: 200 } }] },
        };
      }
      if (path.startsWith("/v1/evidence/tests")) {
        return {
          ok: true,
          status: 200,
          text: "{}",
          json: { reports: [{ payload: { suiteId: "s1", withinEnvelope: false, responsiblePerson: "qa-lead" } }] },
        };
      }
      return {
        ok: true,
        status: 200,
        text: "{}",
        json: { manifest: { schemaVersion: "1.0", retentionSealReceiptId: "r-seal-1" } },
      };
    }),
  );

  handle.elements.sysInput.value = "sys-credit-01";
  handle.elements.loadBtn.dispatchEvent({ type: "click" });
  await new Promise((r) => setTimeout(r, 10));
  assert.match(handle.elements.driftBanner.textContent, /Substantial modification review required/);
  assert.match(textOf(handle.elements.reportsList), /OUT OF ENVELOPE/);

  handle.elements.exportBtn.dispatchEvent({ type: "click" });
  await new Promise((r) => setTimeout(r, 10));
  assert.ok(calls.some((c) => c.path === "/v1/evidence/export/sys-credit-01" && c.method === "POST"));
  assert.match(handle.elements.exportPre.textContent, /r-seal-1/);
  handle.destroy();
});
