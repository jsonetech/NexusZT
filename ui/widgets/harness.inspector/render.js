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
    ["boot_status", "Boot Status"],
    ["account_status", "Account Status"],
    ["typert_status", "Typert RPC Status"],
    ["otel_status", "OTel Telemetry Status"],
    ["lsp_providers", "LSP Providers"],
    ["forge_providers", "Forge Providers"],
    ["im_status", "IM Receipts Status"],
    ["liveshare_policy", "Liveshare Policy"],
    ["terminal_sessions", "Terminal Sessions"],
    ["web_providers", "Web Providers"],
    ["web_client_read_state", "Web Client Read State"],
    ["claude_code_mods", "Claude Code Mods"],
    ["browser_use_status", "Browser Use Slot"],
    ["computer_use_status", "Computer Use Slot"],
    ["office_kit_status", "Office Kit Status"],
    ["shared_texture_status", "Shared Texture Claims"],
    ["voice_input_providers", "Voice Input Providers"],
    ["ssh_validate", "POST: SSH Config Validate"],
    ["ptc_resolve", "POST: PTC Run Resolve"],
    ["web_server_validate_host", "POST: Web Server Validate Host"],
    ["read_aloud_plan", "POST: Read Aloud Plan"],
    ["translation_resolve", "POST: Translation Resolve"],
    ["adapter_speech_status", "Adapter: Speech Status"],
    ["adapter_ssh_probe", "POST: Adapter SSH Probe"],
    ["adapter_lsp_probe", "POST: Adapter LSP Probe"],
    ["adapter_otel_export", "POST: Adapter OTel Export"],
    ["adapter_speech_tts", "POST: Adapter Speech TTS"],
    ["adapter_web_fetch", "POST: Adapter Web Fetch"],
  ];
  for (const [val, label] of sections) {
    const opt = makeEl(doc, "option", "", label);
    opt.value = val;
    sectionSelect.appendChild(opt);
  }

  const refreshBtn = makeEl(doc, "button", "kk-bevel-btn kk-bevel-btn--cobalt nx-btn-sm", "Inspect");
  refreshBtn.type = "button";
  const payloadBox = makeEl(doc, "textarea", "nx-harness-search");
  payloadBox.rows = 4;
  payloadBox.setAttribute("aria-label", "JSON payload for POST actions");
  payloadBox.style.display = "none";
  payloadBox.style.width = "100%";
  payloadBox.style.marginTop = "0.5rem";
  const output = makeEl(doc, "pre", "nx-code mono", "Click Inspect to query Harness Core.");
  output.style.maxHeight = "22rem";
  output.style.overflow = "auto";
  output.style.margin = "0.5rem 0 0 0";

  controls.appendChild(sessionInput);
  controls.appendChild(sectionSelect);
  controls.appendChild(refreshBtn);
  root.appendChild(controls);
  root.appendChild(payloadBox);
  root.appendChild(output);
  container.appendChild(root);

  let destroyed = false;

  const postActions = {
    ssh_validate: {
      path: "/api/harness/ssh/validate",
      sample: {
        host: "example.internal",
        launch: { kind: "executable" },
        helper: "/usr/local/bin/dsh-helper",
        helper_hash: "0000000000000000000000000000000000000000000000000000000000000000",
        workspace: "/work",
      },
    },
    ptc_resolve: {
      path: "/api/harness/ptc/resolve",
      sample: { program: "return 1;", bindings: ["tools"] },
    },
    web_server_validate_host: {
      path: "/api/harness/web-server/validate-host",
      sample: { host: "127.0.0.1" },
    },
    read_aloud_plan: {
      path: "/api/harness/read-aloud/plan",
      sample: { text: "Hello world. Second sentence.", max_chars: 20 },
    },
    translation_resolve: {
      path: "/api/harness/translation/resolve",
      sample: { text: "hola", target_language: "en" },
    },
    adapter_ssh_probe: {
      path: "/api/harness/adapters/ssh/probe",
      sample: {
        host: "example.internal",
        launch: { kind: "executable" },
        helper: "/usr/local/bin/dsh-helper",
        helper_hash: "0000000000000000000000000000000000000000000000000000000000000000",
        workspace: "/work",
      },
    },
    adapter_lsp_probe: {
      path: "/api/harness/adapters/lsp/probe",
      sample: { command: "rust-analyzer", args: [], timeout_ms: 5000 },
    },
    adapter_otel_export: {
      path: "/api/harness/adapters/otel/export",
      sample: { endpoint: "http://127.0.0.1:4318/v1/logs", payloads: [{ body: "ping" }] },
    },
    adapter_speech_tts: {
      path: "/api/harness/adapters/speech/tts",
      sample: { text: "NexusZT online", voice: "alloy", model: "tts-1" },
    },
    adapter_web_fetch: {
      path: "/api/harness/adapters/web/fetch",
      sample: { url: "https://example.com/", max_bytes: 16384, timeout_ms: 5000 },
    },
  };

  function syncPayloadBox() {
    const action = postActions[sectionSelect.value];
    if (action) {
      payloadBox.style.display = "block";
      payloadBox.value = JSON.stringify(action.sample, null, 2);
      refreshBtn.textContent = "Run POST";
    } else {
      payloadBox.style.display = "none";
      refreshBtn.textContent = "Inspect";
    }
  }

  async function req(path, opts) {
    if (typeof ctx.gwRequest === "function") {
      return ctx.gwRequest(path, opts);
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
      boot_status: "/api/harness/boot/status",
      account_status: "/api/harness/account/status",
      typert_status: "/api/harness/typert/status",
      otel_status: "/api/harness/otel/status",
      lsp_providers: "/api/harness/lsp/providers",
      forge_providers: "/api/harness/forge/providers",
      im_status: "/api/harness/im/status",
      liveshare_policy: "/api/harness/liveshare/policy",
      terminal_sessions: "/api/harness/terminal/sessions",
      web_providers: "/api/harness/web/providers",
      web_client_read_state: "/api/harness/web-client/read-state",
      claude_code_mods: "/api/harness/claude-code-mods",
      browser_use_status: "/api/harness/browser-use/status",
      computer_use_status: "/api/harness/computer-use/status",
      office_kit_status: "/api/harness/office-kit/status",
      shared_texture_status: "/api/harness/shared-texture/status",
      voice_input_providers: "/api/harness/voice-input/providers",
      adapter_speech_status: "/api/harness/adapters/speech/status",
    };

    try {
      const action = postActions[kind];
      if (action) {
        let body;
        try {
          body = JSON.parse(payloadBox.value || "{}");
        } catch (parseErr) {
          output.textContent = `Invalid JSON: ${parseErr?.message || String(parseErr)}`;
          return;
        }
        const res = await req(action.path, { method: "POST", body });
        if (destroyed) return;
        output.textContent = res.ok
          ? JSON.stringify(res.json, null, 2)
          : `Error: HTTP ${res.status}\n${res.text || ""}`;
      } else if (kind === "all") {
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
  sectionSelect.addEventListener("change", () => {
    syncPayloadBox();
    if (!postActions[sectionSelect.value]) refresh();
  });

  return {
    refresh,
    destroy: () => {
      destroyed = true;
      container.replaceChildren();
    },
  };
}
