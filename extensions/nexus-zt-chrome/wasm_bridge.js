// Offline WebAssembly bridge for nexus-context-wasm.

let wasmInstance = null;

async function ensureWasm() {
  if (wasmInstance) return wasmInstance;
  const url = chrome.runtime.getURL("wasm/nexus_context_wasm.wasm");
  const resp = await fetch(url);
  if (!resp.ok) {
    throw new Error(`WASM module unavailable (${resp.status})`);
  }
  const bytes = await resp.arrayBuffer();
  const { instance } = await WebAssembly.instantiate(bytes, {});
  wasmInstance = instance;
  return wasmInstance;
}

export async function arbitrateOfflineWasm(inputText) {
  const inst = await ensureWasm();
  const exports = inst.exports;
  const encoder = new TextEncoder();
  const decoder = new TextDecoder();
  const inputBytes = encoder.encode(inputText);

  const inPtr = exports.wasm_alloc(inputBytes.length);
  const mem = new Uint8Array(exports.memory.buffer);
  mem.set(inputBytes, inPtr);

  const ok = exports.wasm_arbitrate_json(inPtr, inputBytes.length);
  exports.wasm_dealloc(inPtr, inputBytes.length);

  if (ok === 0) {
    throw new Error("WASM arbitration failed");
  }

  const outPtr = exports.wasm_result_ptr();
  const outLen = exports.wasm_result_len();
  const outMem = new Uint8Array(exports.memory.buffer, outPtr, outLen);
  const jsonText = decoder.decode(outMem);
  return JSON.parse(jsonText);
}
