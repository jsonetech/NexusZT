import { METRICS, ackReviewItem, clearSession, createInvitation, createRecord, encodeBase64Utf8, getAcpPosture, getIdentity, getProfile, getReviewQueue, getTenantKeys, gwRequest, listReceipts, listTenantReceipts, listTenantUsers, loadSession, loadSettings, login, logout, parsePrometheusMetrics, registerAccount, revokeTenantUserSessions, saveSession, saveSettings, sealReceipt, submitReviewChoice, updateTenantUser, verifyBundle } from "./api.js";
import { icon } from "./design/icons.js";
import { mountWidgetHome } from "./layout/home.js";
import { loadRegistry } from "./layout/registry.js";
import { createPublicVerifier } from "./layout/verify.js";
import { createVocab } from "./shell/vocabulary.js";
import { arbitrateOfflineWasm } from "./wasm_bridge.js";
import { createProfileWizard } from "./wizard/profile-wizard.js";
import { adminErrorCode, isOwnerRole } from "./widgets/admin.users/render.js";
import { createAllRenderers } from "./widgets/renderers.js";
import { SlotRuntime } from "./harness/slots.js";
import { mountOperationsDock, ALL_OPS_WIDGETS } from "./harness/dock.js";
import { createCommandPalette } from "./harness/palette.js";
import { loadTenantKey } from "./widgets/tenant.keys/render.js";

const $ = (id) => document.getElementById(id);
const tauriInvoke = window.__TAURI__?.core?.invoke || null;
const tauriListen = window.__TAURI__?.event?.listen || null;

/* Text resolution (§14): the profile vocabulary, then the generic system text,
 * then the key's English fallback. The access and registration screens run
 * before any profile is loaded, so their static text resolves with the system
 * text; a tenant profile can override the same keys later. */
const vocab = createVocab();

/** Resolves the static text of the page from the vocabulary keys (§14). */
function applyVocabulary(root = document) {
  for (const el of root.querySelectorAll("[data-vocab]")) el.textContent = vocab(el.dataset.vocab);
  for (const el of root.querySelectorAll("[data-vocab-placeholder]")) el.placeholder = vocab(el.dataset.vocabPlaceholder);
  for (const el of root.querySelectorAll("[data-vocab-aria-label]")) el.setAttribute("aria-label", vocab(el.dataset.vocabAriaLabel));
}

function setPill(el, text, variant) {
  el.textContent = text;
  el.className = `pill pill-${variant}`;
}

/** The design-layer badge (§11.4): text plus a tone, never colour alone. */
function setBadge(el, text, tone) {
  if (!el) return;
  el.textContent = text;
  el.className = "nx-badge";
  if (tone) el.setAttribute("data-tone", tone);
  else el.removeAttribute("data-tone");
}

/* Status rendering: one helper per concern so values and their state cannot drift apart. */

const SUBSYSTEM_LEVELS = ["ok", "warn", "error", "unknown"];

function levelForState(text) {
  const value = String(text).toLowerCase();
  if (/(unavailable|absent|offline|error|failed)/.test(value)) return "error";
  if (/(degraded|disabled)/.test(value)) return "warn";
  if (/(ready|healthy|active|online)/.test(value)) return "ok";
  return "unknown";
}

function setSubsystemState(id, text, level = levelForState(text)) {
  const el = $(id);
  if (!el) return;
  // The state is written as a word: the colour class only reinforces it (§15).
  el.textContent = text;
  for (const name of SUBSYSTEM_LEVELS) el.classList.remove(`nx-state--${name}`);
  el.classList.add(`nx-state--${level}`);
}

/* KPI values: loaded once per refresh, painted into the kpi.counter widget of
 * the home (the HUD markup moved there in M3). The widget keeps the explicit
 * "No data" state distinct from a measured zero (T11); this file only holds
 * the last loaded figures so a late widget mount can still show them. */
const latestHud = { tokens: null, hits: null, ratio: null, o3: null };

function paintHudWidget() {
  const hud = widgetHome?.getWidgetHandle("kpi.counter");
  if (!hud) return;
  hud.set("tokens", latestHud.tokens);
  hud.set("hits", latestHud.hits);
  hud.set("ratio", latestHud.ratio, (v) => `${v.toFixed(1)}%`);
  hud.set("o3", latestHud.o3);
}

/* Key/value list mirror of the KPI data: "no data" instead of a fake zero. */
function setKvValue(id, value, format = (v) => String(v)) {
  const el = $(id);
  if (!el) return;
  const hasData = value !== null && value !== undefined && Number.isFinite(Number(value));
  el.textContent = hasData ? format(Number(value)) : "no data";
  el.classList.toggle("is-empty", !hasData);
}

/* Single source of truth for the O3 violation count (T1): the header pill and
 * the KPI tile are both rendered from this value. */
function setO3ViolationCount(count) {
  const hasData = Number.isFinite(count);
  const pill = $("violations-pill");
  if (pill) {
    if (hasData) setPill(pill, `O3 Violations: ${count}`, count > 0 ? "err" : "ok");
    else setPill(pill, "O3 Violations: unavailable", "warn");
  }
  latestHud.o3 = hasData ? count : null;
  paintHudWidget();
}

/* Gateway link indicator: colour is always paired with visible text (T5). */
function setGatewayLinkState(state) {
  const text =
    state === "online" ? "Gateway link: online" : state === "offline" ? "Gateway link: offline" : "Gateway link: unknown";
  const led = $("rack-led");
  if (led) {
    led.setAttribute("aria-label", text);
    led.title = text;
    led.classList.toggle("neo-led--offline", state === "offline");
  }
  const label = $("rack-led-label");
  if (label) label.textContent = text;
  // The widget home shell shows the same state in its top bar (DESIGN.md §13).
  widgetHome?.setLinkState?.(state);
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

/* T12: Enterprise Neutral is the default skin; Operator / Liquid Metal remains selectable. */
function applySkin(skin) {
  const next = skin === "operator" ? "operator" : "enterprise";
  document.documentElement.dataset.skin = next;
  try {
    localStorage.setItem("nexus_zt_skin", next);
  } catch { /* ignore */ }
  const select = $("cfg-skin");
  if (select) select.value = next;
}

/* T6: accent finish swatches live in Settings and drive the existing finish engine. */
function applyAccentFinish(finish) {
  const next = finish || "chrome";
  if (next === "chrome") delete document.documentElement.dataset.lmFinish;
  else document.documentElement.dataset.lmFinish = next;
  try {
    localStorage.setItem("nexus_zt_lm_finish", next);
  } catch { /* ignore */ }
  document.querySelectorAll("#accent-picker-grid [data-lm-finish]").forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.lmFinish === next);
  });
}

/* §8: the static markup carries `data-icon` placeholders; the icon set draws
 * them as real SVG nodes, never as glyph text. */
