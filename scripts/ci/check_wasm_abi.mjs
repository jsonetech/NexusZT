// Check the shape of a NexusZT WebAssembly module: what the JS bridge relies on.
//
//   node scripts/ci/check_wasm_abi.mjs [path/to/module.wasm]   (default: ui/wasm/nexus_context_wasm.wasm)
//   node scripts/ci/check_wasm_abi.mjs --verify [path/to/module.wasm]  (ui/wasm/nexus_verify_wasm.wasm)
//
// Both bridges instantiate the module with an empty import object, so a module that has gained an
// import (a `getrandom` backend, a panic hook, ...) loads in no browser. They also call these
// exports by name. Exit status 1 and one line per problem when something is off.

import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const verify = process.argv.includes("--verify");
const positional = process.argv.slice(2).filter((arg) => !arg.startsWith("--"));
const file =
  positional[0] ??
  fileURLToPath(
    new URL(
      verify ? "../../ui/wasm/nexus_verify_wasm.wasm" : "../../ui/wasm/nexus_context_wasm.wasm",
      import.meta.url,
    ),
  );
const EXPORTS = verify
  ? {
      memory: "memory",
      wasm_alloc: "function",
      wasm_dealloc: "function",
      wasm_verify_bundle_json: "function",
      wasm_verify_with_policy_note_json: "function",
      wasm_result_ptr: "function",
      wasm_result_len: "function",
    }
  : {
      memory: "memory",
      wasm_alloc: "function",
      wasm_dealloc: "function",
      wasm_arbitrate_json: "function",
      wasm_result_ptr: "function",
      wasm_result_len: "function",
    };

let module;
try {
  module = new WebAssembly.Module(readFileSync(file));
} catch (err) {
  console.error(`${file}: not a loadable WebAssembly module: ${err.message}`);
  process.exit(1);
}

const problems = [];
for (const imp of WebAssembly.Module.imports(module)) {
  problems.push(`imports ${imp.module}.${imp.name} (${imp.kind}); the bridge supplies no imports`);
}
const exported = new Map(WebAssembly.Module.exports(module).map((e) => [e.name, e.kind]));
for (const [name, kind] of Object.entries(EXPORTS)) {
  if (!exported.has(name)) problems.push(`does not export ${name}`);
  else if (exported.get(name) !== kind) problems.push(`exports ${name} as a ${exported.get(name)}, expected a ${kind}`);
}

if (problems.length) {
  for (const p of problems) console.error(`${file}: ${p}`);
  process.exit(1);
}
console.log(`${file}: ok (no imports; ${Object.keys(EXPORTS).join(", ")})`);
