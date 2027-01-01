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
const STORAGE_SESSION = "nexus_zt_session";
const STORAGE_IDENTITY = "nexus_zt_identity";

/** The stored `nxs_` session token and the identity JSON saved with it. */
export function loadSession() {
  let identity = null;
  try {
    identity = JSON.parse(localStorage.getItem(STORAGE_IDENTITY) || "null");
  } catch {
    identity = null; // A hand-edited or half-written value is treated as absent.
  }
  return { token: localStorage.getItem(STORAGE_SESSION) || "", identity };
}

export function saveSession(token, identity) {
  localStorage.setItem(STORAGE_SESSION, token);
  if (identity !== undefined) localStorage.setItem(STORAGE_IDENTITY, JSON.stringify(identity));
}

export function clearSession() {
  localStorage.removeItem(STORAGE_SESSION);
  localStorage.removeItem(STORAGE_IDENTITY);
}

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
  // One credential, never both: the `nxs_` session when there is one, else the
  // legacy shared token.
  const { token: sessionToken } = loadSession();
  const token = sessionToken || bearerToken;
  if (token) {
    headers.set("Authorization", `Bearer ${token}`);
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
  return { ok: resp.ok, status: resp.status, text, json, headers: resp.headers || null };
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

/** Seals one attestation; the gateway signs and chains it. */
export async function sealReceipt(kindCode, payload) {
  return gwRequest("/v1/acp/receipt", {
    method: "POST",
    body: JSON.stringify({ kind_code: kindCode, payload }),
  });
}

/**
 * Seals one typed domain record against the active profile's payload schema
 * (POST /v1/records): the gateway validates the fields and answers the same
 * seal data as /v1/acp/receipt plus the schema id and the normalized payload.
 */
export async function createRecord(schemaId, fields, idempotencyKey) {
  const body = { schemaId, fields };
  if (idempotencyKey) body.idempotencyKey = idempotencyKey;
  return gwRequest("/v1/records", { method: "POST", body: JSON.stringify(body) });
}

/**
 * Seals a correction of an earlier record (POST /v1/records/corrections): the
 * original receipt is never rewritten; the new one cites it. The correction
 * screen of the Registrar lands in a later F2 unit; the call is here so the UI
 * and the gateway contract stay enumerated together.
 */
export async function correctRecord(schemaId, fields, correctsReceiptId, reason) {
  return gwRequest("/v1/records/corrections", {
    method: "POST",
    body: JSON.stringify({ schemaId, fields, correctsReceiptId, reason }),
  });
}

/**
 * Seals an array of records in one request (POST /v1/records/batch): each item
 * is validated and sealed independently and answered with its own result.
 */
export async function createRecordBatch(records) {
  return gwRequest("/v1/records/batch", {
    method: "POST",
    body: JSON.stringify({ records }),
  });
}

/** The tenant's API keys (never their tokens). */
export async function listApiKeys() {
  return gwRequest("/v1/tenant/api-keys");
}

/** Mints one API key; the token is in the answer once and never again. */
export async function createApiKey(name) {
  return gwRequest("/v1/tenant/api-keys", {
    method: "POST",
    body: JSON.stringify({ name }),
  });
}

/** Revokes one API key of the tenant (idempotent). */
export async function revokeApiKey(id) {
  return gwRequest(`/v1/tenant/api-keys/${encodeURIComponent(id)}/revoke`, { method: "POST" });
}

/** The stored Ed25519 audit receipts. */
export async function listReceipts() {
  return gwRequest("/admin/acp/receipts");
}

/** Verifies an evidence bundle on the public verifier (no account needed). */
export async function verifyBundle(bundle) {
  return gwRequest("/v1/verify", { method: "POST", body: JSON.stringify(bundle) });
}

/** This tenant's own receipts (tenant-scoped log). */
export async function listTenantReceipts() {
  return gwRequest("/v1/acp/receipts");
}

export async function registerAccount(tenantName, email, password, invitationToken) {
  const body = { tenant_name: tenantName, email, password };
  if (invitationToken) body.invitation_token = invitationToken;
  return gwRequest("/v1/auth/register", {
    method: "POST",
    body: JSON.stringify(body),
  });
}

/** Creates an invitation for `email` with `role`; the token is returned once. */
export async function createInvitation(email, role, expiresInSecs) {
  const body = { email, role };
  if (expiresInSecs) body.expires_in_secs = expiresInSecs;
  return gwRequest("/v1/invitations", {
    method: "POST",
    body: JSON.stringify(body),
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

export async function getTenantKeys() {
  return gwRequest("/v1/tenant/keys");
}

export async function getProfile() {
  return gwRequest("/v1/profile");
}

export async function getProfileCatalog() {
  return gwRequest("/v1/profile/catalog");
}

export async function setTenantProfile(tenantId, profileId) {
  return gwRequest(`/admin/tenants/${encodeURIComponent(tenantId)}/profile`, {
    method: "PUT",
    body: JSON.stringify({ profile_id: profileId }),
  });
}

/** The resolved UI layout (user > role > profile) and where it came from. */
export async function getUiLayout({ profileId, breakpoint } = {}) {
  const params = new URLSearchParams();
  if (profileId) params.set("profile_id", profileId);
  if (breakpoint) params.set("breakpoint", breakpoint);
  const query = params.toString();
  return gwRequest("/v1/ui/layout" + (query ? `?${query}` : ""));
}

/** Saves the layout; the gateway validates it before persisting. */
export async function saveUiLayout(layout) {
  return gwRequest("/v1/ui/layout", { method: "PUT", body: JSON.stringify(layout) });
}

/** Drops the saved layout (one breakpoint, or all when omitted). */
export async function resetUiLayout(breakpoint) {
  const query = breakpoint ? `?breakpoint=${encodeURIComponent(breakpoint)}` : "";
  return gwRequest("/v1/ui/layout/reset" + query, { method: "POST" });
}

/** Exports the resolved layout as a portable, versioned document. */
export async function exportUiLayout(breakpoint) {
  const query = breakpoint ? `?breakpoint=${encodeURIComponent(breakpoint)}` : "";
  return gwRequest("/v1/ui/layout/export" + query);
}

/** Imports an exported layout; the gateway re-validates it for this user. */
export async function importUiLayout(layout) {
  return gwRequest("/v1/ui/layout/import", { method: "PUT", body: JSON.stringify(layout) });
}

/** Forces publication of the current checkpoint to the configured RFC 3161 TSA. */
export async function anchorCheckpoint() {
  return gwRequest("/v1/anchor", { method: "POST" });
}

/** Returns TSA configuration state, pending counter, and last manual anchor outcome. */
export async function getAnchorStatus() {
  return gwRequest("/v1/anchor/status");
}

/** Creates and persists a salted SHA-256(salt || secret) evidence commitment. */
export async function createSaltedCommitment(secret, saltHex, receiptId) {
  const body = { secret, salt_hex: saltHex };
  if (receiptId) body.receipt_id = receiptId;
  return gwRequest("/v1/records/salted-commitment", {
    method: "POST",
    body: JSON.stringify(body),
  });
}

/** Verifies in constant time that `secret` opens `commitment`. */
export async function verifySaltedCommitment(commitment, secret) {
  return gwRequest("/v1/records/verify-commitment", {
    method: "POST",
    body: JSON.stringify({ commitment, secret }),
  });
}

/** Lists persisted salted commitments for the caller's tenant, newest first. */
export async function listSaltedCommitments({ receiptId, limit } = {}) {
  const params = new URLSearchParams();
  if (receiptId) params.set("receipt_id", receiptId);
  if (limit !== undefined) params.set("limit", String(limit));
  const query = params.toString();
  return gwRequest("/v1/records/salted-commitments" + (query ? `?${query}` : ""));
}

/** Returns periodic MTC landmark scheduler state and transparency target outcomes. */
export async function getLandmarkStatus() {
  return gwRequest("/v1/landmarks/status");
}

/** Creates an immutable manifest-backed snapshot of the gateway state directory. */
export async function createBackup(destination) {
  return gwRequest("/admin/backup", {
    method: "POST",
    body: JSON.stringify({ destination }),
  });
}

/** Verifies an existing backup snapshot directory against its manifest. */
export async function verifyBackup(destination) {
  return gwRequest("/admin/backup/verify", {
    method: "POST",
    body: JSON.stringify({ destination }),
  });
}

// --- Evidence Plane API (EU AI Act Art. 6(3), 12, 14, 18, Annex IV 2(f)/2(g)) ---

export async function listEvidenceSystems(query = "") {
  return gwRequest(`/v1/evidence/systems${query}`);
}

export async function upsertEvidenceSystem(system) {
  return gwRequest("/v1/evidence/systems", { method: "POST", body: JSON.stringify(system) });
}

export async function getEvidenceSystem(id) {
  return gwRequest(`/v1/evidence/systems/${encodeURIComponent(id)}`);
}

export async function submitEvidenceAssessment(id, assessment) {
  return gwRequest(`/v1/evidence/systems/${encodeURIComponent(id)}/assessment`, {
    method: "POST",
    body: JSON.stringify(assessment),
  });
}

export async function ingestProtocolEvent(event) {
  return gwRequest("/v1/evidence/events", { method: "POST", body: JSON.stringify(event) });
}

export async function ingestProtocolEventsBatch(events) {
  return gwRequest("/v1/evidence/events/batch", {
    method: "POST",
    body: JSON.stringify({ events }),
  });
}

export async function getEvidenceCorrelation(correlationId) {
  return gwRequest(`/v1/evidence/correlations/${encodeURIComponent(correlationId)}`);
}

export async function createOversightInterrupt(interrupt) {
  return gwRequest("/v1/evidence/oversight/interrupts", {
    method: "POST",
    body: JSON.stringify(interrupt),
  });
}

export async function getOversightQueue() {
  return gwRequest("/v1/evidence/oversight/queue");
}

export async function ackOversightInterrupt(id, reviewerNote) {
  return gwRequest(`/v1/evidence/oversight/${encodeURIComponent(id)}/ack`, {
    method: "POST",
    body: JSON.stringify({ reviewerNote }),
  });
}

export async function decideOversightInterrupt(id, choice, cancelExpired = false) {
  return gwRequest(`/v1/evidence/oversight/${encodeURIComponent(id)}/decide`, {
    method: "POST",
    body: JSON.stringify({ choice, cancelExpired }),
  });
}

export async function resumeOversightThread(threadId) {
  return gwRequest(`/v1/evidence/oversight/resume/${encodeURIComponent(threadId)}`, {
    method: "POST",
  });
}

export async function listChangeEnvelopes(systemId) {
  const q = systemId ? `?system_id=${encodeURIComponent(systemId)}` : "";
  return gwRequest(`/v1/evidence/changes${q}`);
}

export async function createChangeEnvelope(envelope) {
  return gwRequest("/v1/evidence/changes", { method: "POST", body: JSON.stringify(envelope) });
}

export async function listTestReports(systemId) {
  const q = systemId ? `?system_id=${encodeURIComponent(systemId)}` : "";
  return gwRequest(`/v1/evidence/tests${q}`);
}

export async function createTestReport(report) {
  return gwRequest("/v1/evidence/tests", { method: "POST", body: JSON.stringify(report) });
}

export async function getEvidenceRetention() {
  return gwRequest("/v1/evidence/retention");
}

export async function putEvidenceRetention(policy) {
  return gwRequest("/v1/evidence/retention", { method: "PUT", body: JSON.stringify(policy) });
}

export async function exportEvidencePack(systemId) {
  return gwRequest(`/v1/evidence/export/${encodeURIComponent(systemId)}`, { method: "POST" });
}

export async function getEvidenceMetrics() {
  return gwRequest("/v1/evidence/metrics");
}

// --- Optional A2A v1 Adapter (--features a2a) ---

export async function a2aJsonRpc(payload) {
  return gwRequest("/a2a/jsonrpc", {
    method: "POST",
    headers: { "A2A-Version": "1.0" },
    body: JSON.stringify(payload),
  });
}

export async function getReadyz() {
  return gwRequest("/readyz");
}

export async function a2aRest(path, options = {}) {
  const clean = String(path || "").replace(/^\/+/, "");
  const headers = new Headers(options.headers || {});
  if (!headers.has("A2A-Version")) headers.set("A2A-Version", "1.0");
  return gwRequest(`/a2a/rest/${clean}`, { ...options, headers });
}

// --- Clean-room ARTEX API (/api/artex/*) ---

export async function listArtexFindingTraffic(taskId, findingId) {
  return gwRequest(
    `/api/artex/tasks/${encodeURIComponent(taskId)}/findings/${encodeURIComponent(findingId)}/traffic`,
  );
}

export async function createArtexExchange(taskId, payload) {
  return gwRequest(`/api/artex/tasks/${encodeURIComponent(taskId)}/exchanges`, {
    method: "POST",
    body: JSON.stringify(payload),
  });
}

export async function getArtexExchange(exchangeId) {
  return gwRequest(`/api/artex/exchanges/${encodeURIComponent(exchangeId)}`);
}

export async function getArtexAnchor(taskId) {
  return gwRequest(`/api/artex/tasks/${encodeURIComponent(taskId)}/anchor`);
}

export function artexEventsUrl() {
  return "/api/artex/events";
}

export async function listArtexApprovals() {
  return gwRequest("/api/artex/approvals");
}

export async function decideArtexApproval(approvalId, decision) {
  return gwRequest(`/api/artex/approvals/${encodeURIComponent(approvalId)}/decide`, {
    method: "POST",
    body: JSON.stringify({ decision }),
  });
}

// --- Clean-room AI-Infra-Guard API (/api/ai-guard/*) ---

export async function listAiGuardRules() {
  return gwRequest("/api/ai-guard/rules");
}

export async function scanAiGuardSnapshots(snapshots) {
  return gwRequest("/api/ai-guard/scan", {
    method: "POST",
    body: JSON.stringify({ snapshots }),
  });
}

// --- Opt-in, Owner-only local terminal (/api/terminal/*) ---

export async function getTerminalStatus() {
  return gwRequest("/api/terminal/status");
}

export async function execTerminalCommand(command, cwd = undefined, timeoutSecs = undefined) {
  const payload = { command };
  if (cwd) payload.cwd = cwd;
  if (timeoutSecs) payload.timeout_secs = timeoutSecs;
  return gwRequest("/api/terminal/exec", {
    method: "POST",
    body: JSON.stringify(payload),
  });
}

// --- Clean-room ScopeSentry orchestration (/api/scope/*) ---

export async function getScopeStatus() {
  return gwRequest("/api/scope/status");
}

export async function validateScopeTarget(allowedDomains, target, port = undefined) {
  const payload = { allowed_domains: allowedDomains, target };
  if (port) payload.port = port;
  return gwRequest("/api/scope/validate", {
    method: "POST",
    body: JSON.stringify(payload),
  });
}

export async function prepareScopeAdapter(allowedDomains, enabledScanners, scanner, target) {
  return gwRequest("/api/scope/prepare", {
    method: "POST",
    body: JSON.stringify({
      allowed_domains: allowedDomains,
      enabled_scanners: enabledScanners,
      scanner,
      target,
    }),
  });
}

// --- Clean-room DeepSeek Harness core (/api/harness/*) ---

export async function getHarnessManifest() {
  return gwRequest("/api/harness/manifest");
}

export async function getHarnessLayout() {
  return gwRequest("/api/harness/layout");
}

export async function applyHarnessLayoutOp(payload) {
  return gwRequest("/api/harness/layout/op", {
    method: "POST",
    body: JSON.stringify(payload),
  });
}

export async function listHarnessSessions() {
  return gwRequest("/api/harness/sessions");
}

export async function getHarnessConversation(sessionId) {
  return gwRequest(`/api/harness/sessions/${encodeURIComponent(sessionId)}/conversation`);
}

export async function searchHarnessSession(sessionId, query = "", limit = 50) {
  const q = encodeURIComponent(query);
  return gwRequest(`/api/harness/sessions/${encodeURIComponent(sessionId)}/search?q=${q}&limit=${limit}`);
}

export async function getHarnessPlan(sessionId) {
  return gwRequest(`/api/harness/sessions/${encodeURIComponent(sessionId)}/plan`);
}

export async function listHarnessSessionEvents(sessionId, cursor = null, limit = 50) {
  const c = cursor === null ? "" : `&cursor=${encodeURIComponent(String(cursor))}`;
  return gwRequest(`/api/harness/sessions/${encodeURIComponent(sessionId)}/events?limit=${limit}${c}`);
}

export async function getHarnessGoal(sessionId) {
  return gwRequest(`/api/harness/sessions/${encodeURIComponent(sessionId)}/goal`);
}

export async function listHarnessPresets() {
  return gwRequest("/api/harness/presets");
}

export async function getHarnessGuards() {
  return gwRequest("/api/harness/guards");
}

export async function listHarnessSchedules() {
  return gwRequest("/api/harness/schedules");
}

export async function listHarnessSubagents() {
  return gwRequest("/api/harness/subagents");
}

export async function getHarnessDeliverables(sessionId) {
  return gwRequest(`/api/harness/sessions/${encodeURIComponent(sessionId)}/deliverables`);
}

export async function listHarnessInteractions() {
  return gwRequest("/api/harness/interactions");
}

export async function listHarnessFeedback() {
  return gwRequest("/api/harness/feedback");
}

export async function listHarnessAttachments() {
  return gwRequest("/api/harness/attachments");
}

export async function getHarnessIdentity() {
  return gwRequest("/api/harness/identity");
}

export async function listHarnessSettings() {
  return gwRequest("/api/harness/settings");
}

export async function listHarnessJobs(sessionId) {
  return gwRequest(`/api/harness/sessions/${encodeURIComponent(sessionId)}/jobs`);
}

export async function listHarnessStorageChanges() {
  return gwRequest("/api/harness/storage/changes");
}

export async function getHarnessSubprocessPolicy() {
  return gwRequest("/api/harness/subprocess/policy");
}

export async function listHarnessAuthSources() {
  return gwRequest("/api/harness/auth/sources");
}

export async function getHarnessApprovalState(sessionId) {
  return gwRequest(`/api/harness/sessions/${encodeURIComponent(sessionId)}/approval`);
}

export async function getHarnessTokenMeter(sessionId) {
  return gwRequest(`/api/harness/sessions/${encodeURIComponent(sessionId)}/tokens`);
}

export async function listHarnessMcpServers() {
  return gwRequest("/api/harness/mcp/servers");
}

export async function appendHarnessEvent(sessionId, payload) {
  return gwRequest(`/api/harness/sessions/${encodeURIComponent(sessionId)}/events`, {
    method: "POST",
    body: JSON.stringify(payload),
  });
}

export async function mutateHarnessGoal(sessionId, command) {
  return gwRequest(`/api/harness/sessions/${encodeURIComponent(sessionId)}/goal`, {
    method: "POST",
    body: JSON.stringify(command),
  });
}

export async function mutateHarnessApproval(sessionId, action) {
  return gwRequest(`/api/harness/sessions/${encodeURIComponent(sessionId)}/approval`, {
    method: "POST",
    body: JSON.stringify(action),
  });
}

export async function mutateHarnessSchedule(action) {
  return gwRequest("/api/harness/schedules", {
    method: "POST",
    body: JSON.stringify(action),
  });
}

export async function mutateHarnessJob(sessionId, action) {
  return gwRequest(`/api/harness/sessions/${encodeURIComponent(sessionId)}/jobs`, {
    method: "POST",
    body: JSON.stringify(action),
  });
}

export async function getHarnessPromptAssembly() {
  return gwRequest("/api/harness/prompt/assembly");
}

export async function listHarnessTools() {
  return gwRequest("/api/harness/tools");
}

export async function getHarnessSandboxPolicy() {
  return gwRequest("/api/harness/sandbox/policy");
}

export async function getHarnessPermissionPresets(sessionId) {
  return gwRequest(`/api/harness/sessions/${encodeURIComponent(sessionId)}/permissions`);
}

export async function setHarnessPermissionPreset(sessionId, preset) {
  return gwRequest(`/api/harness/sessions/${encodeURIComponent(sessionId)}/permissions`, {
    method: "POST",
    body: JSON.stringify({ preset }),
  });
}

export async function getHarnessSessionTitle(sessionId) {
  return gwRequest(`/api/harness/sessions/${encodeURIComponent(sessionId)}/title`);
}

export async function renameHarnessSessionTitle(sessionId, title) {
  return gwRequest(`/api/harness/sessions/${encodeURIComponent(sessionId)}/title`, {
    method: "POST",
    body: JSON.stringify({ title }),
  });
}

export async function getHarnessSessionWorktree(sessionId) {
  return gwRequest(`/api/harness/sessions/${encodeURIComponent(sessionId)}/worktree`);
}

export async function getHarnessSessionCwd(sessionId) {
  return gwRequest(`/api/harness/sessions/${encodeURIComponent(sessionId)}/cwd`);
}

export async function setHarnessSessionCwd(sessionId, path, host) {
  const payload = host === undefined ? { path } : { path, host };
  return gwRequest(`/api/harness/sessions/${encodeURIComponent(sessionId)}/cwd`, {
    method: "POST",
    body: JSON.stringify(payload),
  });
}

export async function listHarnessSessionReferences(sessionId, q = "") {
  const qs = q ? `?q=${encodeURIComponent(q)}` : "";
  return gwRequest(`/api/harness/sessions/${encodeURIComponent(sessionId)}/references${qs}`);
}

export async function validateHarnessWebhook(payload) {
  return gwRequest("/api/harness/webhooks/validate", {
    method: "POST",
    body: JSON.stringify(payload),
  });
}

export async function getHarnessSessionTodos(sessionId) {
  return gwRequest(`/api/harness/sessions/${encodeURIComponent(sessionId)}/todos`);
}

export async function replaceHarnessSessionTodos(sessionId, todos) {
  return gwRequest(`/api/harness/sessions/${encodeURIComponent(sessionId)}/todos`, {
    method: "POST",
    body: JSON.stringify({ todos }),
  });
}

export async function listHarnessExecHosts() {
  return gwRequest("/api/harness/exec-hosts");
}

export async function getHarnessSessionQuestions(sessionId) {
  return gwRequest(`/api/harness/sessions/${encodeURIComponent(sessionId)}/questions`);
}

export async function getHarnessSessionProjections(sessionId) {
  return gwRequest(`/api/harness/sessions/${encodeURIComponent(sessionId)}/projections`);
}

export async function queryHarnessSessionEvents(sessionId, query = "") {
  const qs = query ? `?${query.replace(/^\?/, "")}` : "";
  return gwRequest(`/api/harness/sessions/${encodeURIComponent(sessionId)}/query/events${qs}`);
}

export async function getHarnessSessionTelemetryLedger(sessionId) {
  return gwRequest(`/api/harness/sessions/${encodeURIComponent(sessionId)}/telemetry/ledger`);
}

export async function resolveHarnessShellSpec(request) {
  return gwRequest("/api/harness/shell/resolve", {
    method: "POST",
    body: JSON.stringify(request),
  });
}

export async function previewHarnessFsEdit(payload) {
  return gwRequest("/api/harness/fs/edit/preview", {
    method: "POST",
    body: JSON.stringify(payload),
  });
}

export async function getHarnessScopesInfo() {
  return gwRequest("/api/harness/scopes");
}

export async function searchHarnessSessionFields(sessionId, q, limit = 20) {
  const qs = `q=${encodeURIComponent(q)}&limit=${encodeURIComponent(String(limit))}`;
  return gwRequest(`/api/harness/sessions/${encodeURIComponent(sessionId)}/search/fields?${qs}`);
}

export async function listHarnessSidebarTabs() {
  return gwRequest("/api/harness/sidebar/tabs");
}

export async function assembleHarnessStream(chunks) {
  return gwRequest("/api/harness/stream/assemble", {
    method: "POST",
    body: JSON.stringify({ chunks }),
  });
}

export async function getHarnessClientBootGraph() {
  return gwRequest("/api/harness/client/boot-graph");
}

export async function listHarnessClientResources() {
  return gwRequest("/api/harness/client/resources");
}

export async function listHarnessExtensions() {
  return gwRequest("/api/harness/extensions");
}

export function harnessEventsUrl() {
  return "/api/harness/events";
}
