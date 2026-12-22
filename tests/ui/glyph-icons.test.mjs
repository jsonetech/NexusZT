// D10 (DESIGN.md §8): a Unicode glyph or an emoji is never an icon. The icon
// set (ui/design/icons.js) draws every icon shape; this test keeps the old
// habit out of the sources.
//
// What is flagged, in ui/**/*.{js,html,css}:
// - a string literal in JS or CSS holding a symbol character (raw, \uXXXX
//   escaped, or an HTML entity);
// - a symbol character anywhere in the HTML, outside comments.
//
// Ordinary text punctuation is not a symbol and stays allowed: · (middle dot),
// – and — (dashes), … (ellipsis), ° (degree), accented letters.

import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { join, relative } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const ui = fileURLToPath(new URL("../../ui/", import.meta.url));

/** Arrows, technical and geometric shapes, dingbats, emoji and their joiners. */
const SYMBOLS = /[\u00D7\u2190-\u21FF\u2300-\u23FF\u25A0-\u25FF\u2600-\u27BF\u2B00-\u2BFF\uFE0F\u200D]|[\u{1F000}-\u{1FAFF}]/u;

/** HTML named entities that stand for a symbol (numeric ones are decoded directly). */
const NAMED_ENTITIES = {
  rarr: "\u2192", larr: "\u2190", uarr: "\u2191", darr: "\u2193", harr: "\u2194",
  check: "\u2713", cross: "\u2715", times: "\u00D7", star: "\u2605", bullet: "\u2022",
};

export function decodeEntities(text) {
  return String(text)
    .replace(/&#x([0-9a-f]+);/gi, (_, hex) => String.fromCodePoint(Number.parseInt(hex, 16)))
    .replace(/&#(\d+);/g, (_, dec) => String.fromCodePoint(Number(dec)))
    .replace(/&([a-z]+);/gi, (whole, name) => NAMED_ENTITIES[name.toLowerCase()] ?? whole);
}

export function decodeEscapes(text) {
  return String(text)
    .replace(/\\u\{([0-9a-f]+)\}/gi, (_, hex) => String.fromCodePoint(Number.parseInt(hex, 16)))
    .replace(/\\u([0-9a-f]{4})/gi, (_, hex) => String.fromCodePoint(Number.parseInt(hex, 16)))
    .replace(/\\x([0-9a-f]{2})/gi, (_, hex) => String.fromCodePoint(Number.parseInt(hex, 16)));
}

const STRING = /"(?:[^"\\\n]|\\.)*"|'(?:[^'\\\n]|\\.)*'|`(?:[^`\\]|\\.)*`/g;
const stripCssComments = (source) => source.replace(/\/\*[\s\S]*?\*\//g, "");
const stripHtmlComments = (source) => source.replace(/<!--[\s\S]*?-->/g, "");

/** Every glyph-or-emoji-as-icon occurrence in one source file. */
export function findGlyphIcons(source, file) {
  const found = [];
  if (file.endsWith(".html")) {
    const html = decodeEntities(stripHtmlComments(source));
    html.split(/\r?\n/).forEach((line, index) => {
      if (SYMBOLS.test(line)) found.push(`${file}:${index + 1}: ${line.trim().slice(0, 80)}`);
    });
    return found;
  }
  const css = file.endsWith(".css");
  const text = css ? stripCssComments(source) : String(source);
  text.split(/\r?\n/).forEach((line, index) => {
    if (!css && /^\s*(\/\/|\/\*|\*)/.test(line)) return; // a comment is not code
    for (const [literal] of line.matchAll(STRING)) {
      if (SYMBOLS.test(decodeEscapes(literal.slice(1, -1)))) {
        found.push(`${file}:${index + 1}: ${literal.slice(0, 40)}`);
      }
    }
  });
  return found;
}

function sourceFiles(dir) {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) return sourceFiles(path);
    return /\.(m?js|html|css)$/.test(entry.name) ? [path] : [];
  });
}

test("the detector flags every glyph-as-icon form and accepts real text", () => {
  const samples = [
    ['glyph.textContent = "\u2302";', "raw glyph"],
    ['link.textContent = "Docs \\u2197";', "escaped glyph"],
    ['<span class="kk-glyph-icon">\u25EB</span>', "glyph in HTML"],
    ["<a>Powered by ACP &#8599;</a>", "entity in HTML"],
    ['close.textContent = "\\u00D7";', "times sign"],
    ['const label = "\u{1F512}";', "emoji"],
  ];
  for (const [code, name] of samples) {
    assert.equal(findGlyphIcons(code, `sample.${code.startsWith("<") ? "html" : "js"}`).length, 1, `${name} is not detected in: ${code}`);
  }
  const accepted = [
    ['span.textContent = `Chat \u2014 ${agent.description}`;', "js"],
    ['const x = "ML-KEM \u00B7 ChaCha20 \u00B7 Ed25519";', "js"],
    ['const y = "Length 0 \u00B7 ~0 bits \u00B7 Weak";', "js"],
    ['const z = "3,5 \u00B0C";', "js"],
    ['const d = "M12 5v14M5 12h14";', "js"],
    ['/* \u21D2 only in a comment */\na { color: var(--ds-text); }', "css"],
    ['<!-- \u25EB in an HTML comment --><p>NEXUS\u00B7ZT</p>', "html"],
  ];
  for (const [code, ext] of accepted) {
    assert.deepEqual(findGlyphIcons(code, `sample.${ext}`), [], code);
  }
});

test("no glyph or emoji is used as an icon in the UI sources", () => {
  const files = sourceFiles(ui);
  assert.ok(files.length >= 3, `expected the dashboard's sources under ${ui}, found ${files.length}`);
  const offenders = files.flatMap((file) =>
    findGlyphIcons(readFileSync(file, "utf8"), relative(ui, file).replace(/\\/g, "/")),
  );
  assert.deepEqual(offenders, []);
});
