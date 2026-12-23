// The industry-strings gate (blueprint §5 rule 2: "Ninguna rama por industria o
// profileId en código"; F1 exit: "0 cadenas de industria fuera de config/").
//
// The detector, defined honestly:
//
// - Vocabulary: the tokens that are industry-specific in this repository - the
//   shipped profile ids and the distinctive words of their documents:
//   haccp, ai-act, ai_act, food, kitchen, sanitary, milli_celsius.
//   Deliberately NOT listed: words that also have a generic meaning and would
//   make the gate noisy - `temperature` (a model sampling parameter, and a
//   generic data example), `inspector`, `customer`, `auditor` (occupations).
//   The gate covers the unambiguous markers, case-insensitively.
// - Scope: ui/**/*.js and crates/**/src/**/*.rs - production source only.
//   config/ is where industry text belongs; test modules and fixtures are
//   excluded (they legitimately name industries as data).
// - Rust test code: everything from the first `#[cfg(test)]` line to the end of
//   the file is skipped. That is this repository's convention (test modules go
//   last); the file header of a production item must stay above it.
// - One exception: a line that references a file under config/profiles/. The
//   compiled-in profile catalog has to name the TOML files it embeds
//   (crates/nexus-gateway/src/profile/loader.rs); that is a data path, not a
//   branch on an industry.
//
// A violation is reported as `file:line: token: text` and fails the test.

import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join, relative } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const ROOT = fileURLToPath(new URL("../../", import.meta.url));

/** The industry markers of this repository (see the header for the list). */
export const INDUSTRY_VOCABULARY = Object.freeze([
  "haccp",
  "ai-act",
  "ai_act",
  "food",
  "kitchen",
  "sanitary",
  "milli_celsius",
]);

/** The compiled-in catalog path: the one allowed reason to name an industry file. */
const CONFIG_REFERENCE = "config/profiles/";

/** Everything from the first `#[cfg(test)]` line is test code. */
export function productionText(file, text) {
  if (!file.endsWith(".rs")) return text;
  const lines = text.split("\n");
  const cut = lines.findIndex((line) => /^\s*#\[cfg\(test\)\]/.test(line));
  return (cut >= 0 ? lines.slice(0, cut) : lines).join("\n");
}

/** The vocabulary hits of one file: `[{ line, token, text }]` (1-based line). */
export function findIndustryStrings(file, text, vocabulary = INDUSTRY_VOCABULARY) {
  const hits = [];
  const lines = productionText(file, text).split("\n");
  for (const [index, line] of lines.entries()) {
    if (line.includes(CONFIG_REFERENCE)) continue; // the catalog path exception
    const lower = line.toLowerCase();
    for (const token of vocabulary) {
      if (lower.includes(token)) hits.push({ line: index + 1, token, text: line.trim().slice(0, 120) });
    }
  }
  return hits;
}

/** Every file under `directory` whose name ends with one of `extensions`. */
function filesUnder(directory, extensions) {
  const files = [];
  for (const entry of readdirSync(join(ROOT, directory), { withFileTypes: true })) {
    const path = join(ROOT, directory, entry.name);
    if (entry.isDirectory()) files.push(...filesUnder(join(directory, entry.name), extensions));
    else if (extensions.some((extension) => entry.name.endsWith(extension))) files.push(path);
  }
  return files;
}

// ---------------------------------------------------------------- detector

test("the detector catches an industry string and spares generic words", () => {
  const planted = findIndustryStrings("sample.js", 'const label = "HACCP record";');
  assert.equal(planted.length, 1);
  assert.equal(planted[0].token, "haccp");
  assert.equal(planted[0].line, 1);

  assert.deepEqual(findIndustryStrings("sample.js", 'const temperature = 0.2; // generic'), []);
  assert.deepEqual(
    findIndustryStrings("loader.rs", 'file: "config/profiles/haccp.toml",'),
    [],
    "a config path is the documented exception",
  );
  assert.deepEqual(
    findIndustryStrings("receipts.rs", "#[cfg(test)]\nmod tests {\n const X: &str = \"haccp\";\n}"),
    [],
    "test modules are excluded",
  );
});

// ---------------------------------------------------------------- the tree

test("no industry string lives outside config/ in production code", () => {
  const files = [
    ...filesUnder("ui", [".js"]),
    ...filesUnder(join("crates"), [".rs"]).filter((file) => file.split(/[\\/]/).includes("src")),
  ];
  assert.ok(files.length > 100, `the scan covers the tree (${files.length} files)`);
  let lines = 0;
  const offenders = [];
  for (const file of files) {
    const text = readFileSync(file, "utf8");
    lines += text.split("\n").length;
    for (const hit of findIndustryStrings(file, text)) {
      offenders.push(`${relative(ROOT, file)}:${hit.line}: ${hit.token}: ${hit.text}`);
    }
  }
  assert.ok(lines > 10_000, `the scan reads the sources (${lines} lines)`);
  assert.deepEqual(offenders, []);
});
