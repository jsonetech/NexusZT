// SPDX-License-Identifier: Apache-2.0
import assert from "node:assert/strict";
import { test } from "node:test";
import {
  buildSnapshot,
  canonicalCounterMessage,
  computeLogIdHash,
  processReport,
  renderBadgeSvg,
  timingSafeTokenEqual,
  type CounterStore,
  type InstanceRecord,
} from "../src/core.ts";

class MemoryCounterStore implements CounterStore {
  private readonly rows = new Map<string, InstanceRecord>();

  getInstance(logIdHash: string): InstanceRecord | null {
    return this.rows.get(logIdHash) ?? null;
  }

  upsertInstance(record: InstanceRecord): void {
    this.rows.set(record.logIdHash, { ...record });
  }

  deleteInstance(logIdHash: string): boolean {
    return this.rows.delete(logIdHash);
  }

  updateProgress(logIdHash: string, treeSize: number, lastTimestamp: number, updatedAt: number): void {
    const existing = this.rows.get(logIdHash);
    if (existing && treeSize > existing.treeSize) {
      this.rows.set(logIdHash, { ...existing, treeSize, lastTimestamp, updatedAt });
    }
  }

  listInstances(): InstanceRecord[] {
    return [...this.rows.values()];
  }
}

async function generateEd25519Identity(salt: string, appTag: string) {
  const keyPair = await crypto.subtle.generateKey({ name: "Ed25519" }, true, ["sign", "verify"]);
  const rawPub = new Uint8Array(await crypto.subtle.exportKey("raw", keyPair.publicKey));
  const pubkeyB64 = btoa(String.fromCharCode(...rawPub));
  const logIdHash = await computeLogIdHash(salt, rawPub);
  return { keyPair, rawPub, pubkeyB64, logIdHash, appTag };
}

async function signReport(
  identity: Awaited<ReturnType<typeof generateEd25519Identity>>,
  treeSize: number,
  timestamp: number,
  overrides: Partial<{
    appTag: string;
    env: string;
    logIdHash: string;
    signedTreeSize: number;
    pubkeyB64: string;
  }> = {},
) {
  const appTag = overrides.appTag ?? identity.appTag;
  const logIdHash = overrides.logIdHash ?? identity.logIdHash;
  const msg = canonicalCounterMessage(logIdHash, overrides.signedTreeSize ?? treeSize, timestamp, appTag);
  const sig = await crypto.subtle.sign("Ed25519", identity.keyPair.privateKey, new TextEncoder().encode(msg));
  const signatureB64 = btoa(String.fromCharCode(...new Uint8Array(sig)));
  return {
    log_id_hash: logIdHash,
    pubkey_b64: overrides.pubkeyB64,
    tree_size: treeSize,
    timestamp,
    app_tag: appTag,
    env: overrides.env ?? "production",
    signature_b64: signatureB64,
  };
}

test("starts honestly at zero with no leaked identifiers", () => {
  const store = new MemoryCounterStore();
  const snap = buildSnapshot(store, "allowlist");
  assert.deepEqual(snap, {
    total: 0,
    instances: 0,
    byApp: {},
    updatedAt: 0,
    authMode: "allowlist",
    version: 1,
  });
  const svg = renderBadgeSvg({ label: "NexusZT attestations", count: snap.total });
  assert.match(svg, />0</);
  assert.match(svg, /NexusZT attestations: 0/);
});

test("canonical counter message matches shared cross-language contract", () => {
  const msg = canonicalCounterMessage("a".repeat(64), 42, 1798270000, "sazn");
  assert.equal(
    msg,
    `nexus-zt.counter/v1\n${"a".repeat(64)}\n42\n1798270000\nsazn`,
  );
});

test("allowlist mode aggregates SAZN and KitKraft monotonically without leaking hashes", async () => {
  const now = 1798270000;
  const store = new MemoryCounterStore();
  const sazn = await generateEd25519Identity("sazn-salt", "sazn");
  const kitkraft = await generateEd25519Identity("kk-salt", "kitkraft");

  store.upsertInstance({
    logIdHash: sazn.logIdHash,
    pubkeyB64: sazn.pubkeyB64,
    appTag: "sazn",
    env: "production",
    treeSize: 0,
    lastTimestamp: 0,
    registeredAt: now,
    updatedAt: now,
  });
  store.upsertInstance({
    logIdHash: kitkraft.logIdHash,
    pubkeyB64: kitkraft.pubkeyB64,
    appTag: "kitkraft",
    env: "production",
    treeSize: 0,
    lastTimestamp: 0,
    registeredAt: now,
    updatedAt: now,
  });

  const r1 = await processReport(store, await signReport(sazn, 5, now), {
    authMode: "allowlist",
    nowSecs: now,
  });
  assert.equal(r1.ok, true);
  if (!r1.ok) return;
  assert.equal(r1.accepted, true);
  assert.equal(r1.delta, 5);
  assert.equal(r1.snapshot.total, 5);
  assert.deepEqual(r1.snapshot.byApp, { sazn: 5, kitkraft: 0 });

  const r2 = await processReport(store, await signReport(kitkraft, 3, now + 1), {
    authMode: "allowlist",
    nowSecs: now + 1,
  });
  assert.equal(r2.ok, true);
  if (!r2.ok) return;
  assert.equal(r2.snapshot.total, 8);
  assert.deepEqual(r2.snapshot.byApp, { sazn: 5, kitkraft: 3 });

  // Duplicate and regression are rejected cleanly without double-counting.
  const dup = await processReport(store, await signReport(sazn, 5, now + 2), {
    authMode: "allowlist",
    nowSecs: now + 2,
  });
  assert.equal(dup.ok, true);
  if (!dup.ok) return;
  assert.equal(dup.accepted, false);
  assert.equal(dup.reason, "non_monotonic");
  assert.equal(dup.snapshot.total, 8);

  const reg = await processReport(store, await signReport(sazn, 2, now + 3), {
    authMode: "allowlist",
    nowSecs: now + 3,
  });
  assert.equal(reg.ok, true);
  if (!reg.ok) return;
  assert.equal(reg.accepted, false);
  assert.equal(reg.snapshot.total, 8);

  // Privacy: public snapshot JSON never exposes log_id_hash or pubkey_b64.
  const serialized = JSON.stringify(r2.snapshot);
  assert.equal(serialized.includes(sazn.logIdHash), false);
  assert.equal(serialized.includes(sazn.pubkeyB64), false);
  assert.equal(serialized.includes(kitkraft.logIdHash), false);
  assert.equal(serialized.includes(kitkraft.pubkeyB64), false);
});

