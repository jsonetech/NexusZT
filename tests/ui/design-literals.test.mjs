import assert from "node:assert/strict";
import { test } from "node:test";

import { designFiles, readDesign, stripComments, lines, report } from "./helpers/design.mjs";

// §19.1 design-literals gate in REPORT mode: no color, radius, shadow or duration literal
// outside tokens.ref.css (§3.4). REPORT mode prints violations and never fails. To enforce,
// replace report(t, ...) with assert.deepEqual(violations, []).

const PRIMITIVES = "tokens.ref.css";

const COLOR = [
  [/#[0-9a-f]{3,8}\b/i, "color hexadecimal"],
  [/\brgba?\s*\(/i, "rgb()/rgba()"],
  [/\bhsla?\s*\(/i, "hsl()/hsla()"],
];
const NAMED = /^(white|black|red|green|blue|yellow|orange|purple|gray|grey|silver|maroon|navy|teal|aqua|fuchsia|lime|olive)$/i;
const COLOR_PROPERTY = /^(color|background|background-color|border-color|border-(top|right|bottom|left|block|inline)(-start|-end)?-color|outline-color|fill|stroke|box-shadow|text-shadow|caret-color|accent-color)$/i;
const SHAPED = /^(border-radius|box-shadow|text-shadow)$/i;
const TIMED = /^(transition|transition-duration|animation|animation-duration)$/i;

/** Literals that belong in tokens.ref.css only, with file:line for each. */
export function findLiterals(source, file) {
  const found = [];
  lines(stripComments(source)).forEach((line, index) => {
    const where = `${file}:${index + 1}`;
    for (const [pattern, name] of COLOR) {
      if (pattern.test(line)) found.push(`${where}: ${name}`);
    }
    for (const [, property, value] of line.matchAll(/([\w-]+)\s*:\s*([^;]+)/g)) {
      if (COLOR_PROPERTY.test(property) && NAMED.test(value.trim())) {
        found.push(`${where}: color con nombre (${property}: ${value.trim()})`);
      }
      if (SHAPED.test(property) && !value.includes("var(")) {
        found.push(`${where}: valor literal (${property}: ${value.trim().slice(0, 40)})`);
      }
      if (TIMED.test(property) && /\b\d*\.?\d+m?s\b/.test(value)) {
        found.push(`${where}: duración literal (${property}: ${value.trim().slice(0, 40)})`);
      }
    }
  });
  return found;
}

test("el detector encuentra literales y acepta tokens", () => {
  assert.equal(findLiterals("a { color: #fff; }", "x.css").length, 1);
  assert.equal(findLiterals("a { color: var(--sys-text); }", "x.css").length, 0);
  assert.equal(findLiterals("a { border-radius: 8px; }", "x.css").length, 1);
  assert.equal(findLiterals("a { border-radius: var(--sys-radius-control); }", "x.css").length, 0);
  assert.equal(findLiterals("a { background: color-mix(in srgb, var(--sys-ok) 12%, var(--sys-surface)); }", "x.css").length, 0);
  assert.equal(findLiterals("a { transition: opacity 120ms var(--sys-ease); }", "x.css").length, 1);
});

test("literales fuera de tokens.ref.css en ui/design/", (t) => {
  const violations = designFiles()
    .filter((file) => file !== PRIMITIVES)
    .flatMap((file) => findLiterals(readDesign(file), file));
  report(t, "design-literals", violations);
});
