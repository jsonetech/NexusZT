// S10 Integraciones (DESIGN.md §13): the integrations surface the gateway
// really has, as panels with their real actions and the five states of §11.11:
//
// - MCP endpoint (POST /v1/mcp): the JSON-RPC console of the tenant route -
//   initialize, tools/list and tools/call of the three gateway tools - with the
//   request snippet as the screen's visual focus (§13).
// - ACP Hub (GET/PUT /admin/acp-hub/*): the agents, the policy presets and
//   acp.json. These routes are the operator plane, so a tenant session gets no
//   permission and the panel says who holds it instead of pretending.
// - API access (GET /v1/tenant/keys, POST /v1/invitations): the tenant signing
//   key and the one-time invitation tokens. Both are Owner-only: the invitation
//   controls exist only for an Owner, and every other role is answered with
//   who can grant them.
//
// Profile tenants only: the legacy home (no profile) never mounts this screen,
// so its composition stays exactly as it was.
//
// Pure view: createElement and textContent only (no HTML strings), nx-*
// components, every label through the vocabulary.

import { copyText, element, hashElement } from "../widgets/history.table/view.js";

const DEFAULT_VOCAB = (key, fallback) => fallback ?? key;

/** The MCP tools the gateway serves (crates/nexus-gateway/src/routes/mcp.rs). */
export const MCP_TOOLS = Object.freeze([
  "nexus_arbitrate_toon",
  "nexus_list_acp_agents",
  "nexus_gateway_overview",
]);

/** The request snippet shown as the screen's visual focus (§13 S10). */
export const MCP_SNIPPET = '{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}';

/** The tenant roles an invitation may name (the closed set of the gateway). */
export const INVITE_ROLES = Object.freeze(["operator", "verifier", "auditor", "owner"]);

/**
 * The §11.11 state of one gateway answer: `{ state, code }` with `state` one of
 * `data`, `forbidden`, `error` or `offline`. A missing answer is offline: no
 * request could be made.
 */
export function callView(response) {
  if (!response) return { state: "offline", code: "" };
  if (!response.ok) {
    if (response.status === 403) return { state: "forbidden", code: "HTTP 403" };
    if (!response.status) return { state: "offline", code: "" };
    return { state: "error", code: `HTTP ${response.status}: ${response.text ?? ""}` };
  }
  return { state: "data", code: "" };
}

/** A `div.nx-state` of §11.11: only the parts the state really has. */
function stateBlock(document, state, { title, body, code, actions = [], skeletons = 0 } = {}) {
  const block = element(document, "div", "nx-state");
  block.dataset.state = state;
  // §15: polite for results; a state that keeps a retry is not an assertive alert.
  block.setAttribute("role", "status");
  if (title) block.append(element(document, "p", "nx-state__title", title));
  if (body) block.append(element(document, "p", "nx-state__body", body));
  if (code) block.append(hashElement(document, { shown: code, full: code }));
  for (let line = 0; line < skeletons; line += 1) block.append(element(document, "div", "nx-skeleton"));
  if (actions.length) {
    const row = element(document, "div", "nx-state__actions");
    for (const action of actions) row.append(action);
    block.append(row);
  }
  return block;
}

/**
 * Builds S10 into the element it returns. Options: `document`, `vocab`,
 * `profile`, `identity` (`{ role, tenantId, tenantName }`), `api` (`{
 * gwRequest, getTenantKeys, createInvitation }`) and `onNavigate(capability)`.
 *
 * Returns `{ element, refresh, setActive, panels, destroy }`; `setActive(true)`
 * shows the screen and loads the ACP Hub and the API access panels.
 */
