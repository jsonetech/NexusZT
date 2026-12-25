import assert from "node:assert/strict";
import { test } from "node:test";

import { METRICS, anchorCheckpoint, clearSession, createApiKey, createInvitation, createRecordBatch, createSaltedCommitment, encodeBase64Utf8, exportUiLayout, getAnchorStatus, getLandmarkStatus, getTenantKeys, getUiLayout, gwRequest, importUiLayout, listApiKeys, listReceipts, listSaltedCommitments, loadSession, loadSettings, parsePrometheusMetrics, resetUiLayout, revokeApiKey, saveSession, saveSettings, saveUiLayout, sealReceipt, verifySaltedCommitment } from "../../ui/api.js";
import { installBrowser, reply } from "./browser.mjs";

// ---------------------------------------------------------------- settings

test("served by the gateway under /ui, the default gateway URL is the page's own origin", () => {
  installBrowser({ href: "https://gw.example:3002/ui/" });
  assert.equal(loadSettings().gatewayUrl, "https://gw.example:3002");
});

test("opened from a file, or from outside /ui, the default is the local gateway address", () => {
  // A file whose path happens to start with /ui has no usable origin, so it must not count.
  installBrowser({ href: "file:///ui/index.html" });
  assert.equal(loadSettings().gatewayUrl, "http://127.0.0.1:3002");
  installBrowser({ href: "file:///home/me/ui/index.html" });
  assert.equal(loadSettings().gatewayUrl, "http://127.0.0.1:3002");
  installBrowser({ href: "http://gw.example:3002/somewhere/else" });
  assert.equal(loadSettings().gatewayUrl, "http://127.0.0.1:3002");
});

test("with nothing saved: no token, theme auto", () => {
  installBrowser();
  const settings = loadSettings();
  assert.equal(settings.bearerToken, "");
  assert.equal(settings.theme, "auto");
});

test("saved settings are read back; trailing slashes on the URL are dropped", () => {
  installBrowser();
  saveSettings({ gatewayUrl: "http://10.0.0.5:3002///", bearerToken: "t0k3n", theme: "dark" });
  assert.deepEqual(loadSettings(), {
    gatewayUrl: "http://10.0.0.5:3002",
    bearerToken: "t0k3n",
    theme: "dark",
  });
});

test("the URL is stored without trailing slashes, and one stored with them is still read without", () => {
  // The second half is for values written by an older version, or by hand in the browser's
  // storage; the first keeps them out of storage in the first place.
  installBrowser();
  saveSettings({ gatewayUrl: "http://10.0.0.5:3002/" });
  assert.equal(localStorage.getItem("nexus_zt_gateway_url"), "http://10.0.0.5:3002");

  localStorage.setItem("nexus_zt_gateway_url", "http://10.0.0.6:3002//");
  assert.equal(loadSettings().gatewayUrl, "http://10.0.0.6:3002");
});

test("saving some settings leaves the others as they were", () => {
  installBrowser();
  saveSettings({ gatewayUrl: "http://a:1", bearerToken: "first", theme: "light" });
  saveSettings({ bearerToken: "second" });
  assert.deepEqual(loadSettings(), { gatewayUrl: "http://a:1", bearerToken: "second", theme: "light" });
  saveSettings({});
  assert.equal(loadSettings().bearerToken, "second");
});

test("clearing the token (an empty string) is a change, not a no-op", () => {
  installBrowser();
  saveSettings({ bearerToken: "secret" });
  saveSettings({ bearerToken: "" });
  assert.equal(loadSettings().bearerToken, "");
});

// ---------------------------------------------------------------- gwRequest

const header = (call, name) => call.init.headers.get(name);

test("gwRequest asks the saved gateway, joining the path without a doubled slash", async () => {
  const { calls } = installBrowser({ respond: () => reply(200, { ok: true }) });
  saveSettings({ gatewayUrl: "http://gw:3002/" });
  await gwRequest("/v1/models");
  assert.equal(calls.length, 1);
  assert.equal(calls[0].url, "http://gw:3002/v1/models");
});

test("gwRequest sends the bearer token when there is one, and no Authorization header when not", async () => {
  const { calls } = installBrowser({ respond: () => reply(200, {}) });
  await gwRequest("/health");
  assert.equal(header(calls[0], "Authorization"), null);

  saveSettings({ bearerToken: "t0k3n" });
  await gwRequest("/health");
  assert.equal(header(calls[1], "Authorization"), "Bearer t0k3n");
});

