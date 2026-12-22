// Captures the legacy home DOM baseline from the inline markup of
// ui/index.html BEFORE the M1 widget migration (blueprint UI §12 F1-M1).
//
// The two migrated sections are sliced out of the page by anchor, parsed with
// a small tag tokenizer into the mini DOM and serialized deterministically, so
// the fixture is a faithful picture of today's inline path - not a hand
// transcription of it. Run with:
//
//   node tests/ui/helpers/capture-legacy-home.mjs
//
// The M1 widgets must serialize to the same text (tests/ui/legacy-home-snapshot.test.mjs).

import { readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

import { createDocument, serializeChildren } from "./mini-dom.mjs";

const ROOT = new URL("../../../", import.meta.url);
export const INDEX_HTML = new URL("ui/index.html", ROOT);
export const BASELINE = new URL("tests/ui/fixtures/legacy-home.baseline.txt", ROOT);

// Every difference between the HTML source and the fixture, and why.
export const NORMALIZATIONS = Object.freeze([
  "Whitespace: source indentation and newlines between tags are dropped, and each text run is trimmed with internal runs collapsed to one space (HTML whitespace semantics). The rendered page is unchanged.",
  'Attribute quoting: values are serialized double-quoted and escaped, so the source single-quoted placeholder becomes placeholder="{&quot;note&quot;:&quot;reviewed&quot;}".',
  "Attribute order: attributes keep the source order; the widgets set them in the same order.",
  "Entities: decoded while parsing (the captured fragments only carry the placeholder quotes; no & entities).",
  "Dynamic values: none. Neither section has a timestamp or a counter; the two mutable outputs (#acp-verify-pre and #acp-receipts-pre) are captured at their initial markup text.",
]);

/** HTML character references used by the captured fragments. */
function decodeEntities(value) {
  return value
    .replace(/&#x([0-9a-f]+);/gi, (_, hex) => String.fromCodePoint(Number.parseInt(hex, 16)))
    .replace(/&#(\d+);/g, (_, dec) => String.fromCodePoint(Number(dec)))
    .replace(/&quot;/g, '"')
    .replace(/&apos;/g, "'")
    .replace(/&lt;/g, "<")
    .replace(/&gt;/g, ">")
    .replace(/&amp;/g, "&");
}

const TOKEN =
  /<!--[\s\S]*?-->|<\/([a-zA-Z][\w.-]*)\s*>|<([a-zA-Z][\w.-]*)((?:\s+[^\s=/>]+(?:\s*=\s*(?:"[^"]*"|'[^']*'|[^\s>]+))?)*)\s*\/?>|([^<]+)/g;
const ATTRIBUTE = /([^\s=/>]+)(?:\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s>]+)))?/g;

/**
 * Parses a well-formed HTML fragment (no void elements) into mini-DOM nodes.
 * Returns the top-level nodes.
 */
export function parseHtmlFragment(html, document = createDocument()) {
  const roots = [];
  const stack = [];
  const append = (node) => (stack.length ? stack[stack.length - 1] : { appendChild: (n) => roots.push(n) }).appendChild(node);
  let match;
  const tokens = new RegExp(TOKEN.source, "g");
  while ((match = tokens.exec(html)) !== null) {
    const [raw, closeTag, openTag, attributes, text] = match;
    if (raw.startsWith("<!--")) continue;
    if (closeTag) {
      stack.pop();
      continue;
    }
    if (openTag) {
      const element = document.createElement(openTag);
      const attrs = new RegExp(ATTRIBUTE.source, "g");
      let attribute;
      while ((attribute = attrs.exec(attributes ?? "")) !== null) {
        const [, name, doubleQuoted, singleQuoted, bare] = attribute;
        element.setAttribute(name, decodeEntities(doubleQuoted ?? singleQuoted ?? bare ?? ""));
      }
      append(element);
      stack.push(element);
      continue;
    }
    if (text !== undefined) {
      const normalized = text.replace(/\s+/g, " ").trim();
      if (normalized) append(document.createTextNode(normalized));
    }
  }
  return roots;
}

function lineIndex(lines, needle, from = 0) {
  for (let index = from; index < lines.length; index += 1) {
    if (lines[index].includes(needle)) return index;
  }
  return -1;
}

function slice(lines, start, end) {
  if (start < 0 || end < start) throw new Error(`anchor not found in ui/index.html (${start}..${end})`);
  return lines.slice(start, end + 1).join("\n");
}

/**
 * The inline markup of the two M1 sections, keyed by widget id:
 * - seal.form: the Receipt Verification form row plus its result pre.
 * - history.table: the Ed25519 Receipts trigger and its dialog.
 */
export function extractLegacyFragments(html) {
  const lines = html.split(/\r?\n/);
  const heading = lineIndex(lines, "Receipt Verification (POST /admin/acp/receipts/verify)");
  const formStart = lineIndex(lines, '<div class="form-row">', heading);
  const verifyPre = lineIndex(lines, 'id="acp-verify-pre"', formStart);
  const receiptsButton = lineIndex(lines, 'id="acp-receipts-btn"');
  const dialogStart = lineIndex(lines, 'id="acp-receipts-dialog"');
  const dialogEnd = lineIndex(lines, "</dialog>", dialogStart);
  return {
    "seal.form": slice(lines, formStart, verifyPre),
    "history.table": `${lines[receiptsButton].trim()}\n${slice(lines, dialogStart, dialogEnd)}`,
  };
}

/** The full fixture text: header, normalization list and one section per widget. */
export function captureLegacyHome(html = readFileSync(INDEX_HTML, "utf8")) {
  const fragments = extractLegacyFragments(html);
  const lines = [
    "# Legacy home DOM baseline, captured from ui/index.html before the M1 widget",
    "# migration (blueprint UI section 12, F1-M1). Generated by:",
    "#   node tests/ui/helpers/capture-legacy-home.mjs",
    "# Format: tests/ui/helpers/mini-dom.mjs serializeChildren() output.",
    "# Normalizations (the only allowed differences from the HTML source):",
    ...NORMALIZATIONS.map((note, index) => `#   ${index + 1}. ${note}`),
  ];
  for (const [widgetId, fragment] of Object.entries(fragments)) {
    const document = createDocument();
    const holder = document.createElement("div");
    for (const node of parseHtmlFragment(fragment, document)) holder.appendChild(node);
    lines.push(`[${widgetId}]`, serializeChildren(holder));
  }
  return `${lines.join("\n")}\n`;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const text = captureLegacyHome();
  writeFileSync(BASELINE, text);
  console.log(`wrote ${fileURLToPath(BASELINE)} (${text.split("\n").length - 1} lines)`);
}
