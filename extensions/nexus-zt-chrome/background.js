import { arbitrateOfflineWasm } from "./wasm_bridge.js";

const DEFAULT_CFG = {
  gatewayUrl: "http://127.0.0.1:3002",
  bearerToken: "",
};

async function getConfig() {
  const stored = await chrome.storage.local.get(["gatewayUrl", "bearerToken"]);
  return {
    gatewayUrl: (stored.gatewayUrl || DEFAULT_CFG.gatewayUrl).replace(/\/+$/, ""),
    bearerToken: stored.bearerToken || DEFAULT_CFG.bearerToken,
  };
}

async function gwFetch(path, options = {}) {
  const cfg = await getConfig();
  const headers = new Headers(options.headers || {});
  if (cfg.bearerToken) {
    headers.set("Authorization", `Bearer ${cfg.bearerToken}`);
  }
  if (options.body && !headers.has("Content-Type")) {
    headers.set("Content-Type", "application/json");
  }
  const resp = await fetch(`${cfg.gatewayUrl}${path}`, {
    ...options,
    headers,
  });
  const text = await resp.text();
  let json = null;
  try {
    json = JSON.parse(text);
  } catch {
    // Prometheus /metrics returns plain text.
  }
  return { ok: resp.ok, status: resp.status, text, json };
}

function inferProvider(urlStr) {
  try {
    const host = new URL(urlStr).hostname;
    if (host.includes("claude.ai")) return "claude-web";
    if (host.includes("chatgpt.com")) return "chatgpt-web";
    if (host.includes("gemini.google.com")) return "gemini-web";
    if (host.includes("deepseek.com")) return "deepseek-web";
    if (host.includes("moonshot.cn")) return "kimi-web";
    return host;
  } catch {
    return "unknown";
  }
}

function encodeBase64Utf8(str) {
  const bytes = new TextEncoder().encode(str);
  let bin = "";
  for (const b of bytes) bin += String.fromCharCode(b);
  return btoa(bin);
}

async function captureActiveSession(userId, accountId) {
  const [tab] = await chrome.tabs.query({ active: true, currentWindow: true });
  if (!tab || !tab.url) {
    throw new Error("No active tab URL available");
  }
  const cookies = await chrome.cookies.getAll({ url: tab.url });
  const provider = inferProvider(tab.url);
  const serializedCookies = JSON.stringify(
    cookies.map((c) => ({
      name: c.name,
      value: c.value,
      domain: c.domain,
      path: c.path,
      secure: c.secure,
      http_only: c.httpOnly,
    }))
  );
  const payload = {
    provider,
    account_id: accountId || "default",
    user_id: userId || "chrome-ext-user",
    cookies: encodeBase64Utf8(serializedCookies),
    user_agent: navigator.userAgent,
  };
  return gwFetch("/admin/capture", {
    method: "POST",
    body: JSON.stringify(payload),
  });
}

chrome.runtime.onInstalled.addListener(() => {
  chrome.contextMenus.create({
    id: "nexus-compress-toon",
    title: "NEXUS-ZT: Compress selection to TOON (WASM)",
    contexts: ["selection"],
  });
  chrome.contextMenus.create({
    id: "nexus-send-chat",
    title: "NEXUS-ZT: Send selection to Gateway Chat",
    contexts: ["selection"],
  });
});

chrome.contextMenus.onClicked.addListener(async (info, tab) => {
  if (!info.selectionText) return;
  await chrome.storage.local.set({
    pendingSelection: {
      action: info.menuItemId === "nexus-compress-toon" ? "toon" : "chat",
      text: info.selectionText,
      ts: Date.now(),
    },
  });
  await chrome.action.setBadgeText({ text: "1" });
  await chrome.action.setBadgeBackgroundColor({ color: "#0284c7" });
  if (tab?.windowId && chrome.sidePanel?.open) {
    try {
      await chrome.sidePanel.open({ windowId: tab.windowId });
    } catch {
      // Ignore if not triggered in a valid window context.
    }
  }
});

chrome.runtime.onMessage.addListener((msg, _sender, sendResponse) => {
  (async () => {
    try {
      switch (msg.type) {
        case "getConfig": {
          sendResponse({ ok: true, data: await getConfig() });
          break;
        }
        case "saveConfig": {
          await chrome.storage.local.set({
            gatewayUrl: msg.gatewayUrl,
            bearerToken: msg.bearerToken,
          });
          sendResponse({ ok: true });
          break;
        }
        case "getStatus": {
          const [health, ready, arbiter, errors] = await Promise.all([
            gwFetch("/health"),
            gwFetch("/ready"),
            gwFetch("/admin/arbiter"),
            gwFetch("/admin/errors"),
          ]);
          sendResponse({ ok: true, data: { health, ready, arbiter, errors } });
          break;
        }
        case "getMetrics": {
          const metrics = await gwFetch("/metrics");
          sendResponse({ ok: true, data: metrics });
          break;
        }
        case "captureSession": {
          const res = await captureActiveSession(msg.userId, msg.accountId);
          sendResponse({ ok: true, data: res });
          break;
        }
        case "getOverview": {
          const [overview, network, browsers] = await Promise.all([
            gwFetch("/admin/overview"),
            gwFetch("/admin/network"),
            gwFetch("/admin/browsers"),
          ]);
          sendResponse({ ok: true, data: { overview, network, browsers } });
          break;
        }
        case "toggleArbiter": {
          const res = await gwFetch("/admin/arbiter/toggle", {
            method: "POST",
            body: JSON.stringify({}),
          });
          sendResponse({ ok: true, data: res });
          break;
        }
        case "chatCompletion": {
          const headers = {};
          if (msg.useArbiter !== undefined) {
            headers["x-format-arbiter"] = msg.useArbiter ? "true" : "false";
          }
          if (msg.preprocessStructured !== undefined) {
            headers["x-preprocess-structured"] = msg.preprocessStructured ? "true" : "false";
          }
          const res = await gwFetch("/v1/chat/completions", {
            method: "POST",
            headers,
            body: JSON.stringify({
              user_id: msg.userId || "chrome-ext-user",
              prompt: msg.prompt,
            }),
          });
          sendResponse({ ok: true, data: res });
          break;
        }
        case "previewGateway": {
          const res = await gwFetch("/admin/arbiter/preview", {
            method: "POST",
            body: JSON.stringify({ input: msg.input }),
          });
          sendResponse({ ok: true, data: res });
          break;
        }
        case "previewWasm": {
          const res = await arbitrateOfflineWasm(msg.input);
          sendResponse({ ok: true, data: res });
          break;
        }
        default:
          sendResponse({ ok: false, error: `Unknown message: ${msg.type}` });
      }
    } catch (err) {
      sendResponse({ ok: false, error: String(err) });
    }
  })();
  return true;
});
