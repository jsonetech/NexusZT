// Captures the header brand block of ui/index.html (the logo button) as a
// mini-DOM snapshot, the same way capture-legacy-home.mjs captures the widget
// sections: sliced out of the page by anchor, parsed by the shared tag
// tokenizer and serialized deterministically. Run to regenerate:
//
//   node tests/ui/helpers/brand.mjs
//
// The fixture is the DOM guard of the brand: it changes only when the brand
// changes on purpose (DESIGN.md §19.4).

import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

import { parseHtmlFragment } from "./capture-legacy-home.mjs";
import { createDocument, serializeChildren } from "./mini-dom.mjs";

export const INDEX_HTML = new URL("../../../ui/index.html", import.meta.url);
export const BRAND_BASELINE = new URL("../fixtures/brand-header.baseline.txt", import.meta.url);

/** The brand block: the logo button line through its closing tag. */
export function extractBrand(html = readFileSync(INDEX_HTML, "utf8")) {
  const lines = String(html).split(/\r?\n/);
  const start = lines.findIndex((line) => line.includes('id="logo-home-btn"'));
  if (start < 0) throw new Error('brand anchor id="logo-home-btn" not found in ui/index.html');
  let end = start;
  while (end < lines.length && !lines[end].includes("</button>")) end += 1;
  if (end >= lines.length) throw new Error("the brand button is never closed in ui/index.html");
  return lines.slice(start, end + 1).join("\n");
}

/** The serialized brand block, as committed in the fixture (with a final newline). */
export function captureBrand(html) {
  const document = createDocument();
  const holder = document.createElement("div");
  for (const node of parseHtmlFragment(extractBrand(html), document)) holder.appendChild(node);
  return `${serializeChildren(holder)}\n`;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  // Write only on a real change: a CRLF checkout must not dirty the fixture.
  const text = captureBrand();
  const current = existsSync(BRAND_BASELINE)
    ? readFileSync(BRAND_BASELINE, "utf8").replace(/\r\n/g, "\n")
    : "";
  if (current === text) {
    console.log(`unchanged ${fileURLToPath(BRAND_BASELINE)}`);
  } else {
    writeFileSync(BRAND_BASELINE, text);
    console.log(`wrote ${fileURLToPath(BRAND_BASELINE)} (${text.split("\n").length - 1} lines)`);
  }
}
