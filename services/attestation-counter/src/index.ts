// SPDX-License-Identifier: Apache-2.0
import { DurableObject } from "cloudflare:workers";
import {
  APP_TAG_RE,
  buildSnapshot,
  LOG_ID_HASH_RE,
  MAX_ADMIN_BODY_BYTES,
  MAX_REPORT_BODY_BYTES,
  parseAuthMode,
  parseMaxSkewSecs,
  processReport,
  readLimitedJson,
  renderBadgeSvg,
  timingSafeTokenEqual,
  validateRegisterPayload,
  type CounterSnapshot,
  type CounterStore,
  type InstanceRecord,
} from "./core";

export interface Env {
  COUNTER_DO: DurableObjectNamespace<AttestationCounterDO>;
  AUTH_MODE?: string;
  MAX_SKEW_SECS?: string;
  ADMIN_TOKEN?: string;
}

const DO_NAME = "global-production-counter-v1";

interface SqlRow {
  log_id_hash: string;
  pubkey_b64: string;
  app_tag: string;
  env: string;
  tree_size: number;
  last_timestamp: number;
  registered_at: number;
  updated_at: number;
}

function rowToRecord(row: SqlRow): InstanceRecord {
  return {
    logIdHash: row.log_id_hash,
    pubkeyB64: row.pubkey_b64,
    appTag: row.app_tag,
    env: "production",
    treeSize: row.tree_size,
    lastTimestamp: row.last_timestamp,
    registeredAt: row.registered_at,
    updatedAt: row.updated_at,
  };
}

function jsonResponse(body: unknown, status = 200, extraHeaders?: Record<string, string>): Response {
  return new Response(JSON.stringify(body), {
    status,
    headers: {
      "content-type": "application/json; charset=utf-8",
      "x-content-type-options": "nosniff",
      ...extraHeaders,
    },
  });
}

function publicCorsHeaders(): Record<string, string> {
  return {
    "access-control-allow-origin": "*",
    "access-control-allow-methods": "GET, OPTIONS",
    "cache-control": "no-store",
  };
}

function extractBearer(request: Request): string | null {
  const header = request.headers.get("authorization");
  if (!header) return null;
  const prefix = "Bearer ";
  if (!header.startsWith(prefix)) return null;
  const token = header.slice(prefix.length).trim();
  return token.length > 0 ? token : null;
}

async function authorizeAdmin(request: Request, env: Env): Promise<Response | null> {
  const expected = env.ADMIN_TOKEN?.trim();
  if (!expected) {
    return jsonResponse(
      { ok: false, code: "admin_disabled", error: "ADMIN_TOKEN secret is not configured." },
      503,
    );
  }
  const provided = extractBearer(request);
  if (!provided || !(await timingSafeTokenEqual(provided, expected))) {
    return jsonResponse({ ok: false, code: "unauthorized", error: "Invalid admin token." }, 401);
  }
  return null;
}

/**
 * Single-writer SQLite Durable Object coordinating the global attestation count.
 *
 * All writes are persisted synchronously to DO SQLite before broadcasting to
 * connected WebSocket (hibernatable) and SSE listeners.
 */
export class AttestationCounterDO extends DurableObject<Env> {
  private readonly sseClients = new Set<ReadableStreamDefaultController<Uint8Array>>();
  private readonly encoder = new TextEncoder();

  constructor(ctx: DurableObjectState, env: Env) {
    super(ctx, env);
    ctx.blockConcurrencyWhile(async () => {
      this.ctx.storage.sql.exec(`
        CREATE TABLE IF NOT EXISTS instances (
          log_id_hash TEXT PRIMARY KEY,
          pubkey_b64 TEXT NOT NULL,
          app_tag TEXT NOT NULL,
          env TEXT NOT NULL CHECK (env = 'production'),
          tree_size INTEGER NOT NULL DEFAULT 0 CHECK (tree_size >= 0),
          last_timestamp INTEGER NOT NULL DEFAULT 0,
          registered_at INTEGER NOT NULL,
          updated_at INTEGER NOT NULL
        )
      `);
    });
  }

