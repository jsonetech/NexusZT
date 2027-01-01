// AI-Infra-Guard widget: vanilla-JS view over /api/ai-guard/rules and
// /api/ai-guard/scan. Uses textContent exclusively (zero innerHTML) for XSS safety.

const RULES_ENDPOINT = "/api/ai-guard/rules";
const SCAN_ENDPOINT = "/api/ai-guard/scan";

function clearChildren(node) {
  if (typeof node.replaceChildren === "function") {
    node.replaceChildren();
    return;
  }
  while (node.firstChild) {
    node.removeChild(node.firstChild);
  }
}

function makeEl(doc, tag, className, text) {
  const el = doc.createElement(tag);
  if (className) el.className = className;
  if (typeof text === "string") el.textContent = text;
  return el;
}

/** Renders AI-Infra-Guard rule inventory or scan findings safely. */
export function renderAiGuardState(container, state) {
  const doc = container.ownerDocument;
  clearChildren(container);

  if (state.status === "loading") {
    container.appendChild(makeEl(doc, "p", "artex-state artex-loading", "Loading AI-Infra-Guard rules..."));
    return;
  }

  if (state.status === "error") {
    container.appendChild(
      makeEl(doc, "p", "artex-state artex-error", `Error: ${state.message || "request failed"}`)
    );
    return;
  }

  const summary = makeEl(
    doc,
    "p",
    "mono",
    `Rules loaded: ${state.fingerprintCount ?? 0} fingerprints, ${state.vulnCount ?? 0} vulns`
  );
  container.appendChild(summary);

  const findings = Array.isArray(state.findings) ? state.findings : [];
  if (state.services && Array.isArray(state.services) && state.services.length > 0) {
    const svcList = makeEl(doc, "p", "", `Detected: ${state.services.map((s) => s.version ? `${s.name} ${s.version}` : s.name).join(", ")}`);
    container.appendChild(svcList);
  }

  if (findings.length === 0) {
    container.appendChild(makeEl(doc, "p", "artex-state artex-empty", state.scanned ? "No matching vulnerabilities." : "Submit an HTTP snapshot to scan."));
    return;
  }

  const table = makeEl(doc, "table", "artex-tasks-table");
  const thead = makeEl(doc, "thead");
  const headRow = makeEl(doc, "tr");
  for (const label of ["ID", "Product", "Severity", "Version"]) {
    headRow.appendChild(makeEl(doc, "th", "", label));
  }
  thead.appendChild(headRow);
  table.appendChild(thead);

  const tbody = makeEl(doc, "tbody");
  for (const f of findings) {
    const tr = makeEl(doc, "tr");
    tr.appendChild(makeEl(doc, "td", "mono", String(f.vuln_id ?? "")));
    tr.appendChild(makeEl(doc, "td", "", String(f.product ?? "")));
    tr.appendChild(makeEl(doc, "td", "artex-badge", String(f.severity ?? "UNKNOWN")));
    tr.appendChild(makeEl(doc, "td", "mono", String(f.detected_version ?? "--")));
    tbody.appendChild(tr);
  }
  table.appendChild(tbody);
  container.appendChild(table);
}

/** Loads the rule inventory via `api.gwRequest` and updates `listEl`. */
export async function refreshAiGuardRules(listEl, api = {}) {
  renderAiGuardState(listEl, { status: "loading" });
  const gwRequest = api.gwRequest ?? ((path, opts) => fetch(path, opts).then(async (r) => ({
    ok: r.ok,
    status: r.status,
    json: r.headers.get("content-type")?.includes("application/json") ? await r.json() : null,
    text: r.ok ? "" : await r.text(),
  })));
  try {
    const res = await gwRequest(RULES_ENDPOINT, { method: "GET" });
    if (!res.ok) {
      renderAiGuardState(listEl, { status: "error", message: res.text || `HTTP ${res.status}` });
      return;
    }
    const data = res.json || {};
    renderAiGuardState(listEl, {
      status: "data",
      fingerprintCount: data.fingerprintCount ?? 0,
      vulnCount: data.vulnCount ?? 0,
      findings: [],
      scanned: false,
    });
  } catch (err) {
    renderAiGuardState(listEl, { status: "error", message: err?.message || String(err) });
  }
}

/** Mounts the AI-Infra-Guard widget into `container`. */
export function mount(container, ctx = {}) {
  const doc = container.ownerDocument;
  clearChildren(container);

  const root = makeEl(doc, "div", "ai-guard-widget");
  const listEl = makeEl(doc, "div", "ai-guard-body");
  const refreshBtn = makeEl(doc, "button", "btn btn-sm", "Refresh Rules");
  refreshBtn.type = "button";
  refreshBtn.addEventListener("click", () => {
    void refreshAiGuardRules(listEl, ctx);
  });

  const scanBtn = makeEl(doc, "button", "btn btn-sm", "Sample Scan");
  scanBtn.type = "button";
  scanBtn.addEventListener("click", async () => {
    const gwRequest = ctx.gwRequest ?? ((path, opts) => fetch(path, opts).then(async (r) => ({
      ok: r.ok,
      status: r.status,
      json: r.headers.get("content-type")?.includes("application/json") ? await r.json() : null,
      text: r.ok ? "" : await r.text(),
    })));
    try {
      const res = await gwRequest(SCAN_ENDPOINT, {
        method: "POST",
        body: JSON.stringify({
          snapshots: [{ path: "/api/version", status: 200, headers: {}, body: '{"version":"0.5.7"}' }],
        }),
      });
      if (!res.ok) {
        renderAiGuardState(listEl, { status: "error", message: res.text || `HTTP ${res.status}` });
        return;
      }
      const data = res.json || {};
      renderAiGuardState(listEl, {
        status: "data",
        services: data.services || [],
        findings: data.findings || [],
        scanned: true,
      });
    } catch (err) {
      renderAiGuardState(listEl, { status: "error", message: err?.message || String(err) });
    }
  });

  const toolbar = makeEl(doc, "div", "artex-toolbar");
  toolbar.appendChild(refreshBtn);
  toolbar.appendChild(scanBtn);
  root.appendChild(toolbar);
  root.appendChild(listEl);
  container.appendChild(root);

  void refreshAiGuardRules(listEl, ctx);
  return {
    refresh: () => refreshAiGuardRules(listEl, ctx),
    destroy: () => {
      clearChildren(container);
    },
  };
}
