import assert from "node:assert/strict";
import { test } from "node:test";

import { contrastRatio, readDesign, stripComments, report } from "./helpers/design.mjs";

// §19.1 design-contrast gate: every pair of the §4.2 matrix must reach its minimum in every
// theme, and the measured worst case must reproduce the documented number. The pairs fixed by
// the §18 debt D1-D4 are ENFORCED (assert); every other pair stays in REPORT mode until its
// migration step lands, printing each violation with t.diagnostic.

// WCAG relative luminance and contrast ratio, exactly as §19.1 defines them.
export const ratio = contrastRatio;

// token -> hex, from the primitive sheet only. tokens.sys.css maps them per theme.
const REF = Object.fromEntries(
  [...stripComments(readDesign("tokens.ref.css")).matchAll(/(--ref-[\w-]+):\s*(#[0-9a-f]{6})\b/g)]
    .map((m) => [m[1], m[2]]),
);
const SYS = stripComments(readDesign("tokens.sys.css"));

function block(selector) {
  const found = {};
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  for (const [, body] of SYS.matchAll(new RegExp(`(?:^|\\n)${escaped} \\{([^}]*)\\}`, "g"))) {
    for (const [, name, ref] of body.matchAll(/(--sys-[\w-]+):\s*var\((--ref-[\w-]+)\)/g)) if (REF[ref]) found[name] = REF[ref];
  }
  return found;
}

const dark = block(":root");
const THEMES = {
  dark,
  light: { ...dark, ...block(':root[data-theme="light"]') },
  "high-contrast": { ...dark, ...block(':root[data-theme="high-contrast"]') },
};

// color-mix(in srgb, fg 12%, bg) as §4.3 defines the state fill: plain sRGB interpolation.
const mix = (fg, bg, weight) => `#${[1, 3, 5].map((i) => Math.round(
  parseInt(fg.slice(i, i + 2), 16) * weight + parseInt(bg.slice(i, i + 2), 16) * (1 - weight),
).toString(16).padStart(2, "0")).join("")}`;

const SURFACES = ["canvas", "surface", "raised"];

// §4.2, one row per line: [foreground, backgrounds, minimum, documented dark, documented light].
// "fill" means the foreground over its own 12 % fill on --sys-surface. A null documented value
// means the table does not measure that theme (high contrast has no documented figures).
const MATRIX = [
  ["text", SURFACES, 4.5, 14.63, 15.90],
  ["text-2", SURFACES, 4.5, 7.36, 13.87],
  ["text-3", SURFACES, 4.5, 4.61, 12.43],
  ["link", SURFACES, 4.5, 7.36, 5.96],
  ["ok", SURFACES, 4.5, 6.20, 6.62],
  ["warn", SURFACES, 4.5, 7.34, 6.42],
  ["danger", SURFACES, 4.5, 7.10, 6.55],
  ["info", SURFACES, 4.5, 9.26, 5.96],
  ["ok", ["fill"], 4.5, 5.77, 5.92],
  ["warn", ["fill"], 4.5, 6.71, 5.75],
  ["danger", ["fill"], 4.5, 6.50, 5.74],
  ["info", ["fill"], 4.5, 7.99, 5.32],
  ["on-action", ["action"], 4.5, 5.17, 5.17],
  ["on-action", ["action-hover"], 4.5, 6.70, 6.70],
  ["on-action", ["action-press"], 4.5, 8.72, 8.72],
  ["border-control", ["canvas", "surface", "raised", "well"], 3, 3.71, 4.04],
  ["focus", SURFACES, 3, 7.36, 5.96],
];

function background(tokens, name, fg) {
  if (name === "fill") return mix(tokens[`--sys-${fg}`], tokens["--sys-surface"], 0.12);
  return tokens[`--sys-${name}`];
}

// §18 D1-D4 pairs: link (D1), white on the action hover (D2), danger (D3) and the control
// border (D4). These are enforced; the rest of the matrix keeps reporting.
const ENFORCED_FOREGROUND = new Set(["link", "danger", "border-control"]);
const ENFORCED_PAIRS = new Set(["on-action/action-hover"]);
const pairKey = (fg, bgs) => `${fg}/${bgs.join(",")}`;

test("la fórmula WCAG reproduce valores conocidos", () => {
  assert.equal(ratio("#ffffff", "#000000").toFixed(2), "21.00");
  assert.equal(ratio("#000000", "#ffffff").toFixed(2), "21.00");
  assert.equal(ratio("#0e1218", "#0e1218"), 1);
  assert.ok(Object.keys(dark).length >= 20, `only ${Object.keys(dark).length} --sys-* tokens resolved from tokens.sys.css`);
});

for (const [theme, tokens] of Object.entries(THEMES)) {
  test(`contraste del tema ${theme}`, (t) => {
    const violations = [];
    for (const [fg, bgs, min, documentedDark, documentedLight] of MATRIX) {
      const pair = pairKey(fg, bgs);
      const row = [];
      const fgHex = tokens[`--sys-${fg}`];
      if (!fgHex) {
        row.push(`--sys-${fg} no resuelve`);
      } else {
        const measured = [];
        for (const bg of bgs) {
          const bgHex = background(tokens, bg, fg);
          if (!bgHex || !/^#[0-9a-f]{6}$/i.test(bgHex)) {
            row.push(`--sys-${bg} no resuelve (par ${fg}/${bg})`);
            continue;
          }
          const value = ratio(fgHex, bgHex);
          measured.push(value);
          if (value < min) row.push(`${fg} sobre ${bg}: ${value.toFixed(2)} < ${min}`);
        }
        const documented = theme === "dark" ? documentedDark : theme === "light" ? documentedLight : null;
        if (documented !== null && measured.length === bgs.length) {
          const worst = Math.min(...measured);
          if (Math.abs(worst - documented) > 0.005) {
            row.push(`${fg} sobre ${bgs.join("/")}: peor caso ${worst.toFixed(2)} no reproduce §4.2 (${documented})`);
          }
        }
      }
      if (ENFORCED_FOREGROUND.has(fg) || ENFORCED_PAIRS.has(pair)) {
        assert.deepEqual(row, [], `§18 ${pair} en el tema ${theme}`);
      } else {
        violations.push(...row.map((violation) => `${pair}: ${violation}`));
      }
    }
    report(t, `contraste del tema ${theme}`, violations);
  });
}
