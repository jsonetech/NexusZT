import { encodeBase64Utf8, gwRequest, loadSettings, parsePrometheusMetrics, saveSettings } from "./api.js";
import { arbitrateOfflineWasm } from "./wasm_bridge.js";

const $ = (id) => document.getElementById(id);
const tauriInvoke = window.__TAURI__?.core?.invoke || null;
const tauriListen = window.__TAURI__?.event?.listen || null;

function setPill(el, text, variant) {
  el.textContent = text;
  el.className = `pill pill-${variant}`;
}

function applyTheme(theme) {
  const root = document.documentElement;
  if (theme === "light" || theme === "dark") {
    root.dataset.theme = theme;
  } else {
    delete root.dataset.theme;
  }
  $("theme-toggle-btn").textContent = `Theme: ${theme[0].toUpperCase()}${theme.slice(1)}`;
}

function switchView(viewId, label) {
  document.querySelectorAll(".nav-btn").forEach((b) => b.classList.toggle("active", b.dataset.view === viewId));
  document.querySelectorAll(".view").forEach((v) => v.classList.toggle("active", v.id === `view-${viewId}`));
  $("view-heading").textContent = label;
}

async function refreshAll() {
  try {
    const health = await gwRequest("/health");
    setPill($("health-pill"), health.ok ? `Health: ${health.json?.version || "ok"}` : `Health: ${health.status}`, health.ok ? "ok" : "err");
  } catch {
    setPill($("health-pill"), "Health: offline", "err");
  }

  try {
    const [overview, network, browsers, metrics, models, captures] = await Promise.all([
      gwRequest("/admin/overview"),
      gwRequest("/admin/network"),
      gwRequest("/admin/browsers"),
      gwRequest("/metrics"),
      gwRequest("/v1/models"),
      gwRequest("/admin/captures"),
    ]);

    if (overview.ok && overview.json) {
      const ov = overview.json;
      setPill($("ready-pill"), ov.ready?.ready ? "Ready: true" : "Ready: degraded", ov.ready?.ready ? "ok" : "warn");
      $("sub-crypto").textContent = ov.ready?.crypto || "--";
      $("sub-durable").textContent = ov.ready?.durable || "--";
      $("sub-secrets").textContent = ov.ready?.secrets || "--";
      $("sub-agent").textContent = ov.ready?.agent || "--";
      $("sub-network").textContent = ov.network_healthy ? "healthy" : "degraded";
      $("sub-auth").textContent = ov.auth_store_ready ? "ready" : "unavailable";
      $("sub-capture").textContent = ov.capture_store_ready ? "ready" : "unavailable";
      $("sub-arbiter").textContent = ov.arbiter?.toon_disabled ? "disabled" : "active";

      $("m-cache-size").textContent = String(ov.arbiter?.cache_size ?? "--");
      $("m-hit-ratio").textContent = Number(ov.arbiter?.cache_hit_ratio ?? 0).toFixed(3);
      $("m-crypto-flags").textContent = `FIPS:${ov.config?.fips_enabled} PQC:${ov.config?.pqc_enabled}`;
      $("m-resp-cache").textContent = `${ov.response_cache_entries ?? 0} entries`;

      const errs = ov.errors || { count: 0, recent_errors: [] };
      setPill($("err-rate-badge"), `${errs.count} errors`, errs.count > 0 ? "warn" : "ok");
      $("recent-errors-pre").textContent = errs.recent_errors?.length ? JSON.stringify(errs.recent_errors, null, 2) : "No errors recorded.";
    } else {
      setPill($("ready-pill"), `Auth: ${overview.status}`, "warn");
    }

    if (metrics.ok) {
      const m = parsePrometheusMetrics(metrics.text);
      $("m-hits").textContent = String(m.nexus_cache_hits_total ?? 0);
      $("m-misses").textContent = String(m.nexus_cache_misses_total ?? 0);
      $("m-saved").textContent = String(m.nexus_estimated_tokens_saved_total ?? 0);
    }

    $("network-json").textContent = network.ok ? JSON.stringify(network.json, null, 2) : `HTTP ${network.status}: ${network.text}`;
    $("browsers-json").textContent = browsers.ok ? JSON.stringify(browsers.json, null, 2) : `HTTP ${browsers.status}: ${browsers.text}`;

    if (models.ok && models.json?.data) {
      const sel = $("chat-model");
      const prev = sel.value;
      sel.replaceChildren();
      const autoOpt = document.createElement("option");
      autoOpt.value = "auto";
      autoOpt.textContent = "auto (Smart Router + Fallback)";
      sel.appendChild(autoOpt);
      const defaultOpt = document.createElement("option");
      defaultOpt.value = "";
      defaultOpt.textContent = "Default (Active Session / Provider)";
      sel.appendChild(defaultOpt);
      for (const m of models.json.data) {
        const opt = document.createElement("option");
        opt.value = m.id;
        opt.textContent = m.id;
        sel.appendChild(opt);
      }
      sel.value = prev;
    }

    if (captures.ok && captures.json) {
      $("cap-list-pre").textContent = captures.json.captures?.length
        ? JSON.stringify(captures.json.captures, null, 2)
        : "No captured web sessions stored yet. Capture from the Chrome extension or form above.";
    }
    const { gatewayUrl } = loadSettings();
    $("hermes-snippet").textContent = `OPENAI_BASE_URL=${gatewayUrl}/v1\nOPENAI_API_KEY=<your NEXUS_ZT_TOKEN>\nOPENAI_MODEL=auto\nNEXUS_MCP_URL=${gatewayUrl}/v1/mcp`;
    $("hermes-env-snippet").textContent = `OPENAI_BASE_URL=${gatewayUrl}/v1\nOPENAI_API_KEY=<your NEXUS_ZT_TOKEN>\nHERMES_MODEL=auto\nAPI_SERVER_ENABLED=true\nAPI_SERVER_HOST=127.0.0.1\nAPI_SERVER_PORT=8642\nAPI_SERVER_KEY=<your hermes api key>\nAPI_SERVER_CORS_ORIGINS=${gatewayUrl}`;
  } catch (err) {
    setPill($("ready-pill"), "Gateway unreachable", "err");
    $("recent-errors-pre").textContent = String(err);
  }
}

