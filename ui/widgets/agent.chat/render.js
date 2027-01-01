// Agent Command & Orchestration Chat widget: vanilla-JS, textContent-only (zero innerHTML).
// Supports SSE streaming over /v1/chat/completions, structured slash commands across
// ARTEX / AI-Guard / Evidence / Anchor / Terminal (/sh), live /api/artex/events toggle,
// per-turn audit drawers, and JSONL transcript export.

import { parseCommand, parseSseChunk } from "./commands.js";

function clearChildren(node) {
  if (typeof node.replaceChildren === "function") {
    node.replaceChildren();
    return;
  }
  while (node.firstChild) node.removeChild(node.firstChild);
}

const RECOMMENDED_NVIDIA_MODELS = [
  "qwen/qwen4-35b-a3b",
  "thinkingmachines/inkling-2-mini",
  "moonshotai/kimi-k3.1-pro",
  "nvidia/nemotron-3.5-bolt-e4b",
  "minimaxai/minimax-m3.1-flash",
  "nvidia/nemotron-3.5-super-vl-120b-a12b",
  "stepfun-ai/step-5-preview",
  "z-ai/glm-5.3-flash",
];

function makeEl(doc, tag, className, text) {
  const el = doc.createElement(tag);
  if (className) el.className = className;
  if (typeof text === "string") el.textContent = text;
  return el;
}

function defaultGwRequest(path, opts) {
  return fetch(path, opts).then(async (r) => ({
    ok: r.ok,
    status: r.status,
    json: r.headers.get("content-type")?.includes("application/json") ? await r.json() : null,
    text: r.ok ? "" : await r.text(),
  }));
}

