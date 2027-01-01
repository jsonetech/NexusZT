// Dedicated Harness Core Inspector widget (strictly textContent-only, zero innerHTML).
// Inspects manifest, goal, plan, schedules, subagents, presets, guards, deliverables,
// interactions, feedback, attachments, and session search from `/api/harness/*`.

const DEFAULT_SESSION = "00000000-0000-0000-0000-000000000000";

function makeEl(doc, tag, className, text) {
  const el = doc.createElement(tag);
  if (className) el.className = className;
  if (typeof text === "string") el.textContent = text;
  return el;
}

export function mount(container, ctx = {}) {
  const doc = container.ownerDocument;
  container.replaceChildren();

  const root = makeEl(doc, "div", "nx-harness-inspector");
  const controls = makeEl(doc, "div", "nx-harness-toolbar");
  const sessionInput = makeEl(doc, "input", "nx-harness-search");
  sessionInput.type = "text";
  sessionInput.value = DEFAULT_SESSION;
  sessionInput.placeholder = "Session UUID";
  sessionInput.setAttribute("aria-label", "Harness session UUID");

  const sectionSelect = makeEl(doc, "select", "nx-harness-secondary-select");
  sectionSelect.setAttribute("aria-label", "Harness section");
  const sections = [
    ["all", "All Overview"],
    ["manifest", "Manifest (Plugins/Slots)"],
    ["goal", "Goal"],
    ["plan", "Plan"],
    ["schedules", "Schedules"],
    ["subagents", "Subagents"],
    ["presets", "Presets"],
    ["guards", "Guards"],
    ["deliverables", "Deliverables"],
    ["interactions", "Interactions"],
    ["feedback", "Feedback"],
    ["attachments", "Attachments"],
    ["identity", "Identity"],
    ["settings", "Settings"],
    ["jobs", "Jobs"],
    ["storage", "Storage Changes"],
    ["subprocess", "Subprocess Policy"],
    ["auth_sources", "Auth Sources"],
    ["approval", "Approval Policy"],
    ["tokens", "Token Meter"],
    ["mcp", "MCP Servers"],
    ["prompt", "System Prompt"],
    ["tools", "Tool Schemas"],
    ["sandbox", "Sandbox Policy"],
    ["permissions", "Permission Presets"],
    ["title", "Session Title"],
    ["worktree", "Worktree State"],
    ["cwd", "Working Directory"],
    ["references", "Session References"],
    ["todos", "Todos"],
    ["exec_hosts", "Execution Hosts"],
    ["questions", "User Questions"],
    ["projections", "Session Projections"],
    ["query_events", "Query Events"],
    ["telemetry_ledger", "Telemetry Ledger"],
    ["scopes", "Scope Layers"],
    ["sidebar_tabs", "Sidebar Tabs"],
    ["boot_graph", "Client Boot Graph"],
    ["resources", "Client Resources"],
    ["extensions", "Dynamic Extensions"],
  ];
  for (const [val, label] of sections) {
    const opt = makeEl(doc, "option", "", label);
    opt.value = val;
    sectionSelect.appendChild(opt);
  }

  const refreshBtn = makeEl(doc, "button", "kk-bevel-btn kk-bevel-btn--cobalt nx-btn-sm", "Inspect");
  refreshBtn.type = "button";
  const output = makeEl(doc, "pre", "nx-code mono", "Click Inspect to query Harness Core.");
  output.style.maxHeight = "22rem";
  output.style.overflow = "auto";
  output.style.margin = "0.5rem 0 0 0";

  controls.appendChild(sessionInput);
  controls.appendChild(sectionSelect);
  controls.appendChild(refreshBtn);
  root.appendChild(controls);
  root.appendChild(output);
  container.appendChild(root);

  let destroyed = false;

  async function req(path) {
    if (typeof ctx.gwRequest === "function") {
      return ctx.gwRequest(path);
    }
    return { status: 0, ok: false, json: null, text: "gwRequest unavailable" };
  }

  async function refresh() {
    if (destroyed) return;
    const sid = encodeURIComponent(sessionInput.value.trim() || DEFAULT_SESSION);
    const kind = sectionSelect.value;
    output.textContent = "Loading Harness Core snapshot...";

    const endpoints = {
      manifest: "/api/harness/manifest",
      goal: `/api/harness/sessions/${sid}/goal`,
      plan: `/api/harness/sessions/${sid}/plan`,
      schedules: "/api/harness/schedules",
      subagents: "/api/harness/subagents",
      presets: "/api/harness/presets",
      guards: "/api/harness/guards",
      deliverables: `/api/harness/sessions/${sid}/deliverables`,
      interactions: "/api/harness/interactions",
      feedback: "/api/harness/feedback",
      attachments: "/api/harness/attachments",
      identity: "/api/harness/identity",
      settings: "/api/harness/settings",
      jobs: `/api/harness/sessions/${sid}/jobs`,
      storage: "/api/harness/storage/changes",
      subprocess: "/api/harness/subprocess/policy",
      auth_sources: "/api/harness/auth/sources",
      approval: `/api/harness/sessions/${sid}/approval`,
      tokens: `/api/harness/sessions/${sid}/tokens`,
      mcp: "/api/harness/mcp/servers",
      prompt: "/api/harness/prompt/assembly",
      tools: "/api/harness/tools",
      sandbox: "/api/harness/sandbox/policy",
      permissions: `/api/harness/sessions/${sid}/permissions`,
      title: `/api/harness/sessions/${sid}/title`,
      worktree: `/api/harness/sessions/${sid}/worktree`,
      cwd: `/api/harness/sessions/${sid}/cwd`,
      references: `/api/harness/sessions/${sid}/references`,
      todos: `/api/harness/sessions/${sid}/todos`,
      exec_hosts: "/api/harness/exec-hosts",
      questions: `/api/harness/sessions/${sid}/questions`,
      projections: `/api/harness/sessions/${sid}/projections`,
      query_events: `/api/harness/sessions/${sid}/query/events`,
      telemetry_ledger: `/api/harness/sessions/${sid}/telemetry/ledger`,
      scopes: "/api/harness/scopes",
      sidebar_tabs: "/api/harness/sidebar/tabs",
      boot_graph: "/api/harness/client/boot-graph",
      resources: "/api/harness/client/resources",
      extensions: "/api/harness/extensions",
    };

    try {
      if (kind === "all") {
        const keys = Object.keys(endpoints);
        const results = await Promise.all(keys.map((k) => req(endpoints[k])));
        if (destroyed) return;
        const summary = {};
        keys.forEach((k, i) => {
          const r = results[i];
          summary[k] = r.ok ? r.json : { error: `HTTP ${r.status}` };
        });
        output.textContent = JSON.stringify(summary, null, 2);
      } else {
        const res = await req(endpoints[kind]);
        if (destroyed) return;
        output.textContent = res.ok
          ? JSON.stringify(res.json, null, 2)
          : `Error: HTTP ${res.status}`;
      }
    } catch (err) {
      if (!destroyed) output.textContent = `Error: ${err?.message || String(err)}`;
    }
  }

  refreshBtn.addEventListener("click", refresh);
  sectionSelect.addEventListener("change", refresh);

  return {
    refresh,
    destroy: () => {
      destroyed = true;
      container.replaceChildren();
    },
  };
}
