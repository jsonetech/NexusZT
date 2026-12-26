// SPDX-License-Identifier: Apache-2.0
/**
 * Pure, runtime-agnostic core for the NexusZT global attestation counter.
 *
 * Uses only standard WebCrypto (`crypto.subtle`) so the exact same code runs
 * inside Cloudflare Workers and in Node.js tests with zero npm dependencies.
 */

export const COUNTER_MESSAGE_PREFIX = "nexus-zt.counter/v1";
export const DEFAULT_MAX_SKEW_SECS = 300;
export const MAX_REPORT_BODY_BYTES = 4096;
export const MAX_ADMIN_BODY_BYTES = 4096;
export const MAX_TREE_SIZE = Number.MAX_SAFE_INTEGER;
export const MAX_BADGE_LABEL_LEN = 48;

export const LOG_ID_HASH_RE = /^[0-9a-f]{64}$/;
export const APP_TAG_RE = /^[a-z0-9][a-z0-9_-]{0,31}$/;
export const BASE64_STD_RE = /^(?:[A-Za-z0-9+/]{4})*(?:[A-Za-z0-9+/]{2}==|[A-Za-z0-9+/]{3}=)?$/;

export type AuthMode = "allowlist" | "open_signed";

export interface InstanceRecord {
  logIdHash: string;
  pubkeyB64: string;
  appTag: string;
  env: "production";
  treeSize: number;
  lastTimestamp: number;
  registeredAt: number;
  updatedAt: number;
}

export interface CounterSnapshot {
  total: number;
  instances: number;
  byApp: Record<string, number>;
  updatedAt: number;
  authMode: AuthMode;
  version: 1;
}

export interface RegisterRequest {
  log_id_hash: string;
  pubkey_b64: string;
  app_tag: string;
  env: string;
}

export interface ReportRequest {
  log_id_hash: string;
  pubkey_b64?: string;
  tree_size: number;
  timestamp: number;
  app_tag: string;
  env: string;
  signature_b64: string;
}

export interface CounterStore {
  getInstance(logIdHash: string): InstanceRecord | null;
  upsertInstance(record: InstanceRecord): void;
  deleteInstance(logIdHash: string): boolean;
  updateProgress(logIdHash: string, treeSize: number, lastTimestamp: number, updatedAt: number): void;
  listInstances(): InstanceRecord[];
}

export interface ValidationError {
  ok: false;
  status: number;
  code: string;
  error: string;
}

export type ValidationResult<T> = { ok: true; value: T } | ValidationError;

export interface ReportResult {
  ok: true;
  accepted: boolean;
  reason?: "non_monotonic";
  delta: number;
  snapshot: CounterSnapshot;
}

/**
 * Exact canonical message signed by NexusZT instances and verified here.
 *
 * Binding `app_tag` into the signed payload prevents an intermediary from
 * relabeling one project's attestations under another project's tag.
 */
export function canonicalCounterMessage(
  logIdHash: string,
  treeSize: number,
  timestamp: number,
  appTag: string,
): string {
  return `${COUNTER_MESSAGE_PREFIX}\n${logIdHash}\n${treeSize}\n${timestamp}\n${appTag}`;
}

export function isAuthMode(value: string | undefined): value is AuthMode {
  return value === "allowlist" || value === "open_signed";
}

export function parseAuthMode(value: string | undefined): AuthMode {
  return value === "open_signed" ? "open_signed" : "allowlist";
}

export function parseMaxSkewSecs(value: string | undefined): number {
  if (!value) return DEFAULT_MAX_SKEW_SECS;
  const parsed = Number.parseInt(value, 10);
  if (!Number.isFinite(parsed) || parsed < 10 || parsed > 86_400) {
    return DEFAULT_MAX_SKEW_SECS;
  }
  return parsed;
}

/**
 * Strict RFC 4648 standard Base64 decoder (padding required, whitespace rejected).
 */