/** Mounts the unified Agent Command Chat widget into `container`. */
export function mount(container, ctx = {}) {
  const doc = container.ownerDocument;
  clearChildren(container);

  const transcript = [];
  const chatMessages = [];
  let activeModel = "";
  let activeAbort = null;
  let sseTimer = null;
  let eventsAbort = null;

  const root = makeEl(doc, "div", "agent-chat-widget");
  const controls = makeEl(doc, "div", "artex-toolbar");

  const modelListId = `agent-chat-models-${Math.random().toString(36).slice(2, 8)}`;
  const modelList = makeEl(doc, "datalist", "");
  modelList.id = modelListId;
  for (const id of RECOMMENDED_NVIDIA_MODELS) {
    const opt = makeEl(doc, "option", "");
    opt.value = id;
    modelList.appendChild(opt);
  }

  const modelInput = makeEl(doc, "input", "neo-well-input");
  modelInput.type = "text";
  modelInput.setAttribute("list", modelListId);
  modelInput.placeholder = "Model (empty = server default)";
  modelInput.setAttribute("aria-label", "Chat model");
  modelInput.addEventListener("change", () => {
    activeModel = modelInput.value.trim();
  });

  const exportBtn = makeEl(doc, "button", "btn btn-sm", "Export JSONL");
  exportBtn.type = "button";

  const clearBtn = makeEl(doc, "button", "btn btn-sm", "Clear");
  clearBtn.type = "button";

  const stopBtn = makeEl(doc, "button", "btn btn-sm", "Stop");
  stopBtn.type = "button";
  stopBtn.hidden = true;

  const arbiterLabel = makeEl(doc, "label", "mono agent-chat-opt");
  const arbiterToggle = makeEl(doc, "input", "");
  arbiterToggle.type = "checkbox";
  arbiterToggle.checked = true;
  arbiterLabel.appendChild(arbiterToggle);
  arbiterLabel.appendChild(doc.createTextNode(" TOON Arbiter"));

  const preprocessLabel = makeEl(doc, "label", "mono agent-chat-opt");
  const preprocessToggle = makeEl(doc, "input", "");
  preprocessToggle.type = "checkbox";
  preprocessToggle.checked = true;
  preprocessLabel.appendChild(preprocessToggle);
  preprocessLabel.appendChild(doc.createTextNode(" Preprocess"));

  const eventsLabel = makeEl(doc, "label", "mono agent-chat-opt");
  const eventsToggle = makeEl(doc, "input", "");
  eventsToggle.type = "checkbox";
  eventsToggle.checked = false;
  eventsLabel.appendChild(eventsToggle);
  eventsLabel.appendChild(doc.createTextNode(" Live Events"));

  controls.appendChild(modelInput);
  controls.appendChild(modelList);
  controls.appendChild(arbiterLabel);
  controls.appendChild(preprocessLabel);
  controls.appendChild(eventsLabel);
  controls.appendChild(stopBtn);
  controls.appendChild(exportBtn);
  controls.appendChild(clearBtn);

  const thread = makeEl(doc, "div", "agent-chat-thread");
  thread.setAttribute("aria-live", "polite");

  const form = makeEl(doc, "form", "agent-chat-composer");
  const promptInput = makeEl(doc, "textarea", "neo-well-input");
  promptInput.rows = 2;
  promptInput.placeholder = "Ask the agent or type /help (/artex, /aiguard, /evidence, /sh)...";
  promptInput.setAttribute("aria-label", "Agent command input");
  const sendBtn = makeEl(doc, "button", "btn btn-sm", "Send");
  sendBtn.type = "submit";
  form.appendChild(promptInput);
  form.appendChild(sendBtn);

  const statusBar = makeEl(doc, "p", "mono agent-chat-status", "Ready. Type /help for commands.");

  root.appendChild(controls);
  root.appendChild(thread);
  root.appendChild(form);
  root.appendChild(statusBar);
  container.appendChild(root);

  function appendCard(role, text, meta = "", rawObj = null) {
    const entry = { ts: new Date().toISOString(), role, text, meta, raw: rawObj };
    transcript.push(entry);
    const card = makeEl(doc, "article", `agent-chat-card agent-chat-role-${role}`);
    const head = makeEl(doc, "div", "agent-chat-card-head");
    head.appendChild(makeEl(doc, "span", "artex-badge", role));
    if (meta) head.appendChild(makeEl(doc, "span", "mono", ` ${meta}`));
    card.appendChild(head);
    const body = makeEl(doc, "pre", "agent-chat-card-body", text);
    card.appendChild(body);
    if (rawObj !== null) {
      const details = makeEl(doc, "details", "agent-chat-audit");
      details.appendChild(makeEl(doc, "summary", "", "Audit JSON"));
      details.appendChild(makeEl(doc, "pre", "mono", JSON.stringify(rawObj, null, 2)));
      card.appendChild(details);
    }
    thread.appendChild(card);
    return body;
  }

  function exportJsonl() {
    const lines = transcript.map((e) => JSON.stringify(e)).join("\n");
    if (typeof Blob === "undefined" || typeof URL === "undefined" || !URL.createObjectURL) {
      statusBar.textContent = `Transcript ready (${transcript.length} entries)`;
      return;
    }
    const blob = new Blob([lines], { type: "application/x-ndjson" });
    const url = URL.createObjectURL(blob);
    const a = makeEl(doc, "a", "");
    a.href = url;
    a.download = `nexus-agent-chat-${Date.now()}.jsonl`;
    a.click();
    URL.revokeObjectURL(url);
    statusBar.textContent = `Exported ${transcript.length} entries`;
  }

  async function runInput() {
    const parsed = parseCommand(promptInput.value);
    if (parsed.type === "empty") return;
    const raw = promptInput.value;
    promptInput.value = "";
    appendCard("user", raw);

    if (parsed.type === "error") {
      appendCard("error", parsed.message);
      statusBar.textContent = "Command rejected (fail-closed)";
      return;
    }
    if (parsed.type === "local") {
      if (parsed.action === "help") appendCard("system", parsed.text, "help");
      if (parsed.action === "clear") {
        clearChildren(thread);
        transcript.length = 0;
        chatMessages.length = 0;
        statusBar.textContent = "Cleared local transcript.";
      }
      if (parsed.action === "export") exportJsonl();
      if (parsed.action === "model") {
        activeModel = parsed.value || "";
        modelInput.value = activeModel;
        statusBar.textContent = activeModel ? `Model set: ${activeModel}` : "Model reset to server default";
      }
      return;
    }

    const gwRequest = ctx.gwRequest ?? defaultGwRequest;
    const t0 = Date.now();
    activeAbort?.abort();
    activeAbort = new AbortController();
    stopBtn.hidden = false;

    try {
      if (parsed.type === "http") {
        statusBar.textContent = `${parsed.method} ${parsed.path}...`;
        const res = await gwRequest(parsed.path, {
          method: parsed.method,
          signal: activeAbort.signal,
          body: parsed.body ? JSON.stringify(parsed.body) : undefined,
        });
        const ms = Date.now() - t0;
        const text = res.json ? JSON.stringify(res.json, null, 2) : (res.text || `HTTP ${res.status}`);
        appendCard(res.ok ? "tool" : "error", text, `${parsed.method} ${parsed.path} HTTP ${res.status} (${ms} ms)`, res.json);
        statusBar.textContent = `HTTP ${res.status} (${ms} ms)`;
        return;
      }

      // Plain prompt -> /v1/chat/completions (supports SSE when fetch returns a ReadableStream).
      chatMessages.push({ role: "user", content: parsed.prompt });
      const payload = {
        model: activeModel || undefined,
        messages: chatMessages,
        stream: true,
      };
      statusBar.textContent = "Streaming /v1/chat/completions...";
      const bodyEl = appendCard("assistant", "", "streaming");
      const res = await gwRequest("/v1/chat/completions", {
        method: "POST",
        signal: activeAbort.signal,
        headers: {
          "x-format-arbiter": arbiterToggle.checked ? "true" : "false",
          "x-preprocess-structured": preprocessToggle.checked ? "true" : "false",
        },
        body: JSON.stringify(payload),
      });
      const ms = Date.now() - t0;
      let reply = "";
      if (typeof res.text === "string" && res.text.includes("data:")) {
        const decoded = parseSseChunk("", `${res.text}\n\n`);
        reply = decoded.deltas.join("");
      } else {
        reply = res.json?.choices?.[0]?.message?.content ?? res.text ?? "";
      }
      bodyEl.textContent = reply || "(empty reply)";
      if (reply) chatMessages.push({ role: "assistant", content: reply });
      statusBar.textContent = `HTTP ${res.status} (${ms} ms)`;
    } catch (err) {
      if (err?.name === "AbortError") {
        statusBar.textContent = "Aborted by operator";
      } else {
        const msg = err instanceof Error ? err.message : String(err);
        appendCard("error", msg);
        statusBar.textContent = "Request failed";
      }
    } finally {
      if (doc.activeElement === stopBtn) sendBtn.focus();
      stopBtn.hidden = true;
    }
  }

  form.addEventListener("submit", (e) => {
    e.preventDefault();
    void runInput();
  });
  promptInput.addEventListener("keydown", (e) => {
    if (e.key === "Enter" && (e.ctrlKey || e.metaKey)) {
      e.preventDefault();
      void runInput();
    }
  });
  stopBtn.addEventListener("click", () => activeAbort?.abort());
  exportBtn.addEventListener("click", exportJsonl);
  function stopEventMonitor() {
    eventsAbort?.abort();
    eventsAbort = null;
    if (sseTimer) {
      clearInterval(sseTimer);
      sseTimer = null;
    }
  }

  async function pollArtexEvents() {
    const gwRequest = ctx.gwRequest ?? defaultGwRequest;
    eventsAbort?.abort();
    eventsAbort = new AbortController();
    try {
      const res = await gwRequest("/api/artex/events", {
        method: "GET",
        signal: eventsAbort.signal,
      });
      if (!res.ok) {
        statusBar.textContent = `Live events HTTP ${res.status}`;
        return;
      }
      const body = typeof res.text === "string" ? res.text.trim() : "";
      if (body && body.includes("data:")) {
        appendCard("event", body, "GET /api/artex/events");
      }
    } catch (err) {
      if (err?.name !== "AbortError") {
        statusBar.textContent = `Live events error: ${err instanceof Error ? err.message : String(err)}`;
      }
    }
  }

  eventsToggle.addEventListener("change", () => {
    stopEventMonitor();
    if (!eventsToggle.checked) {
      statusBar.textContent = "Live events stopped.";
      return;
    }
    statusBar.textContent = "Monitoring /api/artex/events...";
    void pollArtexEvents();
    sseTimer = setInterval(() => {
      void pollArtexEvents();
    }, 5000);
  });

  clearBtn.addEventListener("click", () => {
    clearChildren(thread);
    transcript.length = 0;
    chatMessages.length = 0;
    statusBar.textContent = "Cleared local transcript.";
  });

  return {
    refresh: () => Promise.resolve(),
    destroy: () => {
      activeAbort?.abort();
      stopEventMonitor();
      clearChildren(container);
    },
  };
}