test("a stored session token wins over the legacy bearer token, and only one credential is sent", async () => {
  const { calls } = installBrowser({ respond: () => reply(200, {}) });
  saveSettings({ bearerToken: "legacy" });
  saveSession("nxs_session", { email: "owner@example.com" });
  await gwRequest("/health");
  assert.equal(header(calls[0], "Authorization"), "Bearer nxs_session");

  clearSession();
  await gwRequest("/health");
  assert.equal(header(calls[1], "Authorization"), "Bearer legacy");
});

test("loadSession reads back the token and identity, treats broken JSON as absent, and clearSession forgets both", () => {
  installBrowser();
  assert.deepEqual(loadSession(), { token: "", identity: null });
  saveSession("nxs_t", { userId: "u1" });
  assert.deepEqual(loadSession(), { token: "nxs_t", identity: { userId: "u1" } });
  localStorage.setItem("nexus_zt_identity", "{ not json");
  assert.deepEqual(loadSession(), { token: "nxs_t", identity: null });
  clearSession();
  assert.deepEqual(loadSession(), { token: "", identity: null });
});

test("gwRequest exposes the response headers so callers can read Retry-After", async () => {
  installBrowser({
    respond: () => reply(429, { error: "too many" }, { headers: new Headers({ "Retry-After": "42" }) }),
  });
  const res = await gwRequest("/v1/auth/login", { method: "POST", body: "{}" });
  assert.equal(res.status, 429);
  assert.equal(res.headers.get("Retry-After"), "42");
});

test("getTenantKeys calls the tenant keys route", async () => {
  const { calls } = installBrowser({ respond: () => reply(200, { kid: "abcdef", scope: "installation" }) });
  const res = await getTenantKeys();
  assert.equal(calls[0].url, "http://127.0.0.1:3002/v1/tenant/keys");
  assert.equal(res.json.kid, "abcdef");
});

test("the receipt helpers call their gateway routes", async () => {
  const { calls } = installBrowser({ respond: () => reply(200, { ok: true }) });
  await sealReceipt(3, { note: "reviewed" });
  assert.equal(calls[0].url, "http://127.0.0.1:3002/v1/acp/receipt");
  assert.equal(calls[0].init.method, "POST");
  assert.equal(calls[0].init.body, '{"kind_code":3,"payload":{"note":"reviewed"}}');
  await listReceipts();
  assert.equal(calls[1].url, "http://127.0.0.1:3002/admin/acp/receipts");
});

test("the API key and batch helpers call their gateway routes", async () => {
  const { calls } = installBrowser({ respond: () => reply(201, { token: "nxa_abc" }) });
  const created = await createApiKey("ingest");
  assert.equal(calls[0].url, "http://127.0.0.1:3002/v1/tenant/api-keys");
  assert.equal(calls[0].init.method, "POST");
  assert.equal(calls[0].init.body, '{"name":"ingest"}');
  assert.equal(created.json.token, "nxa_abc");

  await listApiKeys();
  assert.equal(calls[1].url, "http://127.0.0.1:3002/v1/tenant/api-keys");

  await revokeApiKey("k 1");
  assert.equal(calls[2].url, "http://127.0.0.1:3002/v1/tenant/api-keys/k%201/revoke");
  assert.equal(calls[2].init.method, "POST");

  await createRecordBatch([{ schemaId: "haccp.temperature.v1", fields: { a: 1 } }]);
  assert.equal(calls[3].url, "http://127.0.0.1:3002/v1/records/batch");
  assert.equal(calls[3].init.method, "POST");
  assert.equal(calls[3].init.body, '{"records":[{"schemaId":"haccp.temperature.v1","fields":{"a":1}}]}');
});

test("createInvitation calls the invitations route with the email and role", async () => {
  const { calls } = installBrowser({ respond: () => reply(201, { token: "nxi_abc" }) });
  const res = await createInvitation("user@example.com", "verifier");
  assert.equal(calls[0].url, "http://127.0.0.1:3002/v1/invitations");
  assert.equal(calls[0].init.method, "POST");
  assert.equal(calls[0].init.body, '{"email":"user@example.com","role":"verifier"}');
  assert.equal(res.json.token, "nxi_abc");
});