export function decodeStrictBase64(input: string, expectedLength?: number): Uint8Array | null {
  if (input.length === 0 || !BASE64_STD_RE.test(input)) {
    return null;
  }
  let binary: string;
  try {
    binary = atob(input);
  } catch {
    return null;
  }
  if (expectedLength !== undefined && binary.length !== expectedLength) {
    return null;
  }
  const bytes = new Uint8Array(binary.length);
  for (let i = 0; i < binary.length; i += 1) {
    bytes[i] = binary.charCodeAt(i);
  }
  return bytes;
}

export function bytesToHex(bytes: Uint8Array): string {
  let out = "";
  for (let i = 0; i < bytes.length; i += 1) {
    out += (bytes[i] ?? 0).toString(16).padStart(2, "0");
  }
  return out;
}

/**
 * Computes the anonymous instance identifier: `SHA-256(salt || 0x0A || pubkey)`.
 */
export async function computeLogIdHash(salt: string, pubkeyBytes: Uint8Array): Promise<string> {
  const encoder = new TextEncoder();
  const saltBytes = encoder.encode(salt);
  const input = new Uint8Array(saltBytes.length + 1 + pubkeyBytes.length);
  input.set(saltBytes, 0);
  input[saltBytes.length] = 0x0a;
  input.set(pubkeyBytes, saltBytes.length + 1);
  const digest = await crypto.subtle.digest("SHA-256", input);
  return bytesToHex(new Uint8Array(digest));
}

/**
 * Constant-time token comparison using SHA-256 digests so length and byte
 * differences never leak through early returns.
 */
export async function timingSafeTokenEqual(provided: string, expected: string): Promise<boolean> {
  if (!expected) return false;
  const encoder = new TextEncoder();
  const [a, b] = await Promise.all([
    crypto.subtle.digest("SHA-256", encoder.encode(provided)),
    crypto.subtle.digest("SHA-256", encoder.encode(expected)),
  ]);
  const bytesA = new Uint8Array(a);
  const bytesB = new Uint8Array(b);
  let diff = provided.length ^ expected.length;
  for (let i = 0; i < bytesA.length; i += 1) {
    diff |= (bytesA[i] ?? 0) ^ (bytesB[i] ?? 0);
  }
  return diff === 0;
}

/**
 * Verifies a raw 64-byte Ed25519 signature using a raw 32-byte public key via WebCrypto.
 */
export async function verifyEd25519Signature(
  pubkeyBytes: Uint8Array,
  message: string,
  signatureBytes: Uint8Array,
): Promise<boolean> {
  if (pubkeyBytes.length !== 32 || signatureBytes.length !== 64) {
    return false;
  }
  try {
    const key = await crypto.subtle.importKey(
      "raw",
      pubkeyBytes,
      { name: "Ed25519" },
      false,
      ["verify"],
    );
    const data = new TextEncoder().encode(message);
    return await crypto.subtle.verify("Ed25519", key, signatureBytes, data);
  } catch {
    return false;
  }
}