let activeChatAbort = null;
let webMcpAbort = null;
let hermesWs = null;
let hermesSessionId = null;
let hermesRpcId = 1;
let hermesPendingReq = null;
let activeHermesRunId = null;

async function runChat() {
  const engine = $("chat-engine").value;
  const userId = $("chat-user-id").value.trim() || "operator";
  const prompt = $("chat-prompt").value;
  if (!prompt.trim()) return;

  activeChatAbort?.abort();
  activeChatAbort = new AbortController();
  const { signal } = activeChatAbort;

  const stopBtn = $("chat-stop-btn");
  const sendBtn = $("chat-send-btn");
  const outputEl = $("chat-output");
  const progressEl = $("ai-download-progress");
  stopBtn.hidden = false;
  $("chat-meta").textContent = "Running...";
  const t0 = performance.now();

  try {
    if (engine === "chrome-ai") {
      if (!("LanguageModel" in self)) {
        throw new Error("Chrome Built-in LanguageModel API is not available in this browser.");
      }
      const availability = await self.LanguageModel.availability();
      if (availability === "unavailable") {
        throw new Error("LanguageModel is unavailable on this device.");
      }
      const session = await self.LanguageModel.create({
        monitor(m) {
          progressEl.hidden = false;
          m.addEventListener("downloadprogress", (e) => {
            progressEl.value = e.loaded;
          });
        },
      });
      progressEl.hidden = true;
      outputEl.textContent = "";
      outputEl.setAttribute("aria-busy", "true");
      try {
        const stream = session.promptStreaming(prompt, { signal });
        for await (const chunk of stream) {
          outputEl.append(chunk);
        }
      } finally {
        outputEl.setAttribute("aria-busy", "false");
        session.destroy();
      }
      const ms = Math.round(performance.now() - t0);
      $("chat-meta").textContent = `LanguageModel (${ms} ms)`;
      return;
    }

    const selectedModel = $("chat-model").value;
    const res = await gwRequest("/v1/chat/completions", {
      method: "POST",
      signal,
      headers: {
        "x-format-arbiter": $("chat-arbiter-opt").checked ? "true" : "false",
        "x-preprocess-structured": $("chat-preprocess-opt").checked ? "true" : "false",
      },
      body: JSON.stringify({
        model: selectedModel || undefined,
        user: userId,
        messages: [{ role: "user", content: prompt }],
      }),
    });
    const ms = Math.round(performance.now() - t0);
    $("chat-meta").textContent = `HTTP ${res.status} (${ms} ms)`;
    outputEl.textContent = res.json ? JSON.stringify(res.json, null, 2) : res.text;
    refreshAll();
  } catch (err) {
    if (err?.name === "AbortError") {
      $("chat-meta").textContent = "Stopped by user";
    } else {
      $("chat-meta").textContent = "Request failed";
      outputEl.textContent = err instanceof Error ? err.message : String(err);
    }
  } finally {
    progressEl.hidden = true;
    if (document.activeElement === stopBtn) sendBtn.focus();
    stopBtn.hidden = true;
  }
}

