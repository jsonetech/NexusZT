import assert from "node:assert/strict";
import test from "node:test";

import { parseCommand, parseSseChunk } from "../../ui/widgets/agent.chat/commands.js";

test("parseCommand routes plain text to chat and fails closed on unknown commands", () => {
  assert.deepEqual(parseCommand("  "), { type: "empty" });
  assert.deepEqual(parseCommand("audit jwt"), { type: "chat", prompt: "audit jwt" });
  assert.equal(parseCommand("/nonexistent").type, "error");
});

test("parseCommand maps ARTEX, AI-Guard, Evidence, and Terminal slash commands", () => {
  assert.deepEqual(parseCommand("/overview"), {
    type: "http",
    method: "GET",
    path: "/admin/overview",
  });
  assert.deepEqual(parseCommand("/artex task probe auth :: example.com"), {
    type: "http",
    method: "POST",
    path: "/api/artex/tasks",
    body: { goal: "probe auth", scope: "example.com" },
  });
  assert.deepEqual(parseCommand("/aiguard scan /api/version 200 {\"version\":\"0.5\"}"), {
    type: "http",
    method: "POST",
    path: "/api/ai-guard/scan",
    body: { snapshots: [{ path: "/api/version", status: 200, headers: {}, body: "{\"version\":\"0.5\"}" }] },
  });
  assert.deepEqual(parseCommand("/evidence oversight"), {
    type: "http",
    method: "GET",
    path: "/v1/evidence/oversight/queue",
  });
  assert.deepEqual(parseCommand("/sh echo ok"), {
    type: "http",
    method: "POST",
    path: "/api/terminal/exec",
    body: { command: "echo ok" },
  });
  assert.deepEqual(parseCommand("/scope validate example.com api.example.com"), {
    type: "http",
    method: "POST",
    path: "/api/scope/validate",
    body: { allowed_domains: ["example.com"], target: "api.example.com" },
  });
  assert.deepEqual(parseCommand("/evidence decide int-1 approve verified"), {
    type: "http",
    method: "POST",
    path: "/v1/evidence/oversight/int-1/decide",
    body: { choice: "approve", reviewerNote: "verified" },
  });
  assert.equal(parseCommand("/sh").type, "error");
  assert.equal(parseCommand("/scope validate only-one").type, "error");
  assert.equal(parseCommand("/evidence decide int-1 maybe").type, "error");
});

test("parseSseChunk decodes multi-frame OpenAI deltas and [DONE]", () => {
  const first = parseSseChunk("", 'data: {"choices":[{"delta":{"content":"Hel"}}]}\n\ndata: {"cho');
  assert.deepEqual(first.deltas, ["Hel"]);
  assert.equal(first.done, false);

  const second = parseSseChunk(first.rest, 'ices":[{"delta":{"content":"lo"}}]}\n\ndata: [DONE]\n\n');
  assert.deepEqual(second.deltas, ["lo"]);
  assert.equal(second.done, true);
  assert.equal(second.rest, "");
});
