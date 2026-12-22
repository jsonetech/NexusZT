// Command palette filtering (blueprint UI §2.1): the list narrows by label,
// id, capability or keywords, every token must match, and the order is kept.

import assert from "node:assert/strict";
import { test } from "node:test";

import { filterCommands } from "../../ui/shell/command-palette.js";

const commands = [
  { id: "nav:attestation.seal", label: "Record", capability: "attestation.seal" },
  { id: "nav:attestation.history", label: "History", capability: "attestation.history" },
  { id: "layout:edit", label: "Edit layout", keywords: ["grid", "move", "resize"] },
  { id: "shell:settings", label: "Settings" },
];

const ids = (list) => list.map((command) => command.id);

test("an empty query keeps every command in order", () => {
  assert.deepEqual(ids(filterCommands(commands, "")), ids(commands));
  assert.deepEqual(ids(filterCommands(commands, "   ")), ids(commands));
});

test("the query matches labels case-insensitively", () => {
  assert.deepEqual(ids(filterCommands(commands, "layout")), ["layout:edit"]);
  assert.deepEqual(ids(filterCommands(commands, "HISTORY")), ["nav:attestation.history"]);
});

test("the query also matches the capability, the id and the keywords", () => {
  assert.deepEqual(ids(filterCommands(commands, "attestation.seal")), ["nav:attestation.seal"]);
  assert.deepEqual(ids(filterCommands(commands, "shell:")), ["shell:settings"]);
  assert.deepEqual(ids(filterCommands(commands, "resize")), ["layout:edit"]);
});

test("every whitespace-separated token must match", () => {
  assert.deepEqual(ids(filterCommands(commands, "edit grid")), ["layout:edit"]);
  assert.deepEqual(ids(filterCommands(commands, "edit history")), []);
});

test("no match is an empty list", () => {
  assert.deepEqual(filterCommands(commands, "zzz"), []);
});
