import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

import { ROOT, designFiles, report } from "./helpers/design.mjs";

// §19.1 design-served gate in REPORT mode: every file under ui/design/ must be embedded and
// served by the gateway router (§3.4), or it answers 404. The Rust UI test suite cannot run
// inside node --test, so this gate checks the two places that make the 200 true: the
// include_str! + match arm in crates/nexus-gateway/src/routes/ui.rs, and the row in
// crates/nexus-gateway/tests/gateway.rs that actually requests the path through the router.
// REPORT mode prints violations and never fails. To enforce, replace report(t, ...) with
// assert.deepEqual.

const UI_ROUTE = join(ROOT, "crates/nexus-gateway/src/routes/ui.rs");
const GATEWAY_TEST = join(ROOT, "crates/nexus-gateway/tests/gateway.rs");

const route = readFileSync(UI_ROUTE, "utf8");
const gatewayTest = readFileSync(GATEWAY_TEST, "utf8");

const embedded = new Set(
  [...route.matchAll(/include_str!\("(?:\.\.\/)+ui\/([^"]+)"\)/g)].map((m) => m[1]),
);
const arms = new Map(
  [...route.matchAll(/"([^"]+)"\s*=>\s*\{?\s*asset_response\("([^"]+)"/g)].map((m) => [m[1], m[2]]),
);

test("el registro del gateway se puede leer", () => {
  assert.ok(embedded.has("index.html"), "index.html is not embedded in routes/ui.rs");
  assert.ok(arms.has("styles.css"), "styles.css has no asset arm in routes/ui.rs");
});

test("cada archivo de ui/design/ se sirve con 200", (t) => {
  const files = designFiles("");
  const violations = [];
  for (const file of files) {
    const path = `design/${file}`;
    if (!embedded.has(path)) violations.push(`${path}: sin include_str! en routes/ui.rs`);
    const contentType = arms.get(path);
    if (!contentType) violations.push(`${path}: sin arm en asset_handler`);
    else if (file.endsWith(".css") && !contentType.startsWith("text/css")) {
      violations.push(`${path}: content-type ${contentType}`);
    }
    if (!gatewayTest.includes(`/ui/${path}`)) {
      violations.push(`${path}: no se pide en crates/nexus-gateway/tests/gateway.rs`);
    }
  }
  for (const path of arms.keys()) {
    if (path.startsWith("design/") && !files.includes(path.slice("design/".length))) {
      violations.push(`${path}: arm sin archivo en ui/design/`);
    }
  }
  report(t, `design-served (${files.length} archivos)`, violations);
});
