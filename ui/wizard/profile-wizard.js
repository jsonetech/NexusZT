// Steps 3-4 of the S2 registration wizard (blueprint §4.4, UI §8.1): the
// questions merged from the profile catalog, the answer -> profile/role
// mapping and the confirmation with the kiosk home preview.
//
// The wizard owns the step contents and the profile activation; the page
// (ui/app.js) owns the stepper, the identity and organization steps and the
// register call. Every dependency is injectable so the flow is tested in the
// mini DOM without a gateway.

import { getProfileCatalog, setTenantProfile } from "../api.js";
import { createVocab } from "../shell/vocabulary.js";
import { renderHomePreview } from "./home-preview.js";
import { buildQuestionTree, mapAnswers } from "./profile-mapping.js";

function setText(element, text) {
  if (element) element.textContent = text ?? "";
}

function setError(element, text) {
  if (!element) return;
  element.textContent = text || "";
  element.hidden = !text;
}

function section(titleText, content) {
  const element = document.createElement("section");
  element.className = "nx-steps__confirm";
  const title = document.createElement("h4");
  title.textContent = titleText;
  element.append(title, content);
  return element;
}

/**
 * Creates the step 3-4 controller.
 *
 * Options:
 * - `api`: `{ getProfileCatalog, setTenantProfile }` (defaults to ui/api.js)
 * - `elements`: `{ questions, confirmation, step3Error, step4Error, status,
 *   confirmButton }` - the hosts and messages the controller fills
 * - `vocab(key, fallback)`: label resolution (defaults to the system text)
 * - `getRole()`: the account role the registration created
 * - `getTenantId()`: the tenant the profile is activated on
 * - `loadRegistry()`: resolves the widget registry for the preview (optional)
 * - `onActivated(profile, response)`: after `setTenantProfile` succeeds
 */