  private store(): CounterStore {
    const sql = this.ctx.storage.sql;
    return {
      getInstance(logIdHash: string): InstanceRecord | null {
        const rows = sql
          .exec<SqlRow>("SELECT * FROM instances WHERE log_id_hash = ?", logIdHash)
          .toArray();
        return rows[0] ? rowToRecord(rows[0]) : null;
      },
      upsertInstance(record: InstanceRecord): void {
        sql.exec(
          `INSERT INTO instances (
            log_id_hash, pubkey_b64, app_tag, env, tree_size, last_timestamp, registered_at, updated_at
          ) VALUES (?, ?, ?, ?, ?, ?, ?, ?)
          ON CONFLICT(log_id_hash) DO UPDATE SET
            pubkey_b64 = excluded.pubkey_b64,
            app_tag = excluded.app_tag,
            env = excluded.env,
            updated_at = excluded.updated_at`,
          record.logIdHash,
          record.pubkeyB64,
          record.appTag,
          record.env,
          record.treeSize,
          record.lastTimestamp,
          record.registeredAt,
          record.updatedAt,
        );
      },
      deleteInstance(logIdHash: string): boolean {
        const existing = sql
          .exec<{ log_id_hash: string }>(
            "SELECT log_id_hash FROM instances WHERE log_id_hash = ?",
            logIdHash,
          )
          .toArray();
        if (existing.length === 0) return false;
        sql.exec("DELETE FROM instances WHERE log_id_hash = ?", logIdHash);
        return true;
      },
      updateProgress(logIdHash: string, treeSize: number, lastTimestamp: number, updatedAt: number): void {
        sql.exec(
          "UPDATE instances SET tree_size = ?, last_timestamp = ?, updated_at = ? WHERE log_id_hash = ? AND tree_size < ?",
          treeSize,
          lastTimestamp,
          updatedAt,
          logIdHash,
          treeSize,
        );
      },
      listInstances(): InstanceRecord[] {
        return sql
          .exec<SqlRow>("SELECT * FROM instances ORDER BY registered_at ASC")
          .toArray()
          .map(rowToRecord);
      },
    };
  }

  private authMode() {
    return parseAuthMode(this.env.AUTH_MODE);
  }

  private maxSkewSecs() {
    return parseMaxSkewSecs(this.env.MAX_SKEW_SECS);
  }

  private broadcast(snapshot: CounterSnapshot): void {
    const payload = JSON.stringify(snapshot);
    for (const ws of this.ctx.getWebSockets()) {
      try {
        ws.send(payload);
      } catch {
        try {
          ws.close(1011, "send failed");
        } catch {
          // Socket already closed.
        }
      }
    }
    const frame = this.encoder.encode(`event: counter\ndata: ${payload}\n\n`);
    for (const controller of this.sseClients) {
      try {
        controller.enqueue(frame);
      } catch {
        this.sseClients.delete(controller);
      }
    }
  }

  async getSnapshot(): Promise<CounterSnapshot> {
    return buildSnapshot(this.store(), this.authMode());
  }

  async registerInstance(raw: unknown): Promise<{ status: number; body: unknown }> {
    const validated = validateRegisterPayload(raw);
    if (!validated.ok) {
      return { status: validated.status, body: validated };
    }
    const req = validated.value;
    const now = Math.floor(Date.now() / 1000);
    const store = this.store();
    const existing = store.getInstance(req.log_id_hash);
    store.upsertInstance({
      logIdHash: req.log_id_hash,
      pubkeyB64: req.pubkey_b64,
      appTag: req.app_tag,
      env: "production",
      treeSize: existing?.treeSize ?? 0,
      lastTimestamp: existing?.lastTimestamp ?? 0,
      registeredAt: existing?.registeredAt ?? now,
      updatedAt: now,
    });
    const snapshot = buildSnapshot(store, this.authMode());
    if (!existing) {
      this.broadcast(snapshot);
    }
    return {
      status: existing ? 200 : 201,
      body: {
        ok: true,
        log_id_hash: req.log_id_hash,
        app_tag: req.app_tag,
        updated: Boolean(existing),
        snapshot,
      },
    };
  }