test("the layout helpers call their gateway routes", async () => {
  const { calls } = installBrowser({ respond: () => reply(200, { source: "profile" }) });
  await getUiLayout();
  assert.equal(calls[0].url, "http://127.0.0.1:3002/v1/ui/layout");
  await getUiLayout({ profileId: "haccp", breakpoint: "tablet" });
  assert.equal(calls[1].url, "http://127.0.0.1:3002/v1/ui/layout?profile_id=haccp&breakpoint=tablet");
  await saveUiLayout({ layoutVersion: 1, breakpoint: "desktop", widgets: [] });
  assert.equal(calls[2].url, "http://127.0.0.1:3002/v1/ui/layout");
  assert.equal(calls[2].init.method, "PUT");
  assert.equal(calls[2].init.body, '{"layoutVersion":1,"breakpoint":"desktop","widgets":[]}');
  await resetUiLayout("mobile");
  assert.equal(calls[3].url, "http://127.0.0.1:3002/v1/ui/layout/reset?breakpoint=mobile");
  assert.equal(calls[3].init.method, "POST");
  await exportUiLayout();
  assert.equal(calls[4].url, "http://127.0.0.1:3002/v1/ui/layout/export");
  await importUiLayout({ layoutVersion: 1, breakpoint: "desktop", widgets: [] });
  assert.equal(calls[5].url, "http://127.0.0.1:3002/v1/ui/layout/import");
  assert.equal(calls[5].init.method, "PUT");
});

test("gwRequest labels a body as JSON unless the caller said otherwise", async () => {
  const { calls } = installBrowser({ respond: () => reply(200, {}) });
  await gwRequest("/v1/chat/completions", { method: "POST", body: "{}" });
  await gwRequest("/x", { method: "POST", body: "plain", headers: { "Content-Type": "text/plain" } });
  await gwRequest("/health");
  assert.equal(header(calls[0], "Content-Type"), "application/json");
  assert.equal(header(calls[1], "Content-Type"), "text/plain");
  assert.equal(header(calls[2], "Content-Type"), null, "no body, no content type");
});

test("gwRequest passes the method and body through", async () => {
  const { calls } = installBrowser({ respond: () => reply(200, {}) });
  await gwRequest("/admin/arbiter/toggle", { method: "POST", body: '{"disabled":true}' });
  assert.equal(calls[0].init.method, "POST");
  assert.equal(calls[0].init.body, '{"disabled":true}');
});

test("gwRequest returns the parsed JSON together with the raw text", async () => {
  installBrowser({ respond: () => reply(200, { data: [1, 2] }) });
  const res = await gwRequest("/v1/models");
  assert.equal(res.ok, true);
  assert.equal(res.status, 200);
  assert.deepEqual(res.json, { data: [1, 2] });
  assert.equal(res.text, '{"data":[1,2]}');
});

test("gwRequest keeps plain-text bodies (such as /metrics) as text with json null", async () => {
  installBrowser({ respond: () => reply(200, "toon_cache_hits_total 4\n") });
  const res = await gwRequest("/metrics");
  assert.equal(res.json, null);
  assert.equal(res.text, "toon_cache_hits_total 4\n");
});

test("gwRequest reports an error status instead of throwing, JSON body or not", async () => {
  installBrowser({
    respond: (url) =>
      url.endsWith("/a")
        ? reply(401, { error: { code: "unauthorized" } })
        : reply(502, "<html>Bad gateway</html>"),
  });
  const unauthorized = await gwRequest("/a");
  assert.equal(unauthorized.ok, false);
  assert.equal(unauthorized.status, 401);
  assert.equal(unauthorized.json.error.code, "unauthorized");

  const badGateway = await gwRequest("/b");
  assert.equal(badGateway.ok, false);
  assert.equal(badGateway.status, 502);
  assert.equal(badGateway.json, null);
  assert.match(badGateway.text, /Bad gateway/);
});

test("gwRequest lets a network failure reach the caller", async () => {
  installBrowser({
    respond: () => {
      throw new TypeError("Failed to fetch");
    },
  });
  await assert.rejects(gwRequest("/health"), /Failed to fetch/);
});

// ---------------------------------------------------------------- Prometheus text

// The shape of what the gateway's /metrics returns (prometheus TextEncoder).
const SAMPLE = `# HELP toon_cache_hits_total Cache hits
# TYPE toon_cache_hits_total counter
toon_cache_hits_total 12
# HELP toon_cache_misses_total Cache misses
# TYPE toon_cache_misses_total counter
toon_cache_misses_total 3
# HELP toon_cache_entries Current entries
# TYPE toon_cache_entries gauge
toon_cache_entries 7
# HELP toon_tokens_saved_total Estimated tokens saved vs JSON
# TYPE toon_tokens_saved_total counter
toon_tokens_saved_total 1500
`;

