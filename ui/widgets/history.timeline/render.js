// The recent-records timeline (capability attestation.history): the Chain
// grouped by day (DESIGN.md §12, §10.4), the compact history of S2 Hoy (§13).
//
// Renderer contract: see ui/widgets/seal.form/render.js - `mount(container,
// ctx) -> { destroy() }`, container-scoped references only.
//
// Data: the tenant's own receipt log (GET /v1/acp/receipts) through
// ctx.api.listTenantReceipts. The five states of §11.11 are written: empty,
// loading, error, no permission and offline (the last loaded copy stays
// visible). The Chain keeps the log's own order (oldest first), so a gap, a
// correction or a cut is drawn and named instead of hidden.

import { renderChain } from "../../design/chain.js";
import { SEAL_TEXT } from "../../design/seal.js";
import {
  abbreviateHash,
  formatReceiptTime,
  receiptRow,
  receiptState,
  receiptsFrom,
} from "../history.table/render.js";

const DEFAULT_VOCAB = (key, fallback) => fallback ?? key;

/** Badge tone of a seal state (§15: the tone only reinforces the written state). */
const STATE_TONE = Object.freeze({
  verified: "ok",
  not_anchored: "warn",
  unknown_issuer: "warn",
  invalid: "danger",
  queued: "info",
  sealing: "info",
});

/**
 * The §11.11 state of one receipts answer: `{ state, rows, code }` with
 * `state` one of `data`, `empty`, `loading`, `error`, `forbidden`, `offline`.
 * A missing answer (`null`) is offline: no request could be made.
 */
export function receiptsView(response) {
  if (!response) return { state: "offline", rows: [], code: "" };
  if (!response.ok) {
    if (response.status === 403) return { state: "forbidden", rows: [], code: "HTTP 403" };
    if (!response.status) return { state: "offline", rows: [], code: "" };
    return { state: "error", rows: [], code: `HTTP ${response.status}: ${response.text ?? ""}` };
  }
  const answer = response.json;
  if (answer && answer.available === false) {
    return { state: "error", rows: [], code: String(answer.error ?? "unavailable") };
  }
  const rows = receiptsFrom(answer).map(receiptRow);
  return { state: rows.length ? "data" : "empty", rows, code: "" };
}

/**
 * The rows grouped by local day, oldest first (the Chain's own order):
 * `[{ key, label, rows }]`. `label` is empty when a record has no usable date;
 * the renderer then writes the reason instead of a made-up date.
 */
export function groupByDay(rows) {
  const days = [];
  for (const row of [...rows].sort((a, b) => a.seq - b.seq)) {
    const date = row.ts ? new Date(row.ts) : null;
    const valid = date !== null && !Number.isNaN(date.getTime());
    const key = valid ? date.toDateString() : "";
    let day = days[days.length - 1];
    if (!day || day.key !== key) {
      day = {
        key,
        label: valid ? new Intl.DateTimeFormat(undefined, { dateStyle: "medium" }).format(date) : "",
        rows: [],
      };
      days.push(day);
    }
    day.rows.push(row);
  }
  return days;
}

function element(document, tag, className, text) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
}

function button(document, label, variant, onClick) {
  const node = element(document, "button", "nx-button", label);
  node.type = "button";
  node.dataset.variant = variant;
  node.addEventListener("click", onClick);
  return node;
}

/** A `span.nx-hash` (§11.13): the code and its copy button. */
function hashElement(document, value) {
  const root = element(document, "span", "nx-hash");
  root.append(element(document, "span", "nx-hash__text", String(value)));
  const copy = element(document, "button", "nx-hash__copy", "Copy");
  copy.type = "button";
  copy.addEventListener("click", async () => {
    try {
      const clipboard = globalThis.navigator?.clipboard;
      if (!clipboard?.writeText) throw new Error("no clipboard");
      await clipboard.writeText(String(value));
      copy.textContent = "Copied";
      copy.dataset.copied = "true";
    } catch {
      copy.textContent = "Could not copy";
      copy.dataset.copied = "false";
    }
  });
  root.append(copy);
  return root;
}

