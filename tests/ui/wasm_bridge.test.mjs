// ui/wasm_bridge.js against the module the gateway really serves (ui/wasm/nexus_context_wasm.wasm).
// By default this tests the committed binary, which is not necessarily a build of the current Rust
// source. NEXUS_WASM_FILE=path/to/other.wasm tests another build instead; CI uses it to run these
// tests on a module freshly built from source (scripts/build-wasm.sh --out ...).

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { installBrowser } from "./browser.mjs";

const WASM_FILE = process.env.NEXUS_WASM_FILE || new URL("../../ui/wasm/nexus_context_wasm.wasm", import.meta.url);
const wasmBytes = readFileSync(WASM_FILE);

let freshModules = 0;
/** The bridge keeps the instance it made in a module variable, so each test imports its own copy. */
async function freshBridge() {
  return import(`../../ui/wasm_bridge.js?copy=${++freshModules}`);
}

function serveTheModule() {
  return installBrowser({
    respond: () => ({
      ok: true,
      status: 200,
      arrayBuffer: async () => wasmBytes.buffer.slice(wasmBytes.byteOffset, wasmBytes.byteOffset + wasmBytes.byteLength),
    }),
  });
}

const rows = (n, extra = (i) => ({})) =>
  JSON.stringify(Array.from({ length: n }, (_, i) => ({ id: i + 1, name: `name${i}`, role: "dev", ...extra(i) })));

// ---------------------------------------------------------------- through the bridge

test("uniform JSON comes back as TOON, with the figures the dashboard shows", async () => {
  serveTheModule();
  const { arbitrateOfflineWasm } = await freshBridge();
  const out = await arbitrateOfflineWasm(rows(6));
  assert.equal(out.mode, "offline-wasm");
  assert.equal(out.format, "json");
  assert.equal(out.converted, true);
  assert.match(out.text, /^\[6\]\{id,name,role\}:\n/);
  assert.ok(out.tokens_saved > 0 && out.tokens_saved === out.tokens_before - out.tokens_after);
  assert.deepEqual(out.blockers, []);
  assert.deepEqual(Object.keys(out.factors).sort(), ["provider", "reliability", "roundtrip", "savings", "size", "uniformity"]);
});

test("text that is not structured data passes through unchanged", async () => {
  serveTheModule();
  const { arbitrateOfflineWasm } = await freshBridge();
  const out = await arbitrateOfflineWasm("hello world");
  assert.equal(out.converted, false);
  assert.equal(out.text, "hello world");
  assert.equal(out.tokens_saved, 0);
  assert.ok(out.blockers.length > 0, "says why it was not converted");
});

test("an empty input is fine (a zero-length buffer is allocated and freed)", async () => {
  serveTheModule();
  const { arbitrateOfflineWasm } = await freshBridge();
  const out = await arbitrateOfflineWasm("");
  assert.equal(out.converted, false);
  assert.equal(out.text, "");
});

test("non-ASCII text survives the trip through linear memory", async () => {
  serveTheModule();
  const { arbitrateOfflineWasm } = await freshBridge();
  const out = await arbitrateOfflineWasm(rows(6, () => ({ city: "Zürich ✓ 日本" })));
  assert.equal(out.converted, true);
  assert.ok(out.text.includes("Zürich ✓ 日本"), out.text);
});

test("one call's result does not leak into the next", async () => {
  serveTheModule();
  const { arbitrateOfflineWasm } = await freshBridge();
  const first = await arbitrateOfflineWasm(rows(6));
  const second = await arbitrateOfflineWasm("just words");
  const third = await arbitrateOfflineWasm(rows(8));
  assert.equal(first.converted, true);
  assert.equal(second.converted, false);
  assert.equal(second.text, "just words");
  assert.match(third.text, /^\[8\]/);
});

