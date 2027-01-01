// Pure slash-command parser and SSE frame decoder for agent.chat (zero DOM deps).

export const COMMAND_HELP = [
  "/help — list available orchestration commands",
  "/overview — fetch gateway overview",
  "metrics — fetch Prometheus metrics",
  "/anchor status — fetch trust anchor status",
  "/artex tasks — list ARTEX tasks",
  "/artex approvals — list pending ARTEX approvals",
  "/artex task <goal> :: <scope> — create ARTEX task",
  "/artex goals <taskId> — list task goals",
  "/artex findings <taskId> — list task findings",
  "/artex anchor <taskId> — fetch task anchor",
  "/aiguard rules — list AI-Infra-Guard rules",
  "/aiguard scan <path> <status> <body> — scan HTTP snapshot",
  "/scope status — show ScopeSentry stages and adapters",
  "/scope validate <domain> <target> — validate target against allowlist",
  "/evidence systems — list registered AI systems",
  "/evidence oversight — fetch oversight queue",
  "/evidence decide <id> <approve|deny> [note] — decide oversight interrupt",
  "/sh <command> — execute audited command (Owner-only, opt-in)",
  "/model <model_id> — set active chat model (empty uses server default)",
  "/clear — clear local chat transcript",
  "/export — download local session transcript as JSONL",
];

/**
 * Parse a user message into either `{ type: "chat", prompt }` or a structured
 * command descriptor `{ type: "cmd" | "local" | "error", ... }`.
 * Unknown `/commands` fail closed with `type: "error"` (never sent to LLM).
 */
export function parseCommand(raw) {
  const text = String(raw ?? "").trim();
  if (!text) return { type: "empty" };
  if (!text.startsWith("/")) return { type: "chat", prompt: text };

  const spaceIdx = text.indexOf(" ");
  const cmd = (spaceIdx === -1 ? text : text.slice(0, spaceIdx)).toLowerCase();
  const rest = spaceIdx === -1 ? "" : text.slice(spaceIdx + 1).trim();

  if (cmd === "/help") return { type: "local", action: "help", text: COMMAND_HELP.join("\n") };
  if (cmd === "/clear") return { type: "local", action: "clear" };
  if (cmd === "/export") return { type: "local", action: "export" };
  if (cmd === "/model") return { type: "local", action: "model", value: rest };

  if (cmd === "/overview") return { type: "http", method: "GET", path: "/admin/overview" };
  if (cmd === "/metrics") return { type: "http", method: "GET", path: "/metrics" };

  if (cmd === "/anchor" && rest === "status") {
    return { type: "http", method: "GET", path: "/v1/anchor/status" };
  }

  if (cmd === "/artex") {
    if (rest === "tasks") return { type: "http", method: "GET", path: "/api/artex/tasks" };
    if (rest === "approvals") return { type: "http", method: "GET", path: "/api/artex/approvals" };
    if (rest.startsWith("task ")) {
      const payload = rest.slice(5).trim();
      const parts = payload.split("::");
      if (parts.length !== 2 || !parts[0].trim() || !parts[1].trim()) {
        return { type: "error", message: "Usage: /artex task <goal> :: <scope>" };
      }
      return {
        type: "http",
        method: "POST",
        path: "/api/artex/tasks",
        body: { goal: parts[0].trim(), scope: parts[1].trim() },
      };
    }
    const [sub, id] = rest.split(/\s+/);
    if ((sub === "goals" || sub === "findings" || sub === "anchor") && id) {
      return {
        type: "http",
        method: "GET",
        path: `/api/artex/tasks/${encodeURIComponent(id)}/${sub}`,
      };
    }
    return { type: "error", message: "Usage: /artex tasks | task <goal> :: <scope> | goals <id> | findings <id> | anchor <id>" };
  }

  if (cmd === "/aiguard") {
    if (rest === "rules") return { type: "http", method: "GET", path: "/api/ai-guard/rules" };
    if (rest.startsWith("scan ")) {
      const m = rest.slice(5).trim().match(/^(\S+)\s+(\d{3})\s+([\s\S]+)$/);
      if (!m) {
        return { type: "error", message: "Usage: /aiguard scan <path> <status> <body>" };
      }
      return {
        type: "http",
        method: "POST",
        path: "/api/ai-guard/scan",
        body: { snapshots: [{ path: m[1], status: Number(m[2]), headers: {}, body: m[3] }] },
      };
    }
    return { type: "error", message: "Usage: /aiguard rules | scan <path> <status> <body>" };
  }

  if (cmd === "/evidence") {
    if (rest === "systems") return { type: "http", method: "GET", path: "/v1/evidence/systems" };
    if (rest === "oversight") return { type: "http", method: "GET", path: "/v1/evidence/oversight/queue" };
    if (rest.startsWith("decide ")) {
      const tokens = rest.slice(7).trim().split(/\s+/);
      const id = tokens[0];
      const choice = tokens[1];
      if (!id || (choice !== "approve" && choice !== "deny")) {
        return { type: "error", message: "Usage: /evidence decide <id> <approve|deny> [note]" };
      }
      const note = tokens.slice(2).join(" ");
      return {
        type: "http",
        method: "POST",
        path: `/v1/evidence/oversight/${encodeURIComponent(id)}/decide`,
        body: note ? { choice, reviewerNote: note } : { choice },
      };
    }
    return { type: "error", message: "Usage: /evidence systems | oversight | decide <id> <approve|deny> [note]" };
  }

  if (cmd === "/scope") {
    if (rest === "status") return { type: "http", method: "GET", path: "/api/scope/status" };
    if (rest.startsWith("validate ")) {
      const [domain, target] = rest.slice(9).trim().split(/\s+/);
      if (!domain || !target) {
        return { type: "error", message: "Usage: /scope validate <domain> <target>" };
      }
      return {
        type: "http",
        method: "POST",
        path: "/api/scope/validate",
        body: { allowed_domains: [domain], target },
      };
    }
    return { type: "error", message: "Usage: /scope status | validate <domain> <target>" };
  }

  if (cmd === "/sh" || cmd === "/term") {
    if (!rest) return { type: "error", message: "Usage: /sh <command>" };
    return { type: "http", method: "POST", path: "/api/terminal/exec", body: { command: rest } };
  }

  return { type: "error", message: `Unknown command: ${cmd}. Try /help.` };
}

/**
 * Decode complete OpenAI SSE frames (`data: {...}\n\n`) from a rolling buffer.
 * Returns `{ deltas, done, rest }`.
 */
export function parseSseChunk(buffer, incoming) {
  const combined = buffer + incoming;
  const parts = combined.split(/\r?\n\r?\n/);
  const rest = parts.pop() ?? "";
  const deltas = [];
  let done = false;

  for (const frame of parts) {
    for (const line of frame.split(/\r?\n/)) {
      if (!line.startsWith("data:")) continue;
      const data = line.slice(5).trim();
      if (data === "[DONE]") {
        done = true;
        continue;
      }
      try {
        const parsed = JSON.parse(data);
        const delta = parsed?.choices?.[0]?.delta?.content ?? parsed?.choices?.[0]?.message?.content;
        if (typeof delta === "string" && delta.length > 0) deltas.push(delta);
      } catch {
        // Ignore malformed partial frames fail-closed.
      }
    }
  }
  return { deltas, done, rest };
}
