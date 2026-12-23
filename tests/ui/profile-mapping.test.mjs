// The pure answer -> (profile, role) mapping of wizard steps 3-4 (blueprint
// §4.4, F1-V6): a case table over the shipped profiles, including the ties
// where two profiles offer the answer, resolved by catalog order.

import assert from "node:assert/strict";
import { test } from "node:test";

import { DEFAULT_ROLE, buildQuestionTree, mapAnswers } from "../../ui/wizard/profile-mapping.js";

import { readProfile } from "./helpers/profile-toml.mjs";

// The gateway's catalog is ordered by profile id.
const CATALOG = ["ai-act", "haccp"].map(readProfile);
const TREE = buildQuestionTree(CATALOG);

/** One answer in the shape the step 3 radios produce (owners from the tree). */
function answer(questionId, choice) {
  const option = TREE.find((question) => question.id === questionId)?.options.find(
    (entry) => entry.choice === choice,
  );
  assert.ok(option, `${questionId} offers ${choice}`);
  return { questionId, choice, profileIds: [...option.profileIds] };
}

// ---------------------------------------------------------------- the tree

test("the merged tree groups the catalog's questions by id, in catalog order", () => {
  assert.deepEqual(
    TREE.map((question) => question.id),
    ["what", "who_verifies"],
  );
  for (const question of TREE) {
    assert.ok(question.text, `${question.id} keeps the profile's text`);
    assert.ok(question.options.length > 0);
    for (const option of question.options) {
      assert.ok(option.profileIds.length > 0, `${question.id}/${option.choice} has an owner`);
    }
  }
});

test("an option offered by both profiles lists both owners (the tie source)", () => {
  const shared = TREE.flatMap((question) =>
    question.options.filter((option) => option.profileIds.length > 1).map((option) => ({
      questionId: question.id,
      choice: option.choice,
      profileIds: option.profileIds,
    })),
  );
  assert.deepEqual(shared, [
    { questionId: "who_verifies", choice: "customer", profileIds: ["ai-act", "haccp"] },
  ]);
});

// ---------------------------------------------------------------- the table

// The full cross product of the shipped choices: 6 "what" answers x 5 "who
// verifies" answers = 30 cases. Every row names the selected profile, whether
// the scores tie and the full candidate list; a tie preselects the first
// profile in catalog order (ai-act before haccp) and the role is always the
// registration's Owner.
const WHAT = ["temperature", "cleaning", "traceability", "model_decision", "human_oversight", "training_data"];
const WHO = ["inspector", "internal_auditor", "customer", "auditor", "regulator"];
// An answer owned by one profile scores 1 for it; the shared verifier
// ("customer") scores 1/2 for each. The winner is the higher total, and a tie
// keeps both candidates.
const HACCP_ONLY = new Set(["temperature", "cleaning", "traceability", "inspector", "internal_auditor"]);
const ACT_ONLY = new Set(["model_decision", "human_oversight", "training_data", "auditor", "regulator"]);

function expected(what, who) {
  let haccp = 0;
  let act = 0;
  for (const choice of [what, who]) {
    if (HACCP_ONLY.has(choice)) haccp += 1;
    else if (ACT_ONLY.has(choice)) act += 1;
    else {
      haccp += 0.5;
      act += 0.5;
    }
  }
  const scores = { "ai-act": act, haccp };
  const best = Math.max(haccp, act);
  const candidates = ["ai-act", "haccp"].filter((id) => scores[id] === best);
  return { profileId: candidates[0], ambiguous: candidates.length > 1, candidates, scores };
}

const CASES = WHAT.flatMap((what) =>
  WHO.map((who) => ({
    name: `${what} + ${who}`,
    answers: [
      ["what", what],
      ["who_verifies", who],
    ],
    role: DEFAULT_ROLE,
    ...expected(what, who),
  })),
);

