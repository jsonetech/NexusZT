// The widget home: the shell over the layout canvas, wired to the layout
// endpoints of the gateway. A tenant with an active profile gets the layout the
// gateway resolves; a tenant without one (profile = null) gets the legacy home:
// the migrated sections of the old dashboard, composed locally and rendered
// through the same shell and grid. The rest of the legacy dashboard of app.js
// is never touched from here.

import { breakpointFor, columnsFor, storesPositions } from "../grid/breakpoints.js";
import { packWidgets } from "../grid/geometry.js";
import { createGrid } from "../grid/grid-engine.js";
import { createShell } from "../shell/app-shell.js";
import { errorMessage, mountWidget } from "../shell/error-boundary.js";
import { createVocab } from "../shell/vocabulary.js";
import {
  describeLayoutError,
  exportLayout,
  importLayoutDocument,
  parseLayoutDocument,
  resetLayout,
  saveLayout,
  toLayoutDocument,
} from "./persistence.js";
import { loadRegistry, manifestFor } from "./registry.js";
import {
  fetchResolvedLayout,
  hiddenReasonLabel,
  normalizeLayoutAnswer,
  sourceLabel,
} from "./resolver.js";
import { createToday } from "./today.js";
import { createHistory } from "./history.js";
import { createIntegrations } from "./integrations.js";
import { createAuditor } from "./auditor.js";
import { describeValidation, validateLayoutDocument } from "./validator.js";

/**
 * The migrated sections of the legacy dashboard, in the order the legacy home
 * shows them: the M1 widgets first, then the M2 extraction of the remaining
 * sections of the page. Every id here has a renderer in ui/widgets/renderers.js.
 */
export const LEGACY_HOME_WIDGETS = Object.freeze([
  "seal.form",
  "history.table",
  "kpi.counter",
  "anchor.status",
  "tenant.keys",
  "admin.users",
  "nav.quick",
]);

/** Whether a manifest admits `role` (the same rule the layout validator uses). */
export function admitsRole(manifest, role) {
  if (!role || !Array.isArray(manifest?.roles) || manifest.roles.length === 0) return true;
  return manifest.roles.some((admitted) => String(admitted).toLowerCase() === String(role).toLowerCase());
}

/**
 * The screen each capability opens in the shell (DESIGN.md §13): the
 * capability nav is the profile's, so a screen is reached exactly when the
 * profile enables its capability and lists it in `ui.nav`.
 *
 * `admin.users` opens S10 Integraciones (the tenant key, the invitations and
 * the MCP endpoint are the tenant's integration surface) and `audit.export`
 * opens S11 Auditor (the read-only browsing and the evidence package the
 * audit.export widget represents). The legacy home has no profile and no nav,
 * so it never reaches any of them.
 */
export const SCREEN_BY_CAPABILITY = Object.freeze({
  "attestation.history": "history",
  "admin.users": "integrations",
  "audit.export": "auditor",
});

/**
 * The legacy home layout (profile = null): the migrated widgets sized from
 * their manifests and packed at the breakpoint's column count - the same shape
 * `normalizeLayoutAnswer` gives a gateway layout. `role` filters the widgets
 * the way the profile resolver does (an Owner-only section is not composed for
 * another role). Pure, so the legacy composition is tested without a DOM.
 */
export function legacyLayoutWidgets(registry, breakpoint = "desktop", { role = null } = {}) {
  const columns = columnsFor(breakpoint);
  const positioned = storesPositions(breakpoint);
  const entries = LEGACY_HOME_WIDGETS.map((widgetId) => {
    const manifest = manifestFor(registry, widgetId);
    if (!admitsRole(manifest, role)) return null;
    const min = manifest?.minSize ?? { w: 1, h: 1 };
    const size = manifest?.defaultSize ?? { w: 4, h: 4 };
    return {
      id: widgetId,
      widgetId,
      config: null,
      x: null,
      y: null,
      w: positioned ? size.w : columns,
      h: size.h,
      minW: min.w,
      minH: min.h,
      defaultW: size.w,
      defaultH: size.h,
      locked: false,
      required: false,
      titleKey: manifest?.titleKey ?? null,
      capability: manifest?.capability ?? null,
      breakpoint,
    };
  });
  return packWidgets(entries.filter(Boolean), { columns });
}