  async revokeInstance(logIdHash: string): Promise<{ status: number; body: unknown }> {
    const deleted = this.store().deleteInstance(logIdHash);
    if (!deleted) {
      return { status: 404, body: { ok: false, code: "not_found", error: "Instance not found." } };
    }
    const snapshot = buildSnapshot(this.store(), this.authMode());
    this.broadcast(snapshot);
    return { status: 200, body: { ok: true, revoked: logIdHash, snapshot } };
  }

  async listAdminInstances(): Promise<
    Array<{
      log_id_hash: string;
      app_tag: string;
      tree_size: number;
      registered_at: number;
      updated_at: number;
    }>
  > {
    return this.store()
      .listInstances()
      .map((row) => ({
        log_id_hash: row.logIdHash,
        app_tag: row.appTag,
        tree_size: row.treeSize,
        registered_at: row.registeredAt,
        updated_at: row.updatedAt,
      }));
  }

  async submitReport(raw: unknown): Promise<{ status: number; body: unknown }> {
    const nowSecs = Math.floor(Date.now() / 1000);
    const result = await processReport(this.store(), raw, {
      authMode: this.authMode(),
      nowSecs,
      maxSkewSecs: this.maxSkewSecs(),
    });
    if (!result.ok) {
      return { status: result.status, body: result };
    }
    if (result.accepted) {
      this.broadcast(result.snapshot);
    }
    return { status: 200, body: result };
  }

  override async fetch(request: Request): Promise<Response> {
    const url = new URL(request.url);

    if (url.pathname === "/v1/counter/ws") {
      if (request.headers.get("upgrade")?.toLowerCase() !== "websocket") {
        return jsonResponse(
          { ok: false, code: "upgrade_required", error: "Expected WebSocket upgrade." },
          426,
        );
      }
      const pair = new WebSocketPair();
      const client = pair[0];
      const server = pair[1];
      this.ctx.acceptWebSocket(server);
      server.send(JSON.stringify(buildSnapshot(this.store(), this.authMode())));
      return new Response(null, { status: 101, webSocket: client });
    }

    if (url.pathname === "/v1/counter/stream") {
      const snapshot = buildSnapshot(this.store(), this.authMode());
      const clients = this.sseClients;
      const encoder = this.encoder;
      let activeController: ReadableStreamDefaultController<Uint8Array> | null = null;
      const stream = new ReadableStream<Uint8Array>({
        start(controller) {
          activeController = controller;
          clients.add(controller);
          controller.enqueue(encoder.encode(`event: counter\ndata: ${JSON.stringify(snapshot)}\n\n`));
        },
        cancel() {
          if (activeController) {
            clients.delete(activeController);
          }
        },
      });
      return new Response(stream, {
        headers: {
          "content-type": "text/event-stream; charset=utf-8",
          "cache-control": "no-cache, no-transform",
          connection: "keep-alive",
          "access-control-allow-origin": "*",
          "x-content-type-options": "nosniff",
        },
      });
    }

    return jsonResponse({ ok: false, code: "not_found", error: "Not found." }, 404);
  }

  override async webSocketMessage(_ws: WebSocket, _message: string | ArrayBuffer): Promise<void> {
    // Read-only stream: clients cannot push counter updates over WebSocket.
  }

  override async webSocketClose(ws: WebSocket, code: number, reason: string): Promise<void> {
    ws.close(code, reason);
  }
}

