// S10 Integraciones (DESIGN.md §13): the MCP endpoint, the ACP Hub and the API
// access (tenant key + invitations) as panels with their real actions and the
// five states of §11.11, the role gating (an Owner gets the invitation
// controls, an Auditor none), and the nav wiring of the home.
// Runs in the mini DOM: no browser, no network, no gateway.

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { mountWidgetHome } from "../../ui/layout/home.js";
import { MCP_TOOLS, callView, createIntegrations } from "../../ui/layout/integrations.js";
import { clearRegistryCache, setRegistry } from "../../ui/layout/registry.js";
import { createVocab } from "../../ui/shell/vocabulary.js";
import { createWidgetRenderers } from "../../ui/widgets/renderers.js";

import { createDocument } from "./helpers/mini-dom.mjs";

const REGISTRY = JSON.parse(readFileSync(new URL("../../ui/registry.json", import.meta.url), "utf8"));
const tick = () => new Promise((resolve) => setTimeout(resolve, 0));

const PROFILE = {
  id: "haccp",
  name: "HACCP / professional kitchen",
  version: 1,
  capabilities: { items: ["attestation.seal", "attestation.history", "admin.users", "audit.export"] },
  ui: {
    nav: [
      { capability: "admin.users", label_key: "nav.admin" },
      { capability: "audit.export", label_key: "nav.export" },
    ],
    home: ["history.table"],
  },
  vocabulary: {},
};

// ---------------------------------------------------------------- DOM helpers

function findAll(node, predicate, out = []) {
  if (node.nodeType === 1 && predicate(node)) out.push(node);
  for (const child of node.childNodes ?? []) {
    if (child.nodeType === 1) findAll(child, predicate, out);
  }
  return out;
}

const byClass = (root, name) => findAll(root, (el) => el.classList?.contains(name));
const byTestId = (root, id) => findAll(root, (el) => el.dataset?.testid === id)[0] ?? null;
const byAction = (root, action) => findAll(root, (el) => el.dataset?.action === action);

/** The controls of a subtree: everything a person could operate. */
const CONTROLS = new Set(["button", "input", "select", "textarea"]);
function controls(root) {
  return findAll(root, (el) => CONTROLS.has(el.localName));
}

/** The first §11.11 state block of a host, with its written text. */
function stateOf(root) {
  const block = byClass(root, "nx-state")[0] ?? null;
  return block ? { state: block.dataset.state, text: block.textContent } : { state: null, text: "" };
}

// ---------------------------------------------------------------- harness

const hubState = (overrides = {}) => ({
  agents: [
    {
      id: "junie",
      name: "Junie",
      version: "1.2.0",
      description: "A coding agent",
      author: "JetBrains",
      homepageUrl: "https://example.com",
      enabled: true,
      section: "installed",
      supportsTerminal: true,
      activeMode: "chat",
    },
    {
      id: "other",
      name: "Other",
      version: "0.1.0",
      description: "Not installed yet",
      author: "Acme",
      homepageUrl: "https://example.com",
      enabled: false,
      section: "available",
      supportsTerminal: false,
      activeMode: "chat",
    },
  ],
  activePreset: "workspace-dev",
  presets: [
    { id: "zero-trust-strict", name: "Zero trust", description: "Strict" },
    { id: "workspace-dev", name: "Workspace", description: "Dev" },
  ],
  ...overrides,
});

const keysAnswer = {
  ok: true,
  status: 200,
  json: { kid: "abcd1234abcd1234", fingerprint: "ff00", scope: "tenant", publicKey: "00ff" },
  text: "",
};

/**
 * Mounts S10 with a gateway that answers by path. Every answer can be
 * overridden per test; `calls` records what the screen asked.
 */
