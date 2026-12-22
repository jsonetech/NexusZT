import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

import { UI, contrastRatio, lines, stripComments, uiFiles } from "./helpers/design.mjs";

// §18 migration step 3 (D1-D4): the legacy sheets must not ship the four measured
// accessibility defects again. Every detector is unit-tested against the OLD value (so the
// test would have caught it) and then run over the whole ui/ tree. The scans are ENFORCED
// (assert) because D1-D4 are the pairs the design-contrast gate now enforces as well.

const CSS = Object.fromEntries(uiFiles(".css").map((file) => [file, readFileSync(join(UI, file), "utf8")]));
const MATERIAL = "app/core/design-system/tokens/material-tokens.css";
const STYLES = "styles.css";

// ---------------------------------------------------------------------------- D1
// The action fill is a background role, never text (§4.3): as text it measures
// 3.63/3.41/3.05:1 over carbon, graphite and elevated.

export function findAccentAsText(source, file = "x.css") {
  const found = [];
  lines(stripComments(source)).forEach((line, index) => {
    for (const [, property, value] of line.matchAll(/([\w-]+)\s*:\s*([^;]+)/g)) {
      if (!/^color$/i.test(property)) continue;
      if (/(^|[^\w-])--(ds-accent-primary|sys-action)(?![\w-])/.test(value) || /#2563eb\b/i.test(value)) {
        found.push(`${file}:${index + 1}: ${property}: ${value.trim()}`);
      }
    }
  });
  return found;
}

/** Body of the first rule whose selector is exactly `selector`, or null. */
export function ruleBody(source, selector) {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const match = stripComments(source).match(new RegExp(`(?:^|\\n)\\s*${escaped}\\s*\\{([^}]*)\\}`));
  return match?.[1] ?? null;
}

test("D1: el detector rechaza el acento de relleno como texto y acepta el enlace", () => {
  assert.equal(findAccentAsText("a { color: var(--ds-accent-primary); }").length, 1);
  assert.equal(findAccentAsText("a { color: var(--sys-action); }").length, 1);
  assert.equal(findAccentAsText("a { color: #2563eb; }").length, 1);
  assert.equal(findAccentAsText("a { color: var(--ds-accent-primary-text); }").length, 0);
  assert.equal(findAccentAsText("a { color: var(--sys-link); }").length, 0);
  assert.equal(findAccentAsText("a { border: 1px solid var(--ds-accent-primary); }").length, 0);
});

test("D1: sin acento de relleno como texto en ui/", () => {
  const violations = Object.entries(CSS).flatMap(([file, source]) => findAccentAsText(source, file));
  assert.deepEqual(violations, []);
});

test("D1: el indicador de estado seleccionado usa el rol de enlace", () => {
  for (const selector of [".nx-mat-btn.active", ".nx-shell__nav-btn.active"]) {
    const body = ruleBody(CSS[STYLES], selector);
    assert.ok(body, `${selector} no existe en ${STYLES}`);
    assert.ok(
      !/(^|[^\w-])--ds-accent-primary(?![\w-])/.test(body),
      `${selector} sigue usando --ds-accent-primary: ${body.trim().replace(/\s+/g, " ")}`,
    );
  }
});

// ---------------------------------------------------------------------------- D2
// White on the accent hover measured 3.75:1 with #2f81f7; #1d4ed8 gives 6.70:1.

export function hoverTextViolations(hex, on = "#ffffff") {
  const value = contrastRatio(on, hex);
  return value < 4.5 ? [`${on} sobre ${hex}: ${value.toFixed(2)} < 4.5`] : [];
}

test("D2: el detector rechaza #2f81f7 y acepta #1d4ed8", () => {
  assert.equal(hoverTextViolations("#2f81f7").length, 1);
  assert.equal(hoverTextViolations("#1d4ed8").length, 0);
});