async function initExperimentalBrowserApis() {
  const pill = $("builtin-ai-pill");
  if ("LanguageModel" in self) {
    try {
      const avail = await self.LanguageModel.availability();
      setPill(pill, `Built-in AI: ${avail}`, avail === "unavailable" ? "warn" : "ok");
    } catch {
      setPill(pill, "Built-in AI: unavailable", "warn");
    }
  } else {
    setPill(pill, "Built-in AI: unavailable", "muted");
  }

  if ("modelContext" in document && document.modelContext?.registerTool) {
    webMcpAbort?.abort();
    webMcpAbort = new AbortController();
    const { signal } = webMcpAbort;
    try {
      const registrations = Promise.all([
        document.modelContext.registerTool(
          {
            name: "nexus_arbitrate_toon",
            description: "Compresses structured JSON or YAML into TOON using the local offline WASM FormatArbiter. Use when checking token savings.",
            inputSchema: {
              type: "object",
              properties: { input: { type: "string", description: "Raw JSON or YAML payload to arbitrate." } },
              required: ["input"],
            },
            async execute({ input }) {
              if (typeof input !== "string" || !input.trim()) {
                return { error: "Provide a non-empty JSON or YAML string." };
              }
              try {
                return await arbitrateOfflineWasm(input);
              } catch (err) {
                return { error: err instanceof Error ? err.message : String(err) };
              }
            },
            annotations: { readOnlyHint: true },
          },
          { signal }
        ),
        document.modelContext.registerTool(
          {
            name: "nexus_gateway_overview",
            description: "Fetches live NEXUS-ZT Gateway subsystem readiness and arbiter telemetry.",
            inputSchema: { type: "object", properties: {} },
            async execute(_input, { signal: execSignal }) {
              try {
                return await gwRequest("/admin/overview", { signal: execSignal });
              } catch (err) {
                if (execSignal?.aborted) throw err;
                return { error: err instanceof Error ? err.message : String(err) };
              }
            },
            annotations: { readOnlyHint: true },
          },
          { signal }
        ),
      ]);
      document.modelContext.waitForToolsUntil?.(registrations);
    } catch {
      // Ignore if WebMCP registration is rejected by browser policy.
    }
  }
}

async function runToonPreview() {
  const input = $("toon-input").value;
  if (!input.trim()) return;
  const engine = $("toon-engine").value;
  $("toon-stats").textContent = "running...";
  try {
    const data =
      engine === "wasm"
        ? await arbitrateOfflineWasm(input, 1)
        : (await gwRequest("/admin/arbiter/preview", { method: "POST", body: JSON.stringify({ input }) })).json;

    $("toon-output").textContent = data?.text || JSON.stringify(data, null, 2);
    $("toon-stats").textContent = `${data.format} | converted=${data.converted} | saved=${data.tokens_saved} tokens | score=${Number(data.score).toFixed(3)}`;
    const bar = $("toon-factors");
    bar.replaceChildren();
    for (const [k, v] of Object.entries(data.factors || {})) {
      const chip = document.createElement("span");
      chip.className = "factor-chip";
      chip.textContent = `${k}: ${Number(v).toFixed(2)}`;
      bar.appendChild(chip);
    }
    if (engine === "gateway") refreshAll();
  } catch (err) {
    $("toon-stats").textContent = "error";
    $("toon-output").textContent = String(err);
  }
}

