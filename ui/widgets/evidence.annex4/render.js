// Evidence Plane widget: Annex IV 2(f) Change Envelopes, 2(g) Test Reports,
// substantial-modification drift alert, and one-click Evidence Pack export.

const DEFAULT_VOCAB = (key, fallback) => fallback ?? key;

function clear(node) {
  if (typeof node.replaceChildren === "function") {
    node.replaceChildren();
    return;
  }
  while (node.firstChild) node.removeChild(node.firstChild);
}

export function mount(container, ctx = {}) {
  const document = container.ownerDocument;
  const vocab = ctx.vocab ?? DEFAULT_VOCAB;
  const api = ctx.api ?? {};

  const root = document.createElement("section");
  root.className = "nx-evidence-annex4";

  const row = document.createElement("div");
  row.className = "actions-row";

  const sysLabel = document.createElement("label");
  sysLabel.setAttribute("for", "ev-a4-system");
  sysLabel.textContent = vocab("evidence.annex4.system", "System ID");

  const sysInput = document.createElement("input");
  sysInput.setAttribute("type", "text");
  sysInput.setAttribute("id", "ev-a4-system");
  sysInput.setAttribute("class", "neo-well-input");
  sysInput.setAttribute("placeholder", "sys-credit-01");

  const loadBtn = document.createElement("button");
  loadBtn.setAttribute("type", "button");
  loadBtn.setAttribute("id", "ev-a4-load");
  loadBtn.setAttribute("class", "kk-bevel-btn kk-bevel-btn--obsidian");
  loadBtn.textContent = vocab("evidence.annex4.load", "Load 2(f) / 2(g)");

  const exportBtn = document.createElement("button");
  exportBtn.setAttribute("type", "button");
  exportBtn.setAttribute("id", "ev-a4-export");
  exportBtn.setAttribute("class", "kk-bevel-btn kk-bevel-btn--cobalt");
  exportBtn.textContent = vocab("evidence.annex4.export", "Export Evidence Pack");

  row.append(sysLabel, sysInput, loadBtn, exportBtn);

  const driftBanner = document.createElement("p");
  driftBanner.setAttribute("class", "nx-hint");
  driftBanner.setAttribute("role", "status");
  driftBanner.setAttribute("aria-live", "polite");
  driftBanner.textContent = vocab("evidence.annex4.idle", "Load Annex IV records or export a pack.");

  const envelopesList = document.createElement("ul");
  envelopesList.setAttribute("class", "nx-list");
  envelopesList.setAttribute("aria-label", "Annex IV 2(f) change envelopes");

  const reportsList = document.createElement("ul");
  reportsList.setAttribute("class", "nx-list");
  reportsList.setAttribute("aria-label", "Annex IV 2(g) test reports");

  const exportPre = document.createElement("pre");
  exportPre.setAttribute("class", "code-box neo-well-input");
  exportPre.textContent = "No evidence pack exported yet.";

  root.append(row, driftBanner, envelopesList, reportsList, exportPre);
  container.append(root);

  const onLoad = async () => {
    if (typeof api.gwRequest !== "function") {
      driftBanner.textContent = vocab("evidence.offline", "Gateway API unavailable.");
      return;
    }
    const sysId = (sysInput.value ?? "").trim();
    const query = sysId ? `?system_id=${encodeURIComponent(sysId)}` : "";
    driftBanner.textContent = vocab("evidence.loading", "Loading...");
    const [envResp, testResp] = await Promise.all([
      api.gwRequest(`/v1/evidence/changes${query}`),
      api.gwRequest(`/v1/evidence/tests${query}`),
    ]);
    clear(envelopesList);
    clear(reportsList);

    const envs = envResp.ok && Array.isArray(envResp.json?.envelopes) ? envResp.json.envelopes : [];
    for (const env of envs) {
      const li = document.createElement("li");
      const p = env.payload ?? {};
      li.textContent = `2(f) ${p.envelopeId ?? "--"} · baseline ${p.baselineMetricBps ?? "--"} bps ± ${p.allowedMetricDeltaBps ?? "--"} bps`;
      envelopesList.append(li);
    }

    const reps = testResp.ok && Array.isArray(testResp.json?.reports) ? testResp.json.reports : [];
    let outOfEnvelope = 0;
    for (const rep of reps) {
      const li = document.createElement("li");
      const p = rep.payload ?? {};
      const status =
        p.withinEnvelope === false
          ? "OUT OF ENVELOPE"
          : p.withinEnvelope === true
            ? "within envelope"
            : "no envelope";
      if (p.withinEnvelope === false) outOfEnvelope += 1;
      li.textContent = `2(g) ${p.suiteId ?? "--"} · ${status} · signer ${p.responsiblePerson ?? "--"}`;
      reportsList.append(li);
    }

    if (outOfEnvelope > 0) {
      driftBanner.textContent = `Substantial modification review required (Art. 3(23) / Art. 43(4)): ${outOfEnvelope} out-of-envelope report(s).`;
    } else {
      driftBanner.textContent = `${envs.length} change envelope(s), ${reps.length} test report(s). All checked reports within envelope.`;
    }
  };

  const onExport = async () => {
    const sysId = (sysInput.value ?? "").trim();
    if (!sysId) {
      driftBanner.textContent = "Enter a system ID before exporting an evidence pack.";
      return;
    }
    if (typeof api.gwRequest !== "function") {
      driftBanner.textContent = vocab("evidence.offline", "Gateway API unavailable.");
      return;
    }
    const resp = await api.gwRequest(`/v1/evidence/export/${encodeURIComponent(sysId)}`, {
      method: "POST",
    });
    if (!resp.ok) {
      driftBanner.textContent = `Export failed (HTTP ${resp.status}): ${resp.text}`;
      return;
    }
    exportPre.textContent = JSON.stringify(resp.json?.manifest ?? resp.json, null, 2);
    driftBanner.textContent = `Evidence pack exported with RetentionSeal for ${sysId}.`;
  };

  loadBtn.addEventListener("click", onLoad);
  exportBtn.addEventListener("click", onExport);

  return {
    elements: { sysInput, loadBtn, exportBtn, driftBanner, envelopesList, reportsList, exportPre },
    destroy() {
      loadBtn.removeEventListener("click", onLoad);
      exportBtn.removeEventListener("click", onExport);
      clear(container);
    },
  };
}