function hydrateIcons(root = document) {
  for (const host of root.querySelectorAll("[data-icon]")) {
    if (host.querySelector(".nx-icon")) continue;
    host.appendChild(icon(host.dataset.icon));
  }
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

/* Widget home: a tenant with an active profile gets the shell + layout grid as
 * its home. A tenant without one (profile = null) gets the legacy home: the
 * migrated sections composed through the same shell and grid, while every
 * other view of this file keeps working unchanged. */

let widgetHome = null;

/* The legacy top nav gets a Home entry while the widget home is mounted, so
 * leaving it is never a one-way trip. */
function ensureHomeNav() {
  if ($("nav-home")) return;
  const nav = document.querySelector(".kk-zone-nav");
  if (!nav) return;
  const collar = document.createElement("span");
  collar.className = "kk-nav-collar";
  collar.id = "nav-home-collar";
  const button = document.createElement("button");
  button.type = "button";
  button.className = "kk-liquid-metal-btn kk-liquid-metal-btn--nav nav-btn";
  button.id = "nav-home";
  button.dataset.view = "home";
  const socket = document.createElement("span");
  socket.className = "kk-nav-glyph-socket";
  socket.setAttribute("aria-hidden", "true");
  socket.appendChild(icon("home"));
  const label = document.createElement("span");
  label.className = "font-headline";
  label.textContent = "Home";
  button.append(socket, label);
  button.addEventListener("click", () => switchView("home", "Home"));
  collar.appendChild(button);
  nav.appendChild(collar);
}

function removeHomeNav() {
  $("nav-home-collar")?.remove();
}

async function initWidgetHome() {
  if (widgetHome || !$("view-home")) return;
  let answer;
  try {
    answer = await getProfile();
  } catch {
    return;
  }
  if (!answer.ok || !answer.json) return;
  // profile = null (the gateway's legacy answer) still gets a home: the
  // migrated sections as the legacy layout.
  const legacy = Boolean(answer.json.legacy) || !answer.json.profile;
  widgetHome = mountWidgetHome({
    host: $("view-home"),
    legacy,
    profile: legacy ? null : answer.json.profile,
    profileId: legacy ? null : answer.json.profileId,
    identity: loadSession().identity,
    // The offline queue's elements are keyed with the session token.
    sessionToken: loadSession().token,
    renderers: createAllRenderers(),
    api: { gwRequest, getProfile, getTenantKeys, createInvitation, createRecord, listReceipts, listTenantReceipts, listTenantUsers, revokeTenantUserSessions, sealReceipt, updateTenantUser, verifyBundle },
    onSwitchView: (viewId, label) => switchView(viewId, label),
    onLogout: submitLogout,
    onSettings: () => $("open-settings-btn")?.click(),
  });
  const mounted = await widgetHome.refresh();
  const home = widgetHome;
  if (!home) return; // destroyed while loading (sign-out)
  if (!loadSession().token && !loadSettings().bearerToken) {
    // Signed out while the layout was loading: discard the late mount.
    home.destroy();
    widgetHome = null;
    return;
  }
  if (mounted) {
    ensureHomeNav();
    paintHudWidget();
    // A legacy tenant keeps its current landing view; Home is one click away.
    if (!legacy) switchView("home", "Home");
  } else {
    home.destroy();
    widgetHome = null;
  }
}

function destroyWidgetHome() {
  const onHome = $("view-home")?.classList.contains("active");
  if (widgetHome) {
    widgetHome.destroy();
    widgetHome = null;
  }
  removeHomeNav();
  if (onHome) switchView("login", "Sign in");
}

/* S8 Verificador público (DESIGN.md §13): the account-free verification view.
 * It is a plain view of the page, not of the widget home, so it is reachable
 * before any session exists (the Verify nav entry is never hidden). */
let publicVerifier = null;

function initPublicVerifier() {
  if (publicVerifier || !$("public-verifier")) return;
  // S8 verifies locally in WebAssembly; no API helper is passed, so the bundle
  // can never be POSTed to /v1/verify from this screen.
  publicVerifier = createPublicVerifier({ document, vocab });
  $("public-verifier").appendChild(publicVerifier.element);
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
    setGatewayLinkState(health.ok ? "online" : "offline");
  } catch {
    setPill($("health-pill"), "Health: offline", "err");
    setGatewayLinkState("offline");
  }

  try {
    const [overview, network, browsers, metrics, models, acpHub, violations, errors, arbiter] = await Promise.all([
      gwRequest("/admin/overview"),
      gwRequest("/admin/network"),
      gwRequest("/admin/browsers"),
      gwRequest("/metrics"),
      gwRequest("/v1/models"),
      gwRequest("/admin/acp-hub/agents"),
      gwRequest("/admin/acp/violations"),
      gwRequest("/admin/errors"),
      gwRequest("/admin/arbiter"),
    ]);

    if (overview.ok && overview.json) {
      const ov = overview.json;
      setPill($("ready-pill"), ov.ready?.ready ? "Ready: true" : "Ready: degraded", ov.ready?.ready ? "ok" : "warn");
      setSubsystemState("sub-crypto", ov.ready?.crypto || "--");
      setSubsystemState("sub-durable", ov.ready?.durable || "--");
      setSubsystemState("sub-secrets", ov.ready?.secrets || "--");
      setSubsystemState("sub-agent", ov.ready?.agent || "--");
      setSubsystemState("sub-network", ov.network_healthy ? "healthy" : "degraded");
      setSubsystemState("sub-auth", ov.auth_store_ready ? "ready" : "unavailable");
      setSubsystemState("sub-acp-hub", `${ov.acp_hub_enabled_count ?? 0} enabled`);
      setSubsystemState("sub-arbiter", ov.arbiter?.toon_disabled ? "disabled" : "active");
      const arb = arbiter.ok && arbiter.json ? arbiter.json : ov.arbiter;
      enforcementDisabled = Boolean(arb?.toon_disabled);
      renderKillSwitch();

      $("m-cache-size").textContent = String(arb?.cache_size ?? "--");
      $("m-crypto-flags").textContent = `FIPS:${ov.config?.fips_enabled} PQC:${ov.config?.pqc_enabled}`;
      $("m-resp-cache").textContent = `${ov.response_cache_entries ?? 0} entries`;
      if (ov.trust) {
        if ($("m-tsa-status")) {
          $("m-tsa-status").textContent = ov.trust.tsaConfigured ? "configured" : "not configured";
        }
        if ($("m-signing-algs")) {
          const algs = Array.isArray(ov.trust.signingAlgorithms) ? ov.trust.signingAlgorithms.join(" + ") : "ed25519";
          $("m-signing-algs").textContent = ov.trust.doubleSignerActive ? `${algs} (dual)` : algs;
        }
        if ($("m-landmark-status")) {
          const lm = ov.trust.landmarks;
          $("m-landmark-status").textContent =
            lm && lm.last_tree_size !== null && lm.last_tree_size !== undefined
              ? `tree ${lm.last_tree_size}`
              : "none yet";
        }
        if ($("m-anchor-pending") && typeof ov.trust.anchorPendingTotal === "number") {
          $("m-anchor-pending").textContent = String(ov.trust.anchorPendingTotal);
        }
      }

      const errs = errors.ok && errors.json ? errors.json : (ov.errors || { count: 0, recent_errors: [] });
      setPill($("err-rate-badge"), `${errs.count} errors`, errs.count > 0 ? "warn" : "ok");
      $("recent-errors-pre").textContent = errs.recent_errors?.length ? JSON.stringify(errs.recent_errors, null, 2) : "No errors recorded.";
      if ($("auth-banner")) $("auth-banner").hidden = true;
    } else {
      const label =
        overview.status === 401
          ? "Auth required (401)"
          : overview.status === 403
            ? "Forbidden (403)"
            : overview.status >= 500
              ? `Gateway error (${overview.status})`
              : `HTTP ${overview.status || "offline"}`;
      setPill($("ready-pill"), label, "warn");
      if ($("auth-banner")) $("auth-banner").hidden = overview.status !== 401;
    }

    const m = metrics.ok ? parsePrometheusMetrics(metrics.text) : null;
    const tokensSaved = m ? (m[METRICS.tokensSaved] ?? null) : null;
    const cacheHits = m ? (m[METRICS.cacheHits] ?? null) : null;
    const cacheMisses = m ? (m[METRICS.cacheMisses] ?? null) : null;
    const hitRatioPct = overview.ok ? Number(overview.json?.arbiter?.cache_hit_ratio ?? 0) * 100 : null;

    setKvValue("m-hits", cacheHits);
    setKvValue("m-misses", cacheMisses);
    setKvValue("m-saved", tokensSaved);
    setKvValue("m-anchor-pending", m ? (m["anchor_pending_total"] ?? null) : null);
    setKvValue("m-hit-ratio", hitRatioPct, (v) => v.toFixed(3));

    latestHud.tokens = tokensSaved;
    latestHud.hits = cacheHits;
    latestHud.ratio = hitRatioPct;
    paintHudWidget();

    if (violations.ok && violations.json && violations.json.available !== false && Number.isFinite(Number(violations.json.count))) {
      setO3ViolationCount(Number(violations.json.count));
    } else {
      setO3ViolationCount(null);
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
      for (const model of models.json.data) {
        const opt = document.createElement("option");
        opt.value = model.id;
        opt.textContent = model.id;
        sel.appendChild(opt);
      }
      sel.value = prev;
    }

    if (acpHub.ok && acpHub.json) {
      cachedAcpHub = acpHub.json;
      renderAcpHub();
    }
  } catch (err) {
    setPill($("ready-pill"), "Gateway unreachable", "err");
    setO3ViolationCount(null);
    setGatewayLinkState("offline");
    $("recent-errors-pre").textContent = String(err);
  }
}

