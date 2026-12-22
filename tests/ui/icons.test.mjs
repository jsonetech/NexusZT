// The icon set (DESIGN.md §8): every declared name builds one SVG on the 24
// grid from path data only. The set is the single source of icon shapes, so an
// empty entry or a name that silently draws nothing is caught here.

import assert from "node:assert/strict";
import { test } from "node:test";

import { ICONS, ICON_NAMES, icon } from "../../ui/design/icons.js";

import { createDocument } from "./helpers/mini-dom.mjs";

// icon() reads the global document, as it does in the browser.
const document = createDocument();
globalThis.document = document;

/** The documented minimum set of DESIGN.md §8. */
const DOCUMENTED = [
  "today", "record", "history", "verify", "export", "integrations", "admin",
  "search", "notify", "user", "offline", "sync", "anchor", "key", "correct",
  "share", "print", "filter", "add", "close", "chevron", "lock", "device",
  "file", "custody", "alert",
];

test("the set contains the documented minimum, without duplicates", () => {
  assert.equal(new Set(ICON_NAMES).size, ICON_NAMES.length);
  for (const name of DOCUMENTED) assert.ok(ICON_NAMES.includes(name), name);
  assert.ok(Object.isFrozen(ICONS));
  assert.ok(Object.isFrozen(ICON_NAMES));
  for (const name of ICON_NAMES) assert.ok(Object.isFrozen(ICONS[name]), name);
});

test("every declared name renders exactly one svg on the 24 grid", () => {
  for (const name of ICON_NAMES) {
    const svg = icon(name);
    assert.equal(svg.localName, "svg", name);
    assert.equal(svg.namespaceURI, "http://www.w3.org/2000/svg", name);
    assert.equal(svg.getAttribute("viewBox"), "0 0 24 24", name);
    assert.equal(svg.getAttribute("class"), "nx-icon", name);
    assert.equal(svg.getAttribute("aria-hidden"), "true", name);
    assert.equal(svg.getAttribute("role"), null, name);
    assert.ok(svg.children.length >= 1, `${name} draws no shape`);
    for (const child of svg.children) {
      assert.equal(child.localName, "path", name);
      assert.ok((child.getAttribute("d") ?? "").length > 0, name);
    }
    assert.equal(svg.textContent, "", `${name} must not carry text`);
  }
});

test("a labelled icon is an image with a name, not a hidden decoration", () => {
  const svg = icon("verify", "Verificado");
  assert.equal(svg.getAttribute("role"), "img");
  assert.equal(svg.getAttribute("aria-label"), "Verificado");
  assert.equal(svg.getAttribute("aria-hidden"), null);
});

test("an unknown name renders an empty icon instead of throwing", () => {
  const svg = icon("not-an-icon");
  assert.equal(svg.localName, "svg");
  assert.equal(svg.children.length, 0);
});

test("icon shapes are path data, never glyphs or text", () => {
  const GLYPH = /[\u2190-\u21FF\u2300-\u23FF\u25A0-\u25FF\u2600-\u27BF\u2B00-\u2BFF\u{1F000}-\u{1FAFF}]/u;
  for (const name of ICON_NAMES) {
    for (const d of ICONS[name]) {
      assert.match(d, /^[MmLlHhVvCcSsQqTtAaZz0-9.,\s-]+$/, `${name}: ${d}`);
      assert.doesNotMatch(d, GLYPH, name);
    }
  }
});
