let wasmExports = null;

async function ensureWasm() {
  if (wasmExports) return wasmExports;
  const resp = await fetch("./wasm/nexus_context_wasm.wasm");
  if (!resp.ok) {
    throw new Error(`Failed to load WASM module (${resp.status})`);
  }
  const bytes = await resp.arrayBuffer();
  const { instance } = await WebAssembly.instantiate(bytes, {});
  wasmExports = instance.exports;
  return wasmExports;
}

export async function arbitrateOfflineWasm(inputText) {
  const exports = await ensureWasm();
  const encoder = new TextEncoder();
  const decoder = new TextDecoder();
  const encoded = encoder.encode(inputText);
  const inPtr = exports.wasm_alloc(encoded.length);
  try {
    new Uint8Array(exports.memory.buffer, inPtr, encoded.length).set(encoded);
    const ok = exports.wasm_arbitrate_json(inPtr, encoded.length);
    if (ok !== 1) {
      throw new Error(`WASM arbitration failed (${ok})`);
    }
    const outPtr = exports.wasm_result_ptr();
    const outLen = exports.wasm_result_len();
    const outJson = decoder.decode(new Uint8Array(exports.memory.buffer, outPtr, outLen));
    return JSON.parse(outJson);
  } finally {
    exports.wasm_dealloc(inPtr, encoded.length);
  }
}
