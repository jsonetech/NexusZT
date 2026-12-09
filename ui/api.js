const STORAGE_URL = "nexus_zt_gateway_url";
const STORAGE_TOKEN = "nexus_zt_bearer_token";
const STORAGE_THEME = "nexus_zt_theme";

export function loadSettings() {
  const defaultUrl =
    window.location.protocol.startsWith("http") && window.location.pathname.startsWith("/ui")
      ? window.location.origin
      : "http://127.0.0.1:3002";
  return {
    gatewayUrl: (localStorage.getItem(STORAGE_URL) || defaultUrl).replace(/\/+$/, ""),
    bearerToken: localStorage.getItem(STORAGE_TOKEN) || "",
    theme: localStorage.getItem(STORAGE_THEME) || "auto",
  };
}

export function saveSettings({ gatewayUrl, bearerToken, theme }) {
  if (gatewayUrl !== undefined) localStorage.setItem(STORAGE_URL, gatewayUrl.replace(/\/+$/, ""));
  if (bearerToken !== undefined) localStorage.setItem(STORAGE_TOKEN, bearerToken);
  if (theme !== undefined) localStorage.setItem(STORAGE_THEME, theme);
}

export async function gwRequest(path, options = {}) {
  const { gatewayUrl, bearerToken } = loadSettings();
  const headers = new Headers(options.headers || {});
  if (bearerToken) {
    headers.set("Authorization", `Bearer ${bearerToken}`);
  }
  if (options.body && !headers.has("Content-Type")) {
    headers.set("Content-Type", "application/json");
  }
  const resp = await fetch(`${gatewayUrl}${path}`, { ...options, headers });
  const text = await resp.text();
  let json = null;
  try {
    json = JSON.parse(text);
  } catch {
    // Plain text responses such as /metrics.
  }
  return { ok: resp.ok, status: resp.status, text, json };
}

export function parsePrometheusMetrics(text) {
  const out = {};
  for (const line of text.split("\n")) {
    if (!line || line.startsWith("#")) continue;
    const parts = line.trim().split(/\s+/);
    if (parts.length >= 2) {
      out[parts[0]] = Number(parts[1]);
    }
  }
  return out;
}

export function encodeBase64Utf8(str) {
  const bytes = new TextEncoder().encode(str);
  let bin = "";
  for (const b of bytes) bin += String.fromCharCode(b);
  return btoa(bin);
}
