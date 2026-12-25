// Evidence Plane widget: Unified MCP / A2A / AG-UI / Art. 14 correlation timeline.

const DEFAULT_VOCAB = (key, fallback) => fallback ?? key;

function clear(node) {
  if (typeof node.replaceChildren === "function") {
    node.replaceChildren();
    return;
  }
  while (node.firstChild) node.removeChild(node.firstChild);
}

/** Renders the ordered DAG returned by GET /v1/evidence/correlations/{id}. */
export function renderTimeline(listEl, statusEl, response, vocab = DEFAULT_VOCAB) {
  clear(listEl);
  const doc = listEl.ownerDocument;
  if (!response) {
    statusEl.textContent = vocab("evidence.timeline.empty", "Enter a correlation ID to inspect.");
    return;
  }
  if (!response.ok || !response.json) {
    statusEl.textContent = `HTTP ${response.status}: ${response.text || "correlation lookup failed"}`;
    return;
  }
  const events = Array.isArray(response.json.events) ? response.json.events : [];
  if (events.length === 0) {
    statusEl.textContent = vocab("evidence.timeline.none", "No correlated events found.");
    return;
  }
  statusEl.textContent = `${events.length} event(s) in correlation chain`;
  for (const ev of events) {
    const li = document.createElement("li");
    li.setAttribute("class", "nx-timeline-item");
    const proto = String(ev.protocol ?? "system").toUpperCase();
    const type = String(ev.eventType ?? "--");
    const outcome = String(ev.outcome ?? "--");
    const rid = String(ev.receiptId ?? "--");
    const parent = ev.parentEventId ? ` <- ${ev.parentEventId}` : "";
    const trace = ev.traceId ? ` · trace ${ev.traceId}` : "";
    li.textContent = `[${proto}] ${type} (${outcome}) · receipt ${rid}${parent}${trace}`;
    listEl.append(li);
  }
}

export function mount(container, ctx = {}) {
  const document = container.ownerDocument;
  const vocab = ctx.vocab ?? DEFAULT_VOCAB;
  const api = ctx.api ?? {};

  const root = document.createElement("section");
  root.className = "nx-evidence-timeline";

  const row = document.createElement("div");
  row.className = "actions-row";

  const label = document.createElement("label");
  label.setAttribute("for", "ev-tl-corr");
  label.textContent = vocab("evidence.timeline.label", "Correlation ID");

  const input = document.createElement("input");
  input.setAttribute("type", "text");
  input.setAttribute("id", "ev-tl-corr");
  input.setAttribute("class", "neo-well-input");
  input.setAttribute("placeholder", "corr-...");

  const searchBtn = document.createElement("button");
  searchBtn.setAttribute("type", "button");
  searchBtn.setAttribute("id", "ev-tl-search");
  searchBtn.setAttribute("class", "kk-bevel-btn kk-bevel-btn--cobalt");
  searchBtn.textContent = vocab("evidence.timeline.search", "Trace Chain");

  row.append(label, input, searchBtn);

  const statusEl = document.createElement("p");
  statusEl.setAttribute("class", "nx-hint");
  statusEl.setAttribute("aria-live", "polite");
  statusEl.textContent = vocab("evidence.timeline.empty", "Enter a correlation ID to inspect.");

  const listEl = document.createElement("ol");
  listEl.setAttribute("class", "nx-timeline");
  listEl.setAttribute("aria-label", "Correlated protocol events");

  root.append(row, statusEl, listEl);
  container.append(root);

  const onSearch = async () => {
    const corr = (input.value ?? "").trim();
    if (!corr) {
      statusEl.textContent = "Enter a correlation ID first.";
      return;
    }
    if (typeof api.gwRequest !== "function") {
      statusEl.textContent = vocab("evidence.offline", "Gateway API unavailable.");
      return;
    }
    statusEl.textContent = vocab("evidence.loading", "Loading...");
    const resp = await api.gwRequest(`/v1/evidence/correlations/${encodeURIComponent(corr)}`);
    renderTimeline(listEl, statusEl, resp, vocab);
  };

  searchBtn.addEventListener("click", onSearch);

  return {
    elements: { input, searchBtn, statusEl, listEl },
    destroy() {
      searchBtn.removeEventListener("click", onSearch);
      clear(container);
    },
  };
}
