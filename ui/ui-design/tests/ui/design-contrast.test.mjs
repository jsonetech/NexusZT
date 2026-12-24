// Generado desde DESIGN.md 3.1. Editar allí.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const read = (name) => readFileSync(new URL(`../../ui/design/${name}`, import.meta.url), "utf8").replace(/\/\*[\s\S]*?\*\//g, "");
const REF = Object.fromEntries([...read("tokens.ref.css").matchAll(/(--ref-[\w-]+):\s*(#[0-9a-f]{6})\b/g)].map((m) => [m[1], m[2]]));
const SYS = read("tokens.sys.css");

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
const rgb = (hex) => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255);
const lum = (hex) => rgb(hex).map((c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4))
  .reduce((sum, c, i) => sum + c * [0.2126, 0.7152, 0.0722][i], 0);
const ratio = (a, b) => { const [hi, lo] = [lum(a), lum(b)].sort((x, y) => y - x); return (hi + 0.05) / (lo + 0.05); };

const SURFACES = ["canvas", "surface", "raised"];
const PAIRS = [
  ...["text", "text-2", "text-3", "link", "ok", "warn", "danger", "info"].flatMap((f) => SURFACES.map((b) => [f, b, 4.5])),
  ...["action", "action-hover", "action-press"].map((b) => ["on-action", b, 4.5]),
  ...["canvas", "surface", "raised", "well"].map((b) => ["border-control", b, 3]),
  ...SURFACES.map((b) => ["focus", b, 3]),
];

for (const [theme, tokens] of Object.entries(THEMES)) {
  test(`contraste del tema ${theme}`, () => {
    for (const [fg, bg, min] of PAIRS) {
      const a = tokens[`--sys-${fg}`];
      const b = tokens[`--sys-${bg}`];
      assert.ok(a && b, `falta --sys-${fg} o --sys-${bg}`);
      assert.ok(ratio(a, b) >= min, `${fg} sobre ${bg}: ${ratio(a, b).toFixed(2)} < ${min}`);
    }
  });
  test(`relleno de estado al 12 % en ${theme}`, () => {
    for (const name of ["ok", "warn", "danger", "info"]) {
      const fg = tokens[`--sys-${name}`];
      const under = tokens["--sys-surface"];
      const mix = `#${[1, 3, 5].map((i) => Math.round(parseInt(fg.slice(i, i + 2), 16) * 0.12 + parseInt(under.slice(i, i + 2), 16) * 0.88).toString(16).padStart(2, "0")).join("")}`;
      assert.ok(ratio(fg, mix) >= 4.5, `${name} sobre su relleno: ${ratio(fg, mix).toFixed(2)}`);
    }
  });
}

test("el tema claro del sistema coincide con el tema claro explícito", () => {
  const media = SYS.match(/:root:not\(\[data-theme\]\) \{([^}]*)\}/)[1];
  const system = Object.fromEntries([...media.matchAll(/(--sys-[\w-]+):\s*var\((--ref-[\w-]+)\)/g)].filter((m) => REF[m[2]]).map((m) => [m[1], REF[m[2]]]));
  assert.deepEqual(system, block(':root[data-theme="light"]'));
});
