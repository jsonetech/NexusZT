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

function applyMaterial(materialId) {
  const mat = materialId || "carbon-3k";
  document.documentElement.dataset.material = mat;
  try {
    localStorage.setItem("nexus_zt_material", mat);
  } catch { /* ignore */ }
  document.querySelectorAll("[data-material-opt]").forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.materialOpt === mat);
  });
}

function switchView(viewId, label) {
  document.querySelectorAll(".nav-btn").forEach((b) => {
    const isActive = b.dataset.view === viewId;
    b.classList.toggle("active", isActive);
    b.classList.toggle("kk-liquid-metal-btn--nav-active", isActive);
    const collar = b.closest(".kk-nav-collar");
    if (collar) collar.classList.toggle("kk-nav-collar--active", isActive);
  });
  document.querySelectorAll(".view").forEach((v) => v.classList.toggle("active", v.id === `view-${viewId}`));
  $("view-heading").textContent = label || viewId;
}

// 100% Port of SpecularLightingService v5 (computeNwSpecular + 0.12 lerp rAF) + [appTilt]
function initOpticalPhysics() {
  const reducedMotion = window.matchMedia?.("(prefers-reduced-motion: reduce)")?.matches;
  const coarsePointer = window.matchMedia?.("(pointer: coarse)")?.matches;
  if (reducedMotion || coarsePointer) return;

  const REST = { x: 18, y: 16, angle: 135, opacity: 0.45 };
  const SPEC_LERP = 0.12;
  const SEL = ".neo-card, .neo-bezel-chassis, .ds-neu-card, .card, .acp-card";
  const targets = new Map();
  let rafId = null;

  const clamp = (v, min, max) => (Number.isFinite(v) ? Math.min(max, Math.max(min, v)) : min);
  const round1 = (v) => Math.round(v * 10) / 10;
  const round2 = (v) => Math.round(v * 100) / 100;

  function computeNwSpecular(box, clientX, clientY) {
    if (!box.width || !box.height) return REST;
    const halfW = box.width / 2;
    const halfH = box.height / 2;
    const nx = clamp((clientX - (box.left + halfW)) / halfW, -1, 1);
    const ny = clamp((clientY - (box.top + halfH)) / halfH, -1, 1);
    const radial = Math.min(1, Math.hypot(nx, ny));
    return {
      x: round1(REST.x + nx * 12),
      y: round1(REST.y + ny * 10),
      angle: round1(REST.angle + (nx - ny) * 9),
      opacity: round2(0.88 - radial * 0.14),
      nx,
      ny,
    };
  }

  function step() {
    let active = false;
    for (const [el, st] of targets) {
      st.x += (st.tx - st.x) * SPEC_LERP;
      st.y += (st.ty - st.y) * SPEC_LERP;
      el.style.setProperty("--neo-spec-x", `${round1(st.x)}%`);
      el.style.setProperty("--neo-spec-y", `${round1(st.y)}%`);
      if (Math.abs(st.tx - st.x) > 0.05 || Math.abs(st.ty - st.y) > 0.05) {
        active = true;
      }
    }
    rafId = active ? requestAnimationFrame(step) : null;
  }

  document.addEventListener("pointermove", (ev) => {
    const rootX = clamp((ev.clientX / Math.max(1, window.innerWidth)) * 100, 10, 90);
    const rootY = clamp((ev.clientY / Math.max(1, window.innerHeight)) * 100, 10, 90);
    document.documentElement.style.setProperty("--kk-light-x", `${round1(rootX)}%`);
    document.documentElement.style.setProperty("--kk-light-y", `${round1(rootY)}%`);

    const card = ev.target?.closest?.(SEL);
    if (!card) return;
    const box = card.getBoundingClientRect();
    const spec = computeNwSpecular(box, ev.clientX, ev.clientY);
    card.style.setProperty("--neo-spec-angle", `${spec.angle}deg`);
    card.style.setProperty("--neo-spec-opacity", `${spec.opacity}`);
    if (card.classList.contains("neo-tilt")) {
      card.style.setProperty("--tilt-x", `${round2(-spec.ny * 2.5)}deg`);
      card.style.setProperty("--tilt-y", `${round2(spec.nx * 2.5)}deg`);
      card.style.setProperty("--specular-x", `${round1(50 + spec.nx * 35)}%`);
      card.style.setProperty("--specular-y", `${round1(50 + spec.ny * 35)}%`);
    }
    let st = targets.get(card);
    if (!st) {
      st = { x: REST.x, y: REST.y, tx: spec.x, ty: spec.y };
      targets.set(card, st);
    } else {
      st.tx = spec.x;
      st.ty = spec.y;
    }
    if (!rafId) rafId = requestAnimationFrame(step);
  }, { passive: true });

  document.addEventListener("pointerout", (ev) => {
    const card = ev.target?.closest?.(SEL);
    if (!card || card.contains(ev.relatedTarget)) return;
    const st = targets.get(card);
    if (st) {
      st.tx = REST.x;
      st.ty = REST.y;
      if (!rafId) rafId = requestAnimationFrame(step);
    }
    if (card.classList.contains("neo-tilt")) {
      card.style.setProperty("--tilt-x", "0deg");
      card.style.setProperty("--tilt-y", "0deg");
    }
  }, { passive: true });
}

