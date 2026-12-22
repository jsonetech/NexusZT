import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { gzipSync } from "node:zlib";

import { UI, designFiles, readDesign, uiFiles, report } from "./helpers/design.mjs";

// §19.1 design-budget gate in REPORT mode: CSS <= 40 KB gzip, fonts <= 90 KB, each image
// <= 120 KB. REPORT mode prints the measured sizes and never fails. To enforce, replace
// report(t, ...) with assert.deepEqual(violations, []).

const KiB = 1024;
const CSS_BUDGET = 40 * KiB;
const FONT_BUDGET = 90 * KiB;
const IMAGE_BUDGET = 120 * KiB;

test("presupuesto de CSS: 40 KB gzip", (t) => {
  const design = gzipSync(Buffer.from(designFiles().map(readDesign).join("\n"))).length;
  const shipped = gzipSync(
    Buffer.from(uiFiles(".css").map((file) => readFileSync(join(UI, file))).join("\n")),
  ).length;
  const violations = [];
  if (design > CSS_BUDGET) violations.push(`ui/design/: ${design} B gzip > ${CSS_BUDGET} B`);
  // §19.1 measures the complete CSS today (≈343 KB, ≈65 KB gzip), so the shipped total is the gate.
  if (shipped > CSS_BUDGET) violations.push(`ui/ completo: ${shipped} B gzip > ${CSS_BUDGET} B`);
  report(t, `CSS gzip: ui/design/ ${design} B, ui/ completo ${shipped} B (presupuesto ${CSS_BUDGET} B)`, violations);
});

test("presupuesto de fuentes: 90 KB", (t) => {
  const fonts = uiFiles(".woff2");
  const total = fonts.reduce((sum, file) => sum + readFileSync(join(UI, file)).length, 0);
  const violations = total > FONT_BUDGET ? [`${total} B > ${FONT_BUDGET} B (${fonts.join(", ")})`] : [];
  report(t, `fuentes ${total} B (presupuesto ${FONT_BUDGET} B)`, violations);
});

test("presupuesto de imagen: 120 KB por imagen", (t) => {
  const images = uiFiles(".png").concat(uiFiles(".webp"));
  let largest = ["", 0];
  const violations = [];
  for (const file of images) {
    const size = readFileSync(join(UI, file)).length;
    if (size > largest[1]) largest = [file, size];
    if (size > IMAGE_BUDGET) violations.push(`${file}: ${size} B > ${IMAGE_BUDGET} B`);
  }
  report(t, `imagen mayor: ${largest[0]} ${largest[1]} B (presupuesto ${IMAGE_BUDGET} B por imagen)`, violations);
});