async function mountScreen({ identity = { role: "owner", tenantName: "Acme Foods", tenantId: "t1" }, api = {}, activate = true } = {}) {
  const document = createDocument();
  const calls = [];
  const gateway = async (path, init = {}) => {
    calls.push({ path, method: init.method ?? "GET", body: init.body ?? null });
    if (path === "/admin/acp-hub/agents") return { ok: true, status: 200, json: hubState(), text: "" };
    if (path === "/v1/tenant/keys") return keysAnswer;
    if (path === "/v1/mcp") return { ok: true, status: 200, json: { jsonrpc: "2.0", id: 1, result: { tools: [] } }, text: "" };
    if (path === "/v1/invitations") {
      return { ok: true, status: 201, json: { email: "x@example.com", role: "operator", token: "nxi_one", expiresAt: "2027-01-01T00:00:00Z" }, text: "" };
    }
    return { ok: true, status: 200, json: {}, text: "" };
  };
  const screen = createIntegrations({
    document,
    vocab: createVocab({}),
    profile: PROFILE,
    identity,
    api: { gwRequest: gateway, ...api },
  });
  document.body.appendChild(screen.element);
  if (activate) {
    screen.setActive(true);
    await tick();
  }
  return { document, screen, calls };
}

// ---------------------------------------------------------------- structure

test("S10: the title row, the three panels and the MCP snippet as the visual focus", async () => {
  const { screen } = await mountScreen();
  assert.equal(screen.element.dataset.testid, "integrations-screen");
  assert.equal(screen.element.hidden, false, "the shell showed it");
  const title = byClass(screen.element, "nx-integrations__title")[0];
  assert.equal(title.localName, "h1", "one h1 for the view");
  assert.equal(title.textContent, "Integrations");

  assert.ok(byTestId(screen.element, "integrations-mcp"), "the MCP endpoint panel");
  assert.ok(byTestId(screen.element, "integrations-acp-hub"), "the ACP Hub panel");
  assert.ok(byTestId(screen.element, "integrations-api-access"), "the API access panel");
  assert.equal(byTestId(screen.element, "mcp-endpoint").textContent, "/v1/mcp");
  assert.ok(byTestId(screen.element, "mcp-snippet"), "§13: the snippet is the focus");

  // §13 S10: the region has one primary action, and it is the Owner's.
  const primary = findAll(screen.element, (el) => el.localName === "button" && el.dataset.variant === "primary");
  assert.ok(primary.some((button) => button.dataset.action === "create-invitation"));
});

test("S10: the MCP tool list is the gateway's, and each tool is offered once", async () => {
  const { screen } = await mountScreen();
  const select = byAction(screen.element, "mcp-tool")[0];
  assert.equal(select.localName, "select");
  assert.deepEqual(
    select.children.map((option) => option.value),
    [...MCP_TOOLS],
  );
});

test("S10: callView maps one answer to the state names", () => {
  assert.equal(callView(null).state, "offline");
  assert.equal(callView({ ok: false, status: 0 }).state, "offline");
  assert.equal(callView({ ok: false, status: 403 }).state, "forbidden");
  assert.equal(callView({ ok: false, status: 500, text: "boom" }).state, "error");
  assert.equal(callView({ ok: false, status: 500, text: "boom" }).code, "HTTP 500: boom");
  assert.equal(callView({ ok: true, status: 200, json: {} }).state, "data");
});

// ---------------------------------------------------------------- MCP states

test("MCP: empty, loading, data - the JSON-RPC answer is the panel's answer", async () => {
  let settle;
  const pending = new Promise((resolve) => {
    settle = resolve;
  });
  let responder = () => pending;
  const { screen } = await mountScreen({ api: { gwRequest: (path) => (path === "/admin/acp-hub/agents" || path === "/v1/tenant/keys" ? Promise.resolve({ ok: true, status: 200, json: {} , text: "" }) : responder()) } });
  const panel = byTestId(screen.element, "integrations-mcp");

  assert.equal(stateOf(panel).state, "empty", "no call yet");
  assert.match(stateOf(panel).text, /No call yet/);

  byAction(panel, "mcp-list")[0].click();
  assert.equal(stateOf(panel).state, "loading");
  assert.ok(byClass(panel, "nx-skeleton").length >= 1, "the loading state has the final shape");

  responder = () => pending;
  settle({ ok: true, status: 200, json: { jsonrpc: "2.0", id: 2, result: { tools: [{ name: "nexus_gateway_overview" }] } }, text: "" });
  await tick();
  assert.equal(stateOf(panel).state, null, "the answer replaces the state");
  assert.match(byTestId(panel, "mcp-answer").textContent, /nexus_gateway_overview/);
});