function downloadJson(filename, data) {
  const text = JSON.stringify(data, null, 2);
  const blob = new Blob([text], { type: "application/json" });
  const url = URL.createObjectURL(blob);
  const link = document.createElement("a");
  link.href = url;
  link.download = filename;
  link.textContent = filename;
  document.body.appendChild(link);
  link.click();
  link.remove();
  setTimeout(() => URL.revokeObjectURL(url), 0);
}

/**
 * Mounts the widget home into `host`.
 *
 * Options: `host`, `profile`, `profileId`, `legacy` (profile = null: the
 * migrated sections as the legacy home), `identity`, `renderers` (Map of
 * widgetId to `mount(container, ctx)`), `api` (gateway helpers handed to the
 * renderers), `fetchLayout` (the resolver call, injectable for tests),
 * `onSwitchView(viewId, label)`, `onLogout`, `onSettings`. Returns
 * `{ refresh, destroy, getBreakpoint, getLayout, getWidgetHandle, notify }`;
 * `refresh` resolves to false when the gateway answers the legacy shape in
 * profile mode.
 */
export function mountWidgetHome(options) {
  const { host, profile, profileId, identity, legacy = false, sessionToken = null } = options;
  const renderers = options.renderers ?? new Map();
  const api = options.api ?? {};
  const fetchLayout = options.fetchLayout ?? fetchResolvedLayout;
  const vocab = createVocab(profile?.vocabulary ?? {});
  const capabilities = new Set(profile?.capabilities?.items ?? []);
  const role = String(identity?.role ?? "");
  const navItems = profile?.ui?.nav ?? [];

  let breakpoint = breakpointFor(window.innerWidth);
  let registry = null;
  let resolved = null;
  let filteredCapability = null;
  let toolbar = null;
  let today = null;
  let history = null;
  let integrations = null;
  let auditor = null;
  let resizeTimer = null;
  const widgetBoundaries = new Map();

  host.replaceChildren();
  host.classList.add("nx-home-view");

  const shell = createShell({
    vocab,
    tenantName: identity?.tenantName ?? identity?.tenantId ?? "",
    profileName: profile?.name ?? profileId ?? "",
    identity,
    navItems,
    commands: buildCommands(),
    onNavigate: (item) => selectCapability(item.capability),
    onLogout: () => options.onLogout?.(),
    onSettings: () => options.onSettings?.(),
    onCommand: (command) => command.run?.(),
  });

  const grid = createGrid({
    vocab,
    columns: columnsFor(breakpoint),
    positions: storesPositions(breakpoint),
    mountWidget: (widget, container) => mountCard(widget, container),
    onChange: () => {},
    onCommit: () => void commit(),
    onCancel: () => setMode("view"),
  });

  toolbar = createToolbar();
  const hiddenNotice = document.createElement("p");
  hiddenNotice.className = "muted nx-home__hidden";
  hiddenNotice.hidden = true;

  const gridHost = document.createElement("div");
  gridHost.className = "nx-home__grid-host";
  gridHost.appendChild(grid.element);

  // S2 Hoy (DESIGN.md §13): the profile home opens with the screen's title
  // row, its key figures, the recent records and the quick actions; the
  // resolved widget layout follows. The legacy home (profile = null) is
  // unchanged: it has no profile to summarize and no today screen.
  if (!legacy) {
    today = createToday({
      document: host.ownerDocument,
      vocab,
      profile,
      identity,
      api,
      onRegister: () => focusRegister(),
      onNavigate: (capability) => selectCapability(capability),
    });
    // S5 Historial / S6 Detalle (DESIGN.md §13): the History screen is a view of
    // the shell, reached through the profile's `attestation.history` nav entry.
    // The legacy home has no profile and no nav, so it never mounts it.
    history = createHistory({
      document: host.ownerDocument,
      vocab,
      profile,
      api,
      perms: {
        canExport: capabilities.has("bundle.export") || capabilities.has("audit.export"),
      },
      onNavigate: (capability) => selectCapability(capability),
    });
    // S10 Integraciones and S11 Auditor (DESIGN.md §13): two more views of the
    // shell, reached through the profile nav like S5. Both only exist for a
    // profile tenant; the legacy home below never sees them.
    integrations = createIntegrations({
      document: host.ownerDocument,
      vocab,
      profile,
      profileId,
      identity,
      api,
      onNavigate: (capability) => selectCapability(capability),
    });
    auditor = createAuditor({
      document: host.ownerDocument,
      vocab,
      profile,
      profileId,
      identity,
      api,
    });
  }

  // The shell owns the region (DESIGN.md §13): the today screen, the history
  // screen, the integrations and auditor screens, the toolbar and the grid are
  // its main content, not siblings of the shell.
  shell.main.append(
    ...[today?.element, history?.element, integrations?.element, auditor?.element, toolbar.bar, hiddenNotice, gridHost].filter(Boolean),
  );
  host.append(shell.element);
  window.addEventListener("resize", onResize);

  function setStatus(text) {
    toolbar.status.textContent = text ?? "";
  }

  function setMode(next) {
    // The legacy home is fixed: no layout to edit, save or cancel.
    if (legacy) return;
    if (next === "edit" && !storesPositions(breakpoint)) {
      setStatus(vocab("grid.desktop_only", "Positions are edited on the desktop breakpoint."));
      return;
    }
    grid.setMode(next);
    const editing = next === "edit";
    toolbar.edit.hidden = editing;
    toolbar.save.hidden = !editing;
    toolbar.cancel.hidden = !editing;
    if (editing) {
      setStatus(vocab("grid.edit_hint", "Drag a widget by its header, resize from the corner, or use the keyboard."));
    }
  }

  function applyAnswer(answer) {
    const normalized = normalizeLayoutAnswer(answer, { registry, breakpoint });
    if (normalized.legacy) return false;
    resolved = normalized;
    renderLayout();
    return true;
  }

  function renderLayout() {
    if (!resolved) return;
    toolbar.sourcePill.textContent = `${vocab("grid.source", "Source:")} ${sourceLabel(resolved.source, vocab)}`;
    toolbar.sourcePill.dataset.source = resolved.source;
    renderHidden();
    const admitted = admittedWidgets(resolved.widgets);
    const widgets = filteredCapability
      ? admitted.filter((widget) => widget.capability === filteredCapability)
      : admitted;
    grid.setWidgets(widgets);
  }

  /**
   * Defense in depth over the gateway's resolution (blueprint UI §7): a widget
   * is only mounted when the active profile enables its capability and the
   * role is admitted by its manifest. The legacy home has no profile; its
   * composition is already filtered by role.
   */
  function admittedWidgets(widgets) {
    if (legacy || !profile) return widgets;
    return widgets.filter((widget) => {
      const manifest = manifestFor(registry, widget.widgetId);
      if (!manifest) return true;
      if (!capabilities.has(manifest.capability)) return false;
      return admitsRole(manifest, role);
    });
  }

  function renderHidden() {
    const hidden = resolved?.hidden ?? [];
    hiddenNotice.hidden = hidden.length === 0;
    hiddenNotice.textContent = hidden.length
      ? `${vocab("grid.hidden", "Widgets not available in this profile:")} ${hidden
          .map((entry) => `${entry.widgetId} (${hiddenReasonLabel(entry.reason, vocab)})`)
          .join(", ")}`
      : "";
  }

  function selectCapability(capability) {
    filteredCapability =
      filteredCapability === capability || capability === null ? null : capability;
    shell.setActiveNav(filteredCapability);
    renderLayout();
    showScreen(SCREEN_BY_CAPABILITY[filteredCapability] ?? "home");
  }

  /**
   * Which screen the main region shows: the S5 History screen, the S10
   * Integrations screen or the S11 Auditor screen when their nav entry is
   * active, the profile home (S2 Hoy + the grid) otherwise. The grid keeps its
   * filtered widgets either way - hiding a region never lies about what it holds.
   */
  function showScreen(screen) {
    if (legacy) return;
    const name = screen ?? "home";
    history?.setActive(name === "history");
    integrations?.setActive(name === "integrations");
    auditor?.setActive(name === "auditor");
    if (today) today.element.hidden = name !== "home";
    toolbar.bar.hidden = name !== "home";
    gridHost.hidden = name !== "home";
  }

  /**
   * S2's primary action (DESIGN.md §13): "Registrar" narrows the layout to the
   * sealing widgets and focuses the first one. A profile without one says so
   * instead of filtering the grid to nothing.
   */
  function focusRegister() {
    if (legacy || !resolved) return;
    const sealWidget = resolved.widgets.find((widget) => widget.capability === "attestation.seal");
    if (!sealWidget) {
      setStatus(vocab("today.no_seal_widget", "This profile has no sealing widget."));
      return;
    }
    filteredCapability = "attestation.seal";
    shell.setActiveNav(filteredCapability);
    renderLayout();
    showScreen("home");
    grid.focusWidget(sealWidget.id);
  }

  async function refresh() {
    if (!registry) {
      try {
        registry = await loadRegistry();
      } catch {
        registry = { widgets: {} };
      }
    }
    if (legacy) {
      // profile = null: the legacy home is composed locally; the gateway has
      // no layout to resolve for this tenant.
      resolved = {
        legacy: true,
        profileId: null,
        breakpoint,
        source: "legacy",
        widgets: legacyLayoutWidgets(registry, breakpoint, { role }),
        hidden: [],
      };
      renderLayout();
      return true;
    }
    const answer = await fetchLayout({ profileId, breakpoint });
    if (!answer.ok) {
      setStatus(`${vocab("grid.load_failed", "The layout could not be loaded:")} ${answer.error}`);
      return false;
    }
    const applied = applyAnswer(answer.answer);
    if (applied) void today?.refresh();
    return applied;
  }

  function clientCheck(document) {
    // Without the registry there is nothing to check against; the gateway
    // still validates every saved or imported document.
    if (!registry || Object.keys(registry.widgets ?? {}).length === 0) return null;
    const check = validateLayoutDocument(document, {
      registry,
      capabilities: [...capabilities],
      role,
      columns: columnsFor(document.breakpoint),
    });
    return check.ok ? null : describeValidation(check);
  }

  async function commit() {
    if (grid.getMode() !== "edit") return;
    const problem = clientCheck(toLayoutDocument(grid.getWidgets(), breakpoint));
    if (problem) {
      setStatus(problem);
      shell.notifications.notify({ level: "error", message: problem });
      return;
    }
    setStatus(vocab("grid.saving", "Saving..."));
    try {
      const response = await saveLayout(grid.getWidgets(), breakpoint);
      if (!response.ok) {
        const message = describeLayoutError(response.json);
        setStatus(`${vocab("grid.save_failed", "The layout could not be saved:")} ${message}`);
        shell.notifications.notify({ level: "error", message });
        return;
      }
      applyAnswer(response.json);
      setMode("view");
      setStatus(vocab("grid.saved", "Layout saved."));
      shell.notifications.notify({ message: vocab("grid.saved", "Layout saved.") });
    } catch (error) {
      setStatus(errorMessage(error));
    }
  }

  async function resetCurrent() {
    setStatus("");
    const response = await resetLayout(breakpoint);
    if (!response.ok) {
      setStatus(describeLayoutError(response.json));
      return;
    }
    applyAnswer(response.json);
    setMode("view");
    setStatus(vocab("grid.reset_done", "Layout reset to the profile default."));
  }

  async function exportCurrent() {
    setStatus("");
    const response = await exportLayout(breakpoint);
    if (!response.ok) {
      setStatus(describeLayoutError(response.json));
      return;
    }
    downloadJson(`nexus-layout-${breakpoint}.json`, response.json);
    setStatus(vocab("grid.exported", "Layout exported."));
  }

  async function importFile(input) {
    const file = input.files?.[0];
    input.value = "";
    if (!file) return;
    const parsed = parseLayoutDocument(await file.text());
    if (!parsed.ok) {
      setStatus(vocab("grid.import_bad_json", "The file is not a layout JSON document."));
      return;
    }
    const problem = clientCheck(parsed.document);
    if (problem) {
      setStatus(problem);
      return;
    }
    setStatus("");
    const response = await importLayoutDocument(parsed.document);
    if (!response.ok) {
      setStatus(describeLayoutError(response.json));
      return;
    }
    applyAnswer(response.json);
    setStatus(vocab("grid.imported", "Layout imported."));
  }

  function createToolbar() {
    const bar = document.createElement("div");
    bar.className = "nx-home__toolbar";
    bar.setAttribute("role", "toolbar");
    bar.setAttribute("aria-label", vocab("grid.toolbar", "Layout"));

    const sourcePill = document.createElement("span");
    sourcePill.className = "pill pill-muted nx-home__source";
    sourcePill.dataset.source = "";

    const status = document.createElement("span");
    status.className = "nx-home__status";
    status.setAttribute("aria-live", "polite");

    const button = (action, label, variant = "obsidian") => {
      const element = document.createElement("button");
      element.type = "button";
      element.className = `kk-bevel-btn kk-bevel-btn--${variant}`;
      element.dataset.action = action;
      element.textContent = label;
      return element;
    };
    const edit = button("edit", vocab("grid.edit", "Edit layout"), "cobalt");
    const save = button("save", vocab("grid.save", "Save"), "cobalt");
    const cancel = button("cancel", vocab("grid.cancel", "Cancel"));
    const reset = button("reset", vocab("grid.reset", "Reset to the profile layout"));
    const exportButton = button("export", vocab("grid.export", "Export"));
    const importButton = button("import", vocab("grid.import", "Import"));
    const importInput = document.createElement("input");
    importInput.type = "file";
    importInput.accept = "application/json,.json";
    importInput.hidden = true;

    save.hidden = true;
    cancel.hidden = true;
    if (legacy) {
      // A tenant without a profile has no stored layout: the legacy home is
      // fixed and the gateway refuses layout writes (profile_required).
      for (const control of [edit, reset, exportButton, importButton]) control.hidden = true;
    }

    edit.addEventListener("click", () => setMode("edit"));
    save.addEventListener("click", () => void commit());
    cancel.addEventListener("click", () => grid.cancel());
    reset.addEventListener("click", () => void resetCurrent());
    exportButton.addEventListener("click", () => void exportCurrent());
    importButton.addEventListener("click", () => importInput.click());
    importInput.addEventListener("change", () => void importFile(importInput));

    bar.append(sourcePill, edit, save, cancel, reset, exportButton, importButton, importInput, status);
    return { bar, sourcePill, status, edit, save, cancel, reset, exportButton, importButton, importInput };
  }

  function buildCommands() {
    const navCommands = navItems.map((item) => ({
      id: `nav:${item.capability}`,
      label: vocab(item.label_key ?? item.labelKey, item.capability),
      capability: item.capability,
      run: () => selectCapability(item.capability),
    }));
    const settingsCommand = {
      id: "shell:settings",
      label: vocab("shell.settings", "Settings"),
      run: () => options.onSettings?.(),
    };
    // The legacy home has no stored layout: layout commands would only fail
    // with profile_required, so they are not offered.
    if (legacy) return [...navCommands, settingsCommand];
    return [
      ...navCommands,
      {
        id: "layout:edit",
        label: vocab("command.edit_layout", "Edit layout"),
        run: () => setMode("edit"),
      },
      {
        id: "layout:reset",
        label: vocab("command.reset_layout", "Reset to the profile layout"),
        run: () => void resetCurrent(),
      },
      {
        id: "layout:export",
        label: vocab("command.export_layout", "Export layout"),
        run: () => void exportCurrent(),
      },
      {
        id: "layout:import",
        label: vocab("command.import_layout", "Import layout"),
        run: () => toolbar?.importInput?.click(),
      },
      settingsCommand,
    ];
  }

  function mountCard(widget, container) {
    const boundary = mountWidget({
      container,
      widgetId: widget.widgetId,
      vocab,
      render: ({ container: body }) => {
        const renderer = renderers.get(widget.widgetId);
        if (typeof renderer === "function") {
          return renderer(body, {
            widgetId: widget.widgetId,
            widget,
            config: widget.config ?? {},
            vocab,
            api,
            // Key material of the offline queue's integrity check (never sent).
            sessionToken,
            // The active profile, for the widgets that generate themselves from
            // it (the S3 Registrar); the legacy home has none.
            profile: legacy ? null : profile,
            perms: {
              role,
              canSeal: capabilities.has("attestation.seal"),
              canExport: capabilities.has("bundle.export"),
              canAdmin: capabilities.has("admin.users"),
              canViewPii: role.toLowerCase() === "owner",
            },
            navigate: (viewId, label) => options.onSwitchView?.(viewId, label),
            actions: {},
            telemetry: { emit() {} },
          });
        }
        return placeholder(widget);
      },
      onError: (error) => {
        shell.notifications.notify({
          level: "error",
          message: `${widget.widgetId}: ${errorMessage(error)}`,
        });
      },
    });
    widgetBoundaries.set(widget.widgetId, boundary);
    return boundary;
  }

  function placeholder(widget) {
    const empty = document.createElement("div");
    empty.className = "nx-widget-empty";
    empty.dataset.testid = `widget-empty-${widget.widgetId}`;
    const title = document.createElement("p");
    title.className = "nx-widget-empty__title";
    title.textContent = vocab("widget.empty", "No renderer is available for this widget in this build.");
    const meta = document.createElement("p");
    meta.className = "ds-metadata";
    meta.textContent = widget.capability
      ? `${widget.widgetId} · ${widget.capability}`
      : widget.widgetId;
    empty.append(title, meta);
    if (widget.config && Object.keys(widget.config).length > 0) {
      const config = document.createElement("pre");
      config.className = "nx-widget-empty__config";
      config.textContent = JSON.stringify(widget.config, null, 2);
      empty.appendChild(config);
    }
    return empty;
  }

  function onResize() {
    if (resizeTimer) clearTimeout(resizeTimer);
    resizeTimer = setTimeout(() => {
      const next = breakpointFor(window.innerWidth);
      if (next === breakpoint) return;
      if (
        grid.getMode() === "edit" &&
        grid.isDirty() &&
        !window.confirm(vocab("grid.discard_confirm", "Discard unsaved layout changes?"))
      ) {
        return;
      }
      breakpoint = next;
      grid.setMode("view");
      setMode("view");
      grid.setColumns(columnsFor(breakpoint), storesPositions(breakpoint));
      void refresh();
    }, 200);
  }

  return {
    refresh,
    getBreakpoint: () => breakpoint,
    getLayout: () => resolved,
    /** The S2 Hoy screen handle, or null in the legacy home. */
    getToday: () => today,
    /** The S5/S6 History screen handle, or null in the legacy home. */
    getHistory: () => history,
    /** The S10 Integrations screen handle, or null in the legacy home. */
    getIntegrations: () => integrations,
    /** The S11 Auditor screen handle, or null in the legacy home. */
    getAuditor: () => auditor,
    /** The widgets the grid actually mounted (after the admission gate). */
    getWidgets: () => grid.getWidgets(),
    /** The mounted widget's handle (from its renderer), or null. */
    getWidgetHandle(widgetId) {
      return widgetBoundaries.get(widgetId)?.getHandle?.() ?? null;
    },
    /** A shell notification, for loaders whose widget is not mounted. */
    notify(notification) {
      return shell.notifications.notify(notification);
    },
    /** The gateway link state shown in the top bar (§13); app.js owns the truth. */
    setLinkState(level) {
      shell.setLinkState(level);
    },
    destroy() {
      widgetBoundaries.clear();
      today?.destroy();
      today = null;
      history?.destroy();
      history = null;
      integrations?.destroy();
      integrations = null;
      auditor?.destroy();
      auditor = null;
      window.removeEventListener("resize", onResize);
      if (resizeTimer) clearTimeout(resizeTimer);
      grid.destroy();
      shell.destroy();
      host.replaceChildren();
      host.classList.remove("nx-home-view");
    },
  };
}
