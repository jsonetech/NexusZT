// S2 Hoy (DESIGN.md §13): the profile home screen. The title row carries the
// org ▸ space context and the region's primary action; the key figures
// (§11.12) are the four S2 items - pending, deviations, last sealed, anchoring
// - and the recent records are the compact history, with the quick actions of
// the profile.
//
// Every data region designs the five states of §11.11 and reads its real data
// through ctx.api: the tenant receipt log (GET /v1/acp/receipts), the active
// profile (GET /v1/profile) and the published landmark
// (GET /v1/landmarks/latest, an existing route - no route is added here).
// Without data a figure is an em dash and a reason, never an invented zero.

import { icon } from "../design/icons.js";
import { capabilityIcon } from "../shell/app-shell.js";
import { mount as mountProfileSummary } from "../widgets/profile.summary/render.js";
import { mount as mountTimeline, receiptsView } from "../widgets/history.timeline/render.js";
import { receiptState } from "../widgets/history.table/render.js";

/** The four S2 items, in the document's order; §11.12 allows no fifth. */
export const FIGURES = Object.freeze(["pending", "deviations", "last_sealed", "anchor"]);

/** §11.12: at most four key figures per row. */
export const MAX_FIGURES_PER_ROW = 4;

/** Label of each figure (key, English fallback). */
const FIGURE_LABELS = Object.freeze({
  pending: ["today.figure.pending", "Pending"],
  deviations: ["today.figure.deviations", "Deviations"],
  last_sealed: ["today.figure.last_sealed", "Last sealed"],
  anchor: ["today.figure.anchor", "Anchoring"],
});

function element(document, tag, className, text) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
}

/** Local date and time of one timestamp (ISO string, Unix ms, or Unix seconds), or null when invalid (§14). */
export function formatWhen(ts) {
  if (ts === null || ts === undefined || ts === "") return null;
  const numeric = typeof ts === "number" ? ts : /^\d+$/.test(String(ts)) ? Number(ts) : null;
  const value = numeric !== null && Number.isFinite(numeric) && numeric > 0 && numeric < 1e12 ? numeric * 1000 : ts;
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return null;
  return {
    date: new Intl.DateTimeFormat(undefined, { dateStyle: "medium" }).format(date),
    time: new Intl.DateTimeFormat(undefined, { timeStyle: "short" }).format(date),
  };
}

/**
 * Builds the S2 screen. Options: `document`, `vocab`, `profile` (the active
 * profile document), `identity` (`{ role, tenantName, tenantId }`), `api`
 * (`{ listTenantReceipts, getProfile, gwRequest }`), `onRegister()` and
 * `onNavigate(capability)`.
 *
 * Returns `{ element, figures, refresh, destroy }`; `refresh` loads the
 * receipts and the landmark and repaints every region.
 */