let activeChatAbort = null;
let webMcpAbort = null;
const chatHistory = [];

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
    const systemPrompt = $("chat-system")?.value?.trim();
    const temp = Number($("chat-temp")?.value ?? 0.2);
    const maxTokens = Number($("chat-max-tokens")?.value ?? 1024);

    chatHistory.push({ role: "user", content: prompt });
    renderChatThread();

    const messages = [];
    if (systemPrompt) messages.push({ role: "system", content: systemPrompt });
    messages.push(...chatHistory);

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
        temperature: Number.isFinite(temp) ? temp : 0.2,
        max_tokens: Number.isFinite(maxTokens) ? maxTokens : 1024,
        messages,
      }),
    });
    const ms = Math.round(performance.now() - t0);
    $("chat-meta").textContent = `HTTP ${res.status} (${ms} ms)`;
    const reply = res.json?.choices?.[0]?.message?.content;
    if (reply) {
      chatHistory.push({ role: "assistant", content: reply });
      renderChatThread();
    }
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
            description: "Fetches live NexusZT Gateway subsystem readiness and arbiter telemetry.",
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
    const inTok = Number(data?.original_tokens ?? Math.ceil(input.length / 4));
    const outTok = Number(data?.output_tokens ?? Math.max(1, inTok - Number(data?.tokens_saved ?? 0)));
    const saved = Number(data?.tokens_saved ?? Math.max(0, inTok - outTok));
    const pct = inTok > 0 ? ((saved / inTok) * 100).toFixed(1) : "0.0";
    if ($("toon-kpi-in")) $("toon-kpi-in").textContent = String(inTok);
    if ($("toon-kpi-out")) $("toon-kpi-out").textContent = String(outTok);
    if ($("toon-kpi-save")) $("toon-kpi-save").textContent = `${pct}%`;
    if ($("toon-kpi-fmt")) $("toon-kpi-fmt").textContent = String(data?.format || "raw").toUpperCase();
    $("toon-stats").textContent = `${data.format} | converted=${data.converted} | saved=${saved} tokens | score=${Number(data.score).toFixed(3)}`;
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

// A hub request the gateway refused or could not carry out: say why instead of doing nothing.
function showHubError(res) {
  alert(res.json?.error ?? `HTTP ${res.status}: ${res.text}`);
}

function renderAcpHub() {
  if (!cachedAcpHub) return;
  const configNotice = $("acp-config-error");
  if (configNotice) {
    const why = cachedAcpHub.configError;
    configNotice.textContent = why ? `acp.json cannot be used, so no agent is enabled: ${why}` : "";
    configNotice.hidden = !why;
  }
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
        } else {
          showHubError(res);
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
        } else {
          showHubError(res);
          renderAcpHub(); // put the switch back to what the gateway still has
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
          } else {
            showHubError(res);
            renderAcpHub(); // put the radio button back to what the gateway still has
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
      link.textContent = "Docs";
      meta.append(author, link);
      card.appendChild(meta);
    }

    if (agent.section === "featured") featuredEl.appendChild(card);
    else if (agent.section === "installed") installedEl.appendChild(card);
    else availableEl.appendChild(card);
  }
}

function renderChatThread() {
  const box = $("chat-thread");
  if (!box) return;
  box.replaceChildren();
  if (!chatHistory.length) {
    const empty = document.createElement("div");
    empty.className = "nx-chat-msg nx-chat-msg--assistant";
    empty.textContent = "Multi-turn session ready. Select a model or preset and send a completion.";
    box.appendChild(empty);
    return;
  }
  for (const m of chatHistory) {
    const div = document.createElement("div");
    div.className = `nx-chat-msg ${m.role === "user" ? "nx-chat-msg--user" : "nx-chat-msg--assistant"}`;
    div.textContent = `${m.role.toUpperCase()}: ${m.content}`;
    box.appendChild(div);
  }
  box.scrollTop = box.scrollHeight;
}

