#!/usr/bin/env node
// Compare the current cryptography inventory (CBOM) with the committed baseline.
//
// Usage: node scripts/ci/diff-cbom.mjs [--baseline <path>]
//
// Exit 0 when the inventory matches the baseline exactly, 1 (listing every
// added, removed or re-versioned component) otherwise. A new cryptographic
// dependency is a decision: update the baseline deliberately in the same PR.
import { readFileSync } from "node:fs";
import { join } from "node:path";

import { currentCbom, repoRoot } from "./gen-cbom.mjs";

const args = process.argv.slice(2);
const baselineIndex = args.indexOf("--baseline");
const baselinePath =
  baselineIndex >= 0
    ? args[baselineIndex + 1]
    : join(repoRoot(), "docs", "security", "cbom-baseline.json");

const baseline = JSON.parse(readFileSync(baselinePath, "utf8"));
const current = currentCbom();

const key = (component) => component["bom-ref"].split("@")[0];
const index = (cbom) => new Map(cbom.components.map((component) => [key(component), component]));

const before = index(baseline);
const after = index(current);

let drift = 0;
for (const [name, component] of after) {
  const previous = before.get(name);
  if (!previous) {
    console.error(`added:    ${component["bom-ref"]} (${component.description})`);
    drift += 1;
  } else if (previous.version !== component.version) {
    console.error(`changed:  ${name} ${previous.version} -> ${component.version}`);
    drift += 1;
  }
}
for (const [name, component] of before) {
  if (!after.has(name)) {
    console.error(`removed:  ${component["bom-ref"]}`);
    drift += 1;
  }
}

if (drift > 0) {
  console.error(
    `cbom: ${drift} drift(s) against ${baselinePath}; update the baseline deliberately if this is intended`,
  );
  process.exit(1);
}
console.log(`cbom: ${after.size} cryptographic component(s) match the baseline`);