test("the table covers every combination of the shipped choices", () => {
  assert.equal(CASES.length, 30);
  assert.equal(WHAT.length * WHO.length, CASES.length);
  assert.ok(CASES.some((entry) => entry.ambiguous), "a tie is covered");
  assert.ok(CASES.some((entry) => entry.profileId === "haccp"), "haccp wins somewhere");
  assert.ok(CASES.some((entry) => entry.profileId === "ai-act"), "ai-act wins somewhere");
});

for (const entry of CASES) {
  test(`mapping: ${entry.name}`, () => {
    const result = mapAnswers(
      entry.answers.map(([questionId, choice]) => answer(questionId, choice)),
      CATALOG,
    );
    assert.equal(result.profileId, entry.profileId);
    assert.equal(result.ambiguous, entry.ambiguous);
    assert.deepEqual(result.candidates, entry.candidates);
    assert.deepEqual(result.scores, entry.scores, "the specificity weights");
    assert.equal(result.role, entry.role, "the registration creates an Owner");
  });
}

test("specificity: a distinctive answer outweighs a shared one", () => {
  const result = mapAnswers(
    [answer("what", "temperature"), answer("who_verifies", "customer")],
    CATALOG,
  );
  assert.equal(result.profileId, "haccp");
  assert.equal(result.ambiguous, false);
  assert.equal(result.scores.haccp, 1.5, "1 for the distinctive answer + 1/2 for the shared one");
  assert.equal(result.scores["ai-act"], 0.5);
});

test("the last answer per question wins", () => {
  const result = mapAnswers(
    [answer("what", "temperature"), answer("what", "model_decision")],
    CATALOG,
  );
  assert.equal(result.profileId, "ai-act");
  assert.equal(result.ambiguous, false);
});

test("an explicit profileIds hint (the DOM's data-profile-id) is honored", () => {
  const result = mapAnswers(
    [{ questionId: "what", choice: "temperature", profileIds: ["ai-act"] }],
    CATALOG,
  );
  assert.equal(result.profileId, "ai-act", "the option's declared owner drives the score");
  assert.equal(result.ambiguous, false);
});

test("an unknown choice scores nothing and falls back to the catalog default", () => {
  const result = mapAnswers([{ questionId: "what", choice: "not-a-choice" }], CATALOG);
  assert.equal(result.profileId, "ai-act");
  assert.equal(result.ambiguous, true);
  assert.deepEqual(result.scores, { "ai-act": 0, haccp: 0 });
});

test("the role is part of the result, defaulted and overridable", () => {
  assert.equal(mapAnswers([], CATALOG).role, "owner");
  assert.equal(mapAnswers([], CATALOG, { role: "auditor" }).role, "auditor");
  assert.equal(mapAnswers([], CATALOG, { role: "" }).role, DEFAULT_ROLE, "an empty role falls back");
});

test("every combination of the shipped choices maps deterministically to one profile", () => {
  const what = TREE.find((question) => question.id === "what").options.map((o) => answer("what", o.choice));
  const who = TREE.find((question) => question.id === "who_verifies").options.map((o) => answer("who_verifies", o.choice));
  const ids = new Set(CATALOG.map((profile) => profile.id));
  let combinations = 0;
  for (const first of what) {
    for (const second of who) {
      const result = mapAnswers([first, second], CATALOG);
      assert.ok(ids.has(result.profileId), `${first.choice}/${second.choice}: ${result.profileId}`);
      assert.ok(result.candidates.includes(result.profileId), "the default is a candidate");
      assert.equal(result.ambiguous, result.candidates.length > 1);
      assert.deepEqual(mapAnswers([first, second], CATALOG), result, "deterministic");
      combinations += 1;
    }
  }
  assert.equal(combinations, 30, "6 what-choices x 5 who-verifies choices");
});

test("an empty catalog maps to no profile instead of throwing", () => {
  const result = mapAnswers([], []);
  assert.equal(result.profileId, null);
  assert.equal(result.ambiguous, false);
  assert.deepEqual(result.candidates, []);
});
