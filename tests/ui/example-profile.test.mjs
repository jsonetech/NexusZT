// The blueprint's first verifiable rule (§5): a new profile in an available
// archetype changes only `config/profiles/<id>/`, never `ui/` or `crates/`.
//
// This test loads config/profiles/field-notes.toml with the same helper the
// wizard uses, composes its home through the generated widget registry, and
// scans every source file of ui/ and crates/ for the profile id: a code branch
// on the profile would have to name it, so zero mentions proves the composition
// is data-driven.

import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join, relative } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

import { DEFAULT_ROLE, buildQuestionTree, mapAnswers } from "../../ui/wizard/profile-mapping.js";
import { createAllRenderers } from "../../ui/widgets/renderers.js";

import { readProfile } from "./helpers/profile-toml.mjs";

const ROOT = fileURLToPath(new URL("../../", import.meta.url));
const EXAMPLE_ID = "field-notes";
const EXAMPLE = readProfile(EXAMPLE_ID);
// The gateway sorts the catalog by profile id.
const CATALOG = ["ai-act", EXAMPLE_ID, "haccp"].map(readProfile);

const REGISTRY = JSON.parse(readFileSync(join(ROOT, "ui", "registry.json"), "utf8"));

/** Every text source file under `directory` (the id can only live in text). */
function sourceFiles(directory, extensions) {
  const files = [];
  for (const entry of readdirSync(join(ROOT, directory), { withFileTypes: true })) {
    const path = join(ROOT, directory, entry.name);
    if (entry.isDirectory()) files.push(...sourceFiles(join(directory, entry.name), extensions));
    else if (extensions.some((extension) => entry.name.endsWith(extension))) files.push(path);
  }
  return files;
}

test("the example profile is a complete, valid document", () => {
  assert.equal(EXAMPLE.id, EXAMPLE_ID);
  assert.ok(EXAMPLE.name.length > 0, "it has a name");
  assert.equal(EXAMPLE.version, 1);
  assert.ok(EXAMPLE.questions.length >= 2, "it carries the wizard's questions");
  assert.ok(EXAMPLE.capabilities.includes("attestation.seal"), "it can seal");
  assert.ok(EXAMPLE.home.length > 0, "it composes a home");
});

test("every widget of the example home is registered with a renderer", () => {
  const renderers = createAllRenderers();
  for (const entry of EXAMPLE.home) {
    const widgetId = typeof entry === "string" ? entry : entry.widget;
    assert.ok(REGISTRY.widgets[widgetId], `${widgetId} is in the widget registry`);
    assert.ok(renderers.has(widgetId), `${widgetId} has a renderer`);
  }
});

test("the wizard maps a distinctive answer to the example profile", () => {
  const tree = buildQuestionTree(CATALOG);
  const answer = (questionId, choice) => {
    const option = tree
      .find((question) => question.id === questionId)
      ?.options.find((entry) => entry.choice === choice);
    assert.ok(option, `${questionId} offers ${choice}`);
    return { questionId, choice, profileIds: [...option.profileIds] };
  };
  const result = mapAnswers([answer("what", "reading"), answer("who_verifies", "reviewer")], CATALOG);
  assert.equal(result.profileId, EXAMPLE_ID);
  assert.equal(result.ambiguous, false);
  assert.deepEqual(result.candidates, [EXAMPLE_ID]);
  assert.equal(result.role, DEFAULT_ROLE);
});

test("no source file in ui/ or crates/ mentions the example profile", () => {
  const files = [
    ...sourceFiles("ui", [".js", ".mjs", ".json", ".css"]),
    ...sourceFiles("crates", [".rs"]),
  ];
  assert.ok(files.length > 100, `the scan covers the tree (${files.length} files)`);
  const offenders = files.filter((file) =>
    readFileSync(file, "utf8").split("\n").some((line) => line.includes(EXAMPLE_ID)),
  );
  assert.deepEqual(
    offenders.map((file) => relative(ROOT, file)),
    [],
    "adding a profile must not touch ui/ or crates/",
  );
});