async function runCapture() {
  const payload = {
    provider: $("cap-provider").value.trim() || "claude-web",
    account_id: $("cap-account").value.trim() || "default",
    user_id: $("cap-user").value.trim() || "operator",
    cookies: encodeBase64Utf8($("cap-cookies").value),
    user_agent: navigator.userAgent,
  };
  $("cap-status").textContent = "Sending...";
  try {
    const res = await gwRequest("/admin/capture", { method: "POST", body: JSON.stringify(payload) });
    $("cap-status").textContent = `HTTP ${res.status}`;
    $("cap-result").textContent = res.json ? JSON.stringify(res.json, null, 2) : res.text;
  } catch (err) {
    $("cap-status").textContent = "Failed";
    $("cap-result").textContent = String(err);
  }
}

function appendHermesLog(line) {
  const pre = $("hermes-ws-log");
  pre.textContent += `${line}\n`;
  pre.scrollTop = pre.scrollHeight;
}

function sendHermesRpc(method, params = {}) {
  if (!hermesWs || hermesWs.readyState !== WebSocket.OPEN) {
    throw new Error("Hermes WebSocket is not connected.");
  }
  const id = String(hermesRpcId++);
  hermesWs.send(JSON.stringify({ jsonrpc: "2.0", id, method, params }));
  return id;
}

async function attachHermesGateway() {
  const pill = $("hermes-ws-pill");
  setPill(pill, "Attaching...", "warn");
  $("hermes-ws-log").textContent = "";
  try {
    const res = tauriInvoke
      ? await tauriInvoke("hermes_gateway_attach", { start: true, recover: false })
      : (await gwRequest("/admin/hermes/attach", { method: "POST", body: JSON.stringify({ start: true, recover: false }) })).json;

    if (!res?.ok || !res.attach?.url) {
      setPill(pill, "Attach failed", "err");
      appendHermesLog(JSON.stringify(res, null, 2));
      return;
    }

    const { url, protocols } = res.attach;
    hermesWs?.close();
    hermesWs = new WebSocket(url, protocols);

    hermesWs.addEventListener("open", () => {
      setPill(pill, "Connected (hermes-gateway-v1)", "ok");
      appendHermesLog(`Connected to ${url}`);
      sendHermesRpc("runtime.describe", {});
    });

    hermesWs.addEventListener("message", (ev) => {
      let msg;
      try {
        msg = JSON.parse(ev.data);
      } catch {
        appendHermesLog(String(ev.data));
        return;
      }

      // Server -> client JSON-RPC request (approval / clarify / sudo).
      if (msg.id && msg.method && !("result" in msg) && !("error" in msg)) {
        hermesPendingReq = msg;
        $("hermes-approval-title").textContent = `Hermes Request: ${msg.method}`;
        $("hermes-approval-body").textContent = JSON.stringify(msg.params || {}, null, 2);
        $("hermes-approval-box").hidden = false;
        return;
      }

      if (msg.method === "gateway.ready") {
        sendHermesRpc("client.capabilities", { server_requests: true });
        sendHermesRpc("session.create", {
          source: "tui",
          client: { name: "nexus-zt-ui", version: "5.0.0" },
        });
      } else if (msg.result?.session_id && !hermesSessionId) {
        hermesSessionId = msg.result.session_id;
        appendHermesLog(`Session created: ${hermesSessionId}`);
      } else if (msg.method === "message.delta") {
        const pre = $("hermes-ws-log");
        pre.textContent += msg.params?.delta || msg.params?.text || "";
      } else if (msg.method === "message.complete") {
        appendHermesLog("\n[message.complete]");
      } else if (msg.method === "request.cancel") {
        $("hermes-approval-box").hidden = true;
        hermesPendingReq = null;
      } else if (msg.method || msg.error) {
        appendHermesLog(JSON.stringify(msg));
      }
    });

    hermesWs.addEventListener("close", () => {
      setPill(pill, "Disconnected", "muted");
      hermesSessionId = null;
    });
  } catch (err) {
    setPill(pill, "Error", "err");
    appendHermesLog(String(err));
  }
}