export function createIntegrations(options = {}) {
  const document = options.document ?? globalThis.document;
  const vocab = options.vocab ?? DEFAULT_VOCAB;
  const api = options.api ?? {};
  const profile = options.profile ?? null;
  const identity = options.identity ?? null;
  const role = String(identity?.role ?? "").toLowerCase();
  const isOwner = role === "owner";
  const text = (key, fallback) => vocab(key, fallback);

  let destroyed = false;
  let hub = null;
  let lastMcp = null;
  let lastMcpRpc = null;
  let lastKey = null;
  let lastInvite = null;

  const root = element(document, "section", "nx-integrations");
  root.dataset.testid = "integrations-screen";
  root.dataset.role = role;
  root.hidden = true;
  root.setAttribute("aria-labelledby", "nx-integrations-title");

  // ------------------------------------------------------------- title row

  const head = element(document, "header", "nx-integrations__head");
  const heading = element(document, "div", "nx-integrations__heading");
  const title = element(document, "h1", "nx-integrations__title", text("integrations.title", "Integrations"));
  title.id = "nx-integrations-title";
  const context = element(
    document,
    "p",
    "nx-integrations__context",
    profile?.name ?? options.profileId ?? "",
  );
  heading.append(title, context);
  // §13 S10: the region's primary action. An invitation is the only key the
  // gateway lets a tenant create (the signing key is made by the first seal),
  // so it is the honest primary - and only an Owner may do it.
  const createAction = isOwner
    ? (() => {
        const action = element(document, "button", "nx-button", text("integrations.invite.create", "Create invitation"));
        action.type = "button";
        action.dataset.variant = "primary";
        action.dataset.action = "create-invitation";
        action.addEventListener("click", () => void createInvitation());
        return action;
      })()
    : null;
  head.append(heading);
  if (createAction) head.append(createAction);

  // ------------------------------------------------------------- MCP panel

  const mcp = buildMcpPanel();

  function buildMcpPanel() {
    const panel = element(document, "section", "nx-panel nx-integrations__panel");
    panel.dataset.testid = "integrations-mcp";
    const panelHead = element(document, "div", "nx-panel__head");
    panelHead.append(element(document, "h2", "nx-panel__title", text("integrations.mcp.title", "MCP endpoint")));
    const endpoint = element(document, "code", "nx-badge", "/v1/mcp");
    endpoint.dataset.testid = "mcp-endpoint";
    panelHead.append(endpoint);

    const body = element(document, "div", "nx-integrations__body");

    const snippetLabel = element(document, "p", "nx-field__help", text("integrations.mcp.snippet", "Request snippet"));
    const snippet = element(document, "pre", "nx-code", MCP_SNIPPET);
    snippet.dataset.testid = "mcp-snippet";

    const actions = element(document, "div", "nx-integrations__actions");
    const initialize = actionButton("mcp-initialize", text("integrations.mcp.initialize", "Initialize"), "secondary", () =>
      callMcp({ jsonrpc: "2.0", id: 1, method: "initialize", params: { protocolVersion: "2025-03-26", clientInfo: { name: "nexus-ui", version: "1.0.0" } } }),
    );
    const list = actionButton("mcp-list", text("integrations.mcp.list", "List tools"), "secondary", () =>
      callMcp({ jsonrpc: "2.0", id: 2, method: "tools/list", params: {} }),
    );
    actions.append(initialize, list);

    const callRow = element(document, "div", "nx-integrations__call");
    const toolField = element(document, "div", "nx-field");
    const toolLabel = element(document, "label", "nx-field__label", text("integrations.mcp.tool", "Tool"));
    toolLabel.setAttribute("for", "nx-mcp-tool");
    const toolBox = element(document, "div", "nx-field__box");
    const toolSelect = document.createElement("select");
    toolSelect.id = "nx-mcp-tool";
    toolSelect.dataset.action = "mcp-tool";
    for (const name of MCP_TOOLS) {
      const option = document.createElement("option");
      option.value = name;
      option.textContent = name;
      toolSelect.append(option);
    }
    toolBox.append(toolSelect);
    toolField.append(toolLabel, toolBox);

    const argsField = element(document, "div", "nx-field");
    const argsLabel = element(document, "label", "nx-field__label", text("integrations.mcp.arguments", "Arguments (JSON)"));
    argsLabel.setAttribute("for", "nx-mcp-args");
    const argsBox = element(document, "div", "nx-field__box");
    const argsInput = document.createElement("input");
    argsInput.type = "text";
    argsInput.id = "nx-mcp-args";
    argsInput.value = "{}";
    argsInput.dataset.action = "mcp-args";
    argsBox.append(argsInput);
    argsField.append(argsLabel, argsBox);

    const run = actionButton("mcp-call", text("integrations.mcp.call", "Run tool"), "primary", () => {
      let args;
      try {
        args = JSON.parse(argsInput.value || "{}");
      } catch {
        paintMcp({ state: "error", code: "INVALID_JSON" }, {
          title: text("integrations.mcp.invalid_args", "The arguments are not one JSON object."),
        });
        return;
      }
      void callMcp({ jsonrpc: "2.0", id: 3, method: "tools/call", params: { name: toolSelect.value, arguments: args } });
    });
    callRow.append(toolField, argsField, run);

    const answerHost = element(document, "div", "nx-integrations__answer");
    const stateHost = element(document, "div", "nx-state-host");

    body.append(snippetLabel, snippet, actions, callRow, stateHost, answerHost);
    panel.append(panelHead, body);
    return { root: panel, stateHost, answerHost };
  }

  // The first paint of the MCP panel: no call yet (the empty state).
  paintMcp({ state: "empty" });

  /** Paints the MCP answer host: the state block, and the last answer when kept. */
  function paintMcp(view, { title, keep = false } = {}) {
    if (destroyed) return;
    mcp.stateHost.replaceChildren();
    if (!keep) mcp.answerHost.replaceChildren();
    const state = view.state;
    if (state === "loading") {
      mcp.stateHost.append(
        stateBlock(document, "loading", {
          title: text("integrations.mcp.loading", "Calling the MCP endpoint..."),
          skeletons: 3,
        }),
      );
      return;
    }
    if (state === "empty") {
      mcp.stateHost.append(
        stateBlock(document, "empty", {
          title: text("integrations.mcp.empty", "No call yet"),
          body: text("integrations.mcp.empty_body", "Initialize the endpoint or list its tools: the answer appears here."),
          actions: [
            actionButton("mcp-list", text("integrations.mcp.list", "List tools"), "secondary", () =>
              callMcp({ jsonrpc: "2.0", id: 2, method: "tools/list", params: {} }),
            ),
          ],
        }),
      );
      return;
    }
    if (state === "forbidden") {
      mcp.stateHost.append(
        stateBlock(document, "forbidden", {
          title: text("integrations.mcp.forbidden", "No permission to call the MCP endpoint."),
          body: text("integrations.mcp.forbidden_body", "Ask an Owner for access: the MCP route is open to every role of this tenant."),
          code: view.code,
        }),
      );
      return;
    }
    if (state === "offline") {
      mcp.stateHost.append(
        stateBlock(document, "offline", {
          title: text("integrations.offline", "Offline"),
          body: text("integrations.offline_body", "The last answer stays visible; retry when the connection returns."),
          actions: [retryMcp()],
        }),
      );
      return;
    }
    mcp.stateHost.append(
      stateBlock(document, "error", {
        title: title ?? text("integrations.mcp.error", "The MCP call did not complete"),
        body: text("error.generic", "Not completed. Retry or copy the code"),
        code: view.code,
        actions: [retryMcp()],
      }),
    );
  }

  function retryMcp() {
    return actionButton("mcp-retry", text("integrations.retry", "Retry"), "secondary", () => {
      if (lastMcpRpc) void callMcp(lastMcpRpc);
    });
  }

  /** One real MCP request: the JSON-RPC answer becomes the panel's answer. */
  async function callMcp(rpc) {
    lastMcpRpc = rpc;
    // The last answer stays while the new call runs: a dropped connection must
    // not erase what the auditor already read (§11.11 offline).
    paintMcp({ state: "loading" }, { keep: Boolean(lastMcp) });
    const response = await callGateway("/v1/mcp", { method: "POST", body: JSON.stringify(rpc) });
    if (destroyed) return;
    const view = callView(response);
    if (view.state === "data") {
      lastMcp = response;
      const answer = element(
        document,
        "pre",
        "nx-code",
        response.json ? JSON.stringify(response.json, null, 2) : String(response.text ?? ""),
      );
      answer.dataset.testid = "mcp-answer";
      mcp.answerHost.replaceChildren(answer);
      mcp.stateHost.replaceChildren();
      return;
    }
    paintMcp(view, { keep: Boolean(lastMcp) });
  }

  // ------------------------------------------------------------- ACP Hub panel

  const hubPanel = buildHubPanel();

  function buildHubPanel() {
    const panel = element(document, "section", "nx-panel nx-integrations__panel");
    panel.dataset.testid = "integrations-acp-hub";
    const panelHead = element(document, "div", "nx-panel__head");
    panelHead.append(element(document, "h2", "nx-panel__title", text("integrations.acp.title", "ACP Hub")));
    panelHead.append(
      actionButton("hub-reload", text("integrations.acp.reload", "Reload"), "secondary", () => void loadHub()),
    );

    const body = element(document, "div", "nx-integrations__body");
    const agentsHost = element(document, "div", "nx-integrations__agents");
    const presetsHost = element(document, "div", "nx-integrations__presets");

    const config = element(document, "details", "nx-integrations__config");
    config.append(element(document, "summary", null, text("integrations.acp.config", "acp.json")));
    const configStatus = element(document, "p", "nx-field__help", "");
    configStatus.setAttribute("aria-live", "polite");
    const editor = document.createElement("textarea");
    editor.rows = 10;
    editor.className = "nx-code";
    editor.dataset.action = "hub-config-text";
    const configActions = element(document, "div", "nx-integrations__actions");
    configActions.append(
      actionButton("hub-config-load", text("integrations.acp.config_load", "Load config"), "secondary", () => void loadConfig()),
      actionButton("hub-config-save", text("integrations.acp.config_save", "Save config"), "primary", () => void saveConfig()),
    );
    config.append(configStatus, editor, configActions);

    const stateHost = element(document, "div", "nx-state-host");
    body.append(stateHost, agentsHost, presetsHost, config);
    panel.append(panelHead, body);
    return { root: panel, stateHost, agentsHost, presetsHost, editor, configStatus };
  }

  /** Loads the hub agents: the operator plane answers a tenant session with 403. */
  async function loadHub() {
    paintHubState("loading");
    const response = await callGateway("/admin/acp-hub/agents");
    if (destroyed) return;
    applyHub(response);
  }

  /** Applies one hub answer: the agents, the presets and the five states. */
  function applyHub(response) {
    const view = callView(response);
    if (view.state === "data") {
      hub = response.json ?? {};
      hubPanel.stateHost.replaceChildren();
      renderAgents();
      renderPresets();
      return;
    }
    if (view.state === "forbidden") {
      hubPanel.agentsHost.replaceChildren();
      hubPanel.presetsHost.replaceChildren();
      paintHubState("forbidden");
      return;
    }
    paintHubState(view.state, { code: view.code, keep: Boolean(hub) });
    if (hub) {
      renderAgents();
      renderPresets();
    }
  }

  function paintHubState(state, { code = "" } = {}) {
    const host = hubPanel.stateHost;
    host.replaceChildren();
    if (state === "loading") {
      host.append(
        stateBlock(document, "loading", {
          title: text("integrations.acp.loading", "Loading ACP Hub agents..."),
          skeletons: 3,
        }),
      );
    } else if (state === "forbidden") {
      host.append(
        stateBlock(document, "forbidden", {
          title: text("integrations.acp.forbidden", "Only the installation operator can manage the ACP Hub."),
          body: text(
            "integrations.acp.forbidden_body",
            "Ask the operator of this gateway for the installation token: a tenant role cannot reach this route.",
          ),
          code,
          actions: [actionButton("hub-reload", text("integrations.acp.reload", "Reload"), "secondary", () => void loadHub())],
        }),
      );
    } else if (state === "empty") {
      host.append(
        stateBlock(document, "empty", {
          title: text("integrations.acp.empty", "No ACP agent is configured."),
          body: text("integrations.acp.empty_body", "Install one from the available list, or reload after the operator configures acp.json."),
          actions: [actionButton("hub-reload", text("integrations.acp.reload", "Reload"), "secondary", () => void loadHub())],
        }),
      );
    } else if (state === "offline") {
      host.append(
        stateBlock(document, "offline", {
          title: text("integrations.offline", "Offline"),
          body: text("integrations.offline_body", "The last answer stays visible; retry when the connection returns."),
          actions: [actionButton("hub-reload", text("integrations.acp.reload", "Reload"), "secondary", () => void loadHub())],
        }),
      );
    } else if (state === "error") {
      host.append(
        stateBlock(document, "error", {
          title: text("integrations.acp.error", "The ACP Hub could not be loaded"),
          body: text("error.generic", "Not completed. Retry or copy the code"),
          code,
          actions: [actionButton("hub-reload", text("integrations.acp.reload", "Reload"), "secondary", () => void loadHub())],
        }),
      );
    }
  }

  function renderAgents() {
    const host = hubPanel.agentsHost;
    host.replaceChildren();
    const agents = Array.isArray(hub?.agents) ? hub.agents : [];
    if (!agents.length) {
      paintHubState("empty");
      return;
    }
    for (const agent of agents) {
      const row = element(document, "div", "nx-integrations__agent");
      row.dataset.agent = String(agent.id ?? "");
      const info = element(document, "div", "nx-integrations__agent-info");
      const name = element(document, "strong", null, String(agent.name ?? agent.id ?? ""));
      const version = element(document, "span", "nx-badge", String(agent.version ?? ""));
      const enabled = element(
        document,
        "span",
        "nx-badge",
        agent.enabled ? text("integrations.acp.enabled", "enabled") : text("integrations.acp.disabled", "disabled"),
      );
      enabled.dataset.tone = agent.enabled ? "ok" : "neutral";
      info.append(name, version, enabled);
      if (agent.description) info.append(element(document, "p", "nx-field__help", String(agent.description)));

      const controls = element(document, "div", "nx-integrations__actions");
      if (agent.section === "available") {
        controls.append(
          actionButton("hub-install", text("integrations.acp.install", "Install"), "secondary", () => void hubAction(`/admin/acp-hub/agents/${encodeURIComponent(agent.id)}/install`, { method: "POST", body: "{}" })),
        );
      } else {
        controls.append(
          actionButton(
            "hub-toggle",
            agent.enabled ? text("integrations.acp.disable", "Disable") : text("integrations.acp.enable", "Enable"),
            "secondary",
            () => void hubAction(`/admin/acp-hub/agents/${encodeURIComponent(agent.id)}/toggle`, { method: "POST", body: JSON.stringify({ enabled: !agent.enabled }) }),
          ),
        );
        if (agent.supportsTerminal) {
          const next = agent.activeMode === "terminal" ? "chat" : "terminal";
          controls.append(
            actionButton(
              "hub-mode",
              `${text("integrations.acp.mode", "Mode")}: ${agent.activeMode ?? "chat"}`,
              "ghost",
              () => void hubAction(`/admin/acp-hub/agents/${encodeURIComponent(agent.id)}/mode`, { method: "POST", body: JSON.stringify({ mode: next }) }),
            ),
          );
        }
      }
      row.append(info, controls);
      host.append(row);
    }
  }

  function renderPresets() {
    const host = hubPanel.presetsHost;
    host.replaceChildren();
    const presets = Array.isArray(hub?.presets) ? hub.presets : [];
    if (!presets.length) return;
    host.append(element(document, "h3", "nx-integrations__subtitle", text("integrations.acp.presets", "Policy presets")));
    for (const preset of presets) {
      const row = element(document, "div", "nx-integrations__preset");
      row.dataset.preset = String(preset.id ?? "");
      const active = hub?.activePreset === preset.id;
      row.append(element(document, "span", "nx-badge", active ? text("integrations.acp.preset_active", "Active") : String(preset.name ?? preset.id ?? "")));
      if (preset.description) row.append(element(document, "p", "nx-field__help", String(preset.description)));
      if (!active) {
        row.append(
          actionButton("hub-preset", text("integrations.acp.preset_apply", "Apply"), "secondary", () =>
            void hubAction("/admin/acp-hub/presets", { method: "POST", body: JSON.stringify({ preset_id: preset.id }) }),
          ),
        );
      }
      host.append(row);
    }
  }

  /** One hub mutation; its answer is the new hub state, or its state block. */
  async function hubAction(path, init) {
    const response = await callGateway(path, init);
    if (destroyed) return;
    applyHub(response);
  }

  async function loadConfig() {
    hubPanel.configStatus.textContent = text("integrations.acp.config_loading", "Loading acp.json...");
    const response = await callGateway("/admin/acp-hub/config");
    if (destroyed) return;
    const view = callView(response);
    if (view.state !== "data") {
      hubPanel.configStatus.textContent = view.code || text("integrations.offline", "Offline");
      return;
    }
    const answer = response.json ?? {};
    hubPanel.editor.value = answer.config ? JSON.stringify(answer.config, null, 2) : String(answer.raw ?? "");
    hubPanel.configStatus.textContent = answer.error
      ? `${text("integrations.acp.config_error", "acp.json cannot be used:")} ${answer.error}`
      : String(answer.path ?? "");
  }

  async function saveConfig() {
    let parsed;
    try {
      parsed = JSON.parse(hubPanel.editor.value);
    } catch {
      hubPanel.configStatus.textContent = text("integrations.acp.config_invalid", "The editor is not one JSON document.");
      return;
    }
    hubPanel.configStatus.textContent = text("integrations.acp.config_saving", "Saving acp.json...");
    const response = await callGateway("/admin/acp-hub/config", { method: "PUT", body: JSON.stringify(parsed) });
    if (destroyed) return;
    const view = callView(response);
    if (view.state === "data") {
      hubPanel.configStatus.textContent = text("integrations.acp.config_saved", "acp.json saved.");
      applyHub(response);
    } else {
      hubPanel.configStatus.textContent = view.code || text("integrations.offline", "Offline");
    }
  }

  // ------------------------------------------------------------- API access

  const access = buildAccessPanel();

  function buildAccessPanel() {
    const panel = element(document, "section", "nx-panel nx-integrations__panel");
    panel.dataset.testid = "integrations-api-access";
    const panelHead = element(document, "div", "nx-panel__head");
    panelHead.append(element(document, "h2", "nx-panel__title", text("integrations.keys.title", "API access")));

    const body = element(document, "div", "nx-integrations__body");
    body.append(element(document, "h3", "nx-integrations__subtitle", text("integrations.keys.signing", "Tenant signing key")));
    const keyList = element(document, "dl", "nx-session");
    const keyField = (label, id) => {
      const wrapper = element(document, "div", null);
      wrapper.append(element(document, "dt", null, label));
      const value = element(document, "dd", "nx-data", "—");
      value.id = id;
      wrapper.append(value);
      keyList.append(wrapper);
      return value;
    };
    const keyKid = keyField(text("admin.keys.kid", "Key id (kid)"), "nx-integrations-kid");
    const keyFingerprint = keyField(text("admin.keys.fingerprint", "Fingerprint (SHA-256)"), "nx-integrations-fingerprint");
    const keyScope = keyField(text("admin.keys.scope", "Scope"), "nx-integrations-scope");
    const keyAlgorithms = keyField(text("admin.keys.algorithms", "Signing algorithms"), "nx-integrations-algorithms");
    const keyMlDsaId = keyField(text("admin.keys.mldsa_id", "ML-DSA-65 key id"), "nx-integrations-mldsa-id");
    const publicKey = element(document, "pre", "nx-code");
    publicKey.hidden = true;
    const accessState = element(document, "div", "nx-state-host");
    body.append(accessState, keyList, publicKey);

    // The invitation form and API key management are Owner write controls:
    // they are not built at all for another role.
    const invite = isOwner ? buildInviteForm(body) : null;
    const apiKeys = isOwner && typeof api.listApiKeys === "function" ? buildApiKeysSection(body) : null;

    panel.append(panelHead, body);
    return {
      root: panel,
      stateHost: accessState,
      keyKid,
      keyFingerprint,
      keyScope,
      keyAlgorithms,
      keyMlDsaId,
      publicKey,
      invite,
      apiKeys,
    };
  }

  function buildApiKeysSection(host) {
    const block = element(document, "section", "nx-integrations__invite");
    block.dataset.testid = "api-keys-panel";
    block.append(element(document, "h3", "nx-integrations__subtitle", text("integrations.api_keys.title", "API keys")));
    const nameField = element(document, "div", "nx-field");
    const nameLabel = element(document, "label", "nx-field__label", text("integrations.api_keys.name", "Key name"));
    nameLabel.setAttribute("for", "nx-apikey-name");
    const nameBox = element(document, "div", "nx-field__box");
    const nameInput = document.createElement("input");
    nameInput.type = "text";
    nameInput.id = "nx-apikey-name";
    nameInput.dataset.action = "api-key-name";
    nameBox.append(nameInput);
    nameField.append(nameLabel, nameBox);
    const createBtn = actionButton("create-api-key", text("integrations.api_keys.create", "Create API key"), "primary", () => void createKey());
    const statusHost = element(document, "div", "nx-state-host");
    const listHost = element(document, "div", "nx-integrations__apikey-list");
    block.append(nameField, createBtn, statusHost, listHost);
    host.append(block);
    return { block, nameInput, statusHost, listHost };
  }

  async function loadApiKeys() {
    if (!access.apiKeys || typeof api.listApiKeys !== "function") return;
    const res = await call(api.listApiKeys);
    if (destroyed) return;
    const listHost = access.apiKeys.listHost;
    listHost.replaceChildren();
    if (!res?.ok) {
      access.apiKeys.statusHost.textContent = res?.status ? `HTTP ${res.status}` : text("integrations.offline", "Offline");
      return;
    }
    const keys = Array.isArray(res.json?.keys) ? res.json.keys : Array.isArray(res.json) ? res.json : [];
    if (keys.length === 0) {
      listHost.append(element(document, "p", "nx-field__help", text("integrations.api_keys.empty", "No API keys created yet.")));
      return;
    }
    for (const item of keys) {
      const row = element(document, "div", "nx-integrations__row");
      const meta = element(document, "span", "nx-data", `${String(item.name ?? item.id ?? "key")} · ${item.revoked ? "revoked" : "active"}`);
      row.append(meta);
      if (!item.revoked && typeof api.revokeApiKey === "function" && item.id) {
        const revokeBtn = actionButton("revoke-api-key", text("integrations.api_keys.revoke", "Revoke"), "secondary", () => void revokeKey(item.id));
        row.append(revokeBtn);
      }
      listHost.append(row);
    }
  }

  async function createKey() {
    if (!access.apiKeys || typeof api.createApiKey !== "function") return;
    const name = access.apiKeys.nameInput.value.trim();
    if (!name) {
      access.apiKeys.statusHost.textContent = text("integrations.api_keys.need_name", "Enter a name for the API key.");
      return;
    }
    const res = await call(api.createApiKey, name);
    if (destroyed) return;
    if (!res?.ok) {
      access.apiKeys.statusHost.textContent = res?.status ? `HTTP ${res.status}: ${res.text ?? ""}` : text("integrations.offline", "Offline");
      return;
    }
    access.apiKeys.nameInput.value = "";
    const token = String(res.json?.token ?? res.json?.apiKey ?? "");
    access.apiKeys.statusHost.replaceChildren();
    if (token) {
      const code = element(document, "pre", "nx-code", token);
      const copy = actionButton("copy-api-key", text("integrations.invite.copy", "Copy token"), "secondary", () => void copyText(token, copy, vocab));
      access.apiKeys.statusHost.append(element(document, "p", "nx-field__help", text("integrations.api_keys.once", "Copy this token now; it is shown only once.")), code, copy);
    }
    void loadApiKeys();
  }

  async function revokeKey(id) {
    if (!access.apiKeys || typeof api.revokeApiKey !== "function") return;
    const res = await call(api.revokeApiKey, id);
    if (destroyed) return;
    if (!res?.ok) {
      access.apiKeys.statusHost.textContent = res?.status ? `HTTP ${res.status}` : text("integrations.offline", "Offline");
      return;
    }
    void loadApiKeys();
  }

  // ------------------------------------------------------------- trust & anchoring

  const trust = buildTrustPanel();

  function buildTrustPanel() {
    const panel = element(document, "section", "nx-panel nx-integrations__panel");
    panel.dataset.testid = "integrations-trust-anchoring";
    const panelHead = element(document, "div", "nx-panel__head");
    panelHead.append(element(document, "h2", "nx-panel__title", text("integrations.trust.title", "Trust, TSA anchoring & landmarks")));
    const body = element(document, "div", "nx-integrations__body");
    const dl = element(document, "dl", "nx-session");
    const field = (label, id) => {
      const w = element(document, "div", null);
      w.append(element(document, "dt", null, label));
      const dd = element(document, "dd", "nx-data", "—");
      dd.id = id;
      w.append(dd);
      dl.append(w);
      return dd;
    };
    const tsaState = field(text("integrations.trust.tsa", "TSA RFC 3161"), "nx-trust-tsa");
    const pendingCount = field(text("integrations.trust.pending", "Anchor failures (pending)"), "nx-trust-pending");
    const lastAnchor = field(text("integrations.trust.last_anchor", "Last manual anchor"), "nx-trust-last-anchor");
    const landmarkSummary = field(text("integrations.trust.landmarks", "Latest landmark"), "nx-trust-landmark");
    const targetsHost = element(document, "div", "nx-integrations__targets");
    const actionStatus = element(document, "p", "nx-field__help", "");
    actionStatus.setAttribute("role", "status");
    const actionsRow = element(document, "div", "nx-integrations__invite-row");
    const refreshBtn = actionButton("refresh-trust", text("integrations.retry", "Refresh"), "secondary", () => void loadTrust());
    actionsRow.append(refreshBtn);
    if (isOwner || role === "Operator") {
      const anchorBtn = actionButton("anchor-now", text("integrations.trust.anchor_now", "Anchor checkpoint now"), "primary", () => void triggerAnchor());
      actionsRow.append(anchorBtn);
    }
    body.append(dl, targetsHost, actionsRow, actionStatus);
    panel.append(panelHead, body);
    return { root: panel, tsaState, pendingCount, lastAnchor, landmarkSummary, targetsHost, actionStatus };
  }

  async function loadTrust() {
    const [anchorRes, lmRes] = await Promise.all([
      typeof api.getAnchorStatus === "function" ? call(api.getAnchorStatus) : callGateway("/v1/anchor/status"),
      typeof api.getLandmarkStatus === "function" ? call(api.getLandmarkStatus) : callGateway("/v1/landmarks/status"),
    ]);
    if (destroyed) return;
    if (anchorRes?.ok && anchorRes.json) {
      const a = anchorRes.json;
      trust.tsaState.textContent = a.tsaConfigured ? text("integrations.trust.configured", "Configured") : text("integrations.trust.not_configured", "Not configured");
      trust.pendingCount.textContent = String(a.anchorPendingTotal ?? 0);
      if (a.lastAnchor) {
        const when = a.lastAnchor.anchoredAt ? new Date(a.lastAnchor.anchoredAt * 1000).toLocaleString() : "";
        trust.lastAnchor.textContent = a.lastAnchor.ok
          ? `OK · tree ${a.lastAnchor.treeSize ?? "—"} · ${when}`
          : `FAILED · ${a.lastAnchor.error ?? "error"} · ${when}`;
      } else {
        trust.lastAnchor.textContent = text("integrations.trust.none", "None yet");
      }
    }
    if (lmRes?.ok && lmRes.json) {
      const lm = lmRes.json;
      const when = lm.last_published_at ? new Date(lm.last_published_at * 1000).toLocaleString() : "";
      trust.landmarkSummary.textContent = lm.last_tree_size !== null && lm.last_tree_size !== undefined
        ? `tree ${lm.last_tree_size} · every ${lm.interval_secs ?? "—"}s · ${when}`
        : text("integrations.trust.no_landmark", "No landmark published yet");
      trust.targetsHost.replaceChildren();
      const targets = Array.isArray(lm.targets) ? lm.targets : [];
      for (const target of targets) {
        const badge = element(document, "span", "nx-badge", `${target.target}: ${target.ok ? "ok" : target.detail || "error"}`);
        badge.dataset.tone = target.ok ? "ok" : "danger";
        trust.targetsHost.append(badge);
      }
    }
  }

  async function triggerAnchor() {
    trust.actionStatus.textContent = text("integrations.trust.anchoring", "Anchoring checkpoint to TSA...");
    const res = typeof api.anchorCheckpoint === "function"
      ? await call(api.anchorCheckpoint)
      : await callGateway("/v1/anchor", { method: "POST" });
    if (destroyed) return;
    if (res?.ok && res.json) {
      trust.actionStatus.textContent = `Verified · tree ${res.json.tree_size} · root ${String(res.json.root_hex ?? "").slice(0, 12)}…`;
    } else if (res?.status === 503) {
      trust.actionStatus.textContent = text("integrations.trust.unavailable", "TSA not configured (HTTP 503).");
    } else if (res?.status === 404) {
      trust.actionStatus.textContent = text("integrations.trust.empty_log", "No receipts to anchor yet (HTTP 404).");
    } else {
      trust.actionStatus.textContent = res?.status
        ? `Anchor failed (HTTP ${res.status}): ${res.json?.detail ?? res.text ?? ""}`
        : text("integrations.offline", "Offline");
    }
    void loadTrust();
  }

  function buildInviteForm(host) {
    const block = element(document, "section", "nx-integrations__invite");
    block.dataset.testid = "invite-form";
    block.append(element(document, "h3", "nx-integrations__subtitle", text("integrations.invites", "Invitations")));
    block.append(
      element(
        document,
        "p",
        "nx-field__help",
        text("admin.invitations_help", "Registration is closed by default: invite a user by email and role, then share the one-time token."),
      ),
    );
    const row = element(document, "div", "nx-integrations__invite-row");

    const emailField = element(document, "div", "nx-field");
    const emailLabel = element(document, "label", "nx-field__label", text("integrations.invite.email", "Email"));
    emailLabel.setAttribute("for", "nx-invite-email");
    const emailBox = element(document, "div", "nx-field__box");
    const emailInput = document.createElement("input");
    emailInput.type = "email";
    emailInput.id = "nx-invite-email";
    emailInput.dataset.action = "invite-email";
    emailBox.append(emailInput);
    emailField.append(emailLabel, emailBox);

    const roleField = element(document, "div", "nx-field");
    const roleLabel = element(document, "label", "nx-field__label", text("integrations.invite.role", "Role"));
    roleLabel.setAttribute("for", "nx-invite-role");
    const roleBox = element(document, "div", "nx-field__box");
    const roleSelect = document.createElement("select");
    roleSelect.id = "nx-invite-role";
    roleSelect.dataset.action = "invite-role";
    for (const name of INVITE_ROLES) {
      const option = document.createElement("option");
      option.value = name;
      option.textContent = name;
      roleSelect.append(option);
    }
    roleBox.append(roleSelect);
    roleField.append(roleLabel, roleBox);

    row.append(emailField, roleField);

    const error = element(document, "p", "nx-field__error", "");
    error.setAttribute("role", "alert");
    error.hidden = true;

    const result = element(document, "div", "nx-integrations__invite-result");
    const resultState = element(document, "div", "nx-state-host");
    result.append(resultState);

    block.append(
      row,
      error,
      actionButton("create-invitation", text("integrations.invite.create", "Create invitation"), "primary", () => void createInvitation()),
      result,
    );
    host.append(block);
    return { block, emailInput, roleSelect, error, resultState };
  }

  /** Loads the tenant signing key; a 404 is the empty state, not an error. */
  async function loadAccess() {
    paintAccessState("loading");
    const response = api.getTenantKeys
      ? await call(api.getTenantKeys)
      : await callGateway("/v1/tenant/keys");
    if (destroyed) return;
    if (response?.ok && response.json) {
      lastKey = response.json;
      paintKey(lastKey);
      access.stateHost.replaceChildren();
      return;
    }
    if (response?.status === 404) {
      lastKey = null;
      paintKey(null);
      paintAccessState("empty");
      return;
    }
    const view = callView(response);
    if (view.state === "forbidden") {
      paintAccessState("forbidden");
      return;
    }
    paintAccessState(view.state, { code: view.code, keep: Boolean(lastKey) });
    if (lastKey) paintKey(lastKey);
  }

  function paintKey(key) {
    access.keyKid.textContent = key?.kid || "—";
    access.keyFingerprint.textContent = key?.fingerprint || "—";
    access.keyScope.textContent = key?.scope || "—";
    const algs = Array.isArray(key?.signingAlgorithms) && key.signingAlgorithms.length > 0
      ? key.signingAlgorithms.join(" + ")
      : key
        ? "ed25519"
        : "—";
    access.keyAlgorithms.textContent = key
      ? `${algs}${key.doubleSignerActive ? " (double signer active)" : ""}`
      : "—";
    access.keyMlDsaId.textContent = key?.mlDsa65?.keyId || "—";
    const parts = [];
    if (key?.publicKey) {
      parts.push(`${text("admin.keys.public", "publicKey (Ed25519 hex)")}\n${key.publicKey}`);
    }
    if (key?.mlDsa65?.publicKey) {
      parts.push(`mlDsa65.publicKey (hex)\n${key.mlDsa65.publicKey}`);
    }
    access.publicKey.hidden = parts.length === 0;
    access.publicKey.textContent = parts.join("\n\n");
  }

  function paintAccessState(state, { code = "" } = {}) {
    const host = access.stateHost;
    host.replaceChildren();
    if (state === "loading") {
      host.append(
        stateBlock(document, "loading", {
          title: text("integrations.keys.loading", "Loading the tenant key..."),
          skeletons: 2,
        }),
      );
    } else if (state === "empty") {
      host.append(
        stateBlock(document, "empty", {
          title: text("integrations.keys.empty", "No signing key yet"),
          body: text("integrations.keys.empty_body", "The first sealed record creates the tenant key."),
        }),
      );
    } else if (state === "forbidden") {
      host.append(
        stateBlock(document, "forbidden", {
          title: text("error.forbidden", "No permission. Ask the owner"),
          body: text("integrations.keys.forbidden_body", "Only an Owner can read the tenant key or create invitations."),
          code,
        }),
      );
    } else if (state === "offline") {
      host.append(
        stateBlock(document, "offline", {
          title: text("integrations.offline", "Offline"),
          body: text("integrations.offline_body", "The last answer stays visible; retry when the connection returns."),
          actions: [actionButton("access-reload", text("integrations.retry", "Retry"), "secondary", () => void loadAccess())],
        }),
      );
    } else if (state === "error") {
      host.append(
        stateBlock(document, "error", {
          title: text("integrations.keys.error", "The tenant key could not be loaded"),
          body: text("error.generic", "Not completed. Retry or copy the code"),
          code,
          actions: [actionButton("access-reload", text("integrations.retry", "Retry"), "secondary", () => void loadAccess())],
        }),
      );
    }
  }

  /** Creates one invitation and shows the one-time token with its expiry. */
  async function createInvitation() {
    if (!isOwner || !access.invite) return;
    const email = access.invite.emailInput.value.trim();
    const role = access.invite.roleSelect.value;
    access.invite.error.hidden = true;
    if (!email.includes("@")) {
      access.invite.error.textContent = text("integrations.invite.need_email", "Enter the email to invite.");
      access.invite.error.hidden = false;
      access.invite.emailInput.focus();
      return;
    }
    access.invite.resultState.replaceChildren(
      stateBlock(document, "loading", { title: text("integrations.invite.creating", "Creating the invitation...") }),
    );
    const response = api.createInvitation
      ? await call(api.createInvitation, email, role)
      : await callGateway("/v1/invitations", { method: "POST", body: JSON.stringify({ email, role }) });
    if (destroyed) return;
    if (response?.ok && response.json) {
      lastInvite = response.json;
      renderInvitation(lastInvite);
      return;
    }
    const view = callView(response);
    if (view.state === "forbidden") {
      access.invite.resultState.replaceChildren(
        stateBlock(document, "forbidden", {
          title: text("error.forbidden", "No permission. Ask the owner"),
          body: text("integrations.invite.forbidden_body", "Only an Owner can create invitations."),
          code: view.code,
        }),
      );
    } else if (view.state === "offline") {
      access.invite.resultState.replaceChildren(
        stateBlock(document, "offline", {
          title: text("integrations.offline", "Offline"),
          body: text("integrations.invite.offline_body", "The invitation was not created; retry when the connection returns."),
        }),
      );
    } else {
      access.invite.resultState.replaceChildren(
        stateBlock(document, "error", {
          title: text("integrations.invite.error", "The invitation was not created"),
          code: view.code,
        }),
      );
    }
  }

  function renderInvitation(invitation) {
    const host = access.invite?.resultState;
    if (!host) return;
    host.replaceChildren();
    const token = String(invitation.token ?? "");
    const expires = invitation.expiresAt ? new Date(invitation.expiresAt) : null;
    const expiresText =
      expires && !Number.isNaN(expires.getTime())
        ? `${text("integrations.invite.expires", "Expires")}: ${new Intl.DateTimeFormat(undefined, { dateStyle: "medium", timeStyle: "short" }).format(expires)}`
        : "";
    const block = element(document, "div", "nx-integrations__token");
    block.dataset.testid = "invite-token";
    block.append(
      element(document, "p", "nx-state__title", text("integrations.invite.created", "Invitation created")),
      element(document, "p", "nx-field__help", `${String(invitation.email ?? "")} · ${String(invitation.role ?? "")} ${expiresText}`.trim()),
    );
    const code = element(document, "pre", "nx-code", token);
    const copy = actionButton("copy-token", text("integrations.invite.copy", "Copy token"), "secondary", () => {
      void copyText(token, copy, vocab);
    });
    block.append(code, copy);
    host.append(block);
  }

  // ------------------------------------------------------------- helpers

  function actionButton(action, label, variant, onClick) {
    const node = element(document, "button", "nx-button", label);
    node.type = "button";
    node.dataset.variant = variant;
    node.dataset.action = action;
    node.addEventListener("click", onClick);
    return node;
  }

  /** One gateway call; a thrown fetch is the offline state, never an exception. */
  async function callGateway(path, init) {
    if (typeof api.gwRequest !== "function") return { ok: false, status: 0, json: null, text: "GW_REQUEST_MISSING" };
    try {
      return await api.gwRequest(path, init);
    } catch {
      return { ok: false, status: 0, json: null, text: "" };
    }
  }

  /** One injected API helper; the same offline shape when it throws. */
  async function call(fn, ...args) {
    try {
      return await fn(...args);
    } catch {
      return { ok: false, status: 0, json: null, text: "" };
    }
  }

  /** Shows or hides the screen as a shell view; showing it loads its panels. */
  function setActive(active) {
    const wasActive = !root.hidden;
    root.hidden = !active;
    if (active && !wasActive) {
      void loadHub();
      void loadAccess();
      void loadApiKeys();
      void loadTrust();
    }
  }

  /** Re-loads the ACP Hub, API access, API keys, and trust/anchoring panels. */
  async function refresh() {
    if (destroyed) return null;
    await Promise.all([loadHub(), loadAccess(), loadApiKeys(), loadTrust()]);
    return lastMcp;
  }

  root.append(head, mcp.root, hubPanel.root, access.root, trust.root);

  return {
    element: root,
    refresh,
    setActive,
    /** The mounted panels, for the shell and the tests. */
    panels: { mcp, hub: hubPanel, access, trust },
    /** The last answers, for the shell and the tests. */
    lastMcp: () => lastMcp,
    lastKey: () => lastKey,
    lastInvite: () => lastInvite,
    destroy() {
      destroyed = true;
      hub = null;
      lastMcp = null;
      lastKey = null;
      lastInvite = null;
      root.remove();
    },
  };
}
