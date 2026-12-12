// The UI and the gateway are built from the same repository but not from the same code, so
// nothing but a test notices when one side renames what the other reads.

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { METRICS } from "../../ui/api.js";

const read = (relative) => readFileSync(new URL(relative, import.meta.url), "utf8");

// Every metric the gateway registers goes through `Opts::new("name", ...)` in this file.
const CACHE_RS = "../../crates/nexus-context/src/format_arbiter/cache.rs";
const registered = [...read(CACHE_RS).matchAll(/Opts::new\(\s*"([a-z0-9_]+)"/g)].map((m) => m[1]);

test("the gateway registers the metrics it is documented to (the check below is not vacuous)", () => {
  assert.ok(registered.length >= 6, `found only ${JSON.stringify(registered)}`);
  assert.ok(registered.includes("toon_cache_hits_total"));
});

test("every metric the dashboard reads is registered by the gateway", () => {
  for (const [what, name] of Object.entries(METRICS)) {
    assert.ok(registered.includes(name), `the UI reads ${what} as "${name}", but the gateway registers ${registered.join(", ")}`);
  }
});

test("the dashboard reads each of those metrics through METRICS, never by a literal name", () => {
  // The dashboard used to read m.nexus_cache_hits_total and two more that were never registered, so
  // its cache figures could not show a value. A name spelled out again would escape the check
  // above, and a constant nobody reads would make it vacuous.
  const app = read("../../ui/app.js");
  assert.doesNotMatch(app, /\bm\s*(?:\.\s*|\[\s*["'`])(?:toon|nexus)_\w+/, "app.js reads a metric by its literal name");
  for (const key of Object.keys(METRICS)) {
    assert.ok(app.includes(`m[METRICS.${key}]`), `app.js never reads METRICS.${key}`);
  }
});

test("the README lists the metrics the dashboard reads", () => {
  const readme = read("../../README.md");
  for (const name of Object.values(METRICS)) {
    assert.ok(readme.includes(name), `README.md does not mention ${name}`);
  }
});