test("rejects unregistered, tampered, wrong-env, stale, and app-spoofed reports", async () => {
  const now = 1798270000;
  const store = new MemoryCounterStore();
  const sazn = await generateEd25519Identity("sazn-salt", "sazn");
  const rogue = await generateEd25519Identity("rogue-salt", "sazn");

  store.upsertInstance({
    logIdHash: sazn.logIdHash,
    pubkeyB64: sazn.pubkeyB64,
    appTag: "sazn",
    env: "production",
    treeSize: 0,
    lastTimestamp: 0,
    registeredAt: now,
    updatedAt: now,
  });

  // Unregistered instance
  const unreg = await processReport(store, await signReport(rogue, 999, now), {
    authMode: "allowlist",
    nowSecs: now,
  });
  assert.equal(unreg.ok, false);
  if (!unreg.ok) assert.equal(unreg.code, "instance_not_registered");

  // Tampered tree_size after signing
  const tampered = await processReport(
    store,
    await signReport(sazn, 1000, now, { signedTreeSize: 1 }),
    { authMode: "allowlist", nowSecs: now },
  );
  assert.equal(tampered.ok, false);
  if (!tampered.ok) assert.equal(tampered.code, "invalid_signature");

  // Non-production env
  const dev = await processReport(store, await signReport(sazn, 1, now, { env: "development" }), {
    authMode: "allowlist",
    nowSecs: now,
  });
  assert.equal(dev.ok, false);
  if (!dev.ok) assert.equal(dev.code, "non_production_env");

  // Stale timestamp outside ±300s skew window
  const stale = await processReport(store, await signReport(sazn, 1, now - 301), {
    authMode: "allowlist",
    nowSecs: now,
  });
  assert.equal(stale.ok, false);
  if (!stale.ok) assert.equal(stale.code, "timestamp_out_of_range");

  // App tag spoofing
  const spoof = await processReport(store, await signReport(sazn, 1, now, { appTag: "kitkraft" }), {
    authMode: "allowlist",
    nowSecs: now,
  });
  assert.equal(spoof.ok, false);
  if (!spoof.ok) assert.equal(spoof.code, "app_tag_mismatch");
});

test("open_signed mode allows self-hosted signed reports and locks pubkey binding", async () => {
  const now = 1798270000;
  const store = new MemoryCounterStore();
  const nodeA = await generateEd25519Identity("salt-a", "other");
  const nodeB = await generateEd25519Identity("salt-b", "other");

  const first = await processReport(
    store,
    await signReport(nodeA, 12, now, { pubkeyB64: nodeA.pubkeyB64 }),
    { authMode: "open_signed", nowSecs: now },
  );
  assert.equal(first.ok, true);
  if (!first.ok) return;
  assert.equal(first.snapshot.total, 12);

  // Attempting to hijack the same log_id_hash with another key fails.
  const hijack = await processReport(
    store,
    await signReport(nodeB, 99, now, { logIdHash: nodeA.logIdHash, pubkeyB64: nodeB.pubkeyB64 }),
    { authMode: "open_signed", nowSecs: now },
  );
  assert.equal(hijack.ok, false);
  if (!hijack.ok) assert.equal(hijack.code, "pubkey_mismatch");
});

test("badge SVG escapes hostile labels and formats large counts cleanly", () => {
  const svg = renderBadgeSvg({ label: `<script>alert("x")</script>`, count: 12345 });
  assert.equal(svg.includes("<script>"), false);
  assert.match(svg, /&lt;script&gt;/);
  assert.match(svg, /12,345/);
});

test("admin token comparison is constant-time and rejects mismatches", async () => {
  assert.equal(await timingSafeTokenEqual("secret-token-123", "secret-token-123"), true);
  assert.equal(await timingSafeTokenEqual("secret-token-124", "secret-token-123"), false);
  assert.equal(await timingSafeTokenEqual("short", "secret-token-123"), false);
  assert.equal(await timingSafeTokenEqual("anything", ""), false);
});