async function callNativeMcp(method, params = {}) {
  const out = $("mcp-output");
  if (out) out.textContent = `Calling ${method}...`;
  const res = await gwRequest("/v1/mcp", {
    method: "POST",
    body: JSON.stringify({ jsonrpc: "2.0", id: Date.now(), method, params }),
  });
  if (out) out.textContent = res.json ? JSON.stringify(res.json, null, 2) : `HTTP ${res.status}: ${res.text}`;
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

/* ---------------------------------------------------------------------------
 * Enforcement mode control (T3): arm -> confirm for the risky direction,
 * single click for the safe re-enable, and the resulting policyHash is shown.
 * ------------------------------------------------------------------------ */

let enforcementDisabled = false;
let killSwitchArmed = false;
let killSwitchArmTimer = null;
let killSwitchError = null;

function renderKillSwitch() {
  const btn = $("kill-switch-rack-btn");
  const status = $("kill-switch-status");
  if (btn) {
    btn.classList.toggle("is-armed", killSwitchArmed);
    btn.textContent = killSwitchArmed
      ? "Confirm: disable enforcement"
      : enforcementDisabled
        ? "Re-enable enforcement"
        : "Disable enforcement (pass-through)";
    btn.setAttribute("aria-pressed", String(killSwitchArmed));
  }
  if (status) {
    status.textContent = killSwitchError
      ?? (killSwitchArmed
        ? "Armed — confirm within 8s to switch to pass-through"
        : enforcementDisabled
          ? "Enforcement: pass-through (disabled)"
          : "Enforcement: active");
  }
}

function showPolicyHash(hash, mode) {
  const box = $("kill-switch-policy-hash");
  const code = $("kill-switch-policy-hash-val");
  if (!box || !code) return;
  box.hidden = false;
  code.textContent = hash || "unavailable";
  box.dataset.mode = mode || "";
}

async function onKillSwitchClick() {
  const status = $("kill-switch-status");
  const disabling = !enforcementDisabled;

  if (disabling && !killSwitchArmed) {
    killSwitchArmed = true;
    renderKillSwitch();
    clearTimeout(killSwitchArmTimer);
    killSwitchArmTimer = setTimeout(() => {
      killSwitchArmed = false;
      renderKillSwitch();
    }, 8000);
    return;
  }

  killSwitchArmed = false;
  killSwitchError = null;
  clearTimeout(killSwitchArmTimer);

  try {
    const res = await gwRequest("/admin/arbiter/toggle", {
      method: "POST",
      body: JSON.stringify({ disabled: disabling }),
    });
    if (res.ok && res.json) {
      enforcementDisabled = Boolean(res.json.toon_disabled);
      showPolicyHash(res.json.policyHash, res.json.mode);
    } else {
      killSwitchError = `Mode change failed (HTTP ${res.status})`;
    }
  } catch (err) {
    killSwitchError = `Mode change failed: ${err instanceof Error ? err.message : String(err)}`;
  }

  const led = $("rack-led");
  if (led) {
    led.classList.add("neo-led--ack");
    setTimeout(() => led.classList.remove("neo-led--ack"), 650);
  }
  renderKillSwitch();
  refreshAll();
}

/* Human review queue: evidence first, then a forced choice per item. */
async function refreshReviewQueue() {
  const list = $("acp-review-list");
  const pre = $("acp-review-pre");
  if (list) list.replaceChildren();
  if (pre) pre.textContent = "Loading the review queue...";
  try {
    const res = await getReviewQueue();
    const items = res.json?.items;
    if (!Array.isArray(items)) {
      if (pre) pre.textContent = res.json ? JSON.stringify(res.json, null, 2) : `HTTP ${res.status}: ${res.text}`;
      return;
    }
    if (pre) pre.textContent = items.length ? "" : "The review queue is empty.";
    for (const item of items) {
      if (!list) break;
      const row = document.createElement("div");
      row.className = "acp-preset-item";
      const info = document.createElement("div");
      const title = document.createElement("strong");
      title.textContent = String(item.id ?? "item");
      const detail = document.createElement("div");
      detail.className = "acp-desc";
      detail.textContent = JSON.stringify(item);
      info.append(title, detail);
      const actions = document.createElement("div");
      actions.className = "actions-row";
      actions.style.margin = "0";
      const ack = document.createElement("button");
      ack.type = "button";
      ack.className = "btn-secondary";
      ack.textContent = "Ack";
      ack.addEventListener("click", async () => {
        const note = prompt("Reviewer note (what you observed):");
        if (!note) return;
        const ackRes = await ackReviewItem(item.id, note);
        if (pre) pre.textContent = ackRes.json ? JSON.stringify(ackRes.json, null, 2) : `HTTP ${ackRes.status}: ${ackRes.text}`;
        refreshReviewQueue();
      });
      const decide = document.createElement("button");
      decide.type = "button";
      decide.className = "btn-primary";
      decide.textContent = "Decide";
      decide.addEventListener("click", async () => {
        const choiceName = prompt("Choice: Approve, Edit, Reject or Escalate", "Approve");
        if (!choiceName) return;
        let choice;
        if (choiceName === "Approve") choice = { Approve: { reason: prompt("Reason (optional)") || null } };
        else if (choiceName === "Edit") choice = { Edit: { feedback: prompt("Feedback") || "" } };
        else if (choiceName === "Reject") choice = { Reject: { reason: prompt("Reason") || "" } };
        else if (choiceName === "Escalate") choice = { Escalate: { to: prompt("Escalate to") || "", reason: prompt("Reason") || "" } };
        else { alert("Unknown choice"); return; }
        const decideRes = await submitReviewChoice(item.id, choice);
        if (pre) pre.textContent = decideRes.json ? JSON.stringify(decideRes.json, null, 2) : `HTTP ${decideRes.status}: ${decideRes.text}`;
        refreshReviewQueue();
      });
      actions.append(ack, decide);
      row.append(info, actions);
      list.appendChild(row);
    }
  } catch (e) {
    if (pre) pre.textContent = String(e);
  }
}

/* ---------------------------------------------------------------------------
 * F0 identity: sign-in (S1), the registration wizard (S2) and tenant
 * administration (S7). The gateway session lives in localStorage under
 * `nexus_zt_session` (see api.js), never in the markup.
 * ------------------------------------------------------------------------ */

// The registration wizard's cross-step state: the tenant created at step 2 and
// the steps 3-4 controller (ui/wizard/).
let profileWizard = null;
let registeredTenantId = "";

// Mirrors the gateway's minimum; the server stays authoritative.
const MIN_PASSWORD_CHARS = 10;
// A short embedded list: the point is to catch the obvious ones, not to be a dictionary.
const COMMON_PASSWORDS = new Set([
  "123456",
  "12345678",
  "123456789",
  "1234567890",
  "111111",
  "abc123",
  "admin",
  "charlie",
  "dragon",
  "football",
  "iloveyou",
  "letmein",
  "monkey",
  "passw0rd",
  "password",
  "password1",
  "princess",
  "qwerty",
  "qwerty123",
  "sunshine",
  "welcome",
]);

function isOwner(identity) {
  return isOwnerRole(identity?.role);
}

function setText(id, text) {
  const el = $(id);
  if (el) el.textContent = text;
}

function setError(id, text) {
  const el = $(id);
  if (!el) return;
  el.textContent = text || "";
  el.hidden = !text;
}

// ---------------------------------------------------------------- S1 sign-in

let loginState = "empty";

function setLoginState(state, detail = "") {
  loginState = state;
  const btn = $("login-submit-btn");
  const busy = state === "loading";
  if (btn) {
    btn.disabled = busy;
    btn.setAttribute("aria-busy", String(busy));
    btn.textContent = busy ? vocab("auth.signing_in", "Signing in...") : vocab("auth.signin", "Sign in");
  }
  setText(
    "login-status",
    busy
      ? vocab("auth.signing_in", "Signing in...")
      : state === "empty"
        ? vocab("auth.empty", "Enter your tenant, email and password, or use a legacy token.")
        : "",
  );
  setError("login-error", state === "error" ? detail : "");
  // §11.2: a field-level failure marks the fields, and the box turns danger.
  const fieldsInvalid = state === "error" && /^(INVALID_CREDENTIALS|MISSING_FIELDS)/.test(detail);
  for (const id of ["login-tenant", "login-email", "login-password"]) {
    $(id)?.setAttribute("aria-invalid", String(fieldsInvalid));
  }
}

function retryAfterSeconds(res) {
  const value = res.headers?.get?.("Retry-After");
  const seconds = Number(value);
  return Number.isFinite(seconds) && seconds > 0 ? Math.round(seconds) : null;
}

// Every login failure is shown as a stable code, never as raw prose.
function loginErrorCode(res) {
  if (res.status === 401) return "INVALID_CREDENTIALS";
  if (res.status === 429) {
    const retry = retryAfterSeconds(res);
    return retry ? `RATE_LIMITED - retry after ${retry}s` : "RATE_LIMITED";
  }
  if (res.status === 503) return "AUTHN_UNAVAILABLE";
  return `HTTP_${res.status}`;
}

/** The code above plus one sentence that says what to do next (§14). */
function loginErrorText(res) {
  const code = loginErrorCode(res);
  if (code.startsWith("INVALID_CREDENTIALS")) {
    return `${code} - ${vocab("auth.invalid_credentials", "The tenant, email or password is wrong.")}`;
  }
  if (code.startsWith("RATE_LIMITED")) {
    return `${code} - ${vocab("auth.rate_limited", "Too many attempts: wait and retry.")}`;
  }
  if (code.startsWith("AUTHN_UNAVAILABLE")) {
    return `${code} - ${vocab("auth.authn_unavailable", "The gateway cannot check credentials right now. Retry shortly.")}`;
  }
  return code;
}

// The views whose routes sit on the operator plane: every tenant session gets
// a 403 there, so a session must not see them (never a dead screen).
const OPERATOR_VIEWS = ["overview", "toon", "acp-hub", "network", "desktop"];

/* A plain tenant session (any role, Owner included) cannot reach the operator
 * plane: hide its nav entries and the enforcement control, and leave a view
 * that became unreachable. The legacy operator token has no identity, so it
 * keeps the full console. */
function applyOperatorVisibility(identity) {
  const session = Boolean(identity);
  for (const view of OPERATOR_VIEWS) {
    const button = document.querySelector(`.nav-btn[data-view="${view}"]`);
    const collar = button?.closest(".kk-nav-collar");
    if (collar) collar.hidden = session;
  }
  const killRack = document.querySelector(".nx-kill-rack");
  if (killRack) killRack.hidden = session;
  if (!session) return;
  const active = document.querySelector(".view.active")?.id?.replace(/^view-/, "");
  if (OPERATOR_VIEWS.includes(active)) {
    if (widgetHome) switchView("home", "Home");
    else switchView("chat", "Chat");
  }
}

function renderSession(identity) {
  const form = $("login-form");
  const panel = $("login-session");
  const pill = $("login-session-pill");
  const adminCollar = $("nav-admin-collar");
  if (identity) {
    setText("session-tenant", identity.tenantName || identity.tenantId || "--");
    setText("session-email", identity.email || "--");
    setText("session-role", identity.role || "--");
    if (panel) panel.hidden = false;
    if (form) form.hidden = true;
    if (pill) setBadge(pill, `${vocab("auth.signed_in", "Signed in")}: ${identity.email || "session"}`, "ok");
    loginState = "signed-in";
  } else {
    if (panel) panel.hidden = true;
    if (form) form.hidden = false;
    if (pill) setBadge(pill, vocab("auth.signed_out", "Signed out"));
    if (loginState === "signed-in") setLoginState("empty");
  }
  if (adminCollar) adminCollar.hidden = !isOwner(identity);
  applyOperatorVisibility(identity);
}

// Validates the stored session against /v1/auth/me. A 401 with a stored nxs_
// token is SESSION_EXPIRED: the token is cleared and the sign-in view returns.
async function loadIdentity() {
  const stored = loadSession();
  if (!stored.token) {
    renderSession(null);
    return null;
  }
  try {
    const res = await getIdentity();
    if (res.ok && res.json) {
      saveSession(stored.token, res.json);
      renderSession(res.json);
      return res.json;
    }
    if (res.status === 401 && stored.token.startsWith("nxs_")) {
      clearSession();
      renderSession(null);
      setLoginState("error", `SESSION_EXPIRED - ${vocab("auth.session_expired", "The session is no longer valid. Sign in again.")}`);
      switchView("login", "Sign in");
      return null;
    }
    // Any other answer keeps the cached identity: the gateway may be down.
    renderSession(stored.identity);
    return null;
  } catch {
    renderSession(stored.identity);
    return null;
  }
}

async function submitLogin(event) {
  event.preventDefault();
  const tenant = $("login-tenant")?.value.trim() || "";
  const email = $("login-email")?.value.trim() || "";
  const password = $("login-password")?.value || "";
  if (!tenant || !email || !password) {
    setLoginState("error", `MISSING_FIELDS - ${vocab("auth.missing_fields", "Tenant, email and password are required.")}`);
    return;
  }
  setLoginState("loading");
  try {
    const res = await login(tenant, email, password);
    if (!res.ok) {
      setLoginState("error", loginErrorText(res));
      return;
    }
    if (!res.json?.token) {
      setLoginState("error", `MALFORMED_RESPONSE - ${vocab("auth.malformed_response", "The gateway answered without a session token.")}`);
      return;
    }
    saveSession(res.json.token, res.json);
    if ($("login-password")) $("login-password").value = "";
    await loadIdentity();
    refreshAll();
    initWidgetHome();
  } catch {
    setLoginState("error", `NETWORK_ERROR - ${vocab("auth.offline", "Offline. Sign-in needs the gateway: check the connection and try again.")}`);
  }
}

async function submitLogout() {
  const btn = $("logout-btn");
  if (btn) btn.disabled = true;
  try {
    await logout();
  } catch {
    // The local session is cleared even when the gateway cannot be reached.
  }
  clearSession();
  renderSession(null);
  setLoginState("empty");
  destroyWidgetHome();
  // The registration wizard belongs to the signed-in tenant: a sign-out
  // starts it from scratch.
  profileWizard?.reset();
  registeredTenantId = "";
  if (btn) btn.disabled = false;
  refreshAll();
}

// ---------------------------------------------------------------- S2 registration

function charsetSize(password) {
  let size = 0;
  if (/[a-z]/.test(password)) size += 26;
  if (/[A-Z]/.test(password)) size += 26;
  if (/[0-9]/.test(password)) size += 10;
  if (/[^a-zA-Z0-9]/.test(password)) size += 33;
  return size;
}

/** Rough entropy: log2(charset) bits per character. */
function estimateEntropyBits(password) {
  const size = charsetSize(password);
  const length = [...password].length;
  if (!length || !size) return 0;
  return Math.round(Math.log2(size) * length);
}

function assessPassword(password) {
  const length = [...password].length;
  const bits = estimateEntropyBits(password);
  const common = COMMON_PASSWORDS.has(password.toLowerCase());
  const longEnough = length >= MIN_PASSWORD_CHARS;
  let problem = "";
  if (!password) problem = vocab("wizard.enter_password", "Enter a password.");
  else if (common) problem = vocab("wizard.common_password", "This password is in the common-password list: choose another one.");
  else if (!longEnough) problem = `${vocab("wizard.min_chars", "Use at least")} ${MIN_PASSWORD_CHARS} ${vocab("wizard.min_chars_suffix", "characters.")}`;
  else if (bits < 40) problem = vocab("wizard.too_predictable", "This password is too predictable: add length or a wider mix of characters.");
  const level = common || bits < 40 ? "weak" : bits < 60 ? "moderate" : bits < 80 ? "strong" : "very strong";
  return { length, bits, common, longEnough, level, problem, acceptable: !problem };
}

function renderPasswordMeter() {
  const check = assessPassword($("register-password")?.value || "");
  const fill = $("password-meter-fill");
  if (fill) {
    fill.style.width = `${Math.min(100, check.bits)}%`;
    const level = check.problem ? "weak" : check.level.replace(" ", "-");
    fill.className = `nx-password-meter__fill nx-password-meter__fill--${level}`;
  }
  const levelKey = check.level.replace(" ", "_");
  setText(
    "password-meter-label",
    `${vocab("wizard.length", "Length")} ${check.length} · ~${check.bits} ${vocab("wizard.bits", "bits")} · ${vocab(`wizard.strength.${levelKey}`, check.level)}`,
  );
}

function showRegisterStep(step) {
  for (const n of [1, 2, 3, 4]) {
    const fieldset = $(`register-step-${n}`);
    if (fieldset) fieldset.hidden = n !== step;
    const tab = $(`register-tab-${n}`);
    if (tab) {
      tab.classList.toggle("done", n < step);
      // §11.14: the current step is marked for assistive technology, not only styled.
      if (n === step) tab.setAttribute("aria-current", "step");
      else tab.removeAttribute("aria-current");
    }
  }
  setText("register-step-pill", `${vocab("wizard.step", "Step")} ${step} ${vocab("wizard.of", "of")} 4`);
  setText("register-status", "");
  // Steps 3-4 read the catalog: an authenticated route, so the tenant exists.
  if (step === 3) void getProfileWizard().loadCatalog();
}

// Steps 3-4 are the profile wizard (ui/wizard/): this page only owns the
// stepper and the identity/organization steps above it.
function getProfileWizard() {
  if (profileWizard) return profileWizard;
  profileWizard = createProfileWizard({
    elements: {
      questions: $("register-questions"),
      confirmation: $("register-confirm"),
      step3Error: $("register-step-3-error"),
      step4Error: $("register-step-4-error"),
      status: $("register-status"),
      confirmButton: $("register-confirm-btn"),
    },
    getRole: () => loadSession().identity?.role ?? "owner",
    getTenantId: () => registeredTenantId || loadSession().identity?.tenantId || "",
    loadRegistry: () => loadRegistry(),
    onActivated: async () => {
      // The tenant now has a profile: the widget home replaces the legacy one
      // (initWidgetHome switches to the home once it is mounted).
      destroyWidgetHome();
      await initWidgetHome();
      refreshAll();
    },
  });
  return profileWizard;
}

function nextRegisterStep() {
  const email = $("register-email")?.value.trim() || "";
  const emailProblem = email.includes("@") ? "" : vocab("wizard.email_invalid", "Enter a valid email (it must contain '@').");
  const check = assessPassword($("register-password")?.value || "");
  setError("register-step-1-error", emailProblem || check.problem);
  if (emailProblem || !check.acceptable) return;
  showRegisterStep(2);
}

// Step 2 creates the tenant (and signs the new Owner in), then step 3 can
// read the profile catalog.
async function startProfileQuestions() {
  if (!(await finishRegistration())) return;
  // Steps 3-4 activate a profile, an Owner action: an invited member joins
  // the tenant as it is and goes straight to its home.
  if (!isOwner(loadSession().identity)) {
    setText("register-status", "");
    switchView("home", "Home");
    return;
  }
  showRegisterStep(3);
}

async function reviewRegistration() {
  if (await getProfileWizard().showConfirmation()) showRegisterStep(4);
}

async function finishRegistration() {
  // The tenant already exists (the user went back and forward again): keep
  // the session created the first time and continue with steps 3-4.
  if (registeredTenantId) return true;
  const tenant = $("register-tenant")?.value.trim() || "";
  const invitationToken = $("register-invitation")?.value.trim() || "";
  if (!tenant && !invitationToken) {
    setError("register-step-2-error", vocab("wizard.tenant_or_invitation", "Enter a name for the tenant, or paste an invitation token."));
    return false;
  }
  setError("register-step-2-error", "");
  const email = $("register-email").value.trim();
  const password = $("register-password").value;
  const btn = $("register-submit-btn");
  if (btn) {
    btn.disabled = true;
    btn.setAttribute("aria-busy", "true");
    btn.textContent = vocab("wizard.creating", "Creating...");
  }
  setText("register-status", vocab("wizard.creating_tenant", "Creating the tenant..."));
  setError("register-error", "");
  try {
    const res = await registerAccount(tenant, email, password, invitationToken);
    if (!res.ok) {
      if (res.status === 403 && res.json?.error === "registration_closed") {
        setError("register-error", `REGISTRATION_CLOSED - ${vocab("wizard.registration_closed", "This gateway does not accept self-registration. Ask an Owner for an invitation.")}`);
      } else if (res.status === 403 && res.json?.error === "invalid_invitation") {
        setError("register-error", `INVALID_INVITATION - ${vocab("wizard.invalid_invitation", "The invitation is unknown, expired, already used or for another email.")}`);
      } else {
        const detail = res.json?.detail ? ` - ${res.json.detail}` : "";
        setError("register-error", `HTTP_${res.status}${detail}`);
      }
      setText("register-status", "");
      return false;
    }
    const created = res.json || {};
    registeredTenantId = created.tenantId || "";
    const result = $("register-result");
    if (result) {
      result.hidden = false;
      result.textContent = JSON.stringify(
        { tenantId: created.tenantId, userId: created.userId, email: created.email, role: created.role },
        null,
        2,
      );
    }
    setText("register-status", vocab("wizard.tenant_created", "Tenant created. Signing in..."));
    // The id always resolves (login takes id, slug or name), so an invited
    // user who never typed the tenant name still signs in.
    const loginRes = await login(registeredTenantId || tenant, email, password);
    if (loginRes.ok && loginRes.json?.token) {
      saveSession(loginRes.json.token, loginRes.json);
      await loadIdentity();
      initWidgetHome();
      return true;
    }
    showRegisterStep(1);
    setText("register-status", `${vocab("wizard.tenant_created", "Tenant created")} (${created.tenantId || "id unknown"}). ${vocab("wizard.tenant_created_signin", "Sign in with your email and password.")}`);
    switchView("login", "Sign in");
    return false;
  } catch (err) {
    setError("register-error", `NETWORK_ERROR - ${err instanceof Error ? err.message : String(err)}`);
    setText("register-status", "");
    return false;
  } finally {
    if (btn) {
      btn.disabled = false;
      btn.removeAttribute("aria-busy");
      btn.textContent = registeredTenantId
        ? vocab("wizard.next_questions", "Next: profile questions")
        : vocab("wizard.create_tenant", "Create tenant");
    }
  }
}

// ---------------------------------------------------------------- S7 tenant admin

let adminLoading = false;

/* The tenant-admin sections live in widgets now: the loader paints them
 * through their mount handles (the shell data resolver does not exist yet). */
function adminWidgetHandles() {
  return {
    users: widgetHome?.getWidgetHandle("admin.users") ?? null,
    keys: widgetHome?.getWidgetHandle("tenant.keys") ?? null,
  };
}

function setHandleText(el, text) {
  if (el) el.textContent = text ?? "";
}

function setHandleError(el, text) {
  if (!el) return;
  el.textContent = text || "";
  el.hidden = !text;
}

/* An error with no mounted widget to show it: the shell notification region. */
function reportAdminError(users, text) {
  if (users?.section?.error) setHandleError(users.section.error, text);
  else widgetHome?.notify({ level: "error", message: text });
}

async function refreshTenantAdmin() {
  const identity = loadSession().identity;
  const { users, keys } = adminWidgetHandles();
  if (!isOwner(identity)) {
    reportAdminError(users, "FORBIDDEN - only the Owner can manage users.");
    setHandleText(users?.section?.status, "");
    return;
  }
  setText("admin-tenant-label", `${identity.tenantName || identity.tenantId || "tenant"} · ${identity.email || ""}`);
  // No admin widget mounted (a profile that does not enable admin.users):
  // there is nothing to paint, and the identity line above is the answer.
  if (!users && !keys) return;
  if (adminLoading) return;
  adminLoading = true;
  setHandleError(users?.section?.error, "");
  setHandleText(users?.section?.status, "Loading users and the tenant key...");
  let failed = false;
  try {
    const usersRes = await listTenantUsers();
    if (usersRes.ok && Array.isArray(usersRes.json)) {
      users?.render(usersRes.json);
    } else {
      failed = true;
      users?.render([]);
      reportAdminError(users, adminErrorCode(usersRes));
    }
    if (keys) {
      const keysRes = await loadTenantKey(keys.elements, { getTenantKeys });
      if (!(keysRes.ok && keysRes.json) && keysRes.status !== 404) {
        failed = true;
        reportAdminError(
          users,
          keysRes.json?.error
            ? `${String(keysRes.json.error).toUpperCase()} (${adminErrorCode(keysRes)})`
            : adminErrorCode(keysRes),
        );
      }
    }
    if (!failed) setHandleText(users?.section?.status, "Loaded.");
  } catch (err) {
    reportAdminError(users, `NETWORK_ERROR - ${err instanceof Error ? err.message : String(err)}`);
    setHandleText(users?.section?.status, "");
  } finally {
    adminLoading = false;
  }
}

function wireEvents() {
  $("acp-sync-btn")?.addEventListener("click", async () => {
    const res = await gwRequest("/admin/acp-hub/sync", { method: "POST", body: "{}" });
    if (res.ok && res.json) {
      cachedAcpHub = res.json;
      renderAcpHub();
    } else {
      showHubError(res);
    }
  });

  $("acp-posture-btn")?.addEventListener("click", async () => {
    const pre = $("acp-posture-pre");
    if (pre) pre.textContent = "Loading verified posture...";
    try {
      const res = await getAcpPosture();
      if (pre) pre.textContent = res.json ? JSON.stringify(res.json, null, 2) : `HTTP ${res.status}: ${res.text}`;
    } catch (e) {
      if (pre) pre.textContent = String(e);
    }
  });

  $("acp-review-refresh-btn")?.addEventListener("click", refreshReviewQueue);

  $("hero-open-acp-btn")?.addEventListener("click", () => {
    document.querySelector('[data-view="acp-hub"]')?.click();
  });

  $("acp-verify-btn")?.addEventListener("click", async () => {
    const pre = $("acp-verify-out");
    if (pre) pre.textContent = "Fetching and verifying latest stored receipt...";
    try {
      const listRes = await gwRequest("/admin/acp/receipts");
      if (!listRes?.ok) {
        if (pre) pre.textContent = `HTTP ${listRes?.status ?? 0}: ${listRes?.text ?? "could not load receipts"}`;
        return;
      }
      const items = Array.isArray(listRes.json?.receipts) ? listRes.json.receipts : [];
      if (items.length === 0) {
        if (pre) pre.textContent = "No stored receipts found in the log yet.";
        return;
      }
      const latest = items[0];
      const verifyBody = {
        receipt: latest.receipt,
        payloadSha256: latest.payloadSha256,
        signatureHex: latest.signatureHex,
        publicKeyHex: latest.publicKeyHex,
        kid: latest.kid,
        alg: latest.alg,
      };
      const res = await gwRequest("/admin/acp/receipts/verify", {
        method: "POST",
        body: JSON.stringify(verifyBody),
      });
      if (pre) pre.textContent = res.json ? JSON.stringify(res.json, null, 2) : `HTTP ${res.status}: ${res.text}`;
    } catch (error) {
      if (pre) pre.textContent = `Verification failed: ${error instanceof Error ? error.message : String(error)}`;
    }
  });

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
      // Both strings come from the gateway's reply: set them as text, never parse them as HTML.
      const name = document.createElement("strong");
      name.textContent = p.name;
      const description = document.createElement("div");
      description.className = "acp-desc";
      description.textContent = p.description;
      info.append(name, description);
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
        } else {
          showHubError(res);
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
      // A file that cannot be used comes back as its raw text, to be repaired and saved again.
      $("acp-json-editor").value = res.json.config
        ? JSON.stringify(res.json.config, null, 2)
        : (res.json.raw ?? "");
      $("acp-json-dialog").showModal();
      if (res.json.error) alert(`acp.json cannot be used: ${res.json.error}`);
    } else {
      showHubError(res);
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
      } else {
        showHubError(res);
      }
    } catch (err) {
      alert(`Invalid acp.json: ${err}`);
    }
  });
  $("acp-trace-btn")?.addEventListener("click", async () => {
    const tid = $("acp-trace-id")?.value?.trim() || "";
    const q = tid ? `?trace_id=${encodeURIComponent(tid)}` : "";
    $("acp-trace-pre").textContent = "Querying /admin/acp/correlation...";
    const res = await gwRequest(`/admin/acp/correlation${q}`);
    $("acp-trace-pre").textContent = res.json ? JSON.stringify(res.json, null, 2) : `HTTP ${res.status}: ${res.text}`;
  });

  $("banner-auth-btn")?.addEventListener("click", () => $("open-settings-btn")?.click());

  document.querySelectorAll("[data-chat-preset]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const p = btn.dataset.chatPreset;
      if (p === "toon") {
        $("chat-prompt").value = JSON.stringify(Array.from({ length: 12 }, (_, i) => ({ id: i + 1, service: `svc-${i}`, latency_ms: 12 + i, ok: true })), null, 2);
      } else if (p === "audit") {
        $("chat-prompt").value = "Summarize the current ACP Ed25519 receipt chain invariants and O3 binding violation checks.";
      } else {
        $("chat-prompt").value = "Review this Rust function for Systems-Rust momo split, cold paths, and Box<str> layout.";
      }
    });
  });

  $("chat-clear-btn")?.addEventListener("click", () => {
    chatHistory.length = 0;
    renderChatThread();
    $("chat-output").textContent = "Raw response payload will appear here...";
  });

  document.querySelectorAll("[data-toon-preset]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const p = btn.dataset.toonPreset;
      if (p === "yaml") {
        $("toon-input").value = "apiVersion: apps/v1\nkind: Deployment\nmetadata:\n  name: nexus-gateway\nspec:\n  replicas: 3\n  strategy:\n    type: RollingUpdate\n";
      } else if (p === "logs") {
        $("toon-input").value = JSON.stringify([
          { ts: "2026-12-12T03:00:01Z", rule: "K4.allow_edit", agent: "claude-acp", ok: true },
          { ts: "2026-12-12T03:00:02Z", rule: "K1.deny_kind", agent: "codex-acp", ok: false }
        ], null, 2);
      }
      runToonPreview();
    });
  });

  $("toon-copy-btn")?.addEventListener("click", async () => {
    try { await navigator.clipboard.writeText($("toon-output")?.textContent || ""); } catch { /* ignore */ }
  });

  $("mcp-init-btn")?.addEventListener("click", () => callNativeMcp("initialize", { protocolVersion: "2024-11-05", clientInfo: { name: "nexus-ui", version: "5.0.0" } }));
  $("mcp-list-btn")?.addEventListener("click", () => callNativeMcp("tools/list", {}));
  $("mcp-call-btn")?.addEventListener("click", () => {
    let args = {};
    try { args = JSON.parse($("mcp-tool-args")?.value || "{}"); } catch { args = {}; }
    callNativeMcp("tools/call", { name: $("mcp-tool-name")?.value, arguments: args });
  });

  $("proc-probe-btn")?.addEventListener("click", async () => {
    const [h, r] = await Promise.all([gwRequest("/health"), gwRequest("/ready")]);
    $("proc-logs").textContent = JSON.stringify({ health: h.json || h.status, ready: r.json || r.status }, null, 2);
  });
  $("kill-switch-rack-btn")?.addEventListener("click", onKillSwitchClick);
  document.querySelectorAll("[data-rack-jump]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const view = btn.dataset.rackJump;
      const widget = btn.dataset.rackWidget;
      switchView(view, btn.textContent.trim());
      if (widget) {
        const target = document.querySelector(`[data-ops-widget="${widget}"]`);
        if (target) target.click();
      }
    });
  });
  $("logo-home-btn")?.addEventListener("click", () => switchView("overview", "Overview & Telemetry"));
  $("material-picker-grid")?.addEventListener("click", (ev) => {
    const btn = ev.target?.closest?.("[data-material-opt]");
    if (btn) applyMaterial(btn.dataset.materialOpt);
  });
  $("accent-picker-grid")?.addEventListener("click", (ev) => {
    const btn = ev.target?.closest?.("[data-lm-finish]");
    if (btn) applyAccentFinish(btn.dataset.lmFinish);
  });
  $("cfg-skin")?.addEventListener("change", (ev) => applySkin(ev.target.value));
  const subsystemGrid = $("subsystem-grid");
  if (subsystemGrid) {
    const toggleSubsystemCard = (card) => {
      const open = card.classList.toggle("is-expanded");
      card.setAttribute("aria-expanded", String(open));
    };
    subsystemGrid.querySelectorAll(".kk-card-hardware").forEach((card) => {
      card.tabIndex = 0;
      card.setAttribute("role", "button");
      card.setAttribute("aria-expanded", "false");
      card.addEventListener("click", () => toggleSubsystemCard(card));
      card.addEventListener("keydown", (ev) => {
        if (ev.key === "Enter" || ev.key === " ") {
          ev.preventDefault();
          toggleSubsystemCard(card);
        }
      });
    });
  }
  $("acp-violations-btn")?.addEventListener("click", async () => {
    // The receipts dialog lives in the history.table widget now: the console
    // paints it through the widget's handle and shows the home to make it visible.
    const history = widgetHome?.getWidgetHandle("history.table");
    const { dialog, output: pre, title, view } = history?.elements ?? {};
    if (!dialog || !pre) return;
    switchView("home", "Home");
    view?.clear();
    if (title) title.textContent = "O3 Binding Violations (NX-AUDIT-007)";
    pre.textContent = "Loading O3.binding_violation events...";
    dialog.showModal();
    try {
      const res = await gwRequest("/admin/acp/violations");
      pre.textContent = JSON.stringify(res.json || res.text, null, 2);
      const count = res.json?.available === false ? null : Number(res.json?.count ?? 0);
      setO3ViolationCount(Number.isFinite(count) ? count : null);
    } catch (e) {
      pre.textContent = String(e);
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

  $("login-form")?.addEventListener("submit", submitLogin);
  $("login-legacy-btn")?.addEventListener("click", () => $("open-settings-btn")?.click());
  $("login-register-btn")?.addEventListener("click", () => {
    showRegisterStep(1);
    switchView("register", "Create a tenant");
  });
  $("register-password")?.addEventListener("input", renderPasswordMeter);
  $("register-next-btn")?.addEventListener("click", nextRegisterStep);
  $("register-back-btn")?.addEventListener("click", () => showRegisterStep(1));
  $("register-submit-btn")?.addEventListener("click", startProfileQuestions);
  $("register-back-3-btn")?.addEventListener("click", () => showRegisterStep(2));
  $("register-next-3-btn")?.addEventListener("click", reviewRegistration);
  $("register-back-4-btn")?.addEventListener("click", () => showRegisterStep(3));
  $("register-to-login-btn")?.addEventListener("click", () => switchView("login", "Sign in"));
  $("logout-btn")?.addEventListener("click", submitLogout);
  $("nav-admin")?.addEventListener("click", refreshTenantAdmin);
  $("invite-create-btn")?.addEventListener("click", async () => {
    const out = $("invite-result");
    const copyBtn = $("invite-copy-btn");
    const email = $("invite-email")?.value.trim() || "";
    const role = $("invite-role")?.value || "operator";
    if (!email) {
      setError("invite-error", vocab("admin.invite.need_email", "Enter the email to invite."));
      return;
    }
    setError("invite-error", "");
    const btn = $("invite-create-btn");
    if (btn) btn.setAttribute("aria-busy", "true");
    try {
      const res = await createInvitation(email, role);
      if (res.status === 403) {
        // §11.11 no permission: say who can grant it.
        setError("invite-error", vocab("error.forbidden", "No permission. Ask the owner"));
      }
      if (out) out.textContent = res.json ? JSON.stringify(res.json, null, 2) : `HTTP ${res.status}: ${res.text}`;
      if (copyBtn) copyBtn.hidden = !(res.ok && res.json?.token);
    } catch {
      setError("invite-error", vocab("admin.invite.offline", "Offline: the invitation was not created; retry when the connection returns."));
    } finally {
      if (btn) btn.removeAttribute("aria-busy");
    }
  });
  $("invite-copy-btn")?.addEventListener("click", async () => {
    const copyBtn = $("invite-copy-btn");
    if (!copyBtn) return;
    // The answer is the JSON the gateway returned: the token is what gets shared.
    let token = $("invite-result")?.textContent ?? "";
    try {
      token = JSON.parse(token).token ?? token;
    } catch {
      // Not JSON: copy what is shown.
    }
    try {
      await navigator.clipboard.writeText(token);
      copyBtn.textContent = vocab("admin.invite.copied", "Token copied");
      copyBtn.dataset.copied = "true";
    } catch {
      copyBtn.textContent = vocab("admin.invite.copy_failed", "Could not copy");
      copyBtn.dataset.copied = "false";
    }
  });
}

const initial = loadSettings();
applyTheme(initial.theme);
applySkin(localStorage.getItem("nexus_zt_skin") || "enterprise");
applyAccentFinish(localStorage.getItem("nexus_zt_lm_finish") || "chrome");
applyMaterial(localStorage.getItem("nexus_zt_material") || "carbon-3k");
hydrateIcons();
applyVocabulary();
wireEvents();
renderPasswordMeter();
loadIdentity();
let operationsDock = null;
let commandPalette = null;

function buildPaletteCommands() {
  const cmds = [];
  document.querySelectorAll(".nav-btn[data-view]").forEach((btn) => {
    const view = btn.dataset.view;
    const label = btn.textContent.trim();
    cmds.push({
      id: `view.${view}`,
      label: `View: ${label}`,
      category: "Navigation",
      run: () => switchView(view, label),
    });
  });
  for (const w of ALL_OPS_WIDGETS) {
    cmds.push({
      id: `widget.${w.id}`,
      label: `Open ${w.label}`,
      category: "Operations",
      run: () => {
        switchView("operations", "Operations");
        document.querySelector(`[data-ops-widget="${w.id}"]`)?.click();
      },
    });
  }
  document.querySelectorAll("#material-picker-grid [data-material-opt]").forEach((btn) => {
    const mat = btn.dataset.materialOpt;
    cmds.push({
      id: `material.${mat}`,
      label: `Material: ${btn.textContent.trim()}`,
      category: "8K Finish",
      run: () => applyMaterial(mat),
    });
  });
  cmds.push(
    { id: "action.refresh", label: "Refresh All Telemetry", category: "Action", run: () => refreshAll() },
    { id: "action.settings", label: "Open Settings", category: "Action", run: () => $("open-settings-btn")?.click() },
    { id: "action.theme", label: "Toggle Color Theme", category: "Action", run: () => $("theme-toggle-btn")?.click() },
  );
  return cmds;
}

function initCommandPalette() {
  if (commandPalette) return;
  commandPalette = createCommandPalette(document, buildPaletteCommands());
  $("open-palette-btn")?.addEventListener("click", () => commandPalette.open());
  document.addEventListener("keydown", (ev) => {
    if ((ev.ctrlKey || ev.metaKey) && ev.key.toLowerCase() === "k") {
      ev.preventDefault();
      commandPalette.toggle();
    }
  });
}

function initOperationsDeck() {
  const host = $("operations-dock-host");
  if (!host || operationsDock) return;
  const slots = new SlotRuntime(createAllRenderers());
  operationsDock = mountOperationsDock(host, slots, {
    gwRequest,
    onOpenPalette: () => commandPalette?.open(),
  });
}

initWidgetHome();
initPublicVerifier();
initCommandPalette();
initOperationsDeck();
initOpticalPhysics();
initDesktopControls();
initExperimentalBrowserApis();
refreshAll();