function isPlainObject(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

export function validateRegisterPayload(raw: unknown): ValidationResult<RegisterRequest> {
  if (!isPlainObject(raw)) {
    return { ok: false, status: 400, code: "invalid_json", error: "Expected a JSON object." };
  }
  const logIdHash = raw.log_id_hash;
  const pubkeyB64 = raw.pubkey_b64;
  const appTag = raw.app_tag ?? "other";
  const env = raw.env ?? "production";

  if (typeof logIdHash !== "string" || !LOG_ID_HASH_RE.test(logIdHash)) {
    return {
      ok: false,
      status: 400,
      code: "invalid_log_id_hash",
      error: "log_id_hash must be 64 lowercase hex characters.",
    };
  }
  if (typeof pubkeyB64 !== "string" || decodeStrictBase64(pubkeyB64, 32) === null) {
    return {
      ok: false,
      status: 400,
      code: "invalid_pubkey",
      error: "pubkey_b64 must be a strict Base64-encoded 32-byte Ed25519 public key.",
    };
  }
  if (typeof appTag !== "string" || !APP_TAG_RE.test(appTag)) {
    return {
      ok: false,
      status: 400,
      code: "invalid_app_tag",
      error: "app_tag must match [a-z0-9][a-z0-9_-]{0,31}.",
    };
  }
  if (env !== "production") {
    return {
      ok: false,
      status: 400,
      code: "non_production_env",
      error: "Only production instances may be registered in the global counter.",
    };
  }

  return {
    ok: true,
    value: {
      log_id_hash: logIdHash,
      pubkey_b64: pubkeyB64,
      app_tag: appTag,
      env: "production",
    },
  };
}

export function validateReportPayload(raw: unknown): ValidationResult<ReportRequest> {
  if (!isPlainObject(raw)) {
    return { ok: false, status: 400, code: "invalid_json", error: "Expected a JSON object." };
  }
  const logIdHash = raw.log_id_hash;
  const pubkeyB64 = raw.pubkey_b64;
  const treeSize = raw.tree_size;
  const timestamp = raw.timestamp;
  const appTag = raw.app_tag ?? "other";
  const env = raw.env;
  const signatureB64 = raw.signature_b64;

  if (typeof logIdHash !== "string" || !LOG_ID_HASH_RE.test(logIdHash)) {
    return {
      ok: false,
      status: 400,
      code: "invalid_log_id_hash",
      error: "log_id_hash must be 64 lowercase hex characters.",
    };
  }
  if (pubkeyB64 !== undefined && (typeof pubkeyB64 !== "string" || decodeStrictBase64(pubkeyB64, 32) === null)) {
    return {
      ok: false,
      status: 400,
      code: "invalid_pubkey",
      error: "pubkey_b64 must be a strict Base64-encoded 32-byte Ed25519 public key.",
    };
  }
  if (typeof treeSize !== "number" || !Number.isInteger(treeSize) || treeSize < 0 || treeSize > MAX_TREE_SIZE) {
    return {
      ok: false,
      status: 400,
      code: "invalid_tree_size",
      error: "tree_size must be a non-negative safe integer.",
    };
  }
  if (typeof timestamp !== "number" || !Number.isInteger(timestamp) || timestamp <= 0) {
    return {
      ok: false,
      status: 400,
      code: "invalid_timestamp",
      error: "timestamp must be a positive Unix epoch integer in seconds.",
    };
  }
  if (typeof appTag !== "string" || !APP_TAG_RE.test(appTag)) {
    return {
      ok: false,
      status: 400,
      code: "invalid_app_tag",
      error: "app_tag must match [a-z0-9][a-z0-9_-]{0,31}.",
    };
  }
  if (env !== "production") {
    return {
      ok: false,
      status: 400,
      code: "non_production_env",
      error: "Only production reports are accepted by the global attestation counter.",
    };
  }
  if (typeof signatureB64 !== "string" || decodeStrictBase64(signatureB64, 64) === null) {
    return {
      ok: false,
      status: 400,
      code: "invalid_signature",
      error: "signature_b64 must be a strict Base64-encoded 64-byte Ed25519 signature.",
    };
  }

  return {
    ok: true,
    value: {
      log_id_hash: logIdHash,
      pubkey_b64: pubkeyB64,
      tree_size: treeSize,
      timestamp,
      app_tag: appTag,
      env: "production",
      signature_b64: signatureB64,
    },
  };
}

/**
 * Computes the privacy-preserving public aggregate snapshot.
 * Never includes `logIdHash`, `pubkeyB64`, or any instance-identifying detail.
 */
export function buildSnapshot(store: CounterStore, authMode: AuthMode): CounterSnapshot {
  const rows = store.listInstances();
  let total = 0;
  let updatedAt = 0;
  const byApp: Record<string, number> = {};

  for (const row of rows) {
    total += row.treeSize;
    byApp[row.appTag] = (byApp[row.appTag] ?? 0) + row.treeSize;
    if (row.updatedAt > updatedAt) {
      updatedAt = row.updatedAt;
    }
  }

  return {
    total,
    instances: rows.length,
    byApp,
    updatedAt,
    authMode,
    version: 1,
  };
}

/**
 * Verifies and applies one signed attestation count report.
 */
export async function processReport(
  store: CounterStore,
  rawPayload: unknown,
  options: { authMode: AuthMode; nowSecs: number; maxSkewSecs?: number },
): Promise<ReportResult | ValidationError> {
  const validated = validateReportPayload(rawPayload);
  if (!validated.ok) return validated;

  const report = validated.value;
  const maxSkewSecs = options.maxSkewSecs ?? DEFAULT_MAX_SKEW_SECS;
  if (Math.abs(options.nowSecs - report.timestamp) > maxSkewSecs) {
    return {
      ok: false,
      status: 400,
      code: "timestamp_out_of_range",
      error: `timestamp skew exceeds allowed window of ${maxSkewSecs}s.`,
    };
  }

  const existing = store.getInstance(report.log_id_hash);
  let pubkeyB64: string;

  if (options.authMode === "allowlist") {
    if (!existing) {
      return {
        ok: false,
        status: 403,
        code: "instance_not_registered",
        error: "Instance is not registered in the production allowlist.",
      };
    }
    if (report.pubkey_b64 !== undefined && report.pubkey_b64 !== existing.pubkeyB64) {
      return {
        ok: false,
        status: 401,
        code: "pubkey_mismatch",
        error: "Reported public key does not match the registered key.",
      };
    }
    if (report.app_tag !== existing.appTag) {
      return {
        ok: false,
        status: 403,
        code: "app_tag_mismatch",
        error: "Reported app_tag does not match the registered tag.",
      };
    }
    pubkeyB64 = existing.pubkeyB64;
  } else {
    if (existing) {
      if (report.pubkey_b64 !== undefined && report.pubkey_b64 !== existing.pubkeyB64) {
        return {
          ok: false,
          status: 401,
          code: "pubkey_mismatch",
          error: "Public key cannot change for an existing log_id_hash.",
        };
      }
      if (report.app_tag !== existing.appTag) {
        return {
          ok: false,
          status: 403,
          code: "app_tag_mismatch",
          error: "app_tag cannot change for an existing log_id_hash.",
        };
      }
      pubkeyB64 = existing.pubkeyB64;
    } else if (report.pubkey_b64) {
      pubkeyB64 = report.pubkey_b64;
    } else {
      return {
        ok: false,
        status: 400,
        code: "missing_pubkey",
        error: "pubkey_b64 is required on first report in open_signed mode.",
      };
    }
  }

  const pubkeyBytes = decodeStrictBase64(pubkeyB64, 32);
  const sigBytes = decodeStrictBase64(report.signature_b64, 64);
  if (!pubkeyBytes || !sigBytes) {
    return {
      ok: false,
      status: 400,
      code: "invalid_encoding",
      error: "Invalid Base64 key or signature encoding.",
    };
  }

  const message = canonicalCounterMessage(
    report.log_id_hash,
    report.tree_size,
    report.timestamp,
    report.app_tag,
  );
  const valid = await verifyEd25519Signature(pubkeyBytes, message, sigBytes);
  if (!valid) {
    return {
      ok: false,
      status: 401,
      code: "invalid_signature",
      error: "Ed25519 signature verification failed.",
    };
  }

  if (existing && report.tree_size <= existing.treeSize) {
    return {
      ok: true,
      accepted: false,
      reason: "non_monotonic",
      delta: 0,
      snapshot: buildSnapshot(store, options.authMode),
    };
  }

  const prevSize = existing?.treeSize ?? 0;
  const delta = report.tree_size - prevSize;

  if (!existing) {
    store.upsertInstance({
      logIdHash: report.log_id_hash,
      pubkeyB64,
      appTag: report.app_tag,
      env: "production",
      treeSize: report.tree_size,
      lastTimestamp: report.timestamp,
      registeredAt: options.nowSecs,
      updatedAt: options.nowSecs,
    });
  } else {
    store.updateProgress(report.log_id_hash, report.tree_size, report.timestamp, options.nowSecs);
  }

  return {
    ok: true,
    accepted: true,
    delta,
    snapshot: buildSnapshot(store, options.authMode),
  };
}

export function escapeXml(value: string): string {
  return value
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;")
    .replaceAll("'", "&#39;");
}

export function formatCount(value: number): string {
  const safe = Number.isFinite(value) && value >= 0 ? Math.floor(value) : 0;
  return safe.toLocaleString("en-US");
}

function estimateTextWidth(text: string): number {
  return Math.max(16, Math.round(text.length * 6.5) + 12);
}

/**
 * Renders a crisp, flat Shields-style SVG badge.
 * Honest by default: zero verified attestations renders literally `0`.
 */
export function renderBadgeSvg(options: {
  label: string;
  count: number;
  color?: string;
}): string {
  const label = options.label.trim().slice(0, MAX_BADGE_LABEL_LEN) || "NexusZT attestations";
  const value = formatCount(options.count);
  const color = options.color ?? (options.count > 0 ? "#0f766e" : "#475569");
  const labelWidth = estimateTextWidth(label);
  const valueWidth = estimateTextWidth(value);
  const totalWidth = labelWidth + valueWidth;
  const labelX = Math.round((labelWidth / 2) * 10);
  const valueX = Math.round((labelWidth + valueWidth / 2) * 10);
  const labelText = escapeXml(label);
  const valueText = escapeXml(value);
  const aria = escapeXml(`${label}: ${value}`);

  return `<svg xmlns="http://www.w3.org/2000/svg" width="${totalWidth}" height="20" role="img" aria-label="${aria}">
  <title>${aria}</title>
  <linearGradient id="s" x2="0" y2="100%">
    <stop offset="0" stop-color="#bbb" stop-opacity=".1"/>
    <stop offset="1" stop-opacity=".1"/>
  </linearGradient>
  <clipPath id="r">
    <rect width="${totalWidth}" height="20" rx="3" fill="#fff"/>
  </clipPath>
  <g clip-path="url(#r)">
    <rect width="${labelWidth}" height="20" fill="#1e293b"/>
    <rect x="${labelWidth}" width="${valueWidth}" height="20" fill="${escapeXml(color)}"/>
    <rect width="${totalWidth}" height="20" fill="url(#s)"/>
  </g>
  <g fill="#fff" text-anchor="middle" font-family="Verdana,Geneva,DejaVu Sans,sans-serif" text-rendering="geometricPrecision" font-size="110">
    <text aria-hidden="true" x="${labelX}" y="150" fill="#010101" fill-opacity=".3" transform="scale(.1)">${labelText}</text>
    <text x="${labelX}" y="140" transform="scale(.1)">${labelText}</text>
    <text aria-hidden="true" x="${valueX}" y="150" fill="#010101" fill-opacity=".3" transform="scale(.1)">${valueText}</text>
    <text x="${valueX}" y="140" transform="scale(.1)">${valueText}</text>
  </g>
</svg>`;
}

/**
 * Reads a request body as UTF-8 while enforcing a strict byte limit.
 */
export async function readLimitedJson(
  request: Request,
  maxBytes: number,
): Promise<ValidationResult<unknown>> {
  const contentLength = request.headers.get("content-length");
  if (contentLength !== null) {
    const parsed = Number.parseInt(contentLength, 10);
    if (Number.isFinite(parsed) && parsed > maxBytes) {
      return {
        ok: false,
        status: 413,
        code: "payload_too_large",
        error: `Request body exceeds ${maxBytes} bytes.`,
      };
    }
  }
  const reader = request.body?.getReader();
  if (!reader) {
    return { ok: false, status: 400, code: "empty_body", error: "Request body is required." };
  }
  const chunks: Uint8Array[] = [];
  let total = 0;
  try {
    while (true) {
      const { done, value } = await reader.read();
      if (done) break;
      total += value.byteLength;
      if (total > maxBytes) {
        await reader.cancel();
        return {
          ok: false,
          status: 413,
          code: "payload_too_large",
          error: `Request body exceeds ${maxBytes} bytes.`,
        };
      }
      chunks.push(value);
    }
  } catch {
    return { ok: false, status: 400, code: "read_error", error: "Failed to read request body." };
  }
  const combined = new Uint8Array(total);
  let offset = 0;
  for (const chunk of chunks) {
    combined.set(chunk, offset);
    offset += chunk.byteLength;
  }
  try {
    return { ok: true, value: JSON.parse(new TextDecoder().decode(combined)) };
  } catch {
    return { ok: false, status: 400, code: "invalid_json", error: "Invalid JSON payload." };
  }
}