export function createProfileWizard(options = {}) {
  const api = options.api ?? { getProfileCatalog, setTenantProfile };
  const elements = options.elements ?? {};
  const vocab = options.vocab ?? createVocab();
  const getRole = options.getRole ?? (() => "owner");
  const getTenantId = options.getTenantId ?? (() => "");

  const state = {
    profiles: null,
    tree: null,
    answers: new Map(),
    mapping: null,
    chosenProfileId: null,
    registry: null,
    loading: null,
    activated: false,
    generation: 0,
  };

  const profileById = (id) => state.profiles?.find((profile) => profile.id === id) ?? null;

  function selectedProfile() {
    return profileById(state.chosenProfileId ?? state.mapping?.profileId);
  }

  // ------------------------------------------------------------- step 3

  async function loadCatalog() {
    if (state.profiles) {
      renderQuestions();
      return state.profiles;
    }
    if (state.loading) return state.loading;
    setError(elements.step3Error, "");
    setText(elements.status, vocab("wizard.loading_catalog", "Loading the profile catalog..."));
    const generation = state.generation;
    state.loading = (async () => {
      try {
        const response = await api.getProfileCatalog();
        // A sign-out (reset) while the catalog was in flight: drop the answer.
        if (generation !== state.generation) return null;
        if (!response?.ok || !Array.isArray(response.json?.profiles)) {
          setError(elements.step3Error, `HTTP_${response?.status ?? "?"} loading the profile catalog.`);
          return null;
        }
        state.profiles = response.json.profiles;
        state.tree = buildQuestionTree(state.profiles);
        renderQuestions();
        return state.profiles;
      } catch (error) {
        setError(
          elements.step3Error,
          `NETWORK_ERROR - ${error instanceof Error ? error.message : String(error)}`,
        );
        return null;
      } finally {
        state.loading = null;
        setText(elements.status, "");
      }
    })();
    return state.loading;
  }

  function setAnswer(questionId, choice, profileIds) {
    state.answers.set(questionId, { questionId, choice, profileIds: [...profileIds] });
    state.mapping = null;
    state.chosenProfileId = null;
    setError(elements.step3Error, "");
  }

  function renderQuestions() {
    const host = elements.questions;
    if (!host) return;
    host.replaceChildren();
    if (!state.tree?.length) {
      const empty = document.createElement("p");
      empty.className = "nx-field__help";
      empty.textContent = vocab("wizard.no_questions", "No profile questions are available.");
      host.appendChild(empty);
      return;
    }
    for (const question of state.tree) {
      const group = document.createElement("fieldset");
      group.className = "nx-steps__question";
      group.dataset.questionId = question.id;
      const legend = document.createElement("legend");
      legend.textContent = question.text;
      group.appendChild(legend);
      for (const option of question.options) {
        const label = document.createElement("label");
        label.className = "nx-steps__option";
        const input = document.createElement("input");
        input.type = "radio";
        input.name = `register-q-${question.id}`;
        input.value = option.choice;
        // The hidden mapping hint: every profile that offers this choice.
        input.dataset.profileId = option.profileIds.join(" ");
        input.checked = state.answers.get(question.id)?.choice === option.choice;
        input.addEventListener("change", () => {
          if (input.checked) setAnswer(question.id, option.choice, option.profileIds);
        });
        const text = document.createElement("span");
        text.textContent = option.choice;
        label.append(input, text);
        group.appendChild(label);
      }
      host.appendChild(group);
    }
  }

  function answersComplete() {
    if (!state.tree?.length) return false;
    return state.tree.every((question) => state.answers.has(question.id));
  }

  // ------------------------------------------------------------- step 4

  async function showConfirmation() {
    if (!state.profiles && !(await loadCatalog())) return false;
    if (!answersComplete()) {
      const missing = state.tree.filter((question) => !state.answers.has(question.id)).length;
      setError(elements.step3Error, `${vocab("wizard.answer_every", "Answer every question")} (${missing} left).`);
      return false;
    }
    state.mapping = mapAnswers([...state.answers.values()], state.profiles ?? [], {
      role: getRole(),
    });
    if (!state.mapping.profileId) {
      setError(elements.step3Error, vocab("wizard.answers_no_profile", "These answers match no profile."));
      return false;
    }
    if (!state.mapping.candidates.includes(state.chosenProfileId)) state.chosenProfileId = null;
    if (state.registry === null && typeof options.loadRegistry === "function") {
      try {
        state.registry = await options.loadRegistry();
      } catch {
        state.registry = null;
      }
    }
    setError(elements.step3Error, "");
    setError(elements.step4Error, "");
    renderConfirmation();
    return true;
  }

  function vocabularyList(profile) {
    const entries = Object.entries(profile?.vocabulary ?? {});
    if (entries.length === 0) {
      const empty = document.createElement("p");
      empty.className = "nx-field__help";
      empty.textContent = vocab("wizard.no_vocabulary", "This profile declares no vocabulary.");
      return empty;
    }
    const list = document.createElement("dl");
    list.className = "nx-session";
    list.dataset.testid = "register-vocabulary";
    for (const [key, value] of entries) {
      const row = document.createElement("div");
      const term = document.createElement("dt");
      term.textContent = key;
      const detail = document.createElement("dd");
      detail.textContent = value;
      row.append(term, detail);
      list.appendChild(row);
    }
    return list;
  }

  function capabilityList(profile) {
    const items = profile?.capabilities?.items ?? [];
    if (items.length === 0) {
      const empty = document.createElement("p");
      empty.className = "nx-field__help";
      empty.textContent = vocab("wizard.no_capabilities", "This profile enables no capability.");
      return empty;
    }
    const list = document.createElement("ul");
    list.className = "nx-steps__list";
    list.dataset.testid = "register-capabilities";
    for (const item of items) {
      const entry = document.createElement("li");
      entry.textContent = item;
      list.appendChild(entry);
    }
    return list;
  }

  function renderConfirmation() {
    const host = elements.confirmation;
    const profile = selectedProfile();
    if (!host || !profile) return;
    host.replaceChildren();

    const heading = document.createElement("h3");
    heading.dataset.testid = "register-mapped-profile";
    heading.textContent = profile.name;
    host.appendChild(heading);

    const role = document.createElement("p");
    role.className = "nx-field__help";
    role.dataset.testid = "register-mapped-role";
    role.textContent = `${vocab("wizard.role", "Role")}: ${state.mapping.role}`;
    host.appendChild(role);

    if (state.mapping.ambiguous) {
      const note = document.createElement("p");
      note.className = "nx-field__help";
      note.dataset.testid = "register-ambiguous";
      note.textContent = vocab(
        "wizard.ambiguous",
        "More than one profile matches these answers. The first in catalog order is preselected: pick another one if it fits better.",
      );
      host.appendChild(note);

      const select = document.createElement("select");
      select.className = "neo-well-input";
      select.setAttribute("aria-label", vocab("wizard.choose_profile", "Profile"));
      for (const id of state.mapping.candidates) {
        const option = document.createElement("option");
        option.value = id;
        option.textContent = profileById(id)?.name ?? id;
        option.selected = id === (state.chosenProfileId ?? state.mapping.profileId);
        select.appendChild(option);
      }
      select.addEventListener("change", () => {
        state.chosenProfileId = select.value;
        renderConfirmation();
      });
      host.appendChild(select);
    }

    host.appendChild(
      section(vocab("wizard.vocabulary", "Key vocabulary"), vocabularyList(profile)),
    );
    host.appendChild(
      section(vocab("wizard.capabilities", "Enabled capabilities"), capabilityList(profile)),
    );

    const previewHost = document.createElement("div");
    if (state.registry) {
      renderHomePreview(previewHost, {
        profile,
        registry: state.registry,
        vocab,
        role: state.mapping.role,
      });
    } else {
      const unavailable = document.createElement("p");
      unavailable.className = "nx-field__help";
      unavailable.textContent = vocab("wizard.preview_unavailable", "The home preview is unavailable.");
      previewHost.appendChild(unavailable);
    }
    host.appendChild(section(vocab("wizard.home_preview", "Home preview"), previewHost));
  }

  // ------------------------------------------------------------- confirm

  async function confirm() {
    const profile = selectedProfile();
    const tenantId = getTenantId();
    if (!profile || !tenantId) {
      setError(elements.step4Error, vocab("wizard.missing_tenant", "The tenant or the profile is missing: go back to the previous steps."));
      return { ok: false };
    }
    const button = elements.confirmButton;
    if (button) {
      button.disabled = true;
      button.setAttribute("aria-busy", "true");
      button.textContent = vocab("wizard.activating", "Activating...");
    }
    setError(elements.step4Error, "");
    setText(elements.status, vocab("wizard.activating", "Activating..."));
    try {
      const response = await api.setTenantProfile(tenantId, profile.id);
      if (!response?.ok) {
        const detail = response?.json?.error ? ` (${response.json.error})` : "";
        setError(elements.step4Error, `HTTP_${response?.status ?? "?"} activating the profile${detail}`);
        return { ok: false, response };
      }
      state.activated = true;
      setText(elements.status, vocab("wizard.activated", "Profile activated."));
      await options.onActivated?.(profile, response);
      return { ok: true, response };
    } catch (error) {
      setError(
        elements.step4Error,
        `NETWORK_ERROR - ${error instanceof Error ? error.message : String(error)}`,
      );
      return { ok: false };
    } finally {
      if (button) {
        button.disabled = false;
        button.removeAttribute("aria-busy");
        button.textContent = vocab("wizard.confirm", "Confirm and activate profile");
      }
    }
  }

  /** Forgets the catalog, the answers and the rendered steps (a sign-out). */
  function reset() {
    state.generation += 1;
    state.profiles = null;
    state.tree = null;
    state.answers.clear();
    state.mapping = null;
    state.chosenProfileId = null;
    state.registry = null;
    state.loading = null;
    state.activated = false;
    elements.questions?.replaceChildren();
    elements.confirmation?.replaceChildren();
    setError(elements.step3Error, "");
    setError(elements.step4Error, "");
    setText(elements.status, "");
  }

  // The confirmation button is the wizard's own action; the stepper buttons
  // belong to the page.
  elements.confirmButton?.addEventListener("click", () => void confirm());

  return {
    loadCatalog,
    showConfirmation,
    confirm,
    reset,
    /** Read-only view of the wizard state (tests and the page's status line). */
    getState: () => ({
      profiles: state.profiles,
      tree: state.tree,
      answers: [...state.answers.values()],
      mapping: state.mapping,
      selectedProfileId: selectedProfile()?.id ?? null,
      activated: state.activated,
    }),
  };
}
