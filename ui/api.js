// The gateway metrics the dashboard shows. They are the names the gateway registers (see
// `CacheMetrics::new` in crates/nexus-context/src/format_arbiter/cache.rs); tests/ui/contract.test.mjs
// fails when one of them is not registered there, which is what a rename on either side looks like.
export const METRICS = Object.freeze({
  cacheHits: "toon_cache_hits_total",
  cacheMisses: "toon_cache_misses_total",
  tokensSaved: "toon_tokens_saved_total",
});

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

export async function getAcpPosture() {
  return gwRequest("/admin/acp/posture");
}

export async function getReviewQueue() {
  return gwRequest("/admin/acp/review/queue");
}

export async function ackReviewItem(id, reviewerNote) {
  return gwRequest("/admin/acp/review/ack", {
    method: "POST",
    body: JSON.stringify({ id, reviewer_note: reviewerNote }),
  });
}

export async function submitReviewChoice(id, choice) {
  return gwRequest("/admin/acp/review/decide", {
    method: "POST",
    body: JSON.stringify({ id, choice }),
  });
}

export async function registerAccount(tenantName, email, password) {
  return gwRequest("/v1/auth/register", {
    method: "POST",
    body: JSON.stringify({ tenant_name: tenantName, email, password }),
  });
}

export async function login(tenant, email, password) {
  return gwRequest("/v1/auth/login", {
    method: "POST",
    body: JSON.stringify({ tenant, email, password }),
  });
}

export async function logout() {
  return gwRequest("/v1/auth/logout", { method: "POST" });
}

export async function getIdentity() {
  return gwRequest("/v1/auth/me");
}

export async function listTenantUsers() {
  return gwRequest("/admin/authn/users");
}

export async function createTenantUser(email, password, role) {
  return gwRequest("/admin/authn/users", {
    method: "POST",
    body: JSON.stringify({ email, password, role }),
  });
}

export async function updateTenantUser(id, { role, disabled } = {}) {
  const body = {};
  if (role !== undefined) body.role = role;
  if (disabled !== undefined) body.disabled = disabled;
  return gwRequest(`/admin/authn/users/${encodeURIComponent(id)}`, {
    method: "PATCH",
    body: JSON.stringify(body),
  });
}

export async function revokeTenantUserSessions(id) {
  return gwRequest(`/admin/authn/users/${encodeURIComponent(id)}/revoke-sessions`, {
    method: "POST",
  });
}
