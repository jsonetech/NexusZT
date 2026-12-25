// S5 Historial and S6 Detalle (DESIGN.md §13, §24): the History screen of a
// profile tenant, served by the shell's main region and reached through the
// `attestation.history` nav entry. The legacy home (no profile) never mounts
// it, so a legacy tenant keeps its current home exactly.
//
// S5 is the §13 screen: the title row with the region's primary action, the
// filter and the count figure (§11.12), the receipts table (§11.6), the Chain
// (§10.4) and the export. S6 is one record in full: the Seal `md` (§10), the
// full hash in groups of 4 with copy (§22), kind, sequence, previous hash with
// copy, the payload rendered by the schema (label + value, never a raw JSON
// dump as the primary view), the Chain context around the record with the
// verification status of each node (§10.2) and the copy/export actions.
// S7 Compartir is the same record as something to hand out: what is shared and
// what stays hidden, why no link is created on an installation without a
// share-link endpoint, the copies (fingerprint, full hash, previous hash), the
// receipt export and the printable evidence certificate of §17.
//
// The table, the hash element, the Chain records and the data mapping are the
// ones the history.table widget already migrated (ui/widgets/history.table/
// view.js): this screen composes them, it does not reimplement them. Every
// data region designs the five states of §11.11 (empty, loading, error, no
// permission, offline).

import { renderChain as renderChainView } from "../design/chain.js";
import { groupHash } from "../design/format.js";
import { SEAL_TEXT, createSeal, sealSymbol } from "../design/seal.js";
import {
  STATE_TONE,
  abbreviateHash,
  buildReceiptTable,
  button,
  chainRecords,
  copyText,
  createCountFigure,
  createFilterField,
  downloadJson,
  element,
  formatReceiptTime,
  hashElement,
  receiptState,
  receiptsView,
} from "../widgets/history.table/view.js";
import { formatBytes, humanize } from "./registrar.js";

const DEFAULT_VOCAB = (key, fallback) => fallback ?? key;

/** The UTC form of a receipt time (§14: local in the detail, UTC beside it). */
export function utcReceiptTime(ts) {
  if (!ts) return "—";
  const date = new Date(ts);
  if (Number.isNaN(date.getTime())) return String(ts);
  return `${new Intl.DateTimeFormat(undefined, { dateStyle: "medium", timeStyle: "short", timeZone: "UTC" }).format(date)} UTC`;
}

// ---------------------------------------------------------------- payload

/** One payload value as readable text (§22): never a JSON dump. */
export function formatPayloadValue(field = {}, value, vocab = DEFAULT_VOCAB) {
  if (value === null || value === undefined || value === "") return "—";
  if (field.type === "bool") {
    return value ? vocab("history.yes", "Yes") : vocab("history.no", "No");
  }
  if (field.type === "enum") return humanize(String(value));
  if (field.type === "int") {
    const number = Number(value);
    const shown = Number.isFinite(number) ? new Intl.NumberFormat().format(number) : String(value);
    return field.unit ? `${shown} ${field.unit}` : shown;
  }
  if (field.type === "date" || field.type === "time" || field.type === "datetime" || field.type === "datetime-local") {
    const date = value instanceof Date ? value : new Date(value);
    if (!Number.isNaN(date.getTime())) {
      const kind = field.type === "date" ? { dateStyle: "medium" } : field.type === "time" ? { timeStyle: "medium" } : { dateStyle: "medium", timeStyle: "short" };
      return new Intl.DateTimeFormat(undefined, kind).format(date);
    }
  }
  if (field.type === "file" && value && typeof value === "object") {
    const parts = [String(value.name ?? "file"), value.size !== undefined ? formatBytes(value.size) : "", value.sha256 ? abbreviateHash(value.sha256) : ""];
    return parts.filter(Boolean).join(" · ");
  }
  if (Array.isArray(value)) return value.map((entry) => String(entry)).join(" · ");
  if (value && typeof value === "object") {
    return Object.entries(value)
      .map(([key, entry]) => `${humanize(key)}: ${String(entry)}`)
      .join(" · ");
  }
  return String(value);
}

/**
 * The profile schema of one payload: among the schemas whose field names cover
 * every payload key, the tightest one; otherwise the schema with the most
 * covered keys; without a payload, the profile's primary schema.
 */
export function schemaForPayload(profile, payload) {
  const schemas = Array.isArray(profile?.payload_schemas) ? profile.payload_schemas : [];
  const primary = schemas.find((schema) => schema.id === profile?.ui?.primary_schema) ?? schemas[0] ?? null;
  if (!payload || typeof payload !== "object" || Array.isArray(payload)) return primary;
  const keys = Object.keys(payload);
  if (keys.length === 0) return primary;
  let best = null;
  let bestCovered = -1;
  let bestExtra = Infinity;
  for (const schema of schemas) {
    const names = new Set((schema.fields ?? []).map((field) => String(field.name)));
    const covered = keys.filter((key) => names.has(key)).length;
    const extra = names.size - covered;
    const better =
      covered > bestCovered ||
      (covered === bestCovered && extra < bestExtra);
    if (better) {
      best = schema;
      bestCovered = covered;
      bestExtra = extra;
    }
  }
  return bestCovered >= 0 ? best : primary;
}

