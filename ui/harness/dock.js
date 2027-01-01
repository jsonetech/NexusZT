// Thin vanilla-JS Dock renderer mirroring `nexus-harness-core::dock`.
// Zero innerHTML, zero drag churn; dispatches discrete tab select/open/close/undo/redo.

function makeEl(doc, tag, className, text) {
  const el = doc.createElement(tag);
  if (className) el.className = className;
  if (typeof text === "string") el.textContent = text;
  return el;
}

export const ALL_OPS_WIDGETS = [
  { id: "agent.chat", label: "Agent Chat", group: "command" },
  { id: "system.terminal", label: "Terminal", group: "command" },
  { id: "aiguard.scan", label: "AI-Infra-Guard", group: "scanners" },
  { id: "scope.scans", label: "ScopeSentry", group: "scanners" },
  { id: "artex.tasks", label: "ARTEX Tasks", group: "artex" },
  { id: "artex.goals", label: "ARTEX Goals", group: "artex" },
  { id: "artex.findings", label: "ARTEX Findings", group: "artex" },
  { id: "artex.traffic", label: "ARTEX Traffic", group: "artex" },
  { id: "artex.assets", label: "ARTEX Assets", group: "artex" },
  { id: "artex.capabilities", label: "ARTEX Capabilities", group: "artex" },
  { id: "artex.intercept", label: "ARTEX Intercept", group: "artex" },
  { id: "artex.lessons", label: "ARTEX Lessons", group: "artex" },
];

/**
 * Mount the unified Operations Dock workbench into `host`, wiring all platform
 * widgets through `slotRuntime` and persisting optional ops via `api.applyLayoutOp`.
 */
export function mountOperationsDock(host, slotRuntime, ctx = {}) {
  const doc = host.ownerDocument;
  host.replaceChildren();

  let activeId = "agent.chat";
  let activeGroup = "all";
  let filterText = "";
  const history = ["agent.chat"];
  let historyIdx = 0;

  const shell = makeEl(doc, "div", "nx-harness-dock");
  const toolbar = makeEl(doc, "div", "nx-harness-toolbar");
  const searchInput = makeEl(doc, "input", "nx-harness-search");
  searchInput.type = "search";
  searchInput.placeholder = "Filter Operations widgets...";
  searchInput.setAttribute("aria-label", "Filter Operations widgets");
  const undoBtn = makeEl(doc, "button", "kk-bevel-btn kk-bevel-btn--obsidian nx-btn-sm", "Undo");
  undoBtn.type = "button";
  const redoBtn = makeEl(doc, "button", "kk-bevel-btn kk-bevel-btn--obsidian nx-btn-sm", "Redo");
  redoBtn.type = "button";
  const paletteBtn = makeEl(doc, "button", "kk-bevel-btn kk-bevel-btn--cobalt nx-btn-sm", "Palette (Ctrl+K)");
  paletteBtn.type = "button";
  toolbar.appendChild(searchInput);
  toolbar.appendChild(undoBtn);
  toolbar.appendChild(redoBtn);
  toolbar.appendChild(paletteBtn);

  const filterBar = makeEl(doc, "div", "nx-harness-filters");
  const tabStrip = makeEl(doc, "div", "nx-harness-tabs");
  tabStrip.setAttribute("role", "tablist");
  tabStrip.setAttribute("aria-label", "Operations widgets");

  const body = makeEl(doc, "div", "nx-harness-body");
  body.setAttribute("role", "tabpanel");

  const footer = makeEl(doc, "p", "mono nx-harness-status", "Harness Core: ready (12 Operations widgets wired)");

  const groups = [
    { id: "all", label: "All (12)" },
    { id: "command", label: "Command & Shell" },
    { id: "scanners", label: "Scanners" },
    { id: "artex", label: "ARTEX (8)" },
  ];

  function selectWidget(widgetId, pushHistory = true) {
    activeId = widgetId;
    if (pushHistory && history[historyIdx] !== widgetId) {
      history.splice(historyIdx + 1);
      history.push(widgetId);
      historyIdx = history.length - 1;
    }
    undoBtn.disabled = historyIdx <= 0;
    redoBtn.disabled = historyIdx >= history.length - 1;
    renderTabs();
    mountActive();
  }

  function renderTabs() {
    tabStrip.replaceChildren();
    const q = filterText.trim().toLowerCase();
    const visible = ALL_OPS_WIDGETS.filter((w) => {
      if (activeGroup !== "all" && w.group !== activeGroup) return false;
      if (q && !w.label.toLowerCase().includes(q) && !w.id.toLowerCase().includes(q)) return false;
      return true;
    });
    if (visible.length > 0 && !visible.some((w) => w.id === activeId)) {
      activeId = visible[0].id;
    }
    for (const w of visible) {
      const cls = w.id === activeId
        ? "kk-bevel-btn kk-bevel-btn--cobalt nx-btn-sm nx-harness-tab is-active"
        : "kk-bevel-btn kk-bevel-btn--obsidian nx-btn-sm nx-harness-tab";
      const btn = makeEl(doc, "button", cls, w.label);
      btn.type = "button";
      btn.dataset.opsWidget = w.id;
      btn.setAttribute("role", "tab");
      btn.setAttribute("aria-selected", w.id === activeId ? "true" : "false");
      btn.addEventListener("click", () => selectWidget(w.id, true));
      tabStrip.appendChild(btn);
    }
  }

  searchInput.addEventListener("input", () => {
    filterText = searchInput.value;
    renderTabs();
  });
  undoBtn.addEventListener("click", () => {
    if (historyIdx > 0) {
      historyIdx -= 1;
      selectWidget(history[historyIdx], false);
    }
  });
  redoBtn.addEventListener("click", () => {
    if (historyIdx < history.length - 1) {
      historyIdx += 1;
      selectWidget(history[historyIdx], false);
    }
  });
  paletteBtn.addEventListener("click", () => {
    if (typeof ctx.onOpenPalette === "function") ctx.onOpenPalette();
  });
  undoBtn.disabled = true;
  redoBtn.disabled = true;

  function mountActive() {
    const ok = slotRuntime.mountInto("ops.dock.active", activeId, body, ctx);
    footer.textContent = ok
      ? `Active slot: ops.dock.active -> ${activeId}`
      : `Missing renderer: ${activeId}`;
  }

  for (const g of groups) {
    const cls = g.id === activeGroup
      ? "kk-bevel-btn kk-bevel-btn--cobalt nx-btn-sm nx-harness-filter is-active"
      : "kk-bevel-btn kk-bevel-btn--obsidian nx-btn-sm nx-harness-filter";
    const btn = makeEl(doc, "button", cls, g.label);
    btn.type = "button";
    btn.addEventListener("click", () => {
      activeGroup = g.id;
      for (const child of filterBar.children) {
        child.classList.remove("is-active", "kk-bevel-btn--cobalt");
        child.classList.add("kk-bevel-btn--obsidian");
      }
      btn.classList.add("is-active", "kk-bevel-btn--cobalt");
      btn.classList.remove("kk-bevel-btn--obsidian");
      renderTabs();
      mountActive();
    });
    filterBar.appendChild(btn);
  }

  shell.appendChild(toolbar);
  shell.appendChild(filterBar);
  shell.appendChild(tabStrip);
  shell.appendChild(body);
  shell.appendChild(footer);
  host.appendChild(shell);

  renderTabs();
  mountActive();

  return {
    destroy: () => {
      slotRuntime.unmount("ops.dock.active");
      host.replaceChildren();
    },
  };
}