test("MCP: error, no permission and offline keep the five states written", async () => {
  let answer = { ok: true, status: 200, json: { result: { tools: [] } }, text: "" };
  const { screen } = await mountScreen({
    api: {
      gwRequest: (path) => {
        if (path === "/admin/acp-hub/agents") return Promise.resolve({ ok: false, status: 403, json: null, text: "" });
        if (path === "/v1/tenant/keys") return Promise.resolve({ ok: false, status: 403, json: null, text: "" });
        return Promise.resolve(answer);
      },
    },
  });
  const panel = byTestId(screen.element, "integrations-mcp");
  const listAction = () => byAction(panel, "mcp-list")[0];

  answer = { ok: false, status: 500, text: "boom" };
  listAction().click();
  await tick();
  assert.equal(stateOf(panel).state, "error");
  assert.match(stateOf(panel).text, /did not complete/);
  assert.equal(byClass(panel, "nx-hash__text")[0].textContent, "HTTP 500: boom");
  assert.equal(byAction(panel, "mcp-retry")[0].textContent, "Retry");

  answer = { ok: false, status: 403, json: null, text: "" };
  listAction().click();
  await tick();
  assert.equal(stateOf(panel).state, "forbidden");
  assert.match(stateOf(panel).text, /Ask an Owner/);

  // A last answer first, then a dropped connection: the copy stays.
  answer = { ok: true, status: 200, json: { result: { tools: [] } }, text: "" };
  listAction().click();
  await tick();
  assert.ok(byTestId(panel, "mcp-answer"));
  answer = Promise.reject(new Error("network down"));
  listAction().click();
  await tick();
  assert.equal(stateOf(panel).state, "offline");
  assert.match(stateOf(panel).text, /last answer stays visible/);
  assert.ok(byTestId(panel, "mcp-answer"), "the last answer is kept");
});

test("MCP: Run tool posts the chosen tool and its parsed arguments to /v1/mcp", async () => {
  const { screen, calls } = await mountScreen();
  const panel = byTestId(screen.element, "integrations-mcp");
  const select = byAction(panel, "mcp-tool")[0];
  select.value = "nexus_arbitrate_toon";
  const args = byAction(panel, "mcp-args")[0];
  args.value = '{"input":"[{\\"a\\":1}]"}';
  byAction(panel, "mcp-call")[0].click();
  await tick();
  const call = calls.find((entry) => entry.path === "/v1/mcp");
  assert.equal(call.method, "POST");
  const rpc = JSON.parse(call.body);
  assert.equal(rpc.method, "tools/call");
  assert.equal(rpc.params.name, "nexus_arbitrate_toon");
  assert.deepEqual(rpc.params.arguments, { input: '[{"a":1}]' });
});

test("MCP: bad arguments are refused before any request", async () => {
  const { screen, calls } = await mountScreen();
  const panel = byTestId(screen.element, "integrations-mcp");
  byAction(panel, "mcp-args")[0].value = "{not json";
  byAction(panel, "mcp-call")[0].click();
  await tick();
  assert.equal(calls.filter((entry) => entry.path === "/v1/mcp").length, 0);
  assert.equal(stateOf(panel).state, "error");
  assert.match(stateOf(panel).text, /not one JSON object/);
});

// ---------------------------------------------------------------- ACP Hub states

test("ACP Hub: a tenant session gets no permission, with who holds it", async () => {
  const { screen } = await mountScreen({
    api: { gwRequest: async () => ({ ok: false, status: 403, json: null, text: "" }) },
  });
  const panel = byTestId(screen.element, "integrations-acp-hub");
  assert.equal(stateOf(panel).state, "forbidden");
  assert.match(stateOf(panel).text, /installation operator/);
  assert.match(stateOf(panel).text, /tenant role cannot reach this route/);
});