test("D2: cada hover del acento lleva el texto blanco a 4.5:1", () => {
  const definitions = Object.entries(CSS).flatMap(([file, source]) =>
    [...stripComments(source).matchAll(/--ds-accent-primary-hover:\s*([^;]+);/gi)]
      .map(([, value]) => ({ file, value: value.trim() })));
  assert.ok(definitions.length > 0, "--ds-accent-primary-hover no está definido");
  for (const { file, value } of definitions) {
    assert.match(value, /^#[0-9a-f]{6}$/i, `${file}: ${value} no es un hex`);
    assert.deepEqual(hoverTextViolations(value.toLowerCase()), [], `${file}: ${value}`);
  }
});

// ---------------------------------------------------------------------------- D3
// --ds-state-danger #ef4444 measured 4.19:1 over the elevated surface; --sys-danger
// (#ff8e86 dark, #a11f15-equivalent light) clears 4.5:1.

export function dangerViolations(hex, surface) {
  const value = contrastRatio(hex, surface);
  return value < 4.5 ? [`${hex} sobre ${surface}: ${value.toFixed(2)} < 4.5`] : [];
}

test("D3: el detector rechaza #ef4444 sobre elevada y acepta #ff8e86", () => {
  assert.equal(dangerViolations("#ef4444", "#1c2330").length, 1);
  assert.equal(dangerViolations("#ff8e86", "#1c2330").length, 0);
});

test("D3: danger se lee sobre la superficie elevada en cada tema", () => {
  const definitions = [...stripComments(CSS[MATERIAL]).matchAll(/--ds-state-danger:\s*(#[0-9a-f]{6})/gi)]
    .map(([, hex]) => hex.toLowerCase());
  assert.ok(definitions.length >= 2, `solo ${definitions.length} definiciones de --ds-state-danger`);
  assert.equal(definitions[0], "#ff8e86", "el danger oscuro debe ser --sys-danger");
  assert.deepEqual(dangerViolations(definitions[0], "#1c2330"), []);
  assert.deepEqual(dangerViolations(definitions[1], "#ffffff"), []);
});

// ---------------------------------------------------------------------------- D4
// border-subtle (≈1.7:1) was the only boundary of a control; border-control measures
// 3.71:1 over the elevated dark surface and 4.04:1 over the light canvas.

const CONTROL = /(^|[\s,>+~])(button|input|select|textarea)\b|\[role=["']?(button|checkbox|switch)|btn|mat-btn|nav-btn|slider|toggle/i;

export function findWeakControlBorders(source, file = "x.css") {
  const found = [];
  for (const [, selector, body] of stripComments(source).matchAll(/([^{}]+)\{([^{}]*)\}/g)) {
    if (!CONTROL.test(selector)) continue;
    for (const [, property, value] of body.matchAll(/([\w-]+)\s*:\s*([^;]+)/g)) {
      if (!/^border(-(top|right|bottom|left|block|inline)(-(start|end))?)?$/i.test(property)) continue;
      if (/(^|[^\w-])--ds-border-subtle(?![\w-])/.test(value)) {
        found.push(`${file}: ${selector.trim().replace(/\s+/g, " ")}: ${property}: ${value.trim()}`);
      }
    }
  }
  return found;
}

test("D4: el detector ve un control con border-subtle como único límite", () => {
  assert.equal(findWeakControlBorders(".x-btn { border: 1px solid var(--ds-border-subtle); }").length, 1);
  assert.equal(findWeakControlBorders(".x-panel { border: 1px solid var(--ds-border-subtle); }").length, 0);
  assert.equal(findWeakControlBorders(".x-btn { border: 1px solid var(--ds-border-control); }").length, 0);
});

test("D4: ningún control tiene border-subtle como único límite", () => {
  const violations = Object.entries(CSS).flatMap(([file, source]) => findWeakControlBorders(source, file));
  assert.deepEqual(violations, []);
});

test("D4: el borde de control alcanza 3:1 en cada tema", () => {
  const definitions = [...stripComments(CSS[MATERIAL]).matchAll(/--ds-border-control:\s*(#[0-9a-f]{6})/gi)]
    .map(([, hex]) => hex.toLowerCase());
  assert.ok(definitions.length >= 2, `solo ${definitions.length} definiciones de --ds-border-control`);
  assert.ok(contrastRatio(definitions[0], "#1c2330") >= 3, `oscuro: ${definitions[0]}`);
  assert.ok(contrastRatio(definitions[1], "#e8edf3") >= 3, `claro: ${definitions[1]}`);
});