async function refreshAll() {
  try {
    const health = await gwRequest("/health");
    setPill($("health-pill"), health.ok ? `Health: ${health.json?.version || "ok"}` : `Health: ${health.status}`, health.ok ? "ok" : "err");
  } catch {
    setPill($("health-pill"), "Health: offline", "err");
  }

  try {
    const [overview, network, browsers, metrics, models, acpHub] = await Promise.all([
      gwRequest("/admin/overview"),
      gwRequest("/admin/network"),
      gwRequest("/admin/browsers"),
      gwRequest("/metrics"),
      gwRequest("/v1/models"),
      gwRequest("/admin/acp-hub/agents"),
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
      $("sub-acp-hub").textContent = `${ov.acp_hub_enabled_count ?? 0} enabled`;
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

    if (acpHub.ok && acpHub.json) {
      cachedAcpHub = acpHub.json;
      renderAcpHub();
    }
    const { gatewayUrl } = loadSettings();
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

let cachedAcpHub = null;

function renderAcpHub() {
  if (!cachedAcpHub) return;
  const query = ($("acp-search")?.value || "").trim().toLowerCase();
  const agents = (cachedAcpHub.agents || []).filter((a) => {
    if (!query) return true;
    return (
      a.name.toLowerCase().includes(query) ||
      a.description.toLowerCase().includes(query) ||
      a.author.toLowerCase().includes(query) ||
      a.id.toLowerCase().includes(query)
    );
  });

  const featuredEl = $("acp-featured-grid");
  const installedEl = $("acp-installed-grid");
  const availableEl = $("acp-available-grid");
  featuredEl.replaceChildren();
  installedEl.replaceChildren();
  availableEl.replaceChildren();

  for (const agent of agents) {
    const card = document.createElement("article");
    card.className = "acp-card";

    const head = document.createElement("div");
    head.className = "acp-card-head";

    const title = document.createElement("div");
    title.className = "acp-card-title";
    title.textContent = agent.name;
    const ver = document.createElement("span");
    ver.className = "acp-badge";
    ver.textContent = agent.version;
    title.appendChild(ver);
    head.appendChild(title);

    if (agent.section === "available") {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "acp-install-btn";
      btn.textContent = "Install";
      btn.addEventListener("click", async () => {
        const res = await gwRequest(`/admin/acp-hub/agents/${agent.id}/install`, { method: "POST", body: "{}" });
        if (res.ok && res.json) {
          cachedAcpHub = res.json;
          renderAcpHub();
          refreshAll();
        }
      });
      head.appendChild(btn);
    } else {
      const swLabel = document.createElement("label");
      swLabel.className = "acp-switch";
      const sw = document.createElement("input");
      sw.type = "checkbox";
      sw.checked = Boolean(agent.enabled);
      sw.addEventListener("change", async () => {
        const res = await gwRequest(`/admin/acp-hub/agents/${agent.id}/toggle`, {
          method: "POST",
          body: JSON.stringify({ enabled: sw.checked }),
        });
        if (res.ok && res.json) {
          cachedAcpHub = res.json;
          renderAcpHub();
          refreshAll();
        }
      });
      const slider = document.createElement("span");
      slider.className = "acp-slider";
      swLabel.append(sw, slider);
      head.appendChild(swLabel);
    }
    card.appendChild(head);

    if (agent.supportsTerminal && agent.section === "featured") {
      const modes = document.createElement("div");
      modes.className = "acp-modes";
      for (const m of ["chat", "terminal"]) {
        const lbl = document.createElement("label");
        lbl.className = "acp-mode-opt";
        const radio = document.createElement("input");
        radio.type = "radio";
        radio.name = `acp-mode-${agent.id}`;
        radio.checked = agent.activeMode === m;
        radio.addEventListener("change", async () => {
          const res = await gwRequest(`/admin/acp-hub/agents/${agent.id}/mode`, {
            method: "POST",
            body: JSON.stringify({ mode: m }),
          });
          if (res.ok && res.json) {
            cachedAcpHub = res.json;
            renderAcpHub();
          }
        });
        const span = document.createElement("span");
        span.textContent = m === "chat" ? `Chat — ${agent.description}` : "Terminal";
        lbl.append(radio, span);
        modes.appendChild(lbl);
      }
      card.appendChild(modes);
    } else {
      const desc = document.createElement("p");
      desc.className = "acp-desc";
      desc.textContent = agent.description;
      card.appendChild(desc);

      const meta = document.createElement("div");
      meta.className = "acp-meta-row";
      const author = document.createElement("span");
      author.className = "acp-badge";
      author.textContent = agent.author;
      const link = document.createElement("a");
      link.href = agent.homepageUrl;
      link.target = "_blank";
      link.rel = "noreferrer";
      link.className = "acp-link";
      link.textContent = "Docs \u2197";
      meta.append(author, link);
      card.appendChild(meta);
    }

    if (agent.section === "featured") featuredEl.appendChild(card);
    else if (agent.section === "installed") installedEl.appendChild(card);
    else availableEl.appendChild(card);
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
  $("acp-search").addEventListener("input", renderAcpHub);
  $("acp-presets-btn").addEventListener("click", () => {
    const list = $("acp-presets-list");
    list.replaceChildren();
    for (const p of cachedAcpHub?.presets || []) {
      const row = document.createElement("div");
      row.className = "acp-preset-item";
      const info = document.createElement("div");
      info.innerHTML = `<strong>${p.name}</strong><div class="acp-desc">${p.description}</div>`;
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = cachedAcpHub?.activePreset === p.id ? "btn-primary" : "btn-secondary";
      btn.textContent = cachedAcpHub?.activePreset === p.id ? "Active" : "Apply";
      btn.addEventListener("click", async () => {
        const res = await gwRequest("/admin/acp-hub/presets", {
          method: "POST",
          body: JSON.stringify({ preset_id: p.id }),
        });
        if (res.ok && res.json) {
          cachedAcpHub = res.json;
          $("acp-presets-dialog").close();
          renderAcpHub();
        }
      });
      row.append(info, btn);
      list.appendChild(row);
    }
    $("acp-presets-dialog").showModal();
  });
  $("acp-presets-close").addEventListener("click", () => $("acp-presets-dialog").close());
  $("acp-edit-json-btn").addEventListener("click", async () => {
    const res = await gwRequest("/admin/acp-hub/config");
    if (res.ok && res.json) {
      $("acp-json-path").textContent = res.json.path || "acp.json";
      $("acp-json-editor").value = JSON.stringify(res.json.config, null, 2);
      $("acp-json-dialog").showModal();
    }
  });
  $("acp-json-cancel").addEventListener("click", () => $("acp-json-dialog").close());
  $("acp-json-save").addEventListener("click", async () => {
    try {
      const parsed = JSON.parse($("acp-json-editor").value);
      const res = await gwRequest("/admin/acp-hub/config", {
        method: "PUT",
        body: JSON.stringify(parsed),
      });
      if (res.ok && res.json) {
        cachedAcpHub = res.json;
        $("acp-json-dialog").close();
        renderAcpHub();
        refreshAll();
      }
    } catch (err) {
      alert(`Invalid acp.json: ${err}`);
    }
  });
  $("acp-receipts-btn").addEventListener("click", async () => {
    $("acp-receipts-pre").textContent = "Loading receipts...";
    $("acp-receipts-dialog").showModal();
    const res = await gwRequest("/admin/acp/receipts");
    $("acp-receipts-pre").textContent = res.ok && res.json ? JSON.stringify(res.json, null, 2) : `HTTP ${res.status}: ${res.text}`;
  });
  $("acp-receipts-close").addEventListener("click", () => $("acp-receipts-dialog").close());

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
  $("kill-switch-rack-btn")?.addEventListener("click", async () => {
    await gwRequest("/admin/arbiter/toggle", { method: "POST", body: JSON.stringify({}) });
    const led = $("rack-led");
    if (led) {
      led.classList.add("neo-led--ack");
      setTimeout(() => led.classList.remove("neo-led--ack"), 650);
    }
    refreshAll();
  });
  $("logo-home-btn")?.addEventListener("click", () => switchView("overview", "Overview & Telemetry"));
  $("material-picker-grid")?.addEventListener("click", (ev) => {
    const btn = ev.target?.closest?.("[data-material-opt]");
    if (btn) applyMaterial(btn.dataset.materialOpt);
  });
  $("acp-violations-btn")?.addEventListener("click", async () => {
    const dlg = $("acp-receipts-dialog");
    const pre = $("acp-receipts-pre");
    const title = $("acp-receipts-title");
    if (title) title.textContent = "O3 Binding Violations (NX-AUDIT-007)";
    if (pre) pre.textContent = "Loading O3.binding_violation events...";
    dlg?.showModal();
    try {
      const res = await gwRequest("/admin/acp/violations");
      if (pre) pre.textContent = JSON.stringify(res.json || res.text, null, 2);
      const count = res.json?.count ?? 0;
      const vp = $("violations-pill");
      if (vp) setPill(vp, `O3 Violations: ${count}`, count > 0 ? "err" : "ok");
    } catch (e) {
      if (pre) pre.textContent = String(e);
    }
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

const initial = loadSettings();
applyTheme(initial.theme);
applyMaterial(localStorage.getItem("nexus_zt_material") || "carbon-3k");
wireEvents();
initOpticalPhysics();
initDesktopControls();
initExperimentalBrowserApis();
refreshAll();
