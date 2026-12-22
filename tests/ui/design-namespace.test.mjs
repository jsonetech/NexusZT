import assert from "node:assert/strict";
import { test } from "node:test";

import { designFiles, readDesign, stripComments, lines, report } from "./helpers/design.mjs";

// §19.1 design-namespace gate in REPORT mode: new code must not use the legacy --ds-* system,
// the --ref-* primitives (only tokens.sys.css reads them) or the --color-* aliases that
// console-shell.css declares with Tailwind's @theme inline (§3.3). REPORT mode prints
// violations and never fails. To enforce, replace report(t, ...) with assert.deepEqual.

const PRIMITIVE = "tokens.ref.css";
const SEMANTIC = "tokens.sys.css";

export function findForbidden(source, file) {
  const found = [];
  lines(stripComments(source)).forEach((line, index) => {
    const where = `${file}:${index + 1}`;
    for (const [, name] of line.matchAll(/(--(?:ds|color)-[\w-]+)/g)) found.push(`${where}: ${name}`);
    if (file !== PRIMITIVE && file !== SEMANTIC) {
      for (const [, name] of line.matchAll(/(--ref-[\w-]+)/g)) found.push(`${where}: ${name}`);
    }
  });
  return found;
}

test("el detector rechaza prefijos heredados y acepta token semántico", () => {
  assert.equal(findForbidden("a { color: var(--ds-text); }", "components/button.css").length, 1);
  assert.equal(findForbidden("a { color: var(--color-primary); }", SEMANTIC).length, 1);
  assert.equal(findForbidden("a { color: var(--ref-ink-50); }", "components/button.css").length, 1);
  assert.equal(findForbidden("a { color: var(--ref-ink-50); }", SEMANTIC).length, 0);
  assert.equal(findForbidden("a { color: var(--sys-text); }", "components/button.css").length, 0);
});

test("sin --ds-*, --ref-* ni --color-* fuera de la capa de tokens", (t) => {
  const violations = designFiles().flatMap((file) => findForbidden(readDesign(file), file));
  report(t, "design-namespace", violations);
});
