// The UI and the gateway are built from the same repository but not from the same code, so
// nothing but a test notices when one side renames what the other reads.

import assert from "node:assert/strict";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

import { METRICS } from "../../ui/api.js";

const read = (relative) => readFileSync(new URL(relative, import.meta.url), "utf8");

// The migrated dashboard sections live in widget modules now, so the route
// contract below has to read them too, not only the legacy page.
const widgetScripts = (() => {
  const walk = (dir) =>
    readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
      const path = join(dir, entry.name);
      if (entry.isDirectory()) return walk(path);
      return /\.m?js$/.test(entry.name) ? [readFileSync(path, "utf8")] : [];
    });
  return walk(fileURLToPath(new URL("../../ui/widgets/", import.meta.url)));
})();

// Every metric the gateway registers goes through `Opts::new("name", ...)` in this file.
const CACHE_RS = "../../crates/nexus-context/src/format_arbiter/cache.rs";
const registered = [...read(CACHE_RS).matchAll(/Opts::new\(\s*"([a-z0-9_]+)"/g)].map((m) => m[1]);

test("the gateway registers the metrics it is documented to (the check below is not vacuous)", () => {
  assert.ok(registered.length >= 6, `found only ${JSON.stringify(registered)}`);
  assert.ok(registered.includes("toon_cache_hits_total"));
});

test("every metric the dashboard reads is registered by the gateway", () => {
  for (const [what, name] of Object.entries(METRICS)) {
    assert.ok(registered.includes(name), `the UI reads ${what} as "${name}", but the gateway registers ${registered.join(", ")}`);
  }
});

test("the dashboard reads each of those metrics through METRICS, never by a literal name", () => {
  // The dashboard used to read m.nexus_cache_hits_total and two more that were never registered, so
  // its cache figures could not show a value. A name spelled out again would escape the check
  // above, and a constant nobody reads would make it vacuous.
  const app = read("../../ui/app.js");
  assert.doesNotMatch(app, /\bm\s*(?:\.\s*|\[\s*["'`])(?:toon|nexus)_\w+/, "app.js reads a metric by its literal name");
  for (const key of Object.keys(METRICS)) {
    assert.ok(app.includes(`m[METRICS.${key}]`), `app.js never reads METRICS.${key}`);
  }
});

test("the README lists the metrics the dashboard reads", () => {
  const readme = read("../../README.md");
  for (const name of Object.values(METRICS)) {
    assert.ok(readme.includes(name), `README.md does not mention ${name}`);
  }
});

// Every route the gateway exposes is reachable from the dashboard: a renamed path would
// otherwise leave the UI calling a 404 with no test noticing.
const GATEWAY_LIB = "../../crates/nexus-gateway/src/lib.rs";
const gateway_routes = [...read(GATEWAY_LIB).matchAll(/\.route\(\s*"([^"]+)"/g)].map((m) => m[1]);

// OWNER_ONLY tenant-management routes: an admin/ops surface deliberately not
// dashboard-facing. The rename-404 contract does not apply to routes the UI
// never calls, so they are exempt from the dashboard-reference requirement.
const ADMIN_ONLY_ROUTES = new Set([
  "/v1/tenants",
  "/v1/tenants/{id}",
  "/v1/tenants/{id}/rotate-data-key",
]);

test("the gateway router is enumerated (the check below is not vacuous)", () => {
  assert.ok(gateway_routes.length >= 15, `found only ${JSON.stringify(gateway_routes)}`);
  assert.ok(gateway_routes.includes("/v1/models"));
});

test("every gateway route is referenced by the dashboard", () => {
  const ui = [
    "../../ui/app.js",
    "../../ui/api.js",
    "../../ui/index.html",
    "../../ui/styles.css",
  ]
    .map(read)
    .concat(widgetScripts)
    .join("\n");
  const missing = gateway_routes.filter((route) => {
    if (route === "/" || route === "/ui" || route === "/ui/") {
      return false; // the dashboard serving itself is a degenerate prefix of every path
    }
    if (ADMIN_ONLY_ROUTES.has(route)) {
      return false; // OWNER_ONLY admin surface; the dashboard never calls these routes
    }
    if (route === "/a2a/rest/{*path}") {
      return !/\/a2a\/rest\//.test(ui);
    }
    if (route.includes("{*path}")) {
      // A wildcard mount serves a directory of static files: the contract is that the
      // directory exists, not that a string appears in the dashboard. `/ui/` serves the
      // dashboard itself, so its mount is the ui root.
      const mount = route.split("/")[1] === "ui" ? "" : `${route.split("/")[1]}/`;
      return !existsSync(new URL(`../../ui/${mount}`, import.meta.url));
    }
    // One shape for both kinds of route: literals escaped, each parameter one interpolated
    // segment, and a boundary after the last segment so a longer route never covers a
    // shorter one for free (the UI interpolates a parameter, it never writes "{id}").
    const pattern = route
      .split(/(\{[^}]+\})/)
      .map((part) =>
        part.startsWith("{")
          ? "[^\"'`/]+"
          : part.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"),
      )
      .join("");
    return !new RegExp(`${pattern}(?![\\w/.-])`).test(ui);
  });
  assert.deepEqual(missing, [], `the dashboard never calls: ${missing.join(", ")}`);
});

test("every path the dashboard calls is served by the gateway", () => {
  // The other direction: a route deleted from the router while the UI still calls it.
  const ui = ["../../ui/app.js", "../../ui/api.js"].map(read).concat(widgetScripts).join("\n");
  const called = new Set(
    [...ui.matchAll(/["'`](\/(?:admin|v1|health|ready|metrics)[^"'`]*)["'`]/g)].map((m) =>
      m[1].split("?")[0],
    ),
  );
  assert.ok(called.size >= 10, `found only ${JSON.stringify([...called])}`);
  // Routes registered through a constant (e.g. resilience::MODEL_ROUTE) still count as served.
  const route_consts = [
    ...read("../../crates/nexus-gateway/src/resilience.rs").matchAll(
      /pub const \w+:\s*&str\s*=\s*"(\/[^"]+)"/g,
    ),
  ].map((m) => m[1]);
  const served = [...gateway_routes, ...route_consts];
  const unserved = [...called].filter((path) => {
    // Interpolated segments (ids, query strings) are not part of the route identity.
    const clean = path.replace(/\$\{[^}]*\}/g, "");
    return !served.some((route) => {
      if (clean === route) return true;
      // Same construction as the forward check, but the parameter is already stripped
      // from `clean`, so its segment is empty: match zero or more characters, anchored.
      const pattern = route
        .split(/(\{[^}]+\})/)
        .map((part) =>
          part.startsWith("{")
            ? "[^\"'`/]*"
            : part.replace(/[.*+?^${}()|[\]\\]/g, "\\$&"),
        )
        .join("");
      return new RegExp(`^${pattern}$`).test(clean);
    });
  });
  assert.deepEqual(unserved, [], `the dashboard calls paths the gateway does not serve: ${unserved.join(", ")}`);
});
