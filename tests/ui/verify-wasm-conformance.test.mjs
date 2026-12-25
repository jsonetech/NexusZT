// F3b conformance: the compiled `ui/wasm/nexus_verify_wasm.wasm` module runs every
// vector of `crates/nexus-verify/tests/vectors/conformance.json` and must return the
// byte-identical Verdict JSON produced by the Rust library and CLI
// (recorded in `crates/nexus-verify-wasm/tests/vectors/expected-verdicts.json`).
//
// The module is instantiated with an empty import object: no wasm-bindgen CLI,
// no generated JS glue at runtime.

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../../", import.meta.url));
const wasmFile = `${root}ui/wasm/nexus_verify_wasm.wasm`;
const corpusFile = `${root}crates/nexus-verify/tests/vectors/conformance.json`;
const expectedFile = `${root}crates/nexus-verify-wasm/tests/vectors/expected-verdicts.json`;

const REQUIRED_EXPORTS = [
  "memory",
  "wasm_alloc",
  "wasm_dealloc",
  "wasm_verify_bundle_json",
  "wasm_verify_with_policy_note_json",
  "wasm_result_ptr",
  "wasm_result_len",
];

/** Instantiates the committed module with zero host imports. */
async function instantiateVerifier() {
  const bytes = readFileSync(wasmFile);
  const module = new WebAssembly.Module(bytes);
  assert.deepEqual(
    WebAssembly.Module.imports(module),
    [],
    "the verifier WASM must not require host imports",
  );
  const exported = new Map(WebAssembly.Module.exports(module).map((entry) => [entry.name, entry.kind]));
  for (const name of REQUIRED_EXPORTS) {
    assert.equal(exported.get(name), name === "memory" ? "memory" : "function", `export ${name}`);
  }
  const { instance } = await WebAssembly.instantiate(bytes, {});
  return instance.exports;
}

/** Runs one JSON input string through the WASM C-ABI; null when malformed. */
function verifyJson(exports, input) {
  const encoded = new TextEncoder().encode(input);
  const ptr = exports.wasm_alloc(encoded.length);
  try {
    new Uint8Array(exports.memory.buffer, ptr, encoded.length).set(encoded);
    const ok = exports.wasm_verify_bundle_json(ptr, encoded.length);
    if (ok !== 1) return null;
    const outPtr = exports.wasm_result_ptr();
    const outLen = exports.wasm_result_len();
    return new TextDecoder().decode(new Uint8Array(exports.memory.buffer, outPtr, outLen));
  } finally {
    exports.wasm_dealloc(ptr, encoded.length);
  }
}

const corpus = JSON.parse(readFileSync(corpusFile, "utf8"));
const expected = JSON.parse(readFileSync(expectedFile, "utf8"));
let lastDurationMs = 0;

test("WASM: every conformance vector returns byte-identical Verdict JSON", async () => {
  const exports = await instantiateVerifier();
  assert.equal(corpus.format, "nexus-verify-conformance/1");
  assert.equal(corpus.vectors.length, Object.keys(expected).length);

  const started = performance.now();
  for (const vector of corpus.vectors) {
    const input = vector.bundle !== undefined
      ? JSON.stringify(vector.bundle)
      : vector.raw;
    const actual = verifyJson(exports, input);
    const want = expected[vector.name];
    assert.equal(actual ?? "", want, `${vector.name}: Verdict JSON differs from Rust/CLI`);
    if (want === "") assert.equal(actual, null, `${vector.name}: malformed input must fail closed`);
    else {
      const verdict = JSON.parse(actual);
      assert.equal(verdict.valid, vector.expected.valid, `${vector.name}: valid`);
      assert.deepEqual(
        Object.fromEntries(verdict.checks.map((check) => [check.id, check.status])),
        vector.expected.checks,
        `${vector.name}: per-check status`,
      );
    }
  }
  lastDurationMs = performance.now() - started;
  assert.ok(lastDurationMs < 5000, `full corpus verification took ${lastDurationMs.toFixed(1)} ms`);
});

test("WASM: verification of the full conformance corpus is under 5 s", async () => {
  const exports = await instantiateVerifier();
  const started = performance.now();
  for (const vector of corpus.vectors) {
    const input = vector.bundle !== undefined ? JSON.stringify(vector.bundle) : vector.raw;
    assert.ok(verifyJson(exports, input) !== undefined, vector.name);
  }
  const elapsedMs = performance.now() - started;
  console.log(
    `verify-wasm: ${corpus.vectors.length} vectors in ${elapsedMs.toFixed(1)} ms ` +
      `(first run ${lastDurationMs.toFixed(1)} ms; per-vector ${(elapsedMs / corpus.vectors.length).toFixed(2)} ms)`,
  );
  assert.ok(elapsedMs < 5000, `verification took ${elapsedMs.toFixed(1)} ms, budget is 5000 ms`);
});

test("verify.js REQUIRED_WASM_EXPORTS matches the conformance test exports", async () => {
  const { REQUIRED_WASM_EXPORTS } = await import("../../ui/layout/verify.js");
  assert.deepEqual([...REQUIRED_WASM_EXPORTS], REQUIRED_EXPORTS);
});
