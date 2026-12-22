// Wizard steps 3-4 in the mini DOM (blueprint §4.4, UI §8.1): the questions
// come from the profile catalog, choosing answers maps to one profile and
// role, the confirmation shows the vocabulary, the capabilities and the kiosk
// home preview, and confirming activates the profile through the API.

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { createVocab } from "../../ui/shell/vocabulary.js";
import { createProfileWizard } from "../../ui/wizard/profile-wizard.js";

import { createDocument } from "./helpers/mini-dom.mjs";
import { readProfile } from "./helpers/profile-toml.mjs";

const REGISTRY = JSON.parse(readFileSync(new URL("../../ui/registry.json", import.meta.url), "utf8"));

/** The shipped profile as `GET /v1/profile/catalog` serializes it. */
function catalogProfile(profile) {
  return {
    id: profile.id,
    name: profile.name,
    version: profile.version,
    questions: profile.questions,
    vocabulary: profile.vocabulary,
    capabilities: { items: [...profile.capabilities] },
    ui: { home: profile.home, nav: [] },
    payload_schemas: [],
    compliance_map: [],
  };
}

// The gateway orders the catalog by profile id.
const CATALOG = ["ai-act", "haccp"].map(readProfile).map(catalogProfile);
const byId = (id) => CATALOG.find((profile) => profile.id === id);

const tick = () => new Promise((resolve) => setTimeout(resolve, 0));

function installDocument() {
  const document = createDocument();
  const saved = globalThis.document;
  globalThis.document = document;
  return {
    document,
    restore() {
      if (saved === undefined) delete globalThis.document;
      else globalThis.document = saved;
    },
  };
}

/** A wizard over stub APIs and a fresh mini-DOM element set. */
function makeWizard({ api = {}, getTenantId = () => "tenant-1", onActivated = null } = {}) {
  const calls = { catalog: 0, activate: [] };
  const apiStub = {
    async getProfileCatalog() {
      calls.catalog += 1;
      return { ok: true, status: 200, json: { profiles: CATALOG } };
    },
    async setTenantProfile(tenantId, profileId) {
      calls.activate.push([tenantId, profileId]);
      return { ok: true, status: 200, json: { profileId } };
    },
    ...api,
  };
  const document = globalThis.document;
  const elements = {
    questions: document.createElement("div"),
    confirmation: document.createElement("div"),
    step3Error: document.createElement("p"),
    step4Error: document.createElement("p"),
    status: document.createElement("p"),
    confirmButton: document.createElement("button"),
  };
  const wizard = createProfileWizard({
    api: apiStub,
    elements,
    vocab: createVocab(),
    getRole: () => "owner",
    getTenantId,
    loadRegistry: async () => REGISTRY,
    onActivated,
  });
  return { wizard, elements, calls };
}

/** The radio input of one option, found by its question group and choice. */
function radio(elements, questionId, choice) {
  const group = elements.questions.children.find((el) => el.dataset.questionId === questionId);
  assert.ok(group, `question ${questionId} is rendered`);
  const input = group.children
    .flatMap((label) => label.children)
    .find((el) => el.localName === "input" && el.value === choice);
  assert.ok(input, `${questionId} offers ${choice}`);
  return input;
}

function choose(elements, questionId, choice) {
  const input = radio(elements, questionId, choice);
  input.checked = true;
  input.dispatchEvent({ type: "change" });
  return input;
}

function findAll(node, predicate, out = []) {
  if (predicate(node)) out.push(node);
  for (const child of node.childNodes ?? []) {
    if (child.nodeType === 1) findAll(child, predicate, out);
  }
  return out;
}

function byTestId(root, testId) {
  return findAll(root, (el) => el.dataset?.testid === testId)[0] ?? null;
}

const INTERACTIVE = new Set(["button", "a", "input", "select", "textarea"]);

/** Asserts a subtree has no control and no listener at all (kiosk mode). */
function assertInert(node, label) {
  assert.ok(!INTERACTIVE.has(node.localName), `${label}: ${node.localName} is interactive`);
  assert.equal(node._listeners?.size ?? 0, 0, `${label}: ${node.localName} has listeners`);
  for (const child of node.childNodes ?? []) {
    if (child.nodeType === 1) assertInert(child, label);
  }
}

test("step 3 renders the merged catalog questions with a hidden data-profile-id per option", async () => {
  const { restore } = installDocument();
  try {
    const { wizard, elements, calls } = makeWizard();
    const profiles = await wizard.loadCatalog();
    assert.equal(profiles.length, 2);
    assert.equal(calls.catalog, 1);
    assert.deepEqual(
      elements.questions.children.map((group) => group.dataset.questionId),
      ["what", "who_verifies"],
    );
    assert.equal(radio(elements, "what", "temperature").dataset.profileId, "haccp");
    assert.equal(radio(elements, "who_verifies", "customer").dataset.profileId, "ai-act haccp");
    // A second entry reuses the catalog: one fetch per wizard.
    await wizard.loadCatalog();
    assert.equal(calls.catalog, 1);
  } finally {
    restore();
  }
});

