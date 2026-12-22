// Captures the legacy DOM baselines from the inline markup of ui/index.html:
//
// - legacy-home.baseline.txt: the M1 sections (seal.form, history.table),
//   captured BEFORE the M1 widget migration.
// - migrated-sections.baseline.txt: the M2 sections (the rest of the migrated
//   widgets), captured BEFORE the M2 extraction.
//
// The fixtures are frozen: they are the DOM guard of the widgets and are never
// regenerated to make a test pass. M3 removed the inline sections from the
// page, so the extractors now return no sections; the snapshot tests assert
// exactly that (the inline path stays gone) while the widgets keep rendering
// the committed fixtures.
//
// The sections are sliced out of the page by anchor, parsed with a small tag
// tokenizer into the mini DOM and serialized deterministically, so each
// fixture is a faithful picture of the inline path that existed - not a hand
// transcription of it. Run with:
//
//   node tests/ui/helpers/capture-legacy-home.mjs
//
// Each widget must serialize to the same text (tests/ui/legacy-home-snapshot
// and tests/ui/migrated-sections-snapshot).

import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

import { createDocument, serializeChildren } from "./mini-dom.mjs";

const ROOT = new URL("../../../", import.meta.url);
export const INDEX_HTML = new URL("ui/index.html", ROOT);
export const BASELINE = new URL("tests/ui/fixtures/legacy-home.baseline.txt", ROOT);
export const MIGRATED_SECTIONS_BASELINE = new URL(
  "tests/ui/fixtures/migrated-sections.baseline.txt",
  ROOT,
);

// Every difference between the HTML source and the M1 fixture, and why.
export const NORMALIZATIONS = Object.freeze([
  "Whitespace: source indentation and newlines between tags are dropped, and each text run is trimmed with internal runs collapsed to one space (HTML whitespace semantics). The rendered page is unchanged.",
  'Attribute quoting: values are serialized double-quoted and escaped, so the source single-quoted placeholder becomes placeholder="{&quot;note&quot;:&quot;reviewed&quot;}".',
  "Attribute order: attributes keep the source order; the widgets set them in the same order.",
  "Entities: decoded while parsing (the captured fragments only carry the placeholder quotes; no & entities).",
  "Dynamic values: none. Neither section has a timestamp or a counter; the two mutable outputs (#acp-verify-pre and #acp-receipts-pre) are captured at their initial markup text.",
]);