test("ACP Hub: agents, presets and their real actions are painted from the answer", async () => {
  const { screen } = await mountScreen();
  const panel = byTestId(screen.element, "integrations-acp-hub");
  const agents = findAll(panel, (el) => el.classList?.contains("nx-integrations__agent"));
  assert.deepEqual(agents.map((agent) => agent.dataset.agent), ["junie", "other"]);
  assert.ok(byAction(panel, "hub-toggle")[0], "an installed agent can be enabled or disabled");
  assert.ok(byAction(panel, "hub-mode")[0], "a terminal-capable agent has its mode");
  assert.ok(byAction(panel, "hub-install")[0], "an available agent can be installed");
  assert.equal(byAction(panel, "hub-preset").length, 1, "the active preset has no Apply");
});

test("ACP Hub: toggle, mode and install call their routes with the real bodies", async () => {
  const { screen, calls } = await mountScreen();
  const panel = byTestId(screen.element, "integrations-acp-hub");
  byAction(panel, "hub-toggle")[0].click();
  byAction(panel, "hub-mode")[0].click();
  byAction(panel, "hub-install")[0].click();
  byAction(panel, "hub-preset")[0].click();
  await tick();
  const byPath = (path) => calls.find((entry) => entry.path === path);
  assert.deepEqual(JSON.parse(byPath("/admin/acp-hub/agents/junie/toggle").body), { enabled: false });
  assert.deepEqual(JSON.parse(byPath("/admin/acp-hub/agents/junie/mode").body), { mode: "terminal" });
  assert.equal(byPath("/admin/acp-hub/agents/other/install").method, "POST");
  assert.deepEqual(JSON.parse(byPath("/admin/acp-hub/presets").body), { preset_id: "zero-trust-strict" });
});

test("ACP Hub: empty, error and offline keep the last copy", async () => {
  let answer = { ok: true, status: 200, json: hubState({ agents: [] }), text: "" };
  const { screen } = await mountScreen({
    api: {
      gwRequest: (path) => {
        if (path === "/admin/acp-hub/agents") return Promise.resolve(answer);
        return Promise.resolve({ ok: true, status: 200, json: {}, text: "" });
      },
    },
  });
  const panel = byTestId(screen.element, "integrations-acp-hub");
  assert.equal(stateOf(panel).state, "empty");
  assert.match(stateOf(panel).text, /No ACP agent is configured/);

  answer = { ok: true, status: 200, json: hubState(), text: "" };
  byAction(panel, "hub-reload")[0].click();
  await tick();
  assert.equal(stateOf(panel).state, null);
  assert.equal(findAll(panel, (el) => el.classList?.contains("nx-integrations__agent")).length, 2);

  answer = { ok: false, status: 500, text: "boom" };
  byAction(panel, "hub-reload")[0].click();
  await tick();
  assert.equal(stateOf(panel).state, "error");
  assert.equal(findAll(panel, (el) => el.classList?.contains("nx-integrations__agent")).length, 2, "the copy stays");

  // A dropped connection is the offline state: the last copy is kept and named.
  answer = Promise.reject(new Error("network down"));
  byAction(panel, "hub-reload")[0].click();
  await tick();
  assert.equal(stateOf(panel).state, "offline");
  assert.match(stateOf(panel).text, /last answer stays visible/);
  assert.equal(findAll(panel, (el) => el.classList?.contains("nx-integrations__agent")).length, 2);
});