/**
 * The payload as label/value rows by schema: declared fields first (with their
 * unit, enum and bool wording), then keys the schema does not declare. Nothing
 * is invented: a key the payload lacks is not drawn.
 */
export function payloadFields(profile, payload, vocab = DEFAULT_VOCAB) {
  const schema = schemaForPayload(profile, payload);
  if (!payload || typeof payload !== "object") return { schemaId: schema?.id ?? "", rows: [] };
  const rows = [];
  const seen = new Set();
  for (const field of schema?.fields ?? []) {
    if (!Object.hasOwn(payload, field.name)) continue;
    seen.add(field.name);
    rows.push({ label: humanize(field.name), value: formatPayloadValue(field, payload[field.name], vocab) });
  }
  for (const [key, value] of Object.entries(payload)) {
    if (seen.has(key)) continue;
    rows.push({ label: humanize(key), value: formatPayloadValue({}, value, vocab) });
  }
  return { schemaId: schema?.id ?? "", rows };
}

// ---------------------------------------------------------------- the screen

/**
 * Builds S5/S6 into the element it returns. Options: `document`, `vocab`,
 * `profile` (the active profile document), `api` (`{ listTenantReceipts,
 * listReceipts }`), `perms` (`{ canExport }`), `onNavigate(capability)` (the
 * empty state's Register action) and `download(filename, data)` (injectable
 * for tests; defaults to a JSON file download).
 *
 * Returns `{ element, refresh, setActive, open, back, showList, destroy }`.
 * `setActive(true)` shows the screen and loads the log; `setActive(false)`
 * returns to whatever the shell shows instead.
 */
