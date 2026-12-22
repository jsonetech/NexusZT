// Brand snapshot (DESIGN.md §2): the header brand block is the sealed head, the
// NEXUS·ZT logotype and the descriptor. The baseline was captured from
// ui/index.html by tests/ui/helpers/brand.mjs and is committed: a brand change
// edits the page, then regenerates the fixture on purpose (§19.4).

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { BRAND_BASELINE, captureBrand } from "./helpers/brand.mjs";

const asLf = (text) => String(text).replace(/\r\n/g, "\n");
const baseline = asLf(readFileSync(BRAND_BASELINE, "utf8")).trimEnd();

/** The documented symbol path, read from the contract itself. */
function documentedSymbolPath() {
  const design = readFileSync(new URL("../../DESIGN.md", import.meta.url), "utf8");
  const section = design.slice(design.indexOf("### 2.2 Símbolo"));
  const match = section.match(/<svg[^>]*>[\s\S]*?<path[^>]*\bd="([^"]+)"/);
  assert.ok(match, "DESIGN.md §2.2 no longer carries the symbol path");
  return match[1];
}

test("the header brand block is exactly the committed snapshot", () => {
  assert.equal(captureBrand(), `${baseline}\n`);
});

test("the brand block is the sealed head, the NEXUS·ZT logotype and the descriptor", () => {
  assert.match(baseline, /^<button [^>]*id="logo-home-btn"[^>]*aria-label="NexusZT Command Center">/);
  assert.ok(baseline.includes('<svg class="nx-brand__mark" viewBox="0 0 24 24" aria-hidden="true" focusable="false">'));
  assert.ok(baseline.includes(documentedSymbolPath()), "the symbol is not the one documented in §2.2");
  assert.ok(baseline.includes('<span class="nx-brand__logotype" aria-hidden="true">'), "the logotype must draw its dot");
  assert.ok(baseline.includes('<span class="nx-brand__dot"></span>'));
  assert.ok(baseline.includes("NEXUS"));
  assert.ok(baseline.includes("ZT"));
  assert.ok(baseline.includes('<span class="nx-brand__descriptor">Evidencia verificable</span>'));
  // D9: the borrowed mark and the old descriptor are gone.
  assert.ok(!baseline.includes(">NX<"), "the NX medallion is not the NexusZT mark");
  assert.ok(!baseline.includes("Zero-Trust Gateway"));
});