test("answers map to the expected profile and role; confirming calls setTenantProfile", async () => {
  const { restore } = installDocument();
  try {
    let activated = null;
    const { wizard, elements, calls } = makeWizard({ onActivated: (profile) => (activated = profile) });
    await wizard.loadCatalog();
    choose(elements, "what", "temperature");
    choose(elements, "who_verifies", "customer");

    assert.equal(await wizard.showConfirmation(), true);
    const state = wizard.getState();
    assert.equal(state.mapping.profileId, "haccp");
    assert.equal(state.mapping.role, "owner");
    assert.equal(state.mapping.ambiguous, false);

    // The confirmation: profile name, role, vocabulary, capabilities, preview.
    assert.equal(byTestId(elements.confirmation, "register-mapped-profile").textContent, "HACCP / professional kitchen");
    assert.equal(byTestId(elements.confirmation, "register-mapped-role").textContent, "Role: owner");
    const vocabulary = byTestId(elements.confirmation, "register-vocabulary");
    const pairs = new Map(
      vocabulary.children.map((row) => [row.children[0].textContent, row.children[1].textContent]),
    );
    assert.equal(pairs.get("receipt"), "Sanitary record");
    assert.equal(pairs.get("verifier"), "Health inspector");
    assert.deepEqual(
      byTestId(elements.confirmation, "register-capabilities").children.map((item) => item.textContent),
      byId("haccp").capabilities.items,
    );

    const preview = findAll(elements.confirmation, (el) => el.className === "nx-home-preview")[0];
    assert.ok(preview, "the home preview is rendered");
    assert.equal(preview.dataset.previewMode, "kiosk");
    assert.deepEqual(
      preview.children[0].children.map((tile) => tile.dataset.widgetId),
      byId("haccp").ui.home.map((entry) => (typeof entry === "string" ? entry : entry.widget)),
      "the preview follows the profile's home order",
    );
    const quick = preview.children[0].children.find((tile) => tile.dataset.widgetId === "capture.quick");
    assert.match(
      quick.children[1].textContent,
      /haccp\.temperature\.v1/,
      "a schema-bound home entry shows its schema",
    );
    assertInert(preview, "preview");

    elements.confirmButton.click();
    await tick();
    assert.deepEqual(calls.activate, [["tenant-1", "haccp"]]);
    assert.equal(activated?.id, "haccp");
    assert.equal(state.activated, false, "the snapshot predates the activation");
    assert.equal(wizard.getState().activated, true);
  } finally {
    restore();
  }
});

test("a tie shows the candidate list and the chosen candidate is the one activated", async () => {
  const { restore } = installDocument();
  try {
    const { wizard, elements, calls } = makeWizard();
    await wizard.loadCatalog();
    choose(elements, "what", "traceability");
    choose(elements, "who_verifies", "auditor");
    assert.equal(await wizard.showConfirmation(), true);

    assert.ok(byTestId(elements.confirmation, "register-ambiguous"), "the tie is explained");
    const select = elements.confirmation.children.find((el) => el.localName === "select");
    assert.deepEqual(select.children.map((option) => option.value), ["ai-act", "haccp"]);
    assert.equal(select.value, "ai-act", "the first in catalog order is preselected");
    assert.equal(byTestId(elements.confirmation, "register-mapped-profile").textContent, byId("ai-act").name);

    select.value = "haccp";
    select.dispatchEvent({ type: "change" });
    assert.equal(byTestId(elements.confirmation, "register-mapped-profile").textContent, byId("haccp").name);

    elements.confirmButton.click();
    await tick();
    assert.deepEqual(calls.activate, [["tenant-1", "haccp"]]);
  } finally {
    restore();
  }
});

test("the confirmation waits for every answer", async () => {
  const { restore } = installDocument();
  try {
    const { wizard, elements } = makeWizard();
    await wizard.loadCatalog();
    choose(elements, "what", "temperature");
    assert.equal(await wizard.showConfirmation(), false);
    assert.equal(elements.step3Error.textContent, "Answer every question (1 left).");
    assert.equal(elements.step3Error.hidden, false);
  } finally {
    restore();
  }
});

test("reset forgets the catalog, the answers and the rendered steps", async () => {
  const { restore } = installDocument();
  try {
    const { wizard, elements, calls } = makeWizard();
    await wizard.loadCatalog();
    choose(elements, "what", "temperature");
    wizard.reset();
    assert.equal(wizard.getState().profiles, null);
    assert.deepEqual(wizard.getState().answers, []);
    assert.equal(elements.questions.children.length, 0);
    assert.equal(elements.confirmation.children.length, 0);
    // The next entry fetches the catalog again.
    await wizard.loadCatalog();
    assert.equal(calls.catalog, 2);
  } finally {
    restore();
  }
});

test("a catalog error and a missing tenant are explicit errors", async () => {
  const { restore } = installDocument();
  try {
    const failing = makeWizard({
      api: { getProfileCatalog: async () => ({ ok: false, status: 401, json: { error: "unauthorized" } }) },
    });
    assert.equal(await failing.wizard.loadCatalog(), null);
    assert.equal(failing.elements.step3Error.textContent, "HTTP_401 loading the profile catalog.");

    const noTenant = makeWizard({ getTenantId: () => "" });
    await noTenant.wizard.loadCatalog();
    choose(noTenant.elements, "what", "temperature");
    choose(noTenant.elements, "who_verifies", "inspector");
    await noTenant.wizard.showConfirmation();
    const result = await noTenant.wizard.confirm();
    assert.equal(result.ok, false);
    assert.match(noTenant.elements.step4Error.textContent, /missing/);
    assert.deepEqual(noTenant.calls.activate, []);
  } finally {
    restore();
  }
});