test("ACP Hub: the config editor loads and saves acp.json as JSON", async () => {
  const sent = [];
  const { screen } = await mountScreen({
    api: {
      gwRequest: async (path, init = {}) => {
        if (path === "/admin/acp-hub/agents") return { ok: true, status: 200, json: hubState(), text: "" };
        if (path === "/v1/tenant/keys") return keysAnswer;
        if (path === "/admin/acp-hub/config" && (init.method ?? "GET") === "GET") {
          return { ok: true, status: 200, json: { path: "/srv/acp.json", config: { version: 1 } }, text: "" };
        }
        if (path === "/admin/acp-hub/config" && init.method === "PUT") {
          sent.push({ path, method: init.method, body: init.body });
          return { ok: true, status: 200, json: hubState(), text: "" };
        }
        return { ok: true, status: 200, json: {}, text: "" };
      },
    },
  });
  const panel = byTestId(screen.element, "integrations-acp-hub");
  byAction(panel, "hub-config-load")[0].click();
  await tick();
  const editor = byAction(panel, "hub-config-text")[0];
  assert.equal(editor.value, JSON.stringify({ version: 1 }, null, 2));
  assert.match(panel.textContent, /\/srv\/acp\.json/);

  editor.value = JSON.stringify({ version: 1, activePreset: "zero-trust-strict" });
  byAction(panel, "hub-config-save")[0].click();
  await tick();
  assert.equal(sent.length, 1);
  assert.deepEqual(JSON.parse(sent[0].body), { version: 1, activePreset: "zero-trust-strict" });
});

// ---------------------------------------------------------------- API access

test("API access: the tenant key is painted, and a 404 is the empty state", async () => {
  const { document, screen } = await mountScreen();
  assert.equal(document.getElementById("nx-integrations-kid").textContent, "abcd1234abcd1234");
  assert.equal(document.getElementById("nx-integrations-fingerprint").textContent, "ff00");
  assert.equal(document.getElementById("nx-integrations-scope").textContent, "tenant");

  const second = await mountScreen({
    api: {
      gwRequest: async (path) => {
        if (path === "/admin/acp-hub/agents") return { ok: true, status: 200, json: hubState(), text: "" };
        return { ok: false, status: 404, json: { error: "no_signing_key" }, text: "" };
      },
    },
  });
  const panel = byTestId(second.screen.element, "integrations-api-access");
  assert.equal(stateOf(panel).state, "empty");
  assert.match(stateOf(panel).text, /first sealed record creates the tenant key/);
});

test("API access: loading, error and offline are written states", async () => {
  let settle;
  const pending = new Promise((resolve) => {
    settle = resolve;
  });
  let keyResponder = () => pending;
  const { screen } = await mountScreen({
    activate: false,
    api: {
      gwRequest: (path) => (path === "/admin/acp-hub/agents" ? Promise.resolve({ ok: true, status: 200, json: hubState(), text: "" }) : keyResponder()),
    },
  });
  screen.setActive(true);
  const panel = byTestId(screen.element, "integrations-api-access");
  assert.equal(stateOf(panel).state, "loading");
  assert.ok(byClass(panel, "nx-skeleton").length >= 1);

  keyResponder = () => Promise.resolve({ ok: false, status: 500, text: "boom" });
  settle({ ok: false, status: 500, json: null, text: "boom" });
  await tick();
  assert.equal(stateOf(panel).state, "error");
  assert.match(stateOf(panel).text, /HTTP 500/);
  assert.ok(byAction(panel, "access-reload")[0], "the retry stays");

  keyResponder = () => Promise.reject(new Error("network down"));
  byAction(panel, "access-reload")[0].click();
  await tick();
  assert.equal(stateOf(panel).state, "offline");
  assert.match(stateOf(panel).text, /last answer stays visible/);
});

test("API access: an Auditor gets no permission and no invitation control", async () => {
  const { screen } = await mountScreen({
    identity: { role: "auditor", tenantName: "Acme Foods", tenantId: "t1" },
    api: { gwRequest: async (path) => (path === "/admin/acp-hub/agents" ? { ok: true, status: 200, json: hubState({ agents: [] }), text: "" } : { ok: false, status: 403, json: null, text: "" }) },
  });
  const panel = byTestId(screen.element, "integrations-api-access");
  assert.equal(stateOf(panel).state, "forbidden");
  assert.match(stateOf(panel).text, /Only an Owner/);
  assert.deepEqual(byAction(screen.element, "create-invitation"), [], "no create control in the DOM");
  assert.equal(byTestId(screen.element, "invite-form"), null, "the form is not built at all");
  assert.deepEqual(controls(panel), [], "the access panel has no control for the Auditor");
});

