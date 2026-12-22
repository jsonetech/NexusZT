// Registration wizard, steps 3-4: the answers choose exactly one industry
// profile and one role (blueprint B2.2 `[[questions]]`, §4.4). The mapping is
// pure data over the profile catalog: no industry string, no DOM.
//
// The catalog is the answer of `GET /v1/profile/catalog`: profiles ordered by
// id, each with `questions[{id, text, choices[]}]`.

/** The role a fresh registration gets: `POST /v1/auth/register` creates an Owner. */
export const DEFAULT_ROLE = "owner";

/**
 * Merges the questions of every profile into one decision tree.
 *
 * Questions are grouped by id (the profiles' own key), keeping the catalog
 * order; the text is the first profile's. Choices are deduplicated and each
 * one remembers every profile that offers it - that list is the hidden
 * `data-profile-id` the wizard puts on the option.
 *
 * Returns `[{ id, text, options: [{ choice, profileIds }] }]`.
 */
export function buildQuestionTree(profiles = []) {
  const byId = new Map();
  for (const profile of profiles ?? []) {
    for (const question of profile?.questions ?? []) {
      if (!question?.id) continue;
      let group = byId.get(question.id);
      if (!group) {
        group = { id: question.id, text: question.text ?? question.id, options: [] };
        byId.set(question.id, group);
      }
      for (const choice of question.choices ?? []) {
        let option = group.options.find((entry) => entry.choice === choice);
        if (!option) {
          option = { choice, profileIds: [] };
          group.options.push(option);
        }
        if (profile.id && !option.profileIds.includes(profile.id)) {
          option.profileIds.push(profile.id);
        }
      }
    }
  }
  return [...byId.values()];
}

/** The choices each profile offers, per question id. */
function choicesByProfile(profiles) {
  const offered = new Map();
  for (const profile of profiles) {
    const questions = new Map();
    for (const question of profile?.questions ?? []) {
      questions.set(question.id, new Set(question.choices ?? []));
    }
    offered.set(profile.id, questions);
  }
  return offered;
}

/**
 * Maps the wizard answers to exactly one profile and one role.
 *
 * Each answer is `{ questionId, choice, profileIds? }` - the shape the step 3
 * radios produce, where `profileIds` is their hidden `data-profile-id` list.
 * When an answer omits `profileIds`, the owners are resolved from `profiles`.
 * Only the last answer per question counts.
 *
 * Specificity rule: an answer offered by one profile weighs 1 for it, an
 * answer shared by N profiles weighs 1/N for each of them. The highest total
 * wins, so a distinctive answer beats a shared one.
 *
 * Tie rule: when several profiles share the highest total they are all kept in
 * `candidates` (catalog order, which the gateway sorts by id), `ambiguous` is
 * true and `profileId` is the first candidate - a deterministic default the
 * UI shows with the candidate list so the user can pick another one.
 *
 * The role is the account role the registration creates (`DEFAULT_ROLE`),
 * passed in when the gateway answered a different one; the answers do not
 * grant roles.
 */
export function mapAnswers(answers = [], profiles = [], { role = DEFAULT_ROLE } = {}) {
  const catalog = profiles ?? [];
  const order = catalog.map((profile) => profile.id);
  const offered = choicesByProfile(catalog);

  const latest = new Map();
  for (const answer of answers ?? []) {
    if (!answer?.questionId || !answer?.choice) continue;
    latest.set(answer.questionId, answer); // last answer per question wins
  }

  const scores = {};
  for (const id of order) scores[id] = 0;
  for (const answer of latest.values()) {
    const declared = Array.isArray(answer.profileIds) ? answer.profileIds : [];
    const owners = declared.length
      ? declared.filter((id) => offered.has(id))
      : order.filter((id) => offered.get(id).get(answer.questionId)?.has(answer.choice));
    if (owners.length === 0) continue;
    const weight = 1 / owners.length;
    for (const id of owners) scores[id] += weight;
  }

  const best = Math.max(0, ...Object.values(scores));
  const candidates = order.filter((id) => Math.abs(scores[id] - best) < 1e-9);
  return {
    profileId: candidates[0] ?? null,
    role: role || DEFAULT_ROLE,
    ambiguous: candidates.length > 1,
    candidates,
    scores,
  };
}