// Every difference between the HTML source and the M2 fixture, and why.
export const SECTION_NORMALIZATIONS = Object.freeze([
  "Whitespace: same rule as the M1 fixture - source indentation and newlines between tags are dropped, and each text run is trimmed with internal runs collapsed to one space (HTML whitespace semantics). The rendered page is unchanged.",
  "Attribute quoting: values are serialized double-quoted and escaped. Once the inline handlers are dropped, none of these fragments carries a single-quoted attribute.",
  "Attribute order: attributes keep the source order; the widgets set them in the same order.",
  "Entities: decoded while parsing. These fragments carry no character references.",
  "Inline event handlers: the Quick Rack buttons navigate through onclick attributes in the page. Inline script is forbidden by the page CSP and a widget attaches behavior with addEventListener, so on* attributes are dropped from the fixture. This is the only DOM difference from the source.",
  "Dynamic values: none. These sections show static labels and placeholder text; the mutable outputs (#hud-* values and notes, #landmark-pre, #admin-key-*, #admin-status, #admin-error and #admin-users-list) are captured at their initial markup text.",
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

// Void elements have no closing tag: they are appended but never pushed on the
// parse stack (the M2 fragments contain an <input>).
const VOID_ELEMENTS = new Set([
  "area", "base", "br", "col", "embed", "hr", "img", "input",
  "link", "meta", "param", "source", "track", "wbr",
]);

const TOKEN =
  /<!--[\s\S]*?-->|<\/([a-zA-Z][\w.-]*)\s*>|<([a-zA-Z][\w.-]*)((?:\s+[^\s=/>]+(?:\s*=\s*(?:"[^"]*"|'[^']*'|[^\s>]+))?)*)\s*\/?>|([^<]+)/g;
const ATTRIBUTE = /([^\s=/>]+)(?:\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s>]+)))?/g;

/**
 * Parses a well-formed HTML fragment into mini-DOM nodes. Void elements are
 * honoured; returns the top-level nodes.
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
      const selfClosing = /\/\s*>$/.test(raw) || VOID_ELEMENTS.has(openTag.toLowerCase());
      if (!selfClosing) stack.push(element);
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
  for (let index = Math.max(0, from); index < lines.length; index += 1) {
    if (lines[index].includes(needle)) return index;
  }
  return -1;
}

function slice(lines, start, end) {
  if (start < 0 || end < start) throw new Error(`anchor not found in ui/index.html (${start}..${end})`);
  return lines.slice(start, end + 1).join("\n");
}

/** Line index of the tag that closes the element opened on `start`. */
function closingLine(lines, start, tag) {
  if (start < 0) throw new Error(`anchor not found in ui/index.html (${start})`);
  const open = new RegExp(`<${tag}(?=[\\s>])`, "g");
  const close = new RegExp(`</${tag}\\s*>`, "g");
  let depth = 0;
  for (let index = start; index < lines.length; index += 1) {
    depth += (lines[index].match(open) || []).length;
    depth -= (lines[index].match(close) || []).length;
    if (index > start && depth === 0) return index;
  }
  throw new Error(`unclosed <${tag}> from line ${start + 1} of ui/index.html`);
}

/** The `[widgetId]` sections of a baseline fixture, keyed by widget id. */
export function parseBaselineSections(text) {
  const sections = new Map();
  let current = null;
  for (const line of String(text).replace(/\r\n/g, "\n").split("\n")) {
    const header = /^\[([a-z0-9.]+)\]$/.exec(line);
    if (header) {
      current = header[1];
      sections.set(current, []);
      continue;
    }
    if (!current || line.startsWith("#")) continue;
    sections.get(current).push(line);
  }
  return new Map([...sections].map(([id, lines]) => [id, lines.join("\n").trimEnd()]));
}

/**
 * The inline markup of the two M1 sections, keyed by widget id:
 * - seal.form: the Receipt Verification form row plus its result pre.
 * - history.table: the Ed25519 Receipts trigger and its dialog.
 *
 * A section missing from the page (removed in M3) is simply absent from the
 * result, so a test can assert that the inline path is gone.
 */
export function extractLegacyFragments(html) {
  const lines = html.split(/\r?\n/);
  const fragments = {};
  const heading = lineIndex(lines, "Receipt Verification (POST /admin/acp/receipts/verify)");
  const formStart = lineIndex(lines, '<div class="form-row">', heading);
  const verifyPre = lineIndex(lines, 'id="acp-verify-pre"', formStart);
  const receiptsButton = lineIndex(lines, 'id="acp-receipts-btn"');
  const dialogStart = lineIndex(lines, 'id="acp-receipts-dialog"');
  const dialogEnd = lineIndex(lines, "</dialog>", dialogStart);
  if (formStart >= 0 && verifyPre >= formStart) {
    fragments["seal.form"] = slice(lines, formStart, verifyPre);
  }
  if (receiptsButton >= 0 && dialogStart >= 0 && dialogEnd >= dialogStart) {
    fragments["history.table"] = `${lines[receiptsButton].trim()}\n${slice(lines, dialogStart, dialogEnd)}`;
  }
  return fragments;
}

/** The full M1 fixture text: header, normalization list and one section per widget. */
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

/**
 * The inline markup of the M2 sections, keyed by widget id:
 * - kpi.counter: the Telemetry HUD KPI tiles.
 * - anchor.status: the MTC Landmarks actions and their output.
 * - tenant.keys: the tenant signing key list and its public key.
 * - admin.users: the Users block of the Tenant administration view.
 * - nav.quick: the Quick Rack of the sidebar.
 *
 * A section missing from the page (removed in M3) is simply absent from the
 * result, so a test can assert that the inline path is gone.
 */
export function extractMigratedSections(html) {
  const lines = html.split(/\r?\n/);
  const sections = {};
  const hud = lineIndex(lines, 'id="telemetry-hud"');
  if (hud >= 0) {
    const bento = lineIndex(lines, '<div class="nx-rune-bento">', hud);
    if (bento >= 0) sections["kpi.counter"] = slice(lines, bento, closingLine(lines, bento, "div"));
  }
  const landmarks = lineIndex(lines, "MTC Landmarks (/v1/landmarks/*)");
  const landmarkActions = lineIndex(lines, '<div class="actions-row" style="margin:0;">', landmarks);
  const landmarkPre = lineIndex(lines, 'id="landmark-pre"', landmarkActions);
  if (landmarks >= 0 && landmarkActions >= 0 && landmarkPre >= landmarkActions) {
    sections["anchor.status"] = slice(lines, landmarkActions, landmarkPre);
  }
  const keyStart = lineIndex(lines, "<h3>Tenant signing key</h3>");
  const keyEnd = lineIndex(lines, 'id="admin-key-public"', keyStart);
  if (keyStart >= 0 && keyEnd >= keyStart) sections["tenant.keys"] = slice(lines, keyStart, keyEnd);
  const usersStart = lineIndex(lines, '<div class="card-header" style="margin-top:0.75rem;">');
  const usersEnd = lineIndex(lines, 'id="admin-error"', usersStart);
  if (usersStart >= 0 && usersEnd >= usersStart) sections["admin.users"] = slice(lines, usersStart, usersEnd);
  const quickRack = lineIndex(lines, '<div class="nx-quick-rack">');
  if (quickRack >= 0) sections["nav.quick"] = slice(lines, quickRack, closingLine(lines, quickRack, "div"));
  return sections;
}

/** Drops on* attributes: inline script is not part of the widget DOM contract. */
function stripInlineHandlers(node) {
  for (const name of [...node.attributes.keys()]) {
    if (/^on/i.test(name)) node.removeAttribute(name);
  }
  for (const child of node.children) stripInlineHandlers(child);
}

/** The full M2 fixture text: header, normalization list and one section per widget. */
export function captureMigratedSections(html = readFileSync(INDEX_HTML, "utf8")) {
  const fragments = extractMigratedSections(html);
  const lines = [
    "# Migrated section DOM baseline for the M2 widget extraction (blueprint UI",
    "# section 12, F1-M2), captured from ui/index.html before the migration.",
    "# Generated by:",
    "#   node tests/ui/helpers/capture-legacy-home.mjs",
    "# Format: tests/ui/helpers/mini-dom.mjs serializeChildren() output.",
    "# Normalizations (the only allowed differences from the HTML source):",
    ...SECTION_NORMALIZATIONS.map((note, index) => `#   ${index + 1}. ${note}`),
  ];
  for (const [widgetId, fragment] of Object.entries(fragments)) {
    const document = createDocument();
    const holder = document.createElement("div");
    for (const node of parseHtmlFragment(fragment, document)) holder.appendChild(node);
    stripInlineHandlers(holder);
    lines.push(`[${widgetId}]`, serializeChildren(holder));
  }
  return `${lines.join("\n")}\n`;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  // Write only on a real change: a checkout may hold CRLF and rewriting it with
  // LF would dirty the working tree without changing the fixture.
  const write = (file, text) => {
    const current = existsSync(file) ? readFileSync(file, "utf8").replace(/\r\n/g, "\n") : "";
    if (current === text) {
      console.log(`unchanged ${fileURLToPath(file)}`);
      return;
    }
    writeFileSync(file, text);
    console.log(`wrote ${fileURLToPath(file)} (${text.split("\n").length - 1} lines)`);
  };
  write(BASELINE, captureLegacyHome());
  write(MIGRATED_SECTIONS_BASELINE, captureMigratedSections());
}
