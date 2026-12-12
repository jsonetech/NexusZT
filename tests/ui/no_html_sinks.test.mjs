import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { join, relative } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

// The dashboard shows text that comes from the gateway: agent names and descriptions, upstream
// error messages. The page also keeps the bearer token in localStorage. Setting any of that text
// as HTML (or running it as code) would let it take the token, so the code builds elements and
// sets textContent instead. This test keeps it that way.
const ui = fileURLToPath(new URL("../../ui/", import.meta.url));

const SINKS = [
  [/\.\s*innerHTML\b/, "innerHTML"],
  [/\.\s*outerHTML\b/, "outerHTML"],
  [/\.\s*insertAdjacentHTML\s*\(/, "insertAdjacentHTML"],
  [/\bdocument\s*\.\s*write(ln)?\s*\(/, "document.write"],
  [/\bsrcdoc\b/, "srcdoc"],
  [/\beval\s*\(/, "eval"],
  [/\bnew\s+Function\s*\(/, "new Function"],
];

/** The sinks used on each line that is code. A line that starts a comment is not looked at. */
function findSinks(source) {
  const found = [];
  source.split("\n").forEach((line, index) => {
    if (/^\s*(\/\/|\/\*|\*)/.test(line)) return;
    for (const [pattern, name] of SINKS) {
      if (pattern.test(line)) found.push(`${name} on line ${index + 1}`);
    }
  });
  return found;
}

function scriptFiles(dir) {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) return scriptFiles(path);
    return /\.m?js$/.test(entry.name) ? [path] : [];
  });
}

test("the detector flags every kind of sink it lists, and nothing else", () => {
  const samples = [
    ["el.innerHTML = x;", "innerHTML"],
    ["el . outerHTML = x;", "outerHTML"],
    ["el.insertAdjacentHTML('beforeend', x);", "insertAdjacentHTML"],
    ["document.write(x);", "document.write"],
    ["frame.srcdoc = x;", "srcdoc"],
    ["eval(x);", "eval"],
    ["const f = new Function('a', x);", "new Function"],
  ];
  for (const [code, name] of samples) {
    assert.equal(findSinks(code).length, 1, `${name} is not detected in: ${code}`);
  }
  assert.deepEqual(findSinks("// el.innerHTML = x;\n  /* eval(x) */\n   * el.innerHTML"), []);
  assert.deepEqual(findSinks("el.textContent = x;\nel.append(a, b);\nel.className = 'acp-desc';"), []);
});

test("nothing in ui/ turns text into HTML or code", () => {
  const files = scriptFiles(ui);
  assert.ok(files.length >= 3, `expected the dashboard's scripts under ${ui}, found ${files.length}`);
  const offenders = files.flatMap((file) =>
    findSinks(readFileSync(file, "utf8")).map((hit) => `${relative(ui, file)}: ${hit}`),
  );
  assert.deepEqual(offenders, []);
});
