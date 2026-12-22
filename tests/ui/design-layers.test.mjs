// Layers wiring (DESIGN.md §3.2): the shipped page loads the design entry and
// the inherited sheet enters the layer system whole. index.html must reference
// exactly one stylesheet, that stylesheet must be the design entry, and the
// legacy sheet must enter with layer() - never bare, never split per file.

import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

import { ROOT, stripComments } from "./helpers/design.mjs";

const read = (relative) => readFileSync(join(ROOT, relative), "utf8");
const INDEX = read("ui/index.html");
const LAYERS = stripComments(read("ui/design/layers.css"));

/** Every @import of the entry: its url and the layer (or nothing) it declares. */
function entryImports() {
  return [...LAYERS.matchAll(/@import\s+url\("([^"]+)"\)\s*([^;]*);/g)].map(([, href, tail]) => ({
    href: href.trim(),
    layer: tail.trim().match(/^layer\(([\w.-]+)\)/)?.[1] ?? null,
  }));
}

test("index.html loads the design entry and no other stylesheet", () => {
  const links = [...INDEX.matchAll(/<link\b[^>]*\brel="stylesheet"[^>]*>/g)].map(([tag]) => tag);
  assert.deepEqual(links, ['<link rel="stylesheet" href="./design/layers.css" />']);
  assert.ok(
    !INDEX.includes('href="./styles.css"'),
    "styles.css must not load outside the layer system (§3.2)",
  );
});

test("the layer order is the contract, and the inherited sheet is the lowest layer", () => {
  const statement = LAYERS.match(/@layer\s+([^;{]+);/);
  assert.ok(statement, "layers.css declares no @layer order");
  assert.deepEqual(
    statement[1].split(",").map((name) => name.trim()),
    ["legacy", "reset", "tokens", "base", "layout", "components", "patterns", "themes", "utilities", "print"],
  );
});

test("the inherited sheet enters whole, once, inside a layer", () => {
  const imports = entryImports();
  const legacy = imports.filter((entry) => entry.href === "../styles.css");
  assert.equal(legacy.length, 1, "the inherited sheet is imported exactly once");
  assert.equal(legacy[0].layer, "legacy", "the inherited sheet enters with layer(), never bare");
  for (const entry of imports) {
    if (entry.href === "../styles.css") continue;
    assert.notEqual(entry.layer, "legacy", `${entry.href} must not share the inherited layer`);
  }
});

test("every import resolves and enters the layer the entry declares for it", () => {
  const expected = new Map([
    ["./tokens.ref.css", "tokens"],
    ["./tokens.sys.css", "tokens"],
    ["./base.css", "base"],
    ["./layout.css", "layout"],
    ["./components.css", "components"],
    ["./seal.css", "patterns"],
    ["./print.css", "print"],
  ]);
  const imports = new Map(entryImports().map((entry) => [entry.href, entry.layer]));
  for (const [href, layer] of expected) assert.equal(imports.get(href), layer, href);
  for (const href of imports.keys()) {
    if (href === "../styles.css") continue;
    assert.ok(expected.has(href), `${href} is imported but is not part of the entry contract`);
  }
  for (const href of imports.keys()) {
    assert.ok(existsSync(join(ROOT, "ui/design", href)), `${href} does not resolve from ui/design/`);
  }
});
