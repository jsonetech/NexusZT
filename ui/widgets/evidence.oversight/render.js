// Evidence Plane widget: Art. 14 Human Oversight queue with two-step anti-anchoring.
// Recommendations stay hidden until the reviewer submits an independent note (/ack).

const DEFAULT_VOCAB = (key, fallback) => fallback ?? key;

function clear(node) {
  if (typeof node.replaceChildren === "function") {
    node.replaceChildren();
    return;
  }
  while (node.firstChild) node.removeChild(node.firstChild);
}

function formatTtl(expiresAtUnix, nowUnix) {
  if (typeof expiresAtUnix !== "number" || !Number.isFinite(expiresAtUnix)) return "--";
  const remaining = Math.max(0, Math.floor(expiresAtUnix - nowUnix));
  if (remaining === 0) return "Expired";
  const hours = Math.floor(remaining / 3600);
  const mins = Math.floor((remaining % 3600) / 60);
  return `${hours}h ${mins}m left`;
}

export function mount(container, ctx = {}) {
  const document = container.ownerDocument;
  const vocab = ctx.vocab ?? DEFAULT_VOCAB;
  const api = ctx.api ?? {};

  let selectedId = "";
  let ackedRecommendation = null;

  const root = document.createElement("section");
  root.className = "nx-evidence-oversight";

  const topRow = document.createElement("div");
  topRow.className = "actions-row";

  const refreshBtn = document.createElement("button");
  refreshBtn.setAttribute("type", "button");
  refreshBtn.setAttribute("id", "ev-ovs-refresh");
  refreshBtn.setAttribute("class", "kk-bevel-btn kk-bevel-btn--cobalt");
  refreshBtn.textContent = vocab("evidence.oversight.refresh", "Load Oversight Queue");

  const statusEl = document.createElement("p");
  statusEl.setAttribute("class", "nx-hint");
  statusEl.setAttribute("aria-live", "polite");
  statusEl.textContent = vocab("evidence.oversight.empty", "No oversight queue loaded.");

  topRow.append(refreshBtn);

  const list = document.createElement("ul");
  list.setAttribute("class", "nx-list");
  list.setAttribute("aria-label", "Pending human oversight interrupts");

  const panel = document.createElement("div");
  panel.setAttribute("class", "nx-panel");

  const selectedLabel = document.createElement("p");
  selectedLabel.setAttribute("class", "nx-data");
  selectedLabel.textContent = "Select an interrupt to begin independent review.";

  const noteLabel = document.createElement("label");
  noteLabel.setAttribute("for", "ev-ovs-note");
  noteLabel.textContent = vocab("evidence.oversight.note", "Step 1: Independent observation note");

  const noteInput = document.createElement("textarea");
  noteInput.setAttribute("id", "ev-ovs-note");
  noteInput.setAttribute("class", "neo-well-input");
  noteInput.setAttribute("rows", "2");
  noteInput.setAttribute("placeholder", "Record your independent assessment before seeing recommendations.");

  const ackBtn = document.createElement("button");
  ackBtn.setAttribute("type", "button");
  ackBtn.setAttribute("id", "ev-ovs-ack");
  ackBtn.setAttribute("class", "kk-bevel-btn kk-bevel-btn--obsidian");
  ackBtn.textContent = vocab("evidence.oversight.ack", "Acknowledge & Reveal Recommendation");

  const recBox = document.createElement("pre");
  recBox.setAttribute("class", "code-box neo-well-input");
  recBox.textContent = "Recommendation withheld until Step 1 acknowledgement (Art. 14(4)(b)).";

  const choiceLabel = document.createElement("label");
  choiceLabel.setAttribute("for", "ev-ovs-choice");
  choiceLabel.textContent = vocab("evidence.oversight.choice", "Step 2: Forced decision");

  const choiceSelect = document.createElement("select");
  choiceSelect.setAttribute("id", "ev-ovs-choice");
  choiceSelect.setAttribute("class", "neo-well-input");
  for (const [value, text] of [
    ["approve", "Approve"],
    ["reject", "Reject (rationale required)"],
    ["edit", "Edit / Override (rationale required)"],
    ["escalate", "Escalate"],
    ["cancel_expired", "Cancel expired interrupt"],
  ]) {
    const opt = document.createElement("option");
    opt.setAttribute("value", value);
    opt.textContent = text;
    choiceSelect.append(opt);
  }

  const rationaleLabel = document.createElement("label");
  rationaleLabel.setAttribute("for", "ev-ovs-rationale");
  rationaleLabel.textContent = vocab("evidence.oversight.rationale", "Justification (mandatory for reject/override)");

  const rationaleInput = document.createElement("textarea");
  rationaleInput.setAttribute("id", "ev-ovs-rationale");
  rationaleInput.setAttribute("class", "neo-well-input");
  rationaleInput.setAttribute("rows", "2");

  const decideBtn = document.createElement("button");
  decideBtn.setAttribute("type", "button");
  decideBtn.setAttribute("id", "ev-ovs-decide");
  decideBtn.setAttribute("class", "kk-bevel-btn kk-bevel-btn--cobalt");
  decideBtn.textContent = vocab("evidence.oversight.decide", "Seal Decision");

  panel.append(
    selectedLabel,
    noteLabel,
    noteInput,
    ackBtn,
    recBox,
    choiceLabel,
    choiceSelect,
    rationaleLabel,
    rationaleInput,
    decideBtn,
  );

  root.append(topRow, statusEl, list, panel);
  container.append(root);

  const selectHandlers = [];

  const clearItemHandlers = () => {
    while (selectHandlers.length > 0) {
      const { btn, fn } = selectHandlers.pop();
      btn.removeEventListener("click", fn);
    }
  };

  const renderQueue = (response) => {
    clearItemHandlers();
    clear(list);
    if (!response.ok || !response.json) {
      statusEl.textContent = `HTTP ${response.status}: ${response.text || "failed to load queue"}`;
      return;
    }
    const items = Array.isArray(response.json.items) ? response.json.items : [];
    const nowUnix = Date.now() / 1000;
    statusEl.textContent = `${items.length} interrupt(s) pending`;
    for (const item of items) {
      const li = document.createElement("li");
      const btn = document.createElement("button");
      btn.setAttribute("type", "button");
      btn.setAttribute("class", "kk-bevel-btn kk-bevel-btn--obsidian");
      const dual = item.requiresDualControl ? " · Dual control (Art. 14(5))" : "";
      const ttl = formatTtl(item.expiresAtUnix, nowUnix);
      btn.textContent = `${item.interruptId} · ${item.systemId ?? "--"} · ${ttl}${dual}`;
      const onSelect = () => {
        selectedId = item.interruptId ?? "";
        ackedRecommendation = null;
        selectedLabel.textContent = `Selected: ${selectedId} (${item.state ?? "pending"})${dual}`;
        recBox.textContent = "Recommendation withheld until Step 1 acknowledgement (Art. 14(4)(b)).";
      };
      btn.addEventListener("click", onSelect);
      selectHandlers.push({ btn, fn: onSelect });
      li.append(btn);
      list.append(li);
    }
  };

  const onRefresh = async () => {
    if (typeof api.gwRequest !== "function") {
      statusEl.textContent = vocab("evidence.offline", "Gateway API unavailable.");
      return;
    }
    statusEl.textContent = vocab("evidence.loading", "Loading...");
    const resp = await api.gwRequest("/v1/evidence/oversight/queue");
    renderQueue(resp);
  };

  const onAck = async () => {
    if (!selectedId) {
      statusEl.textContent = "Select an interrupt first.";
      return;
    }
    const note = (noteInput.value ?? "").trim();
    if (!note) {
      statusEl.textContent = "Enter an independent observation note before acknowledging.";
      return;
    }
    if (typeof api.gwRequest !== "function") {
      statusEl.textContent = vocab("evidence.offline", "Gateway API unavailable.");
      return;
    }
    const resp = await api.gwRequest(
      `/v1/evidence/oversight/${encodeURIComponent(selectedId)}/ack`,
      { method: "POST", body: JSON.stringify({ reviewerNote: note }) },
    );
    if (!resp.ok) {
      statusEl.textContent = `Ack failed (HTTP ${resp.status}): ${resp.text}`;
      return;
    }
    ackedRecommendation = resp.json?.recommendation ?? (
      resp.json?.policyVerdict || resp.json?.ruleId
        ? {
            policyVerdict: resp.json.policyVerdict,
            ruleId: resp.json.ruleId,
            agentRationale: resp.json.agentRationale,
          }
        : null
    );
    recBox.textContent = ackedRecommendation
      ? JSON.stringify(ackedRecommendation, null, 2)
      : "Acknowledged (no recommendation attached).";
    statusEl.textContent = `Acknowledged ${selectedId}. Recommendation revealed.`;
  };

  const onDecide = async () => {
    if (!selectedId) {
      statusEl.textContent = "Select an interrupt first.";
      return;
    }
    const mode = choiceSelect.value;
    const cancelExpired = mode === "cancel_expired";
    const justification = (rationaleInput.value ?? "").trim();
    if ((mode === "reject" || mode === "edit") && !justification) {
      statusEl.textContent = "Justification is mandatory when rejecting or overriding (Art. 14(4)(d)).";
      return;
    }
    if (typeof api.gwRequest !== "function") {
      statusEl.textContent = vocab("evidence.offline", "Gateway API unavailable.");
      return;
    }
    const choice = cancelExpired
      ? { Reject: { reason: justification || "expired interrupt cancelled" } }
      : mode === "approve"
        ? { Approve: { reason: justification || null } }
        : mode === "edit"
          ? { Edit: { feedback: justification } }
          : mode === "escalate"
            ? { Escalate: { to: "compliance-lead", reason: justification || "escalated for review" } }
            : { Reject: { reason: justification } };
    const resp = await api.gwRequest(
      `/v1/evidence/oversight/${encodeURIComponent(selectedId)}/decide`,
      { method: "POST", body: JSON.stringify({ choice, cancelExpired }) },
    );
    if (!resp.ok) {
      statusEl.textContent = `Decision failed (HTTP ${resp.status}): ${resp.text}`;
      return;
    }
    statusEl.textContent = `Sealed decision for ${selectedId}.`;
    ackedRecommendation = null;
    await onRefresh();
  };

  refreshBtn.addEventListener("click", onRefresh);
  ackBtn.addEventListener("click", onAck);
  decideBtn.addEventListener("click", onDecide);

  return {
    elements: { refreshBtn, ackBtn, decideBtn, noteInput, rationaleInput, choiceSelect, recBox, statusEl, list },
    destroy() {
      clearItemHandlers();
      refreshBtn.removeEventListener("click", onRefresh);
      ackBtn.removeEventListener("click", onAck);
      decideBtn.removeEventListener("click", onDecide);
      clear(container);
    },
  };
}
