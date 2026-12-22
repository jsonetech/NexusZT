// The active-profile summary (capability admin.profile): the profile, its
// version and its capabilities (DESIGN.md §12). It is the org ▸ space context
// of S2 Hoy's title row and a standalone widget in the catalog.
//
// Renderer contract: see ui/widgets/seal.form/render.js - `mount(container,
// ctx) -> { destroy() }`, container-scoped references only.
//
// Data: the tenant's active profile (GET /v1/profile) through
// ctx.api.getProfile. The shell that already resolved it paints it with
// `paint(profile)`; `refresh()` asks the gateway again. The five states of
// §11.11 are written: empty (no profile), loading, error, no permission and
// offline (the loaded profile stays).

const DEFAULT_VOCAB = (key, fallback) => fallback ?? key;

/**
 * The §11.11 state of one `GET /v1/profile` answer: `{ state, profile, code }`
 * with `state` one of `data`, `empty`, `error`, `forbidden`, `offline`.
 * A missing answer (`null`) is offline: no request could be made.
 */
export function profileView(response) {
  if (!response) return { state: "offline", profile: null, code: "" };
  if (!response.ok) {
    if (response.status === 403) return { state: "forbidden", profile: null, code: "HTTP 403" };
    if (!response.status) return { state: "offline", profile: null, code: "" };
    return { state: "error", profile: null, code: `HTTP ${response.status}: ${response.text ?? ""}` };
  }
  const profile = response.json?.profile ?? null;
  if (!profile) return { state: "empty", profile: null, code: "" };
  return { state: "data", profile, code: "" };
}

/** The capability list of a profile document (`{ items }` or an array). */
export function capabilitiesOf(profile) {
  const value = profile?.capabilities;
  if (Array.isArray(value)) return value;
  if (Array.isArray(value?.items)) return value.items;
  return [];
}

function element(document, tag, className, text) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
}

export function mount(container, ctx = {}) {
  const document = container.ownerDocument;
  const vocab = ctx.vocab ?? DEFAULT_VOCAB;
  const api = ctx.api ?? {};

  const root = element(document, "div", "nx-profile-summary");
  const name = element(document, "span", "nx-profile-summary__name", "—");
  const version = element(document, "span", "nx-profile-summary__version");
  const capabilities = element(document, "ul", "nx-profile-summary__capabilities");
  const state = element(document, "p", "nx-profile-summary__state");
  state.setAttribute("aria-live", "polite");
  root.append(name, version, capabilities, state);
  container.append(root);

  let lastProfile = null;

  /** Paints one profile document (or the empty state when there is none). */
  function paint(profile) {
    lastProfile = profile ?? null;
    capabilities.replaceChildren();
    if (!lastProfile) {
      name.textContent = "—";
      version.textContent = "";
      state.textContent = vocab("profile.summary.empty", "No profile is active.");
      return;
    }
    name.textContent = lastProfile.name ?? lastProfile.id ?? "—";
    version.textContent = `${vocab("profile.summary.version", "Version")} ${lastProfile.version ?? "—"}`;
    for (const capability of capabilitiesOf(lastProfile)) {
      capabilities.append(element(document, "li", "nx-badge", capability));
    }
    state.textContent = "";
  }

  async function refresh() {
    state.textContent = vocab("profile.summary.loading", "Loading the profile...");
    let response = null;
    if (typeof api.getProfile === "function") {
      try {
        response = await api.getProfile();
      } catch {
        response = { ok: false, status: 0, json: null, text: "" };
      }
    }
    const view = profileView(response);
    if (view.state === "data") {
      paint(view.profile);
      return view;
    }
    if (view.state === "empty") {
      paint(null);
      return view;
    }
    if (view.state === "offline" && lastProfile) {
      paint(lastProfile);
      state.textContent = vocab("profile.summary.offline", "Offline: showing the loaded profile");
      return view;
    }
    state.textContent =
      view.state === "forbidden"
        ? vocab("profile.summary.forbidden", "No permission to read the profile. Ask an Owner for access.")
        : view.state === "offline"
          ? vocab("net.offline", "Offline. Saved here and sent when you reconnect")
          : `${vocab("profile.summary.error", "The profile could not be loaded")} ${view.code}`.trim();
    return view;
  }

  if (ctx.profile) paint(ctx.profile);

  return {
    elements: { root, name, version, capabilities, state },
    paint,
    refresh,
    destroy() {
      container.replaceChildren();
    },
  };
}