test("parsePrometheusMetrics reads the gateway's exposition, skipping HELP and TYPE lines", () => {
  assert.deepEqual(parsePrometheusMetrics(SAMPLE), {
    toon_cache_hits_total: 12,
    toon_cache_misses_total: 3,
    toon_cache_entries: 7,
    toon_tokens_saved_total: 1500,
  });
});

test("every metric the dashboard shows is found in that exposition", () => {
  const parsed = parsePrometheusMetrics(SAMPLE);
  for (const [what, name] of Object.entries(METRICS)) {
    assert.equal(typeof parsed[name], "number", `${what} (${name})`);
  }
});

test("parsePrometheusMetrics copes with CRLF, blank lines, decimals, timestamps and an empty text", () => {
  assert.deepEqual(parsePrometheusMetrics(""), {});
  assert.deepEqual(parsePrometheusMetrics("\n\n"), {});
  assert.deepEqual(parsePrometheusMetrics("a 1\r\n\r\nb 2.5\r\nc 3 1700000000000\r\n"), {
    a: 1,
    b: 2.5,
    c: 3,
  });
});

test("parsePrometheusMetrics keeps a labelled series under its full name", () => {
  const parsed = parsePrometheusMetrics('requests_total{route="/v1/chat",code="200"} 7\nrequests_total{route="/v1/chat",code="500"} 1\n');
  assert.equal(parsed['requests_total{route="/v1/chat",code="200"}'], 7);
  assert.equal(parsed['requests_total{route="/v1/chat",code="500"}'], 1);
});

test("METRICS names are distinct and read like gateway metrics", () => {
  const names = Object.values(METRICS);
  assert.equal(new Set(names).size, names.length);
  for (const name of names) assert.match(name, /^[a-z][a-z0-9_]*$/);
});

// ---------------------------------------------------------------- base64

test("encodeBase64Utf8 encodes the UTF-8 bytes, not the UTF-16 code units", () => {
  assert.equal(encodeBase64Utf8(""), "");
  assert.equal(encodeBase64Utf8("hello"), "aGVsbG8=");
  for (const text of ["héllo ✓", "日本語", "emoji 🙂 text", "line\nbreak"]) {
    assert.equal(encodeBase64Utf8(text), Buffer.from(text, "utf8").toString("base64"), text);
  }
});

// ---------------------------------------------------------------- trust, anchor, salted & landmark helpers

test("anchor, salted commitment, and landmark status helpers call their gateway routes", async () => {
  const seen = [];
  installBrowser({
    respond: async (url, init) => {
      seen.push([String(url), init?.method ?? "GET", init?.body ?? null]);
      return reply({ ok: true });
    },
  });
  await anchorCheckpoint();
  await getAnchorStatus();
  await createSaltedCommitment("my-secret", "ab".repeat(32), "cd".repeat(32));
  await verifySaltedCommitment({ salt: "ab".repeat(32), commitment: "ef".repeat(32) }, "my-secret");
  await listSaltedCommitments({ receiptId: "cd".repeat(32), limit: 10 });
  await getLandmarkStatus();

  assert.equal(seen[0][0].endsWith("/v1/anchor"), true);
  assert.equal(seen[0][1], "POST");
  assert.equal(seen[1][0].endsWith("/v1/anchor/status"), true);
  assert.equal(seen[1][1], "GET");
  assert.equal(seen[2][0].endsWith("/v1/records/salted-commitment"), true);
  assert.equal(seen[2][1], "POST");
  assert.deepEqual(JSON.parse(seen[2][2]), {
    secret: "my-secret",
    salt_hex: "ab".repeat(32),
    receipt_id: "cd".repeat(32),
  });
  assert.equal(seen[3][0].endsWith("/v1/records/verify-commitment"), true);
  assert.equal(seen[3][1], "POST");
  assert.equal(seen[4][0].endsWith(`/v1/records/salted-commitments?receipt_id=${"cd".repeat(32)}&limit=10`), true);
  assert.equal(seen[4][1], "GET");
  assert.equal(seen[5][0].endsWith("/v1/landmarks/status"), true);
  assert.equal(seen[5][1], "GET");
});