export function createToday(options = {}) {
  const { vocab = (key, fallback) => fallback ?? key, profile = null, identity = null } = options;
  const api = options.api ?? {};
  const document = options.document ?? globalThis.document;
  const role = String(identity?.role ?? "");

  const elementRoot = element(document, "section", "nx-today");
  elementRoot.setAttribute("aria-labelledby", "nx-today-title");

  // ------------------------------------------------------------- title row

  const head = element(document, "header", "nx-today__head");
  const heading = element(document, "div", "nx-today__heading");
  const title = element(document, "h1", "nx-today__title", vocab("today.title", "Today"));
  title.setAttribute("id", "nx-today-title");
  const context = element(document, "div", "nx-today__context");
  context.dataset.testid = "today-context";
  const org = element(
    document,
    "span",
    "nx-today__org",
    identity?.tenantName ?? identity?.tenantId ?? "",
  );
  const separator = element(document, "span", "nx-today__sep", "›");
  separator.setAttribute("aria-hidden", "true");
  context.append(org, separator);
  const summary = mountProfileSummary(context, { vocab, api, profile, compact: true });
  heading.append(title, context);

  const register = element(document, "button", "nx-button", vocab("today.register", "Register"));
  register.type = "button";
  register.dataset.variant = "primary";
  register.dataset.action = "register";
  register.addEventListener("click", () => options.onRegister?.());
  head.append(heading, register);

  // ------------------------------------------------------------- key figures

  const figuresSection = element(document, "section", "nx-today__figures");
  figuresSection.setAttribute("aria-label", vocab("today.figures", "Key figures"));
  const figures = new Map();
  for (const id of FIGURES) {
    const root = element(document, "article", "nx-stat nx-today__figure");
    root.dataset.figure = id;
    const value = element(document, "span", "nx-stat__value nx-data", "…");
    const [labelKey, labelFallback] = FIGURE_LABELS[id];
    const label = element(document, "span", "nx-stat__label", vocab(labelKey, labelFallback));
    const period = element(document, "span", "nx-stat__period");
    root.append(value, label, period);
    figuresSection.append(root);
    figures.set(id, { root, value, period });
  }

  function setFigure(id, value, period, { empty = false, tone = null } = {}) {
    const figure = figures.get(id);
    if (!figure) return;
    if (value === null) {
      // §9: the loading shape is a static skeleton of the final answer.
      figure.value.removeAttribute("data-empty");
      figure.value.replaceChildren(element(document, "span", "nx-skeleton nx-today__skeleton"));
    } else {
      figure.value.textContent = value;
      if (empty) figure.value.dataset.empty = "true";
      else figure.value.removeAttribute("data-empty");
    }
    figure.period.textContent = period ?? "";
    if (tone) figure.root.dataset.tone = tone;
    else figure.root.removeAttribute("data-tone");
  }

  // A view without data: every figure is "—" and the reason, never 0 (§11.12).
  function paintNoFigures(reason) {
    for (const id of ["pending", "deviations", "last_sealed"]) {
      setFigure(id, "—", reason, { empty: true });
    }
  }

  function paintReceiptFigures(view) {
    if (view.state === "loading") {
      for (const id of ["pending", "deviations", "last_sealed"]) {
        setFigure(id, null, vocab("today.figure.loading", "loading"));
      }
      return;
    }
    if (view.state === "data") {
      const states = view.rows.map(receiptState);
      const pending = states.filter((state) => state !== "verified").length;
      const deviations = states.filter((state) => state === "invalid").length;
      const newest = [...view.rows].sort((a, b) => b.seq - a.seq)[0];
      const when = formatWhen(newest?.ts);
      setFigure("pending", String(pending), vocab("today.figure.pending_reason", "not verified"), {
        tone: pending > 0 ? "warn" : "ok",
      });
      setFigure(
        "deviations",
        String(deviations),
        vocab("today.figure.deviations_reason", "do not match"),
        { tone: deviations > 0 ? "danger" : null },
      );
      setFigure("last_sealed", when ? when.date : "—", when ? when.time : vocab("today.figure.no_date", "no date"), {
        empty: !when,
      });
      return;
    }
    const reason =
      view.state === "empty"
        ? vocab("today.figure.no_records", "no records yet")
        : view.state === "forbidden"
          ? vocab("today.figure.no_permission", "no permission")
          : view.state === "offline"
            ? vocab("today.figure.offline", "offline")
            : vocab("today.figure.no_data", "could not load");
    paintNoFigures(reason);
  }

  function paintAnchor(state, landmark = null) {
    if (state === "loading") {
      setFigure("anchor", null, vocab("today.figure.loading", "loading"));
      return;
    }
    if (state === "data") {
      const when = formatWhen(landmark?.fetched_at);
      const size = Number(landmark?.tree_size);
      setFigure(
        "anchor",
        Number.isFinite(size) ? String(size) : "—",
        [vocab("today.figure.anchor_reason", "tree size"), when?.time].filter(Boolean).join(" · "),
        { tone: Number.isFinite(size) ? "ok" : null, empty: !Number.isFinite(size) },
      );
      return;
    }
    const reason =
      state === "empty"
        ? vocab("today.figure.anchor_empty", "no landmark published yet")
        : state === "forbidden"
          ? vocab("today.figure.no_permission", "no permission")
          : state === "unavailable"
            ? vocab("today.figure.anchor_unavailable", "anchoring is not available in this view")
            : state === "offline"
              ? vocab("today.figure.offline", "offline")
              : vocab("today.figure.no_data", "could not load");
    setFigure("anchor", "—", reason, { empty: true });
  }

  // ------------------------------------------------------------- recent records

  const columns = element(document, "div", "nx-today__cols");
  const recent = element(document, "section", "nx-panel nx-today__recent");
  recent.setAttribute("aria-labelledby", "nx-today-recent-title");
  const recentHead = element(document, "div", "nx-panel__head");
  const recentTitle = element(document, "h2", "nx-panel__title", vocab("today.recent", "Recent records"));
  recentTitle.setAttribute("id", "nx-today-recent-title");
  const historyAction = element(document, "button", "nx-button", vocab("today.recent_action", "History"));
  historyAction.type = "button";
  historyAction.dataset.variant = "secondary";
  historyAction.addEventListener("click", () => options.onNavigate?.("attestation.history"));
  recentHead.append(recentTitle, historyAction);
  const timelineHost = element(document, "div", "nx-today__timeline");
  recent.append(recentHead, timelineHost);
  const timeline = mountTimeline(timelineHost, {
    vocab,
    api,
    perms: { role },
    widgetId: "history.timeline",
  });

  // ------------------------------------------------------------- quick actions

  const actionsPanel = element(document, "section", "nx-panel nx-today__actions");
  actionsPanel.setAttribute("aria-labelledby", "nx-today-actions-title");
  const actionsHead = element(document, "div", "nx-panel__head");
  const actionsTitle = element(document, "h2", "nx-panel__title", vocab("today.actions", "Quick actions"));
  actionsTitle.setAttribute("id", "nx-today-actions-title");
  actionsHead.append(actionsTitle);
  const actionList = element(document, "div", "nx-today__actions-list");
  const navItems = Array.isArray(profile?.ui?.nav) ? profile.ui.nav.slice(0, 6) : [];
  if (navItems.length === 0) {
    actionList.append(
      element(document, "p", "nx-field__help", vocab("today.actions_empty", "This profile declares no quick actions.")),
    );
  }
  for (const item of navItems) {
    const action = element(document, "button", "nx-button nx-today__action");
    action.type = "button";
    action.dataset.variant = "secondary";
    action.dataset.capability = item.capability;
    const glyph = icon(capabilityIcon(item.capability));
    const label = element(
      document,
      "span",
      null,
      vocab(item.label_key ?? item.labelKey, item.capability),
    );
    action.append(glyph, label);
    action.addEventListener("click", () => options.onNavigate?.(item.capability));
    actionList.append(action);
  }
  actionsPanel.append(actionsHead, actionList);

  columns.append(recent, actionsPanel);
  elementRoot.append(head, figuresSection, columns);

  // ------------------------------------------------------------- data

  let lastView = null;
  let destroyed = false;

  function applyView(view) {
    lastView = view;
    paintReceiptFigures(view);
    timeline.paintView(view);
  }

  async function loadReceipts() {
    let response = null;
    if (typeof api.listTenantReceipts === "function") {
      try {
        response = await api.listTenantReceipts();
      } catch {
        response = { ok: false, status: 0, json: null, text: "" };
      }
    }
    if (destroyed) return;
    const view = receiptsView(response);
    if (view.state === "offline" && lastView && lastView.state === "data") {
      // §11.11 offline: the last copy stays, and the reason is written.
      paintReceiptFigures(lastView);
      for (const id of ["pending", "deviations", "last_sealed"]) {
        const figure = figures.get(id);
        if (figure) {
          figure.period.textContent = `${figure.period.textContent} · ${vocab("today.figure.offline", "offline")}`;
        }
      }
      timeline.paintView(view);
      return view;
    }
    applyView(view);
    return view;
  }

  async function loadAnchor() {
    paintAnchor("loading");
    if (typeof api.gwRequest !== "function") {
      paintAnchor("unavailable");
      return null;
    }
    let response;
    try {
      response = await api.gwRequest("/v1/landmarks/latest");
    } catch {
      if (!destroyed) paintAnchor("offline");
      return null;
    }
    if (destroyed) return null;
    if (!response?.ok) {
      const state =
        response?.status === 404 || response?.status === 503
          ? "empty"
          : response?.status === 403
            ? "forbidden"
            : response?.status
              ? "error"
              : "offline";
      paintAnchor(state);
      return null;
    }
    const landmark = response.json?.landmark ?? response.json ?? null;
    paintAnchor("data", landmark);
    return landmark;
  }

  async function refresh() {
    if (destroyed) return;
    paintReceiptFigures({ state: "loading" });
    const anchor = loadAnchor();
    const receipts = loadReceipts();
    // The profile is re-read when the shell wired the route; the loaded one
    // already paints the context.
    const profileRefresh = typeof api.getProfile === "function" ? summary.refresh() : Promise.resolve(null);
    await Promise.all([receipts, anchor, profileRefresh]);
  }

  return {
    element: elementRoot,
    figures,
    refresh,
    destroy() {
      destroyed = true;
      timeline.destroy();
      summary.destroy();
      elementRoot.replaceChildren();
    },
  };
}
