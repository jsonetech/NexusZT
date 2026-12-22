// Shell text helpers: vocabulary resolution (blueprint UI §6.1) and the
// bounded notification list (§2.1).

import assert from "node:assert/strict";
import { test } from "node:test";

import { SYSTEM_TEXT, createVocab } from "../../ui/shell/vocabulary.js";
import { MAX_NOTIFICATIONS, trimNotifications } from "../../ui/shell/notifications.js";

test("the profile vocabulary wins over the system text", () => {
  const vocab = createVocab({ "shell.logout": "Salir", "nav.seal": "Registrar" });
  assert.equal(vocab("shell.logout"), "Salir");
  assert.equal(vocab("nav.seal"), "Registrar");
});

test("a missing key falls back to the system text, then the caller's fallback, then the key", () => {
  const vocab = createVocab();
  assert.equal(vocab("grid.save"), SYSTEM_TEXT["grid.save"]);
  assert.equal(vocab("nothing.here", "Fallback"), "Fallback");
  assert.equal(vocab("nothing.here"), "nothing.here");
  assert.equal(createVocab({})(undefined, "Only fallback"), "Only fallback");
});

test("the system text covers the shell actions with generic English only", () => {
  for (const key of ["shell.logout", "shell.settings", "shell.commands", "grid.save", "grid.cancel", "widget.retry"]) {
    assert.equal(typeof SYSTEM_TEXT[key], "string", key);
  }
});

test("trimNotifications keeps the newest toasts up to the maximum", () => {
  const items = [1, 2, 3, 4, 5].map((id) => ({ id }));
  assert.deepEqual(trimNotifications(items, 3).map((item) => item.id), [3, 4, 5]);
  assert.deepEqual(trimNotifications(items.slice(0, 2), 3).map((item) => item.id), [1, 2]);
  assert.equal(trimNotifications(items).length, MAX_NOTIFICATIONS);
  assert.deepEqual(items.map((item) => item.id), [1, 2, 3, 4, 5], "the input list is not mutated");
});
