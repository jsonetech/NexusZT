// The anchor status widget (capability attestation.history): structured MTC
// Landmarks console of the Network view with summary cards, scheduler status,
// and a collapsible raw JSON inspector (updated M2 baseline).

const DEFAULT_VOCAB = (key, fallback) => fallback ?? key;

function truncateHex(hex) {
  if (typeof hex !== "string" || hex.length <= 20) return hex || "--";
  return `${hex.slice(0, 10)}...${hex.slice(-8)}`;
}

function formatEpoch(secs) {
  if (typeof secs !== "number" || !Number.isFinite(secs)) return "--";
  return `${secs}s`;
}

/** Updates both the structured summary and the collapsible raw JSON inspector. */
export function renderLandmarkAnswer(output, response, summary) {
  if (output) {
    output.textContent = response.json
      ? JSON.stringify(response.json, null, 2)
      : `HTTP ${response.status}: ${response.text}`;
  }
  if (!summary) return;
  const doc = summary.ownerDocument;
  const set = (id, value) => {
    const el = doc.getElementById(id);
    if (el) el.textContent = value;
  };
  if (!response.ok || !response.json) {
    set("landmark-sum-status", `HTTP ${response.status}`);
    set("landmark-sum-size", "--");
    set("landmark-sum-root", "--");
    set("landmark-sum-sigs", "--");
    set("landmark-sum-time", "--");
    return;
  }
  const data = response.json.landmark ?? response.json;
  const status = response.json.status
    ?? (typeof data.last_published_at === "number" ? "scheduled" : "ok");
  const size = data.tree_size ?? data.last_tree_size;
  const sigCount = Array.isArray(data.signatures) ? String(data.signatures.length) : "--";
  const ts = data.fetched_at ?? data.last_published_at;
  set("landmark-sum-status", String(status));
  set("landmark-sum-size", size !== undefined && size !== null ? String(size) : "--");
  set("landmark-sum-root", truncateHex(data.root));
  set("landmark-sum-sigs", sigCount);
  set("landmark-sum-time", formatEpoch(ts));
}

async function request(output, summary, api, path) {
  const response = await api.gwRequest(path);
  renderLandmarkAnswer(output, response, summary);
  return response;
}

/** Fetches the latest landmark. */
export async function fetchLatestLandmark(elements, api = {}) {
  const vocab = api.vocab ?? DEFAULT_VOCAB;
  if (elements.output) {
    elements.output.textContent = vocab("anchor.fetching_latest", "Fetching the latest landmark...");
  }
  return request(elements.output, elements.summary, api, "/v1/landmarks/latest");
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
  return request(elements.output, elements.summary, api, `/v1/landmarks/${encodeURIComponent(size)}`);
}

/** Fetches the standalone tree head. */
export async function fetchStandaloneTreeHead(elements, api = {}) {
  return request(elements.output, elements.summary, api, "/v1/landmarks/standalone");
}

/** Fetches periodic landmark scheduler & transparency target status. */
export async function fetchLandmarkStatus(elements, api = {}) {
  return request(elements.output, elements.summary, api, "/v1/landmarks/status");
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

  const statusBtn = document.createElement("button");
  statusBtn.setAttribute("type", "button");
  statusBtn.setAttribute("id", "landmark-status-btn");
  statusBtn.setAttribute("class", "kk-bevel-btn kk-bevel-btn--obsidian");
  statusBtn.textContent = vocab("anchor.status", "Scheduler Status");

  row.append(latest, treeSize, bySize, standalone, statusBtn);

  const summary = document.createElement("dl");
  summary.setAttribute("id", "landmark-summary");
  summary.setAttribute("class", "nx-session");
  for (const [label, id] of [
    ["Status", "landmark-sum-status"],
    ["Tree size", "landmark-sum-size"],
    ["Root", "landmark-sum-root"],
    ["Signatures", "landmark-sum-sigs"],
    ["Timestamp", "landmark-sum-time"],
  ]) {
    const item = document.createElement("div");
    const dt = document.createElement("dt");
    dt.textContent = label;
    const dd = document.createElement("dd");
    dd.setAttribute("id", id);
    dd.setAttribute("class", "nx-data");
    dd.textContent = "--";
    item.append(dt, dd);
    summary.append(item);
  }

  const details = document.createElement("details");
  const detailsSummary = document.createElement("summary");
  detailsSummary.textContent = vocab("anchor.raw_json", "Raw JSON payload");
  const output = document.createElement("pre");
  output.setAttribute("id", "landmark-pre");
  output.setAttribute("class", "code-box neo-well-input kk-lcd-glass kk-scanline-screen");
  output.textContent = vocab("anchor.no_landmark", "No landmark fetched yet.");
  details.append(detailsSummary, output);

  const elements = { output, summary, treeSize };
  const call = (fetcher) => void fetcher(elements, { ...api, vocab });
  const onLatest = () => call(fetchLatestLandmark);
  const onBySize = () => call(fetchLandmarkBySize);
  const onStandalone = () => call(fetchStandaloneTreeHead);
  const onStatus = () => call(fetchLandmarkStatus);
  latest.addEventListener("click", onLatest);
  bySize.addEventListener("click", onBySize);
  standalone.addEventListener("click", onStandalone);
  statusBtn.addEventListener("click", onStatus);

  container.append(row, summary, details);

  return {
    elements,
    destroy() {
      latest.removeEventListener("click", onLatest);
      bySize.removeEventListener("click", onBySize);
      standalone.removeEventListener("click", onStandalone);
      statusBtn.removeEventListener("click", onStatus);
      container.replaceChildren();
    },
  };
}