export function createHistory(options = {}) {
  const document = options.document ?? globalThis.document;
  const vocab = options.vocab ?? DEFAULT_VOCAB;
  const api = options.api ?? {};
  const profile = options.profile ?? null;
  const perms = options.perms ?? {};
  const text = (key, fallback) => vocab(key, fallback);
  const download = options.download ?? ((filename, data) => downloadJson(document, filename, data));
  // The certificate prints through the browser; tests inject the call.
  const print = options.print ?? (() => globalThis.print?.());

  let rows = [];
  let lastAnswer = null;
  let lastLoaded = null;
  let lastView = null;
  let currentId = null;
  let view = "list";
  let filter = "";
  let direction = "desc";
  let offline = false;
  let rowElements = new Map();
  let shareActionElement = null;
  let printActionElement = null;
  let certificateElement = null;
  let destroyed = false;

  const root = element(document, "section", "nx-history");
  root.dataset.testid = "history-screen";
  root.dataset.view = "list";
  root.setAttribute("aria-labelledby", "nx-history-title");
  root.hidden = true;

  // ------------------------------------------------------------- title row

  const head = element(document, "header", "nx-history__head");
  const heading = element(document, "div", "nx-history__heading");
  const backButton = button(document, text("history.back", "Back to history"), "ghost", () => goBack());
  backButton.classList.add("nx-history__back");
  backButton.hidden = true;
  const title = element(document, "h1", "nx-history__title", text("history.screen.title", "History"));
  title.id = "nx-history-title";
  const context = element(document, "p", "nx-history__context");
  context.hidden = true;
  heading.append(backButton, title, context);
  const headActions = element(document, "div", "nx-history__actions");
  const exportButton = button(document, text("history.export", "Export"), "primary", () => exportCurrent());
  if (perms.canExport === false) {
    exportButton.disabled = true;
    exportButton.title = text("history.export_forbidden", "Your role cannot export records.");
  }
  headActions.append(exportButton);
  head.append(heading, headActions);

  // ------------------------------------------------------------- S5 list

  const listSection = element(document, "section", "nx-history__list");
  listSection.setAttribute("aria-label", text("history.list", "Receipt history"));
  const tools = element(document, "div", "nx-receipts__tools");
  const { field: filterField } = createFilterField({
    document,
    vocab,
    id: "nx-history-filter",
    onInput: (value) => {
      filter = value;
      renderList();
    },
  });
  const figure = createCountFigure({ document, vocab });
  tools.append(filterField, figure.root);
  const listState = element(document, "div", "nx-state-host");
  const tableHost = element(document, "div");
  const chainHost = element(document, "section", "nx-receipts__chain");
  listSection.append(tools, listState, tableHost, chainHost);

  // ------------------------------------------------------------- S6 detail

  const recordSection = element(document, "section", "nx-history__record");
  recordSection.hidden = true;
  recordSection.setAttribute("aria-labelledby", "nx-history-title");
  const recordState = element(document, "div", "nx-state-host");
  const recordBody = element(document, "div", "nx-history__record-body");
  recordSection.append(recordState, recordBody);
  recordSection.addEventListener("keydown", (event) => {
    // §21: Esc closes the detail and returns the focus to its row.
    if (event.key === "Escape" && view === "detail") {
      event.preventDefault?.();
      back();
    }
  });

  // ------------------------------------------------------------- S7 Compartir

  // The share view of one record: what goes out and what stays hidden, the
  // real actions, and the §17 certificate (hidden on screen, printed alone).
  const shareSection = element(document, "section", "nx-history__share");
  shareSection.hidden = true;
  shareSection.setAttribute("aria-labelledby", "nx-history-title");
  shareSection.addEventListener("keydown", (event) => {
    if (event.key === "Escape" && view === "share") {
      event.preventDefault?.();
      closeShare();
    }
  });

  const live = element(document, "p", "nx-seal-live nx-sr-only");
  live.setAttribute("aria-live", "polite");

  root.append(head, listSection, recordSection, shareSection, live);

  // ------------------------------------------------------------- the views

  function showList() {
    view = "list";
    currentId = null;
    clearCertificate();
    root.dataset.view = "list";
    listSection.hidden = false;
    recordSection.hidden = true;
    shareSection.hidden = true;
    backButton.hidden = true;
    context.hidden = true;
    exportButton.hidden = false;
    title.textContent = text("history.screen.title", "History");
    exportButton.textContent = text("history.export", "Export");
    for (const node of rowElements.values()) node.removeAttribute("aria-current");
  }

  /** Opens S6 for one record and focuses its back action. */
  function open(rowId) {
    currentId = rowId;
    view = "detail";
    clearCertificate();
    root.dataset.view = "detail";
    listSection.hidden = true;
    recordSection.hidden = false;
    shareSection.hidden = true;
    backButton.hidden = false;
    exportButton.hidden = false;
    exportButton.textContent = text("history.export_record", "Export record");
    for (const [id, node] of rowElements) {
      if (id === currentId) node.setAttribute("aria-current", "true");
      else node.removeAttribute("aria-current");
    }
    paintDetail();
    backButton.focus();
    return true;
  }

  /** Returns from S6 to S5, restoring the focus to the row that was open. */
  function back() {
    const id = currentId;
    showList();
    rowElements.get(id)?.focus();
  }

  /** The back action of the head: S7 returns to S6, S6 returns to S5. */
  function goBack() {
    if (view === "share") {
      closeShare();
      return;
    }
    back();
  }

  function matchingRows() {
    const query = filter.trim().toLowerCase();
    return rows.filter(
      (row) =>
        !query ||
        [row.hash, row.kind, row.rule, row.session, row.kid].some((value) =>
          String(value).toLowerCase().includes(query),
        ),
    );
  }

  function sortedRows() {
    const factor = direction === "asc" ? 1 : -1;
    return [...matchingRows()].sort((a, b) => (a.seq - b.seq || a.id.localeCompare(b.id)) * factor);
  }

  function renderList() {
    tableHost.replaceChildren();
    chainHost.replaceChildren();
    const list = sortedRows();
    figure.value.textContent = String(list.length);
    figure.label.textContent = filter.trim()
      ? `${text("history.count", "receipts")} (${rows.length})`
      : text("history.count", "receipts");
    if (!rows.length) return;
    if (!list.length) {
      tableHost.append(element(document, "p", "nx-state__body", text("history.filter_empty", "No receipt matches the filter.")));
      return;
    }
    const built = buildReceiptTable({
      document,
      vocab,
      rows: list,
      current: currentId,
      direction,
      onActivate: (row) => open(row.id),
      onSort: () => {
        direction = direction === "asc" ? "desc" : "asc";
        renderList();
      },
    });
    rowElements = built.rows;
    tableHost.append(built.wrap);
    tableHost.append(
      element(document, "p", "nx-field__help", text("history.row_hint", "Activate a row (Enter) to see its detail.")),
    );
    chainHost.append(element(document, "p", "nx-receipts__chain-title", text("history.chain", "Chain")));
    chainHost.append(
      renderChainView(chainRecords(list), {
        document,
        vocab,
        filtered: Boolean(filter.trim()),
        current: currentId,
      }),
    );
  }

  /** Paints one of the five list states (§11.11); `keep` leaves the last copy. */
  function paintListState(state, { code = "", keep = false, action = null } = {}) {
    listState.replaceChildren();
    if (!keep) {
      tableHost.replaceChildren();
      chainHost.replaceChildren();
    }
    const block = element(document, "div", "nx-state");
    block.dataset.state = state;
    // §15: polite for results; the retry stays available, so no assertive alert.
    block.setAttribute("role", "status");
    const actions = element(document, "div", "nx-state__actions");
    if (state === "loading") {
      block.append(element(document, "p", "nx-state__title", text("history.loading", "Loading receipts...")));
      // §24 S5: six skeleton rows with the shape of the final table.
      for (let line = 0; line < 6; line += 1) block.append(element(document, "div", "nx-skeleton"));
      figure.value.textContent = "—";
      figure.root.title = text("history.loading", "Loading receipts...");
    } else if (state === "empty") {
      figure.value.textContent = "0";
      figure.root.title = "";
      block.append(element(document, "p", "nx-state__title", text("empty.history", "Your sealed records appear here")));
      block.append(element(document, "p", "nx-state__body", text("claim.integrity", "Proves it has not changed, not that it is true")));
      actions.append(
        action ??
          button(document, text("history.empty_action", "Refresh"), "secondary", () => void refresh()),
      );
    } else if (state === "error") {
      figure.value.textContent = "—";
      figure.root.title = code || text("error.generic", "Not completed. Retry or copy the code");
      block.append(element(document, "p", "nx-state__title", text("history.error", "The receipts could not be loaded")));
      block.append(element(document, "p", "nx-state__body", text("error.generic", "Not completed. Retry or copy the code")));
      if (code) block.append(hashElement(document, { shown: code, full: code, vocab }));
      actions.append(button(document, text("history.refresh", "Refresh"), "secondary", () => void refresh()));
    } else if (state === "forbidden") {
      figure.value.textContent = "—";
      figure.root.title = text("error.forbidden", "No permission. Ask the owner");
      block.append(element(document, "p", "nx-state__title", text("error.forbidden", "No permission. Ask the owner")));
      block.append(element(document, "p", "nx-state__body", text("history.forbidden", "No permission to read the receipts. Ask an Owner for access.")));
    } else if (state === "offline") {
      figure.value.textContent = rows.length ? String(rows.length) : "—";
      figure.root.title = text("history.offline", "Offline");
      block.append(element(document, "p", "nx-state__title", text("history.offline", "Offline")));
      const loaded = lastLoaded
        ? `${text("history.last_loaded", "Last loaded")} ${formatReceiptTime(lastLoaded.toISOString())}`
        : "";
      block.append(
        element(
          document,
          "p",
          "nx-state__body",
          `${text("history.offline_body", "The last loaded copy stays visible; new receipts load when the connection returns.")} ${loaded}`.trim(),
        ),
      );
      actions.append(button(document, text("history.refresh", "Refresh"), "secondary", () => void refresh()));
    }
    if (actions.childNodes.length) block.append(actions);
    listState.append(block);
  }

  /** The five states of S6 (§11.11, §24): the record region answers them too. */
  function paintRecordState(state, { code = "" } = {}) {
    recordState.replaceChildren();
    recordBody.replaceChildren();
    const block = element(document, "div", "nx-state");
    block.dataset.state = state;
    block.setAttribute("role", "status");
    const actions = element(document, "div", "nx-state__actions");
    if (state === "loading") {
      block.append(element(document, "p", "nx-state__title", text("history.record_loading", "Loading the record...")));
      // The Seal's skeleton: its plate and the shape of the final face, no invented verdict.
      const skeleton = element(document, "div", "nx-seal nx-history__seal-skeleton");
      skeleton.setAttribute("aria-hidden", "true");
      const mark = element(document, "div", "nx-skeleton nx-history__seal-mark");
      const lines = element(document, "div", "nx-history__seal-lines");
      for (let line = 0; line < 3; line += 1) lines.append(element(document, "div", "nx-skeleton"));
      skeleton.append(mark, lines);
      block.append(skeleton);
    } else if (state === "empty") {
      block.append(element(document, "p", "nx-state__title", text("history.record_empty", "This record does not exist or you have no access to it.")));
      actions.append(button(document, text("history.back", "Back to history"), "secondary", () => back()));
    } else if (state === "forbidden") {
      block.append(element(document, "p", "nx-state__title", text("error.forbidden", "No permission. Ask the owner")));
      block.append(element(document, "p", "nx-state__body", text("history.forbidden", "No permission to read the receipts. Ask an Owner for access.")));
      actions.append(button(document, text("history.back", "Back to history"), "secondary", () => back()));
    } else if (state === "offline") {
      block.append(element(document, "p", "nx-state__title", text("history.offline", "Offline")));
      block.append(
        element(
          document,
          "p",
          "nx-state__body",
          text("history.offline_body", "The last loaded copy stays visible; new receipts load when the connection returns."),
        ),
      );
      actions.append(button(document, text("history.refresh", "Refresh"), "secondary", () => void refresh()));
    } else {
      block.append(element(document, "p", "nx-state__title", text("history.error", "The receipts could not be loaded")));
      block.append(element(document, "p", "nx-state__body", text("error.generic", "Not completed. Retry or copy the code")));
      if (code) block.append(hashElement(document, { shown: code, full: code, vocab }));
      actions.append(button(document, text("history.refresh", "Refresh"), "secondary", () => void refresh()));
    }
    if (actions.childNodes.length) block.append(actions);
    recordState.append(block);
  }

  // ------------------------------------------------------------- S6 body

  function paintDetail() {
    recordState.replaceChildren();
    recordBody.replaceChildren();
    const row = rows.find((entry) => entry.id === currentId) ?? null;
    if (!row) {
      context.hidden = true;
      paintRecordState("empty");
      return;
    }
    const state = receiptState(row);
    const verdict = text(`state.${state}`, SEAL_TEXT[state]);
    title.textContent = `${text("history.detail.title", "Receipt")} #${row.seq}`;
    context.textContent = [row.kind, formatReceiptTime(row.ts)].filter(Boolean).join(" · ");
    context.hidden = !context.textContent;
    live.textContent = `${title.textContent}: ${verdict}`;

    if (offline) {
      recordBody.append(
        element(
          document,
          "p",
          "nx-state__body nx-history__offline",
          `${text("history.offline", "Offline")}: ${text("history.offline_body", "The last loaded copy stays visible; new receipts load when the connection returns.")}`,
        ),
      );
    }

    const sealHost = element(document, "div", "nx-history__seal");
    sealHost.append(
      createSeal(
        {
          state,
          verdict,
          meta: [formatReceiptTime(row.ts), row.problem].filter(Boolean).join(" · "),
          hash: abbreviateHash(row.hash),
          size: "md",
        },
        document,
      ),
    );

    const copyAction = button(document, text("history.copy_hash", "Copy hash"), "secondary", () => {
      void copyText(row.hash, copyAction, vocab);
    });

    const grid = element(document, "div", "nx-history__record-grid");
    const main = element(document, "div", "nx-history__record-main");
    const aside = element(document, "aside", "nx-history__record-aside");

    // Data: one dt/dd per field, hashes grouped by 4 with copy (§22).
    const data = element(document, "dl", "nx-session nx-history__data");
    const addField = (label, value, { hash = false } = {}) => {
      if (!value) return;
      const wrapper = document.createElement("div");
      wrapper.append(element(document, "dt", null, label));
      const dd = document.createElement("dd");
      if (hash) dd.append(hashElement(document, { shown: groupHash(value), full: value, vocab }));
      else dd.append(document.createTextNode(String(value)));
      wrapper.append(dd);
      data.append(wrapper);
    };
    const yes = (value) => (value === null ? "" : value ? text("history.yes", "Yes") : text("history.no", "No"));
    addField(text("history.detail.hash", "Payload hash"), row.hash, { hash: true });
    addField(text("history.detail.prev", "Previous hash"), row.prevHash, { hash: true });
    addField(text("history.detail.kind", "Kind"), row.kind);
    addField(text("history.detail.seq", "Sequence"), String(row.seq));
    addField(text("history.detail.time", "Sealed at"), row.ts ? formatReceiptTime(row.ts) : "");
    addField(text("history.detail.rule", "Rule"), row.rule);
    addField(text("history.detail.session", "Session"), row.session);
    addField(text("history.detail.kid", "Key id"), row.kid);
    const algSummary =
      Array.isArray(row.signingAlgorithms) && row.signingAlgorithms.length > 0
        ? row.signingAlgorithms.join(" + ")
        : row.alg;
    addField(text("history.detail.algorithm", "Algorithms"), algSummary);
    addField(text("history.detail.signature", "Signature"), row.signature, { hash: true });
    addField(text("history.detail.public_key", "Public key"), row.publicKey, { hash: true });
    addField(text("history.detail.self", "Self-consistent"), yes(row.selfConsistent));
    addField(text("history.detail.trusted", "Signed by the trusted key"), yes(row.trusted));
    if (row.problem) {
      const wrapper = document.createElement("div");
      wrapper.append(element(document, "dt", null, text("history.detail.problem", "Problem")));
      const dd = document.createElement("dd");
      dd.append(element(document, "span", "nx-field__error", row.problem));
      wrapper.append(dd);
      data.append(wrapper);
    }

    // Payload by schema: label + value, the commitment when the log keeps none.
    const payloadBlock = element(document, "section", "nx-history__payload");
    payloadBlock.append(element(document, "h2", "nx-history__section-title", text("history.detail.payload", "Payload")));
    if (row.payload) {
      const { schemaId, rows: fields } = payloadFields(profile, row.payload, vocab);
      if (schemaId) payloadBlock.append(element(document, "p", "nx-field__help", `${text("history.detail.schema", "Schema")}: ${schemaId}`));
      const list = element(document, "dl", "nx-session");
      for (const entry of fields) {
        const wrapper = document.createElement("div");
        wrapper.append(element(document, "dt", null, entry.label));
        const dd = document.createElement("dd");
        dd.append(document.createTextNode(entry.value));
        wrapper.append(dd);
        list.append(wrapper);
      }
      payloadBlock.append(list);
    } else {
      payloadBlock.append(
        element(
          document,
          "p",
          "nx-field__help",
          text("history.detail.no_payload", "The log keeps only the payload commitment, not the payload itself."),
        ),
      );
      if (row.commitment) {
        const list = element(document, "dl", "nx-session");
        const wrapper = document.createElement("div");
        wrapper.append(element(document, "dt", null, text("history.detail.commitment", "Payload commitment")));
        const dd = document.createElement("dd");
        dd.append(hashElement(document, { shown: groupHash(row.commitment), full: row.commitment, vocab }));
        wrapper.append(dd);
        list.append(wrapper);
        payloadBlock.append(list);
      }
    }

    // The Chain context: the record with its neighbours and each node's state.
    const chainBlock = element(document, "section", "nx-history__chain-context");
    chainBlock.append(element(document, "h2", "nx-history__section-title", text("history.detail.chain", "Chain context")));
    const ordered = [...rows].sort((a, b) => a.seq - b.seq);
    const at = ordered.findIndex((entry) => entry.id === row.id);
    if (ordered.length < 2 || at === -1) {
      chainBlock.append(element(document, "p", "nx-field__help", text("history.detail.chain_single", "This record is alone in the loaded log.")));
    } else {
      const around = ordered.slice(Math.max(0, at - 1), Math.min(ordered.length, at + 2));
      const fragment = renderChainView(chainRecords(around), { document, vocab, current: row.id });
      const list = fragment.childNodes[0];
      [...list.children].forEach((item, index) => {
        const entry = around[index];
        const nodeState = receiptState(entry);
        const badge = element(document, "span", "nx-badge", text(`state.${nodeState}`, SEAL_TEXT[nodeState]));
        if (STATE_TONE[nodeState]) badge.dataset.tone = STATE_TONE[nodeState];
        item.append(badge);
      });
      chainBlock.append(fragment);
    }

    // Technical detail: the raw receipt, collapsed (never the primary view).
    const technical = element(document, "details", "nx-history__technical");
    technical.append(element(document, "summary", null, text("history.detail.technical", "Technical detail")));
    const pre = element(document, "pre", "nx-code");
    pre.textContent = JSON.stringify(row.raw ?? {}, null, 2);
    technical.append(pre);

    main.append(data, payloadBlock, technical);
    aside.append(chainBlock);
    grid.append(main, aside);
    const shareAction = button(document, text("history.share.action", "Share"), "primary", () => openShare());
    shareAction.dataset.testid = "share-record";
    shareActionElement = shareAction;
    const detailActions = element(document, "div", "nx-history__actions nx-history__record-actions");
    detailActions.append(copyAction, shareAction);
    // §13 S6's primary action is Compartir: the head's export steps down to
    // secondary while the detail is open (it stays primary on S5).
    exportButton.dataset.variant = "secondary";
    recordBody.append(sealHost, detailActions, grid);
  }

  // ------------------------------------------------------------- S7 Compartir

  /** Opens S7 for the record S6 shows. */
  function openShare() {
    const row = rows.find((entry) => entry.id === currentId);
    if (!row) return false;
    view = "share";
    root.dataset.view = "share";
    recordSection.hidden = true;
    shareSection.hidden = false;
    backButton.hidden = false;
    // The certificate is the region's real action; the head export is repeated
    // inside S7, so the head hides it instead of offering it twice.
    exportButton.hidden = true;
    title.textContent = `${text("history.share.title", "Share receipt")} #${row.seq}`;
    paintShare(row);
    printActionElement?.focus?.();
    return true;
  }

  /** Returns from S7 to S6 of the same record. */
  function closeShare() {
    if (!currentId) {
      showList();
      return;
    }
    view = "detail";
    root.dataset.view = "detail";
    shareSection.hidden = true;
    recordSection.hidden = false;
    exportButton.hidden = false;
    clearCertificate();
    const row = rows.find((entry) => entry.id === currentId);
    if (row) {
      title.textContent = `${text("history.detail.title", "Receipt")} #${row.seq}`;
      paintDetail();
    }
    shareActionElement?.focus?.();
  }

  /** Paints S7: what is shared, what stays hidden, why, and the actions. */
  function paintShare(row) {
    shareSection.replaceChildren();
    const state = receiptState(row);

    const summary = element(document, "div", "nx-history__share-summary");
    const shared = element(document, "section", "nx-history__share-block");
    shared.append(element(document, "h2", "nx-history__section-title", text("history.share.shared", "What is shared")));
    const sharedList = element(document, "ul", "nx-history__share-list");
    sharedList.append(
      element(
        document,
        "li",
        null,
        text(
          "history.share.shared_receipt",
          "The signed receipt: its payload hash, signature, public key, kind, sequence and dates.",
        ),
      ),
    );
    shared.append(sharedList);

    const kept = element(document, "section", "nx-history__share-block");
    kept.append(element(document, "h2", "nx-history__section-title", text("history.share.hidden", "What stays hidden")));
    const keptList = element(document, "ul", "nx-history__share-list");
    keptList.append(
      element(
        document,
        "li",
        null,
        text("history.share.hidden_payload", "The attested payload: the log keeps only its commitment, not the data."),
      ),
      element(
        document,
        "li",
        null,
        text("history.share.hidden_session", "Your session and tenant credentials: nothing shared here names them."),
      ),
    );
    kept.append(keptList);

    const noLink = element(
      document,
      "p",
      "nx-history__share-expiry",
      text(
        "history.share.no_link",
        "This installation has no share-link endpoint, so no link is created and nothing expires. Share the record by copying its hash, exporting the receipt, or printing the certificate.",
      ),
    );
    summary.append(shared, kept, noLink);

    const actions = element(document, "div", "nx-history__actions nx-history__share-actions");
    const copyFingerprint = button(document, text("history.share.copy_fingerprint", "Copy fingerprint"), "secondary", () => {
      void copyText(abbreviateHash(row.hash), copyFingerprint, vocab);
    });
    const copyFull = button(document, text("history.copy_hash", "Copy hash"), "secondary", () => {
      void copyText(row.hash, copyFull, vocab);
    });
    const copyPrevious = row.prevHash
      ? button(document, text("history.share.copy_prev", "Copy previous hash"), "secondary", () => {
          void copyText(row.prevHash, copyPrevious, vocab);
        })
      : null;
    const exportAction = button(document, text("history.export_record", "Export record"), "secondary", () => {
      if (row.raw) download("nexus-receipt.json", row.raw);
    });
    const printAction = button(document, text("history.share.print", "Print certificate"), "primary", () => print());
    printAction.dataset.testid = "share-print";
    printActionElement = printAction;
    actions.append(...[copyFingerprint, copyFull, copyPrevious, exportAction, printAction].filter(Boolean));

    shareSection.append(summary, actions);
    mountCertificate(row, state);
  }

  /**
   * The §17 certificate is a print view, not screen content: it hangs off the
   * body so the print stylesheet can hide everything else and show it alone
   * (a nested block could never escape a hidden ancestor). It is removed as
   * soon as S7 closes, so it always reflects the record that was open.
   */
  function mountCertificate(row, state) {
    clearCertificate();
    certificateElement = certificate(row, state);
    document.body.append(certificateElement);
  }

  function clearCertificate() {
    certificateElement?.remove();
    certificateElement = null;
  }

  /**
   * The §17 evidence certificate: A4, monochrome when printed, with the record
   * number, the data table, the author and both dates, the Seal's state at
   * print time with the check date, the full hash in groups of 4, what it
   * proves and does not prove, and the source-of-truth footer.
   *
   * It is hidden on screen (the print stylesheet shows it alone), so it always
   * reflects the record that was open when it was built. A verified state is
   * never printed as "Verified" alone: the verdict carries its date and key.
   */
  function certificate(row, state) {
    const verdict = text(`state.${state}`, SEAL_TEXT[state]);
    const checked = new Date();
    const checkedLocal = formatReceiptTime(checked.toISOString());
    const cert = element(document, "article", "nx-certificate");
    cert.dataset.state = state;
    cert.setAttribute("aria-label", text("history.share.certificate", "Evidence certificate"));

    const head = element(document, "header", "nx-certificate__head");
    const brand = element(document, "p", "nx-certificate__brand");
    brand.append(sealSymbol("sealed", document), element(document, "span", "nx-certificate__brand-name", "NEXUS·ZT"));
    head.append(
      brand,
      element(document, "p", "nx-certificate__number", `${text("history.certificate.record", "Record no.")} ${row.seq}`),
    );

    const title = element(
      document,
      "h2",
      "nx-certificate__title",
      row.kind ? humanize(row.kind) : text("history.detail.title", "Receipt"),
    );

    const columns = element(document, "div", "nx-certificate__columns");
    const table = element(document, "table", "nx-certificate__table");
    table.append(element(document, "caption", "nx-sr-only", text("history.certificate.data", "Record data")));
    const tbody = document.createElement("tbody");
    const fields = [
      [text("history.detail.hash", "Payload hash"), groupHash(row.hash)],
      [text("history.detail.prev", "Previous hash"), groupHash(row.prevHash)],
      [text("history.detail.kind", "Kind"), row.kind ? humanize(row.kind) : ""],
      [text("history.detail.seq", "Sequence"), String(row.seq)],
      [text("history.detail.time", "Sealed at"), row.ts ? formatReceiptTime(row.ts) : ""],
      [text("history.detail.rule", "Rule"), row.rule],
      [text("history.detail.session", "Session"), row.session],
      [text("history.detail.kid", "Key id"), row.kid],
    ].filter(([, value]) => value);
    for (const [label, value] of fields) {
      const tr = document.createElement("tr");
      tr.append(element(document, "th", null, label), element(document, "td", null, value));
      tbody.append(tr);
    }
    table.append(tbody);

    const author = element(document, "div", "nx-certificate__author");
    author.append(element(document, "h3", null, text("history.certificate.author", "Author")));
    author.append(element(document, "p", "nx-certificate__author-key", row.kid || "unknown"));
    author.append(
      element(
        document,
        "p",
        null,
        `${text("history.certificate.local", "Local")}: ${row.ts ? formatReceiptTime(row.ts) : "—"}`,
      ),
    );
    author.append(
      element(document, "p", null, `${text("history.certificate.utc", "UTC")}: ${utcReceiptTime(row.ts)}`),
    );
    columns.append(table, author);

    const seal = element(document, "div", "nx-certificate__seal");
    seal.append(sealSymbol(state, document));
    const printedState =
      state === "verified"
        ? `${verdict} · ${row.ts ? formatReceiptTime(row.ts) : "no date"} · ${row.kid || "unknown key"}`
        : verdict;
    seal.append(
      element(
        document,
        "p",
        "nx-certificate__seal-state",
        `${text("history.certificate.state", "State at print")}: ${printedState}`,
      ),
      element(
        document,
        "p",
        "nx-certificate__seal-date",
        `${text("history.certificate.checked", "Checked")}: ${checkedLocal}`,
      ),
    );

    const hash = element(document, "div", "nx-certificate__hash");
    hash.append(element(document, "p", "nx-certificate__label", text("history.certificate.full_hash", "Full hash")));
    hash.append(element(document, "code", "nx-certificate__hash-value", groupHash(row.hash)));

    const claims = element(document, "div", "nx-certificate__claims");
    const proves = element(document, "section");
    proves.append(element(document, "h3", null, text("history.certificate.proves", "What it proves")));
    const provesList = element(document, "ul");
    provesList.append(
      element(
        document,
        "li",
        null,
        text(
          "history.certificate.proves_line",
          "That the record existed with this content when it was printed: its Ed25519 signature matches the public key it embeds, and its hash continues the previous record's chain.",
        ),
      ),
    );
    proves.append(provesList);
    const notProves = element(document, "section");
    notProves.append(element(document, "h3", null, text("history.certificate.not_proves", "What it does not prove")));
    const notProvesList = element(document, "ul");
    notProvesList.append(
      element(
        document,
        "li",
        null,
        text(
          "history.certificate.not_proves_line",
          "That the attested fact is true, or that the key belongs to who the paper says: check it against the gateway.",
        ),
      ),
    );
    notProves.append(notProvesList);
    claims.append(proves, notProves);

    const footer = element(document, "footer", "nx-certificate__footer");
    footer.append(
      element(document, "p", null, "La fuente de verdad es el paquete verificable, no este papel"),
    );

    cert.append(head, title, columns, seal, hash, claims, footer);
    return cert;
  }

  // ------------------------------------------------------------- the data

  /** Applies one normalized answer to the list and the detail. */
  function applyView(next, response) {
    lastView = next;
    if (next.state === "data" || next.state === "empty") {
      rows = next.rows;
      lastAnswer = response?.json ?? null;
      lastLoaded = new Date();
      offline = false;
    } else if (next.state === "offline") {
      offline = rows.length > 0;
    } else {
      offline = false;
    }

    if (next.state === "data") {
      listState.replaceChildren();
      renderList();
      if (view === "detail") paintDetail();
      if (view === "share") {
        const row = rows.find((entry) => entry.id === currentId);
        if (row) paintShare(row);
        else showList();
      }
      return next;
    }
    if (next.state === "empty") {
      rows = [];
      // §24 S5: the empty state offers the way to fill it - Register - or the
      // reload when the screen has no shell to navigate.
      paintListState("empty", {
        action: options.onNavigate
          ? button(document, text("history.register", "Register"), "secondary", () => options.onNavigate("attestation.seal"))
          : null,
      });
      if (view === "detail") paintRecordState("empty");
      return next;
    }
    if (next.state === "offline") {
      paintListState("offline", { keep: rows.length > 0 });
      if (rows.length) renderList();
      if (view === "detail") {
        if (rows.length) paintDetail();
        else paintRecordState("offline");
      }
      return next;
    }
    paintListState(next.state, { code: next.code });
    if (view === "detail") paintRecordState(next.state === "forbidden" ? "forbidden" : "error", { code: next.code });
    return next;
  }

  async function refresh() {
    if (destroyed) return null;
    paintListState("loading");
    if (view === "detail") paintRecordState("loading");
    const load = api.listTenantReceipts ?? api.listReceipts;
    let response = null;
    if (typeof load === "function") {
      try {
        response = await load();
      } catch {
        response = { ok: false, status: 0, json: null, text: "" };
      }
    } else {
      response = { ok: false, status: 0, json: null, text: "RECEIPTS_API_MISSING" };
    }
    if (destroyed) return null;
    return applyView(receiptsView(response), response);
  }

  function exportCurrent() {
    if (view === "detail") {
      const row = rows.find((entry) => entry.id === currentId);
      if (row?.raw) download("nexus-receipt.json", row.raw);
      return;
    }
    if (lastAnswer !== null) download("nexus-receipts.json", lastAnswer);
  }

  /** Shows or hides the screen as a shell view; showing it loads the log. */
  function setActive(active) {
    const wasActive = !root.hidden;
    root.hidden = !active;
    if (active && !wasActive) {
      showList();
      void refresh();
    }
  }

  // Without a previous answer there is nothing to keep: the first paint is the
  // loading state, and the mount starts hidden until the shell shows it.
  paintListState("loading");

  return {
    element: root,
    refresh,
    setActive,
    open,
    back,
    showList,
    openShare,
    closeShare,
    view: () => view,
    rows: () => rows,
    lastView: () => lastView,
    destroy() {
      destroyed = true;
      clearCertificate();
      root.remove();
    },
  };
}
