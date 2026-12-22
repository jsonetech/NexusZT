// Captures the widget home shell (DESIGN.md §13) as a mini-DOM snapshot, the
// same way brand.mjs captures the brand block: the shell is built by the real
// modules (app-shell.js with the palette and the notification region) over the
// mini DOM and serialized deterministically. Run to regenerate:
//
//   node tests/ui/helpers/capture-shell.mjs
//
// The fixture changes only when the shell changes on purpose (§19.4).

import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

import { createShell } from "../../../ui/shell/app-shell.js";
import { createVocab } from "../../../ui/shell/vocabulary.js";

import { createDocument, serialize } from "./mini-dom.mjs";

export const SHELL_BASELINE = new URL("../fixtures/shell.baseline.txt", import.meta.url);

/** The capability nav of the snapshot: more than four entries, so More is on. */
export const SHELL_NAV = Object.freeze([
  Object.freeze({ capability: "attestation.seal", label_key: "nav.record" }),
  Object.freeze({ capability: "attestation.history", label_key: "nav.history" }),
  Object.freeze({ capability: "attestation.verify", label_key: "nav.verify" }),
  Object.freeze({ capability: "bundle.export", label_key: "nav.export" }),
  Object.freeze({ capability: "integrations.keys", label_key: "nav.integrations" }),
  Object.freeze({ capability: "admin.users", label_key: "nav.admin" }),
]);

/** The fixed options of the snapshot: a tenant, an owner, six capabilities. */
export function shellOptions() {
  return {
    vocab: createVocab({
      "nav.record": "Register",
      "nav.history": "History",
      "nav.verify": "Verify",
      "nav.export": "Export",
      "nav.integrations": "Integrations",
      "nav.admin": "Administration",
    }),
    tenantName: "Acme Foods",
    profileName: "HACCP",
    identity: { email: "owner@example.com", role: "owner" },
    navItems: SHELL_NAV,
    commands: [],
    linkState: "online",
  };
}

/**
 * Builds the shell over the mini DOM and runs `check(shell)` while the globals
 * it needs are installed. Always restores the globals and destroys the shell.
 */
export function withShell(check, options = shellOptions()) {
  const document = createDocument();
  const saved = { document: globalThis.document, window: globalThis.window };
  globalThis.document = document;
  globalThis.window = { innerWidth: 1280, addEventListener() {}, removeEventListener() {} };
  const shell = createShell(options);
  try {
    return check(shell);
  } finally {
    shell.destroy();
    if (saved.document === undefined) delete globalThis.document;
    else globalThis.document = saved.document;
    if (saved.window === undefined) delete globalThis.window;
    else globalThis.window = saved.window;
  }
}

/** The serialized shell, as committed in the fixture (with a final newline). */
export function captureShell(options = shellOptions()) {
  return withShell((shell) => `${serialize(shell.element)}\n`, options);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  // Write only on a real change: a CRLF checkout must not dirty the fixture.
  const text = captureShell();
  const current = existsSync(SHELL_BASELINE)
    ? readFileSync(SHELL_BASELINE, "utf8").replace(/\r\n/g, "\n")
    : "";
  if (current === text) {
    console.log(`unchanged ${fileURLToPath(SHELL_BASELINE)}`);
  } else {
    writeFileSync(SHELL_BASELINE, text);
    console.log(`wrote ${fileURLToPath(SHELL_BASELINE)} (${text.split("\n").length - 1} lines)`);
  }
}
