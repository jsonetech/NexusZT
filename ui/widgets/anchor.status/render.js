// The anchor status widget (capability attestation.history): the MTC Landmarks
// console of the Network view (latest landmark, by tree size, standalone tree
// head), migrated out of ui/index.html in M2.
//
// Renderer contract: see ui/widgets/seal.form/render.js - `mount(container,
// ctx) -> { destroy() }`, container-scoped references only, DOM identical to
// the inline section (checked against the M2 snapshot baseline).

const DEFAULT_VOCAB = (key, fallback) => fallback ?? key;

/** Writes a landmark answer into the output pre; shared by both paths. */
export function renderLandmarkAnswer(output, response) {
  if (!output) return;
  output.textContent = response.json
    ? JSON.stringify(response.json, null, 2)
    : `HTTP ${response.status}: ${response.text}`;
}

async function request(output, api, path) {
  const response = await api.gwRequest(path);
  renderLandmarkAnswer(output, response);
  return response;
}

/**
 * Fetches the latest landmark. `elements` = `{ output (pre), treeSize (input) }`;
 * `api` = `{ gwRequest, vocab? }`. Shared by the widget and the legacy wiring.
 */
export async function fetchLatestLandmark(elements, api = {}) {
  const vocab = api.vocab ?? DEFAULT_VOCAB;
  if (elements.output) {
    elements.output.textContent = vocab("anchor.fetching_latest", "Fetching the latest landmark...");
  }
  return request(elements.output, api, "/v1/landmarks/latest");
}

/** Fetches the landmark at the entered tree size, or explains what is missing. */
export async function fetchLandmarkBySize(elements, api = {}) {
  const vocab = api.vocab ?? DEFAULT_VOCAB;
  const size = elements.treeSize?.value;
  if (!size) {
    if (elements.output) {
      elements.output.textContent = vocab("anchor.tree_size_required", "Enter a tree size first.");
    }
    return null;
  }
  return request(elements.output, api, `/v1/landmarks/${encodeURIComponent(size)}`);
}

/** Fetches the standalone tree head. */
export async function fetchStandaloneTreeHead(elements, api = {}) {
  return request(elements.output, api, "/v1/landmarks/standalone");
}

export function mount(container, ctx = {}) {
  const document = container.ownerDocument;
  const vocab = ctx.vocab ?? DEFAULT_VOCAB;
  const api = ctx.api ?? {};

  const row = document.createElement("div");
  row.className = "actions-row";
  row.setAttribute("style", "margin:0;");

  const latest = document.createElement("button");
  latest.setAttribute("type", "button");
  latest.setAttribute("id", "landmark-btn");
  latest.setAttribute("class", "kk-bevel-btn kk-bevel-btn--cobalt");
  latest.textContent = vocab("anchor.fetch_latest", "Fetch Latest Landmark");

  const treeSize = document.createElement("input");
  treeSize.setAttribute("type", "number");
  treeSize.setAttribute("min", "1");
  treeSize.setAttribute("id", "landmark-tree-size");
  treeSize.setAttribute("class", "neo-well-input");
  treeSize.setAttribute("style", "max-width:160px;");
  treeSize.setAttribute("placeholder", "tree_size");
  treeSize.setAttribute("aria-label", "Landmark tree size");

  const bySize = document.createElement("button");
  bySize.setAttribute("type", "button");
  bySize.setAttribute("id", "landmark-size-btn");
  bySize.setAttribute("class", "kk-bevel-btn kk-bevel-btn--obsidian");
  bySize.textContent = vocab("anchor.fetch_by_size", "Fetch by Tree Size");

  const standalone = document.createElement("button");
  standalone.setAttribute("type", "button");
  standalone.setAttribute("id", "landmark-standalone-btn");
  standalone.setAttribute("class", "kk-bevel-btn kk-bevel-btn--obsidian");
  standalone.textContent = vocab("anchor.standalone", "Standalone Tree Head");

  row.append(latest, treeSize, bySize, standalone);

  const output = document.createElement("pre");
  output.setAttribute("id", "landmark-pre");
  output.setAttribute("class", "code-box neo-well-input kk-lcd-glass kk-scanline-screen");
  output.textContent = vocab("anchor.no_landmark", "No landmark fetched yet.");

  const elements = { output, treeSize };
  const call = (fetcher) => void fetcher(elements, { ...api, vocab });
  const onLatest = () => call(fetchLatestLandmark);
  const onBySize = () => call(fetchLandmarkBySize);
  const onStandalone = () => call(fetchStandaloneTreeHead);
  latest.addEventListener("click", onLatest);
  bySize.addEventListener("click", onBySize);
  standalone.addEventListener("click", onStandalone);

  container.append(row, output);

  return {
    elements,
    destroy() {
      latest.removeEventListener("click", onLatest);
      bySize.removeEventListener("click", onBySize);
      standalone.removeEventListener("click", onStandalone);
      container.replaceChildren();
    },
  };
}
