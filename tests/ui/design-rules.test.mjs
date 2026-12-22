// Generado desde DESIGN.md 3.1. Editar allí.
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { test } from "node:test";

const DIR = new URL("../../ui/design/", import.meta.url);
const sheets = readdirSync(DIR)
  .filter((name) => name.endsWith(".css") && !name.startsWith("tokens.") && name !== "layers.css")
  .map((name) => [name, readFileSync(new URL(name, DIR), "utf8").replace(/\/\*[\s\S]*?\*\//g, "")]);

function offenders(pattern, skip = []) {
  return sheets
    .filter(([name]) => !skip.includes(name))
    .flatMap(([name, css]) => css.split("\n").filter((line) => pattern.test(line)).map((line) => `${name}: ${line.trim().slice(0, 90)}`));
}

test("design-literals: sin colores literales en componentes", () => {
  assert.deepEqual(offenders(/#[0-9a-fA-F]{3,8}\b|\b(rgba?|hsla?|oklch)\(/), []);
});

test("design-namespace: los componentes no leen primitivos ni sistemas heredados", () => {
  assert.deepEqual(offenders(/var\(--(ref|ds|color)-/, ["print.css"]), []);
});

test("design-scale: la tipografía sale de un token", () => {
  assert.deepEqual(offenders(/(^|[;{\s])font(-size)?:\s*(?!var\(|inherit)[^;]*\d(px|rem|em)\b/, ["base.css"]), []);
});

test("locales: es, ca y en tienen las mismas claves y ningún texto vacío", () => {
  const load = (lang) => JSON.parse(readFileSync(new URL(`locales/${lang}.json`, DIR), "utf8"));
  const [es, ca, en] = ["es", "ca", "en"].map(load);
  for (const other of [ca, en]) assert.deepEqual(Object.keys(other).sort(), Object.keys(es).sort());
  for (const messages of [es, ca, en]) for (const [key, value] of Object.entries(messages)) assert.ok(value.trim(), key);
});