test("API access: an Owner creates an invitation and copies its one-time token", async () => {
  const { screen, calls } = await mountScreen();
  assert.ok(byTestId(screen.element, "invite-form"), "the Owner has the form");
  byAction(screen.element, "invite-email")[0].value = "new@example.com";
  byAction(screen.element, "invite-role")[0].value = "verifier";
  byAction(screen.element, "create-invitation")[0].click();
  await tick();
  const created = calls.find((entry) => entry.path === "/v1/invitations");
  assert.deepEqual(JSON.parse(created.body), { email: "new@example.com", role: "verifier" });
  const token = byTestId(screen.element, "invite-token");
  assert.ok(token);
  assert.match(token.textContent, /nxi_one/);
  assert.match(token.textContent, /Expires/);
  assert.ok(byAction(token, "copy-token")[0]);
});

test("API access: an empty email is refused before the request", async () => {
  const { screen, calls } = await mountScreen();
  byAction(screen.element, "create-invitation")[0].click();
  await tick();
  assert.equal(calls.filter((entry) => entry.path === "/v1/invitations").length, 0);
  const error = findAll(screen.element, (el) => el.classList?.contains("nx-field__error"))[0];
  assert.equal(error.hidden, false);
  assert.match(error.textContent, /Enter the email/);
});

test("API access: a refused invitation answers with its state", async () => {
  const { screen } = await mountScreen({
    api: {
      gwRequest: async (path, init = {}) => {
        if (path === "/admin/acp-hub/agents") return { ok: true, status: 200, json: hubState(), text: "" };
        if (path === "/v1/tenant/keys") return keysAnswer;
        if (path === "/v1/invitations" && init.method === "POST") return { ok: false, status: 403, json: null, text: "" };
        return { ok: true, status: 200, json: {}, text: "" };
      },
    },
  });
  byAction(screen.element, "invite-email")[0].value = "x@example.com";
  byAction(screen.element, "create-invitation")[0].click();
  await tick();
  const result = byClass(screen.element, "nx-integrations__invite-result")[0];
  assert.equal(stateOf(result).state, "forbidden");
  assert.match(stateOf(result).text, /Only an Owner/);
});

// ---------------------------------------------------------------- role gating

test("role gating: an Owner sees the invitation write control, an Auditor does not", async () => {
  const owner = await mountScreen();
  assert.ok(byAction(owner.screen.element, "create-invitation").length >= 1, "the Owner can invite");
  assert.equal(byAction(owner.screen.element, "invite-email").length, 1, "and the form is built");

  const auditor = await mountScreen({
    identity: { role: "auditor", tenantName: "Acme Foods", tenantId: "t1" },
    api: {
      gwRequest: async (path) =>
        path === "/admin/acp-hub/agents"
          ? { ok: true, status: 200, json: hubState(), text: "" }
          : { ok: false, status: 403, json: null, text: "" },
    },
  });
  assert.deepEqual(byAction(auditor.screen.element, "create-invitation"), []);
  assert.deepEqual(byAction(auditor.screen.element, "invite-email"), []);
  assert.equal(byTestId(auditor.screen.element, "invite-form"), null);
});

// ---------------------------------------------------------------- home wiring

function installGlobals() {
  const document = createDocument();
  const saved = { document: globalThis.document, window: globalThis.window };
  globalThis.document = document;
  globalThis.window = { innerWidth: 1280, addEventListener() {}, removeEventListener() {} };
  return {
    document,
    restore() {
      if (saved.document === undefined) delete globalThis.document;
      else globalThis.document = saved.document;
      if (saved.window === undefined) delete globalThis.window;
      else globalThis.window = saved.window;
    },
  };
}