async function hermesRunRequest(pathSuffix, method = "POST", payload = null) {
  const apiUrl = $("hermes-api-url").value.trim();
  const apiKey = $("hermes-api-key").value.trim() || null;
  if (method === "GET") {
    const q = new URLSearchParams({ api_url: apiUrl }).toString();
    const headers = apiKey ? { "x-hermes-token": apiKey } : {};
    return gwRequest(`/admin/hermes/runs/${pathSuffix}?${q}`, { method: "GET", headers });
  }
  return gwRequest(`/admin/hermes/runs${pathSuffix}`, {
    method: "POST",
    body: JSON.stringify({ api_url: apiUrl, api_key: apiKey, payload }),
  });
}

async function initDesktopControls() {
  if (!tauriInvoke) return;
  setPill($("runtime-mode-pill"), "Desktop (Tauri)", "ok");
  $("desktop-hint").textContent = "Manage local nexus-gateway.exe directly from the Desktop shell.";
  if (tauriListen) {
    await tauriListen("gateway-log", (event) => {
      const pre = $("proc-logs");
      pre.textContent += `${event.payload}\n`;
      pre.scrollTop = pre.scrollHeight;
    });
  }
  const syncStatus = async () => {
    const st = await tauriInvoke("gateway_process_status");
    setPill($("proc-pill"), st.running ? `Running (PID ${st.pid})` : "Stopped", st.running ? "ok" : "muted");
  };
  await syncStatus();
  $("proc-start-btn").addEventListener("click", async () => {
    await tauriInvoke("start_gateway", { configPath: $("proc-config").value.trim(), token: $("proc-token").value.trim() || null });
    await syncStatus();
    setTimeout(refreshAll, 800);
  });
  $("proc-stop-btn").addEventListener("click", async () => {
    await tauriInvoke("stop_gateway");
    await syncStatus();
    refreshAll();
  });
}