test("the module is fetched once and then reused", async () => {
  const { calls } = serveTheModule();
  const { arbitrateOfflineWasm } = await freshBridge();
  await arbitrateOfflineWasm("a");
  await arbitrateOfflineWasm("b");
  assert.equal(calls.length, 1);
  assert.match(calls[0].url, /wasm\/nexus_context_wasm\.wasm$/);
});

test("a module that cannot be fetched is reported with the HTTP status", async () => {
  installBrowser({ respond: () => ({ ok: false, status: 404 }) });
  const { arbitrateOfflineWasm } = await freshBridge();
  await assert.rejects(arbitrateOfflineWasm("{}"), /Failed to load WASM module \(404\)/);
});

test("a refusal by the module is an error, and the input buffer is still freed", async () => {
  const freed = [];
  const realInstantiate = WebAssembly.instantiate;
  WebAssembly.instantiate = async () => ({
    instance: {
      exports: {
        memory: new WebAssembly.Memory({ initial: 1 }),
        wasm_alloc: () => 64,
        wasm_dealloc: (ptr, len) => freed.push([ptr, len]),
        wasm_arbitrate_json: () => 0,
        wasm_result_ptr: () => assert.fail("a failed call has no result to read"),
        wasm_result_len: () => assert.fail("a failed call has no result to read"),
      },
    },
  });
  try {
    serveTheModule();
    const { arbitrateOfflineWasm } = await freshBridge();
    await assert.rejects(arbitrateOfflineWasm("héllo"), /WASM arbitration failed \(0\)/);
    assert.deepEqual(freed, [[64, 6]], "the 6 UTF-8 bytes of the input were freed");
  } finally {
    WebAssembly.instantiate = realInstantiate;
  }
});

// ---------------------------------------------------------------- the module's own interface

function instance() {
  return new WebAssembly.Instance(new WebAssembly.Module(wasmBytes), {}).exports;
}

test("the module needs no imports and exports what the bridge calls", () => {
  const module = new WebAssembly.Module(wasmBytes);
  assert.deepEqual(WebAssembly.Module.imports(module), []);
  const exported = WebAssembly.Module.exports(module).map((e) => `${e.name}:${e.kind}`).sort();
  assert.deepEqual(exported, [
    "memory:memory",
    "wasm_alloc:function",
    "wasm_arbitrate_json:function",
    "wasm_dealloc:function",
    "wasm_result_len:function",
    "wasm_result_ptr:function",
  ]);
});

test("bytes that are not UTF-8 are refused with 0", () => {
  const x = instance();
  const bad = new Uint8Array([0x7b, 0xff, 0xfe, 0x7d]);
  const ptr = x.wasm_alloc(bad.length);
  new Uint8Array(x.memory.buffer, ptr, bad.length).set(bad);
  assert.equal(x.wasm_arbitrate_json(ptr, bad.length), 0);
  x.wasm_dealloc(ptr, bad.length);
});

test("a null input pointer is refused with 0, and freeing null does nothing", () => {
  const x = instance();
  assert.equal(x.wasm_arbitrate_json(0, 16), 0);
  x.wasm_dealloc(0, 16);
  const ptr = x.wasm_alloc(0);
  assert.notEqual(ptr, 0, "even a zero-length buffer gets a real address");
  x.wasm_dealloc(ptr, 0);
});

test("buffers freed after every call keep the module's memory from growing without bound", () => {
  const x = instance();
  const text = new TextEncoder().encode(rows(50));
  const call = () => {
    const ptr = x.wasm_alloc(text.length);
    new Uint8Array(x.memory.buffer, ptr, text.length).set(text);
    assert.equal(x.wasm_arbitrate_json(ptr, text.length), 1);
    x.wasm_dealloc(ptr, text.length);
  };
  for (let i = 0; i < 50; i++) call(); // warm up: let the allocator reach its steady state
  const warm = x.memory.buffer.byteLength;
  for (let i = 0; i < 1000; i++) call();
  const growth = x.memory.buffer.byteLength - warm;
  assert.ok(growth <= 4 * 65536, `memory grew by ${growth} bytes over 1000 calls`);
});
