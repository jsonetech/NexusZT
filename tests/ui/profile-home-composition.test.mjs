// M3 profile home composition (blueprint UI section 12, F1-M3): a tenant with
// an active profile mounts exactly the widgets its `[ui] home` declares and
// the role admits, through the resolver answer the gateway produces (GET
// /v1/ui/layout) and the real renderer map. Runs in the mini DOM: no browser,
// no network, no gateway.

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { mountWidgetHome } from "../../ui/layout/home.js";
import { clearRegistryCache, setRegistry } from "../../ui/layout/registry.js";
import { createWidgetRenderers } from "../../ui/widgets/renderers.js";

import { createDocument } from "./helpers/mini-dom.mjs";
import { readProfile } from "./helpers/profile-toml.mjs";

const REGISTRY = JSON.parse(readFileSync(new URL("../../ui/registry.json", import.meta.url), "utf8"));
const PROFILES = ["haccp", "ai-act"];
const ROLES = ["owner", "operator", "verifier", "auditor"];
const GRID_COLUMNS = 12;

const tick = () => new Promise((resolve) => setTimeout(resolve, 0));

// ------------------------------------------------------- expected composition

/** The widget id of a `[ui] home` entry, plain or schema-bound. */
const entryWidget = (entry) => (typeof entry === "string" ? entry : entry.widget);

/** The home entries the role admits, in profile order (the resolver's filter). */
function admittedHome(profile, role) {
  const capabilities = new Set(profile.capabilities);
  const admitted = [];
  const hidden = [];
  for (const entry of profile.home) {
    const widgetId = entryWidget(entry);
    const manifest = REGISTRY.widgets[widgetId];
    assert.ok(manifest, `${widgetId} is part of the widget registry`);
    if (!capabilities.has(manifest.capability)) {
      hidden.push(widgetId);
      continue;
    }
    const admitsRole =
      !manifest.roles?.length ||
      manifest.roles.some((admittedRole) => admittedRole.toLowerCase() === role.toLowerCase());
    if (!admitsRole) {
      hidden.push(widgetId);
      continue;
    }
    admitted.push(widgetId);
  }
  return { admitted, hidden };
}

/** A `GET /v1/ui/layout` answer carrying the profile's whole home. */
function layoutAnswer(profileId, widgetIds, breakpoint = "desktop") {
  let x = 0;
  let y = 0;
  let rowHeight = 0;
  const widgets = widgetIds.map((widgetId) => {
    const size = REGISTRY.widgets[widgetId].defaultSize;
    if (x + size.w > GRID_COLUMNS) {
      x = 0;
      y += rowHeight;
      rowHeight = 0;
    }
    const widget = { widgetId, x, y, w: size.w, h: size.h };
    x += size.w;
    rowHeight = Math.max(rowHeight, size.h);
    return widget;
  });
  return {
    profileId,
    legacy: false,
    breakpoint,
    source: "profile",
    layout: { layoutVersion: 1, breakpoint, widgets },
    hidden: [],
  };
}

/** The profile document as `GET /v1/profile` returns it (fields home.js reads). */
function profileDocument(profile) {
  return {
    id: profile.id,
    name: profile.id,
    capabilities: { items: [...profile.capabilities] },
    ui: { nav: [], home: profile.home },
    vocabulary: {},
  };
}

// ------------------------------------------------------- mini-DOM harness

/** Installs the mini DOM and a window stub for the shell modules. */
function installGlobals() {
  const document = createDocument();
  const saved = { document: globalThis.document, window: globalThis.window };
  globalThis.document = document;
  globalThis.window = {
    innerWidth: 1280,
    addEventListener() {},
    removeEventListener() {},
  };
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

for (const profileId of PROFILES) {
  for (const role of ROLES) {
    test(`${profileId} home for ${role} mounts exactly the admitted [ui] home widgets`, async () => {
      const profile = readProfile(profileId);
      const { admitted, hidden } = admittedHome(profile, role);
      assert.ok(admitted.length > 0, `${profileId} has at least one widget for ${role}`);
      const renderers = createWidgetRenderers();
      const { document, restore } = installGlobals();
      setRegistry(REGISTRY);
      const host = document.createElement("section");
      document.body.appendChild(host);
      const home = mountWidgetHome({
        host,
        legacy: false,
        profile: profileDocument(profile),
        profileId,
        identity: { role, email: "owner@example.com", tenantName: "Tenant" },
        renderers,
        api: {},
        // The gateway resolves the layout; the UI re-checks admission.
        fetchLayout: async () => ({ ok: true, answer: layoutAnswer(profileId, profile.home.map(entryWidget)) }),
      });
      try {
        assert.equal(await home.refresh(), true, "the resolved answer is applied");
        await tick();
        assert.deepEqual(
          home.getWidgets().map((widget) => widget.widgetId),
          admitted,
          "the mounted widget set is the profile home admitted for the role",
        );
        for (const widgetId of admitted) {
          assert.equal(
            Boolean(home.getWidgetHandle(widgetId)),
            renderers.has(widgetId),
            `${widgetId}: a renderer-backed widget exposes its handle, a pending one does not`,
          );
        }
        for (const widgetId of hidden) {
          assert.equal(home.getWidgetHandle(widgetId), null, `${widgetId} is not mounted`);
        }
      } finally {
        home.destroy();
        restore();
        clearRegistryCache();
      }
    });
  }
}