function wireEvents() {
  document.querySelectorAll(".nav-btn").forEach((btn) => {
    btn.addEventListener("click", () => switchView(btn.dataset.view, btn.textContent.trim()));
  });
  $("refresh-all-btn").addEventListener("click", refreshAll);
  $("chat-send-btn").addEventListener("click", runChat);
  $("chat-stop-btn").addEventListener("click", () => activeChatAbort?.abort());
  $("toon-run-btn").addEventListener("click", runToonPreview);
  $("toon-sample-btn").addEventListener("click", () => {
    const rows = Array.from({ length: 60 }, (_, i) => ({ id: i + 1, name: `user_${i + 1}`, role: "engineer", department: "platform" }));
    $("toon-input").value = JSON.stringify(rows, null, 2);
  });
  $("cap-send-btn").addEventListener("click", runCapture);
  $("cap-refresh-btn").addEventListener("click", refreshAll);

  $("hermes-attach-btn").addEventListener("click", attachHermesGateway);
  $("hermes-disconnect-btn").addEventListener("click", () => hermesWs?.close());
  $("hermes-ws-send-btn").addEventListener("click", () => {
    const prompt = $("hermes-ws-prompt").value;
    if (!prompt.trim() || !hermesSessionId) return;
    sendHermesRpc("prompt.submit", { session_id: hermesSessionId, prompt });
  });
  $("hermes-ws-stop-btn").addEventListener("click", () => {
    if (!hermesSessionId) return;
    sendHermesRpc("session.interrupt", { session_id: hermesSessionId, hold_queue: false });
  });
  $("hermes-approve-once").addEventListener("click", () => {
    if (!hermesPendingReq || !hermesWs) return;
    hermesWs.send(JSON.stringify({ jsonrpc: "2.0", id: hermesPendingReq.id, result: { choice: "once" } }));
    $("hermes-approval-box").hidden = true;
    hermesPendingReq = null;
  });
  $("hermes-approve-deny").addEventListener("click", () => {
    if (!hermesPendingReq || !hermesWs) return;
    hermesWs.send(JSON.stringify({ jsonrpc: "2.0", id: hermesPendingReq.id, result: { choice: "deny" } }));
    $("hermes-approval-box").hidden = true;
    hermesPendingReq = null;
  });

  $("hermes-run-start-btn").addEventListener("click", async () => {
    const input = $("hermes-run-input").value;
    if (!input.trim()) return;
    const res = await hermesRunRequest("", "POST", { prompt: input });
    if (res.json?.run_id) {
      activeHermesRunId = res.json.run_id;
      setPill($("hermes-run-pill"), `Run: ${activeHermesRunId}`, "ok");
    }
    $("hermes-run-out").textContent = res.json ? JSON.stringify(res.json, null, 2) : res.text;
  });
  $("hermes-run-poll-btn").addEventListener("click", async () => {
    if (!activeHermesRunId) return;
    const res = await hermesRunRequest(activeHermesRunId, "GET");
    $("hermes-run-out").textContent = res.json ? JSON.stringify(res.json, null, 2) : res.text;
  });
  $("hermes-run-steer-btn").addEventListener("click", async () => {
    if (!activeHermesRunId) return;
    const res = await hermesRunRequest(`/${activeHermesRunId}/steer`, "POST", { text: $("hermes-run-input").value });
    $("hermes-run-out").textContent = res.json ? JSON.stringify(res.json, null, 2) : res.text;
  });
  $("hermes-run-stop-btn").addEventListener("click", async () => {
    if (!activeHermesRunId) return;
    const res = await hermesRunRequest(`/${activeHermesRunId}/stop`, "POST", {});
    $("hermes-run-out").textContent = res.json ? JSON.stringify(res.json, null, 2) : res.text;
  });
  $("toggle-toon-btn").addEventListener("click", async () => {
    await gwRequest("/admin/arbiter/toggle", { method: "POST", body: JSON.stringify({}) });
    refreshAll();
  });
  $("theme-toggle-btn").addEventListener("click", () => {
    const order = ["auto", "dark", "light"];
    const next = order[(order.indexOf(loadSettings().theme) + 1) % order.length];
    saveSettings({ theme: next });
    applyTheme(next);
  });
  $("open-settings-btn").addEventListener("click", () => {
    const cfg = loadSettings();
    $("cfg-url").value = cfg.gatewayUrl;
    $("cfg-token").value = cfg.bearerToken;
    $("settings-dialog").showModal();
  });
  $("cfg-cancel-btn").addEventListener("click", () => $("settings-dialog").close());
  $("settings-dialog").querySelector("form").addEventListener("submit", () => {
    saveSettings({ gatewayUrl: $("cfg-url").value.trim(), bearerToken: $("cfg-token").value.trim() });
    refreshAll();
  });
}

async function refreshDesk() {
  const res = await gwRequest("/v1/desk/state");
  if (!res.ok || !res.json) return;
  const d = res.json;
  setPill($("desk-kill-pill"), d.kill_switch ? "Kill-Switch: ARMED" : "Kill-Switch: OFF", d.kill_switch ? "err" : "ok");
  setPill($("desk-autonomy-pill"), `Autonomy: ${d.autonomy_level}`, d.autonomy_level === "L0" ? "warn" : "ok");
  $("desk-autonomy-select").value = d.autonomy_level || "L0";
  setPill($("desk-corpus-pill"), `Corpus: ${d.corpus_count ?? 0}`, "muted");
  $("desk-journal-pre").textContent = (d.recent_journal && d.recent_journal.length)
    ? JSON.stringify(d.recent_journal, null, 2)
    : "No journal entries yet.";
  if ($("desk-cycle-out").textContent === "Desk state loading...") {
    $("desk-cycle-out").textContent = JSON.stringify({ autonomy_level: d.autonomy_level, kill_switch: d.kill_switch, risk: d.config?.risk }, null, 2);
  }
}

