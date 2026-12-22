import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

import { ROOT, UI } from "./helpers/design.mjs";

// §19.1 module-served gate (ENFORCING): every module reachable from ui/index.html and
// ui/app.js must be embedded and served by the gateway router (§3.4), or the dashboard
// answers 404 in the browser. The Rust UI test suite cannot run inside node --test, so this
// gate checks the two places that make the 200 true: the include_str! + match arm in
// crates/nexus-gateway/src/routes/ui.rs, and the row in crates/nexus-gateway/tests/gateway.rs
// that actually requests the path through the router. The router-side proof is the Rust test
// `every_dashboard_module_is_served`, which parses this same graph at run time.

const UI_ROUTE = join(ROOT, "crates/nexus-gateway/src/routes/ui.rs");
const GATEWAY_TEST = join(ROOT, "crates/nexus-gateway/tests/gateway.rs");

/** Relative module specifiers of a JavaScript source. */
function jsSpecifiers(source) {
  const out = [];
  const patterns = [
    /\bfrom\s*["']([^"']+)["']/g,
    /\bimport\s*\(\s*["']([^"']+)["']/g,
    /\bimport\s+["']([^"']+)["']/g,
  ];
  for (const pattern of patterns) {
    for (const match of source.matchAll(pattern)) {
      if (match[1].startsWith(".")) out.push(match[1]);
    }
  }
  return out;
}

/** `src`/`href` targets of the HTML shell that live under the UI route. */
function htmlSpecifiers(source) {
  const out = [];
  for (const match of source.matchAll(/\b(?:src|href)=["']([^"']+)["']/g)) {
    if (match[1].startsWith(".") || match[1].startsWith("/ui/")) out.push(match[1]);
  }
  return out;
}

/** `@import` targets of a stylesheet (comments stripped: they may mention an import). */
function cssSpecifiers(source) {
  const css = source.replace(/\/\*[\s\S]*?\*\//g, "");
  const out = [];
  for (const match of css.matchAll(/@import\s+([^;]+);/g)) {
    const statement = match[1];
    const url = statement.match(/url\(\s*["']?([^"')]+)["']?\s*\)/);
    const quoted = statement.match(/["']([^"']+)["']/);
    const reference = url?.[1] ?? quoted?.[1];
    if (reference) out.push(reference);
  }
  return out;
}

/** Resolve a specifier against the file that references it, as the browser would. */
function resolveUiPath(from, specifier) {
  if (specifier.startsWith("/ui/")) return specifier.slice("/ui/".length);
  const parts = from.split("/");
  parts.pop();
  for (const segment of specifier.split("/")) {
    if (!segment || segment === ".") continue;
    if (segment === "..") parts.pop();
    else parts.push(segment);
  }
  return parts.join("/");
}

/** Every file the dashboard loads, following JS, CSS and HTML references from the roots. */
function dashboardGraph() {
  const seen = new Set(["index.html", "app.js"]);
  const queue = [...seen];
  while (queue.length) {
    const rel = queue.shift();
    const source = readFileSync(join(UI, rel), "utf8");
    const specifiers = rel.endsWith(".js")
      ? jsSpecifiers(source)
      : rel.endsWith(".css")
        ? cssSpecifiers(source)
        : rel.endsWith(".html")
          ? htmlSpecifiers(source)
          : [];
    for (const specifier of specifiers) {
      const target = resolveUiPath(rel, specifier);
      if (!seen.has(target)) {
        seen.add(target);
        queue.push(target);
      }
    }
  }
  return [...seen].sort();
}

const route = readFileSync(UI_ROUTE, "utf8");
const gatewayTest = readFileSync(GATEWAY_TEST, "utf8");

const embedded = new Set(
  [...route.matchAll(/include_str!\("(?:\.\.\/)+ui\/([^"]+)"\)/g)].map((match) => match[1]),
);
const arms = new Map(
  [...route.matchAll(/"([^"]+)"\s*=>\s*\{?\s*asset_response\(\s*"([^"]+)"/g)].map((match) => [
    match[1],
    match[2],
  ]),
);

function expectedType(path) {
  if (path.endsWith(".js")) return "application/javascript";
  if (path.endsWith(".css")) return "text/css";
  if (path.endsWith(".webmanifest")) return "application/manifest+json";
  return null;
}

test("cada módulo del grafo de importación de app.js se sirve con 200", () => {
  const graph = dashboardGraph();
  assert.ok(graph.length > 20, `grafo sospechosamente chico: ${graph.length} archivos`);
  const violations = [];
  for (const path of graph) {
    const type = expectedType(path);
    if (path === "index.html") {
      if (!embedded.has("index.html")) violations.push("index.html: sin include_str! en routes/ui.rs");
      if (!/"index\.html"\s*=>\s*index_handler\(\)/.test(route)) violations.push("index.html: sin arm index_handler");
    } else if (type) {
      if (!embedded.has(path)) violations.push(`${path}: sin include_str! en routes/ui.rs`);
      const contentType = arms.get(path);
      if (!contentType) violations.push(`${path}: sin arm en asset_handler`);
      else if (!contentType.startsWith(type)) violations.push(`${path}: content-type ${contentType}`);
    }
    if (!gatewayTest.includes(`/ui/${path}`)) {
      violations.push(`${path}: no se pide en crates/nexus-gateway/tests/gateway.rs`);
    }
  }
  assert.deepEqual(violations, [], `${violations.length} módulo(s) importados por el dashboard pero no servidos`);
});