export default {
  async fetch(request: Request, env: Env): Promise<Response> {
    const url = new URL(request.url);
    const { pathname } = url;

    if (request.method === "OPTIONS" && pathname.startsWith("/v1/counter")) {
      return new Response(null, { status: 204, headers: publicCorsHeaders() });
    }

    if (request.method === "GET" && pathname === "/health") {
      return jsonResponse({ ok: true, service: "nexus-zt-attestation-counter" });
    }

    const stub = env.COUNTER_DO.getByName(DO_NAME);

    if (request.method === "GET" && pathname === "/v1/counter") {
      const snapshot = await stub.getSnapshot();
      const appFilter = url.searchParams.get("app");
      if (appFilter) {
        if (!APP_TAG_RE.test(appFilter)) {
          return jsonResponse(
            { ok: false, code: "invalid_app_tag", error: "Invalid app filter." },
            400,
            publicCorsHeaders(),
          );
        }
        return jsonResponse(
          {
            ...snapshot,
            app: appFilter,
            appTotal: snapshot.byApp[appFilter] ?? 0,
          },
          200,
          publicCorsHeaders(),
        );
      }
      return jsonResponse(snapshot, 200, publicCorsHeaders());
    }

    if (request.method === "GET" && pathname === "/v1/counter/badge.svg") {
      const snapshot = await stub.getSnapshot();
      const appFilter = url.searchParams.get("app");
      if (appFilter && !APP_TAG_RE.test(appFilter)) {
        return jsonResponse({ ok: false, code: "invalid_app_tag", error: "Invalid app filter." }, 400);
      }
      const count = appFilter ? (snapshot.byApp[appFilter] ?? 0) : snapshot.total;
      const defaultLabel = appFilter ? `${appFilter} attestations` : "NexusZT attestations";
      const label = url.searchParams.get("label") ?? defaultLabel;
      const svg = renderBadgeSvg({ label, count });
      const etag = `"nexus-counter-${appFilter ?? "all"}-${count}"`;
      if (request.headers.get("if-none-match") === etag) {
        return new Response(null, {
          status: 304,
          headers: {
            etag,
            "cache-control": "public, max-age=30, s-maxage=30",
          },
        });
      }
      return new Response(svg, {
        status: 200,
        headers: {
          "content-type": "image/svg+xml; charset=utf-8",
          "cache-control": "public, max-age=30, s-maxage=30",
          etag,
          "access-control-allow-origin": "*",
          "x-content-type-options": "nosniff",
        },
      });
    }

    if (request.method === "GET" && (pathname === "/v1/counter/stream" || pathname === "/v1/counter/ws")) {
      return stub.fetch(request);
    }

    if (request.method === "POST" && pathname === "/v1/counter/report") {
      const parsed = await readLimitedJson(request, MAX_REPORT_BODY_BYTES);
      if (!parsed.ok) {
        return jsonResponse(parsed, parsed.status);
      }
      const result = await stub.submitReport(parsed.value);
      return jsonResponse(result.body, result.status);
    }

    if (pathname === "/v1/admin/instances" && request.method === "POST") {
      const authError = await authorizeAdmin(request, env);
      if (authError) return authError;
      const parsed = await readLimitedJson(request, MAX_ADMIN_BODY_BYTES);
      if (!parsed.ok) {
        return jsonResponse(parsed, parsed.status);
      }
      const result = await stub.registerInstance(parsed.value);
      return jsonResponse(result.body, result.status);
    }

    if (pathname === "/v1/admin/instances" && request.method === "GET") {
      const authError = await authorizeAdmin(request, env);
      if (authError) return authError;
      const instances = await stub.listAdminInstances();
      return jsonResponse({ ok: true, instances });
    }

    if (pathname.startsWith("/v1/admin/instances/") && request.method === "DELETE") {
      const authError = await authorizeAdmin(request, env);
      if (authError) return authError;
      const logIdHash = pathname.slice("/v1/admin/instances/".length);
      if (!LOG_ID_HASH_RE.test(logIdHash)) {
        return jsonResponse(
          { ok: false, code: "invalid_log_id_hash", error: "log_id_hash must be 64 lowercase hex chars." },
          400,
        );
      }
      const result = await stub.revokeInstance(logIdHash);
      return jsonResponse(result.body, result.status);
    }

    return jsonResponse({ ok: false, code: "not_found", error: "Not found." }, 404);
  },
};