function initDeskControls() {
  let killSwitchState = false;
  const syncAndStore = async () => {
    await refreshDesk();
    killSwitchState = $("desk-kill-pill").textContent.includes("ARMED");
  };
  syncAndStore();

  $("desk-refresh-btn").addEventListener("click", syncAndStore);
  $("desk-kill-btn").addEventListener("click", async () => {
    const res = await gwRequest("/v1/desk/kill-switch", {
      method: "POST",
      body: JSON.stringify({ active: !killSwitchState }),
    });
    if (res.ok && res.json) {
      killSwitchState = Boolean(res.json.kill_switch);
      await refreshDesk();
    }
  });
  $("desk-autonomy-btn").addEventListener("click", async () => {
    const level = $("desk-autonomy-select").value;
    await gwRequest("/v1/desk/autonomy", {
      method: "POST",
      body: JSON.stringify({ level }),
    });
    await refreshDesk();
  });
  $("desk-intel-btn").addEventListener("click", async () => {
    const [country, indicator] = ($("desk-macro-ind").value || "US:CPI_YoY").split(":");
    const res = await gwRequest("/v1/desk/intelligence/analyze", {
      method: "POST",
      body: JSON.stringify({
        pair: $("desk-pair").value.trim() || "EURUSD",
        currencies: [
          { currency: "EUR", rate_score: 7.5, growth_score: 6.5, inflation_score: 6.0, flow_score: 7.0, trade_score: 6.0, positioning_score: 6.5 },
          { currency: "USD", rate_score: 5.0, growth_score: 5.0, inflation_score: 5.0, flow_score: 5.0, trade_score: 4.5, positioning_score: 5.0 },
        ],
        macro_release: {
          country: (country || "US").trim(),
          indicator: (indicator || "CPI_YoY").trim(),
          actual: Number($("desk-macro-actual").value),
          consensus: Number($("desk-macro-cons").value),
          historical_std: 0.15,
        },
      }),
    });
    $("desk-intel-out").textContent = res.json ? JSON.stringify(res.json, null, 2) : res.text;
  });
  $("desk-cycle-btn").addEventListener("click", async () => {
    const nowEpoch = Math.floor(Date.now() / 1000);
    const mcpEndpoint = $("desk-mcp-url").value.trim() || null;
    const res = await gwRequest("/v1/desk/cycle", {
      method: "POST",
      body: JSON.stringify({
        mcp_endpoint: mcpEndpoint,
        snapshot: {
          snapshot_id: `snap-${nowEpoch}`,
          data_hash: `ui-${nowEpoch}`,
          quote_age_s: 1,
          spread_mult: 1.0,
          symbol: $("desk-pair").value.trim() || "EURUSD",
          bid: 1.085,
          ask: 1.0851,
        },
        account: {
          balance: 10000,
          equity: 10000,
          margin_level_pct: 500,
          daily_dd_pct: 0.1,
          total_dd_pct: 0.2,
          open_heat_pct: 0.0,
          open_positions: 0,
        },
        plan: {
          client_order_id: `ui-plan-${nowEpoch}`,
          symbol: $("desk-pair").value.trim() || "EURUSD",
          side: "BUY",
          entry_price: 1.0851,
          stop_loss: 1.0821,
          take_profit: 1.0941,
          lots: 0.1,
          risk_pct: 0.5,
          rr_net: 3.0,
          ev_r: 0.45,
          ica_score: 0.72,
          strategy_id: "london_sweep",
          snapshot_id: `snap-${nowEpoch}`,
        },
      }),
    });
    $("desk-cycle-out").textContent = res.json ? JSON.stringify(res.json, null, 2) : res.text;
    await refreshDesk();
  });

  const syncConnectors = async () => {
    const [tt, finra, cme] = await Promise.all([
      gwRequest("/v1/desk/tastytrade/status"),
      gwRequest("/v1/desk/finra/status"),
      gwRequest("/v1/desk/cme/status"),
    ]);
    if (tt.ok && tt.json) {
      setPill(
        $("tt-status-pill"),
        tt.json.configured ? (tt.json.sandbox ? "tastytrade: Sandbox" : "tastytrade: LIVE") : "tastytrade: Unconfigured",
        tt.json.configured ? (tt.json.sandbox ? "warn" : "ok") : "muted",
      );
    }
    if (finra.ok && finra.json) {
      setPill(
        $("finra-status-pill"),
        finra.json.configured ? "FINRA: Ready" : "FINRA: Unconfigured",
        finra.json.configured ? "ok" : "muted",
      );
    }
    if (cme.ok && cme.json) {
      setPill(
        $("cme-status-pill"),
        cme.json.configured ? "CME: Ready" : "CME: Unconfigured",
        cme.json.configured ? "ok" : "muted",
      );
    }
  };
  syncConnectors();

  $("opt-analyze-btn").addEventListener("click", async () => {
    const [frontIv, rv] = ($("opt-iv-rv").value || "22.5 / 14.5").split("/").map((s) => Number(s.trim()));
    const [putIv, callIv] = ($("opt-skew").value || "25.0 / 18.0").split("/").map((s) => Number(s.trim()));
    const res = await gwRequest("/v1/desk/options/analyze", {
      method: "POST",
      body: JSON.stringify({
        macro_input: {
          underlying: $("opt-underlying").value.trim() || "SPY",
          spot_price: 560.0,
          iv_rank: Number($("opt-ivr").value) || 50.0,
          iv_percentile: Number($("opt-ivr").value) || 50.0,
          front_iv: frontIv || 22.5,
          back_iv: (frontIv || 22.5) - 1.5,
          realized_vol_20d: rv || 14.5,
          put_25d_iv: putIv || 25.0,
          call_25d_iv: callIv || 18.0,
          days_to_catalyst: 10,
        },
      }),
    });
    if (res.ok && res.json?.analysis) {
      setPill($("desk-opt-regime-pill"), `Vol: ${res.json.analysis.vol_regime}`, "ok");
    }
    $("opt-analyze-out").textContent = res.json ? JSON.stringify(res.json, null, 2) : res.text;
  });

  $("tt-accounts-btn").addEventListener("click", async () => {
    const res = await gwRequest("/v1/desk/tastytrade/accounts");
    $("connectors-out").textContent = res.json ? JSON.stringify(res.json, null, 2) : res.text;
  });

  $("finra-short-btn").addEventListener("click", async () => {
    const sym = $("opt-underlying").value.trim() || "SPY";
    const res = await gwRequest("/v1/desk/finra/query", {
      method: "POST",
      body: JSON.stringify({ dataset: "short_interest", symbol: sym, limit: 10 }),
    });
    $("connectors-out").textContent = res.json ? JSON.stringify(res.json, null, 2) : res.text;
  });

  $("cme-greeks-btn").addEventListener("click", async () => {
    const res = await gwRequest("/v1/desk/cme/options-analytics", {
      method: "POST",
      body: JSON.stringify({ product_code: "ES", contract_month: null }),
    });
    $("connectors-out").textContent = res.json ? JSON.stringify(res.json, null, 2) : res.text;
  });

  $("cme-sim-summary-btn").addEventListener("click", async () => {
    const res = await gwRequest("/v1/desk/cme-sim/summary", { method: "POST", body: "{}" });
    if (res.ok && res.json?.funds) {
      setPill($("cme-sim-pill"), `Sim: ${res.json.funds}`, "ok");
    }
    $("cme-sim-out").textContent = res.json ? JSON.stringify(res.json, null, 2) : res.text;
  });

  $("cme-sim-cycle-btn").addEventListener("click", async () => {
    const res = await gwRequest("/v1/desk/cme-sim/run-cycle", {
      method: "POST",
      body: JSON.stringify({
        macro_input: {
          underlying: $("opt-underlying").value.trim() || "MESZ6",
          spot_price: 6000.0,
          iv_rank: Number($("opt-ivr").value) || 55.0,
          iv_percentile: Number($("opt-ivr").value) || 55.0,
          front_iv: 20.0,
          back_iv: 18.5,
          realized_vol_20d: 14.0,
          put_25d_iv: 23.0,
          call_25d_iv: 17.0,
          days_to_catalyst: 10,
        },
      }),
    });
    $("cme-sim-out").textContent = res.json ? JSON.stringify(res.json, null, 2) : res.text;
  });

  $("cme-sim-flatten-btn").addEventListener("click", async () => {
    const res = await gwRequest("/v1/desk/cme-sim/flatten-all", { method: "POST", body: "{}" });
    $("cme-sim-out").textContent = res.json ? JSON.stringify(res.json, null, 2) : res.text;
  });
}

const initial = loadSettings();
applyTheme(initial.theme);
wireEvents();
initDesktopControls();
initDeskControls();
initExperimentalBrowserApis();
refreshAll();
