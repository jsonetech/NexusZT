// Evidence Plane widget: AI Systems Inventory & Art. 6(3) classification.
// Strictly CSP-safe (zero HTML sinks, zero inline handlers) and container-scoped.

const DEFAULT_VOCAB = (key, fallback) => fallback ?? key;

const RISK_LABELS = Object.freeze({
  prohibited: "Prohibited",
  high_risk_annex_i: "High-Risk I",
  high_risk_annex_iii: "High-Risk III",
  limited_art50: "Limited Art. 50",
  minimal: "Minimal",
});

function formatRiskBadge(system) {
  if (system?.assessment6_3?.exemption && system.assessment6_3.exemption !== "none") {
    return "Exempt 6(3)";
  }
  return RISK_LABELS[system?.riskTier] ?? String(system?.riskTier ?? "Unclassified");
}

function clear(node) {
  if (typeof node.replaceChildren === "function") {
    node.replaceChildren();
    return;
  }
  while (node.firstChild) node.removeChild(node.firstChild);
}

/** Renders the inventory list returned by GET /v1/evidence/systems. */
export function renderSystems(tbody, statusEl, response, vocab = DEFAULT_VOCAB) {
  clear(tbody);
  const doc = tbody.ownerDocument;
  if (!response) {
    statusEl.textContent = vocab("evidence.inventory.empty", "No systems loaded.");
    return;
  }
  if (!response.ok || !response.json) {
    statusEl.textContent = `HTTP ${response.status}: ${response.text || "request failed"}`;
    return;
  }
  const systems = Array.isArray(response.json.systems) ? response.json.systems : [];
  if (systems.length === 0) {
    statusEl.textContent = vocab("evidence.inventory.none", "No registered AI systems yet.");
    return;
  }
  statusEl.textContent = `${systems.length} system(s)`;
  for (const sys of systems) {
    const tr = doc.createElement("tr");

    const nameTd = doc.createElement("td");
    nameTd.textContent = `${sys.name ?? sys.systemId ?? "--"} (${sys.version ?? "--"})`;

    const roleTd = document.createElement("td");
    roleTd.textContent = String(sys.role ?? "--");

    const tierTd = doc.createElement("td");
    const badge = doc.createElement("span");
    badge.className = "nx-badge";
    badge.textContent = formatRiskBadge(sys);
    tierTd.append(badge);

    const stackTd = document.createElement("td");
    const comps = Array.isArray(sys.components) ? sys.components : [];
    const protos = [...new Set(comps.map((c) => c.protocol).filter(Boolean))];
    stackTd.textContent = protos.length > 0 ? `${comps.length} (${protos.join(", ")})` : "0";

    const deployTd = document.createElement("td");
    deployTd.textContent = sys.blockedDeploy ? "Blocked" : "Allowed";

    tr.append(nameTd, roleTd, tierTd, stackTd, deployTd);
    tbody.append(tr);
  }
}

export function mount(container, ctx = {}) {
  const document = container.ownerDocument;
  const vocab = ctx.vocab ?? DEFAULT_VOCAB;
  const api = ctx.api ?? {};

  const root = document.createElement("section");
  root.className = "nx-evidence-inventory";

  const controls = document.createElement("div");
  controls.className = "actions-row";

  const filterLabel = document.createElement("label");
  filterLabel.setAttribute("for", "ev-inv-tier");
  filterLabel.textContent = vocab("evidence.inventory.filter", "Risk tier");

  const filterSelect = document.createElement("select");
  filterSelect.setAttribute("id", "ev-inv-tier");
  filterSelect.setAttribute("class", "neo-well-input");
  for (const [value, label] of [
    ["", "All tiers"],
    ["prohibited", "Prohibited"],
    ["high_risk_annex_i", "High-Risk I"],
    ["high_risk_annex_iii", "High-Risk III"],
    ["limited_art50", "Limited Art. 50"],
    ["minimal", "Minimal"],
  ]) {
    const opt = document.createElement("option");
    opt.setAttribute("value", value);
    opt.textContent = label;
    filterSelect.append(opt);
  }

  const refreshBtn = document.createElement("button");
  refreshBtn.setAttribute("type", "button");
  refreshBtn.setAttribute("id", "ev-inv-refresh");
  refreshBtn.setAttribute("class", "kk-bevel-btn kk-bevel-btn--cobalt");
  refreshBtn.textContent = vocab("evidence.inventory.refresh", "Refresh Systems");

  controls.append(filterLabel, filterSelect, refreshBtn);

  const statusEl = document.createElement("p");
  statusEl.setAttribute("class", "nx-hint");
  statusEl.setAttribute("aria-live", "polite");
  statusEl.textContent = vocab("evidence.inventory.empty", "No systems loaded.");

  const table = document.createElement("table");
  table.setAttribute("class", "nx-table");
  const thead = document.createElement("thead");
  const headRow = document.createElement("tr");
  for (const heading of ["System (Version)", "Role", "Art. 6(3) Tier", "Stack", "Deploy"]) {
    const th = document.createElement("th");
    th.setAttribute("scope", "col");
    th.textContent = heading;
    headRow.append(th);
  }
  thead.append(headRow);
  const tbody = document.createElement("tbody");
  table.append(thead, tbody);

  root.append(controls, statusEl, table);
  container.append(root);

  const load = async () => {
    if (typeof api.gwRequest !== "function") {
      statusEl.textContent = vocab("evidence.offline", "Gateway API unavailable.");
      return;
    }
    const tier = filterSelect.value;
    const query = tier ? `?risk_tier=${encodeURIComponent(tier)}` : "";
    statusEl.textContent = vocab("evidence.loading", "Loading...");
    const resp = await api.gwRequest(`/v1/evidence/systems${query}`);
    renderSystems(tbody, statusEl, resp, vocab);
  };

  const onRefresh = () => void load();
  refreshBtn.addEventListener("click", onRefresh);
  filterSelect.addEventListener("change", onRefresh);

  return {
    elements: { filterSelect, refreshBtn, statusEl, tbody },
    load,
    destroy() {
      refreshBtn.removeEventListener("click", onRefresh);
      filterSelect.removeEventListener("change", onRefresh);
      clear(container);
    },
  };
}