export function mount(container, ctx = {}) {
  const document = container.ownerDocument;
  const vocab = ctx.vocab ?? DEFAULT_VOCAB;
  const api = ctx.api ?? {};

  const root = element(document, "div", "nx-timeline");
  const status = element(document, "p", "nx-timeline__status");
  status.setAttribute("aria-live", "polite");
  const stateHost = element(document, "div", "nx-state-host");
  const daysHost = element(document, "div", "nx-timeline__days");
  root.append(status, stateHost, daysHost);
  container.append(root);

  let lastRows = [];
  let lastLoadedAt = null;
  let destroyed = false;

  function badge(state) {
    const node = element(document, "span", "nx-badge", vocab(`state.${state}`, SEAL_TEXT[state]));
    if (STATE_TONE[state]) node.dataset.tone = STATE_TONE[state];
    return node;
  }

  function renderDays(rows) {
    daysHost.replaceChildren();
    const newest = [...rows].sort((a, b) => b.seq - a.seq)[0]?.id;
    groupByDay(rows).forEach((day, index) => {
      const section = element(document, "section", "nx-timeline__day");
      section.append(
        element(document, "h3", "nx-timeline__date", day.label || vocab("timeline.no_date", "No date")),
      );
      if (index > 0) {
        section.append(
          element(document, "p", "nx-timeline__continues", vocab("timeline.continues", "Continues the previous day")),
        );
      }
      const records = day.rows.map((row) => ({
        id: row.id,
        seq: row.seq,
        hash: row.hash,
        prevHash: row.prevHash,
        logId: row.session,
        label: `#${row.seq} ${abbreviateHash(row.hash)}`.trim(),
      }));
      const fragment = renderChain(records, { document, vocab, current: newest });
      const list = fragment.childNodes[0];
      [...(list?.children ?? [])].forEach((item, position) => {
        const row = day.rows[position];
        const state = receiptState(row);
        const meta = element(document, "span", "nx-timeline__meta");
        meta.append(
          element(document, "span", "nx-timeline__time", row.ts ? formatReceiptTime(row.ts) : "—"),
          badge(state),
        );
        item.append(meta);
      });
      section.append(fragment);
      daysHost.append(section);
    });
  }

  function showState(view) {
    stateHost.replaceChildren();
    const block = element(document, "div", "nx-state");
    block.dataset.state = view.state;
    // §15: polite for results; the retry stays available, so no assertive alert.
    block.setAttribute("role", "status");
    const actions = element(document, "div", "nx-state__actions");
    if (view.state === "loading") {
      block.append(element(document, "p", "nx-state__title", vocab("timeline.loading", "Loading records...")));
      for (let line = 0; line < 3; line += 1) block.append(element(document, "div", "nx-skeleton"));
    } else if (view.state === "empty") {
      block.append(element(document, "p", "nx-state__title", vocab("empty.history", "Your sealed records appear here")));
      block.append(element(document, "p", "nx-state__body", vocab("claim.integrity", "Proves it has not changed, not that it is true")));
      actions.append(button(document, vocab("timeline.empty_action", "Refresh"), "secondary", () => void refresh()));
    } else if (view.state === "error") {
      block.append(element(document, "p", "nx-state__title", vocab("timeline.error", "The records could not be loaded")));
      block.append(element(document, "p", "nx-state__body", vocab("error.generic", "Not completed. Retry or copy the code")));
      if (view.code) block.append(hashElement(document, view.code));
      actions.append(button(document, vocab("timeline.retry", "Retry"), "secondary", () => void refresh()));
    } else if (view.state === "forbidden") {
      block.append(element(document, "p", "nx-state__title", vocab("error.forbidden", "No permission. Ask the owner")));
      block.append(element(document, "p", "nx-state__body", vocab("timeline.forbidden", "No permission to read the records. Ask an Owner for access.")));
    } else if (view.state === "offline") {
      block.append(element(document, "p", "nx-state__title", vocab("history.offline", "Offline")));
      const loaded = lastLoadedAt
        ? `${vocab("history.last_loaded", "Last loaded")} ${formatReceiptTime(lastLoadedAt.toISOString())}`
        : "";
      block.append(
        element(
          document,
          "p",
          "nx-state__body",
          `${vocab("timeline.offline_body", "The last loaded copy stays visible; new records load when the connection returns.")} ${loaded}`.trim(),
        ),
      );
      actions.append(button(document, vocab("timeline.retry", "Retry"), "secondary", () => void refresh()));
    }
    if (actions.childNodes.length) block.append(actions);
    stateHost.append(block);
  }

  /** Paints one normalized view; called by the shell that resolved the data. */
  function paintView(view) {
    if (destroyed) return;
    status.textContent = "";
    if (view?.state === "data" || view?.state === "empty") {
      lastRows = view.rows;
      lastLoadedAt = new Date();
    }
    if (view?.state === "offline" && lastRows.length) {
      // §11.11 offline: what is loaded stays visible, and the reason is written.
      renderDays(lastRows);
      showState(view);
      return;
    }
    daysHost.replaceChildren();
    if (view?.state === "data") {
      stateHost.replaceChildren();
      renderDays(view.rows);
      return;
    }
    showState(view ?? { state: "offline" });
  }

  async function refresh() {
    if (destroyed) return null;
    paintView({ state: "loading" });
    let response = null;
    if (typeof api.listTenantReceipts === "function") {
      try {
        response = await api.listTenantReceipts();
      } catch {
        response = { ok: false, status: 0, json: null, text: "" };
      }
    }
    if (destroyed) return null;
    const view = receiptsView(response);
    paintView(view);
    return view;
  }

  return {
    elements: { root, status, stateHost, daysHost },
    paintView,
    refresh,
    destroy() {
      destroyed = true;
      container.replaceChildren();
    },
  };
}
