import assert from "node:assert/strict";
import { test } from "node:test";

import { designFiles, readDesign, stripComments, lines, report } from "./helpers/design.mjs";

// §19.1 design-scale gate in REPORT mode: font sizes come only from the six --sys-type-*
// tokens of §5, never from a literal. The token sheets are where those sizes are defined, so
// they are out of scope. REPORT mode prints violations and never fails. To enforce, replace
// report(t, ...) with assert.deepEqual.

const TOKEN_SHEETS = new Set(["tokens.ref.css", "tokens.sys.css"]);
const SIZE = /\d*\.?\d+(px|rem|em|pt|%|ch|ex|vw|vh|vmin|vmax)(?![\w-])/;

export function findFontSizes(source, file) {
  const found = [];
  lines(stripComments(source)).forEach((line, index) => {
    for (const [, property, value] of line.matchAll(/([\w-]+)\s*:\s*([^;]+)/g)) {
      if (/^font-size$/i.test(property) && SIZE.test(value)) {
        found.push(`${file}:${index + 1}: font-size: ${value.trim()}`);
      }
      if (/^font$/i.test(property) && SIZE.test(value)) {
        found.push(`${file}:${index + 1}: font con tamaño literal: ${value.trim()}`);
      }
    }
  });
  return found;
}

test("el detector ve tamaños literales y acepta los tokens de tipo", () => {
  assert.equal(findFontSizes("a { font-size: 14px; }", "x.css").length, 1);
  assert.equal(findFontSizes("a { font-size: 1rem; }", "x.css").length, 1);
  assert.equal(findFontSizes("a { font-size: var(--sys-size-ui); }", "x.css").length, 0);
  assert.equal(findFontSizes("a { font: var(--sys-type-ui); }", "x.css").length, 0);
  assert.equal(findFontSizes("a { font: 600 0.875rem/1.4 var(--sys-font-brand); }", "x.css").length, 1);
});

test("tamaños de fuente solo por token en ui/design/", (t) => {
  const violations = designFiles()
    .filter((file) => !TOKEN_SHEETS.has(file))
    .flatMap((file) => findFontSizes(readDesign(file), file));
  report(t, "design-scale", violations);
});