function layoutAnswer(widgetIds) {
  return {
    profileId: "haccp",
    legacy: false,
    breakpoint: "desktop",
    source: "profile",
    layout: { layoutVersion: 1, breakpoint: "desktop", widgets: widgetIds.map((widgetId, index) => ({ widgetId, x: index * 6, y: 0, w: 4, h: 4 })) },
    hidden: [],
  };
}

async function mountHome({ legacy = false, nav = PROFILE.ui.nav } = {}) {
  const globals = installGlobals();
  setRegistry(REGISTRY);
  const host = globals.document.createElement("section");
  globals.document.body.appendChild(host);
  const mounted = mountWidgetHome({
    host,
    legacy,
    profile: legacy ? null : { ...PROFILE, ui: { ...PROFILE.ui, nav } },
    profileId: legacy ? null : "haccp",
    identity: { role: "owner", email: "owner@example.com", tenantName: "Acme Foods" },
    renderers: createWidgetRenderers(),
    api: {
      listTenantReceipts: async () => ({ ok: true, status: 200, json: { count: 0, receipts: [] }, text: "" }),
      gwRequest: async (path) => {
        if (path === "/admin/acp-hub/agents") return { ok: false, status: 403, json: null, text: "" };
        if (path === "/v1/tenant/keys") return keysAnswer;
        return { ok: true, status: 200, json: {}, text: "" };
      },
    },
    fetchLayout: async () => ({ ok: true, answer: layoutAnswer(["history.table"]) }),
  });
  await mounted.refresh();
  await tick();
  return {
    document: globals.document,
    host,
    mounted,
    cleanup() {
      mounted.destroy();
      globals.restore();
      clearRegistryCache();
    },
  };
}

test("home: the admin.users nav entry shows S10 and clicking it again returns home", async () => {
  const { host, mounted, cleanup } = await mountHome();
  try {
    assert.ok(mounted.getIntegrations(), "a profile home has the S10 screen");
    assert.equal(mounted.getIntegrations().element.hidden, true, "hidden until its nav entry is chosen");
    const navItem = findAll(host, (node) => node.dataset?.capability === "admin.users")[0];
    assert.ok(navItem, "the profile nav declares admin.users");
    navItem.click();
    assert.equal(mounted.getIntegrations().element.hidden, false);
    assert.equal(mounted.getToday().element.hidden, true, "S10 is the view");
    navItem.click();
    assert.equal(mounted.getIntegrations().element.hidden, true);
    assert.equal(mounted.getToday().element.hidden, false, "the home comes back");
  } finally {
    cleanup();
  }
});

test("home: the audit.export nav entry shows S11, and only one screen at a time", async () => {
  const { host, mounted, cleanup } = await mountHome();
  try {
    assert.ok(mounted.getAuditor(), "a profile home has the S11 screen");
    const admin = findAll(host, (node) => node.dataset?.capability === "admin.users")[0];
    const exportNav = findAll(host, (node) => node.dataset?.capability === "audit.export")[0];
    admin.click();
    assert.equal(mounted.getIntegrations().element.hidden, false);
    exportNav.click();
    assert.equal(mounted.getAuditor().element.hidden, false);
    assert.equal(mounted.getIntegrations().element.hidden, true, "the previous screen steps aside");
    assert.equal(mounted.getToday().element.hidden, true);
  } finally {
    cleanup();
  }
});

test("home: a legacy tenant mounts neither S10 nor S11", async () => {
  const { host, mounted, cleanup } = await mountHome({ legacy: true });
  try {
    assert.equal(mounted.getIntegrations(), null);
    assert.equal(mounted.getAuditor(), null);
    const found = findAll(host, (node) => node.dataset?.testid === "integrations-screen" || node.dataset?.testid === "auditor-screen");
    assert.deepEqual(found, [], "the legacy home has no new screen");
    assert.ok(mounted.getWidgets().length > 0, "and it still composes its legacy widgets");
  } finally {
    cleanup();
  }
});
