// The receipt history widget (capability attestation.history): the Ed25519
// Receipts trigger and its dialog, migrated out of ui/index.html in M1 and
// brought to the design contract in step 7b-2.
//
// Renderer contract: see ui/widgets/seal.form/render.js - `mount(container,
// ctx) -> { destroy() }`, container-scoped references only.
//
// S5 Historial and S6 Detalle (DESIGN.md §13): the dialog holds the receipts
// table (§11.6: fixed header, right-aligned tabular numbers, abbreviated hashes
// with copy, whole-row keyboard activation, aria-sort, a labeled list below
// 420 px), the Chain (§10.4), the detail of the selected receipt (§13 S6) and
// the five states of §11.11. The enhanced regions are built on the first open,
// so the initial dialog (and its frozen M1 snapshot) stays exact; the raw
// answer keeps its own `#acp-receipts-pre`, which is the technical detail of
// §14 (Merkle, checkpoint and TSA text only in the collapsible detail).

import { renderChain as renderChainView } from "../../design/chain.js";
import { SEAL_TEXT, createSeal } from "../../design/seal.js";
import {
  abbreviateHash,
  buildReceiptTable,
  button as sharedButton,
  chainRecords,
  createCountFigure,
  createFilterField,
  downloadJson,
  element as sharedElement,
  formatReceiptTime,
  hashElement as sharedHashElement,
  receiptRow,
  receiptState,
  receiptsFrom,
} from "./view.js";

// The data mapping is shared with the History screen (ui/layout/history.js);
// it stays exported here because the widgets and tests import it from the
// history.table module.
export { abbreviateHash, formatReceiptTime, receiptRow, receiptState, receiptsFrom };

const DEFAULT_VOCAB = (key, fallback) => fallback ?? key;

// ---------------------------------------------------------------- the view

/**
 * The enhanced contents of the receipts dialog. `form` is the dialog form and
 * `output` the raw-answer pre; the new hosts are appended before them on the
 * first call, so nothing exists at mount. `retry` reloads the dialog.
 */
export function createReceiptsView({ document, form, output, actions, vocab, retry, canExport = false }) {
  const text = (key, fallback) => vocab(key, fallback);
  // The shared content module's builders, bound to this dialog's document and
  // vocabulary: the same nodes the History screen uses.
  const element = (tag, className, content) => sharedElement(document, tag, className, content);
  const button = (label, variant, onClick) => sharedButton(document, label, variant, onClick);
  const hashElement = (shown, full) => sharedHashElement(document, { shown, full, vocab });
  const hosts = {};
  let rows = [];
  let current = null;
  let filter = "";
  let sort = { direction: "desc" };
  let lastLoaded = null;
  let lastAnswer = null;
  let countEl = null;
  let countValue = null;
  let countLabel = null;
  let rowElements = new Map();

  function ensure() {
    if (hosts.state) return hosts;
    hosts.state = element("div", "nx-state-host");
    hosts.tools = element("div", "nx-receipts__tools");
    hosts.table = element("div");
    hosts.chain = element("section", "nx-receipts__chain");
    hosts.detail = element("section", "nx-receipt-detail");
    // Re-appending output and actions moves them after the new hosts: the
    // table reads first and the raw answer stays as the technical detail.
    form.append(hosts.state, hosts.tools, hosts.table, hosts.chain, hosts.detail, output, actions);
    if (output) output.classList.add("nx-code");
    buildTools();
    paintDetail(null);
    return hosts;
  }

  function buildTools() {
    const { field, input: filterInput } = createFilterField({
      document,
      vocab,
      id: "acp-receipts-filter",
      onInput: () => {
        filter = filterInput.value;
        renderTable();
        renderChain(matchingRows());
      },
    });
    // The form has method="dialog": Enter in the filter would close it.
    filterInput.addEventListener("keydown", (event) => {
      if (event.key === "Enter") event.preventDefault();
    });
    // §11.12: the receipt count is the view's key figure. Without data it is an
    // em dash with a reason, never an invented zero.
    const figure = createCountFigure({ document, vocab });
    countEl = figure.root;
    countValue = figure.value;
    countLabel = figure.label;
    hosts.tools.append(field, countEl);
    // §13 S5: Export is the region's primary action; the raw answer is what leaves.
    if (canExport) {
      hosts.tools.append(button(text("history.export", "Export"), "primary", exportAnswer));
    }
  }

  /** Downloads the loaded answer as JSON (the same shape the gateway returned). */
  function exportAnswer() {
    if (lastAnswer === null) return;
    downloadJson(document, "nexus-receipts.json", lastAnswer);
  }

  function showState(state, title, body, buttons = [], { keepTable = false } = {}) {
    ensure();
    hosts.state.replaceChildren();
    const block = element("div", "nx-state");
    block.dataset.state = state;
    // §15: polite for results; the retry stays available, so no assertive alert.
    block.setAttribute("role", "status");
    block.append(element("p", "nx-state__title", title));
    if (body) block.append(element("p", "nx-state__body", body));
    if (state === "loading") {
      for (let line = 0; line < 3; line += 1) block.append(element("div", "nx-skeleton"));
    }
    if (buttons.length) {
      const row = element("div", "nx-state__actions");
      for (const entry of buttons) row.append(entry);
      block.append(row);
    }
    hosts.state.append(block);
    if (!keepTable) {
      hosts.table.replaceChildren();
      hosts.chain.replaceChildren();
    }
  }

  function setCount(value, reason = "") {
    if (countValue) countValue.textContent = value;
    if (countEl) countEl.title = reason;
  }

  function paintLoading() {
    ensure();
    setCount("—", text("history.loading", "Loading receipts..."));
    showState("loading", text("history.loading", "Loading receipts..."), null);
  }

  function paintEmpty() {
    setCount("0");
    showState(
      "empty",
      text("empty.history", "Your sealed records appear here"),
      text("claim.integrity", "Proves it has not changed, not that it is true"),
      [button(text("history.empty_action", "Refresh"), "secondary", retry)],
    );
  }

  function paintForbidden() {
    setCount("—", text("error.forbidden", "No permission. Ask the owner"));
    showState("forbidden", text("error.forbidden", "No permission. Ask the owner"), text("history.forbidden", "No permission to read the receipts. Ask an Owner for access."));
  }

  function paintError(code) {
    setCount("—", code ?? text("error.generic", "Not completed. Retry or copy the code"));
    const entries = [button(text("history.refresh", "Refresh"), "secondary", retry)];
    if (code) entries.push(hashElement(code, code));
    showState("error", text("history.error", "The receipts could not be loaded"), text("error.generic", "Not completed. Retry or copy the code"), entries);
  }

  function paintOffline() {
    // The last copy stays on screen with its count; without one there is no figure.
    setCount(rows.length ? String(rows.length) : "—", text("history.offline", "Offline"));
    const loaded = lastLoaded
      ? `${text("history.last_loaded", "Last loaded")} ${formatReceiptTime(lastLoaded.toISOString())}`
      : "";
    showState(
      "offline",
      text("history.offline", "Offline"),
      `${text("history.offline_body", "The last loaded copy stays visible; new receipts load when the connection returns.")} ${loaded}`.trim(),
      [button(text("history.refresh", "Refresh"), "secondary", retry)],
      { keepTable: rows.length > 0 },
    );
    // The loading state cleared the table: the last copy is painted again.
    if (rows.length) {
      renderTable();
      renderChain(matchingRows());
    }
  }

  function paintAnswer(response) {
    ensure();
    if (!response?.ok) {
      if (response?.status === 403) return paintForbidden();
      if (!response?.status) return paintOffline();
      return paintError(`HTTP ${response.status}: ${response.text ?? ""}`);
    }
    const answer = response.json;
    if (answer && answer.available === false) return paintError(String(answer.error ?? "unavailable"));
    lastAnswer = answer;
    rows = receiptsFrom(answer).map(receiptRow);
    lastLoaded = new Date();
    if (!rows.length) return paintEmpty();
    hosts.state.replaceChildren();
    renderTable();
    renderChain(matchingRows());
    paintDetail(current);
  }

  /** The rows the filter admits, in the log's own order (oldest first for the Chain). */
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

  /** The filtered rows in the table's sort order. */
  function sortedRows() {
    const factor = sort.direction === "asc" ? 1 : -1;
    return [...matchingRows()].sort((a, b) => (a.seq - b.seq || a.id.localeCompare(b.id)) * factor);
  }

  function renderTable() {
    const host = hosts.table;
    host.replaceChildren();
    const list = sortedRows();
    if (countValue) countValue.textContent = String(list.length);
    if (countLabel) {
      countLabel.textContent = filter.trim()
        ? `${text("history.count", "receipts")} (${rows.length})`
        : text("history.count", "receipts");
    }
    if (!rows.length) return;
    if (!list.length) {
      host.append(element("p", "nx-state__body", text("history.filter_empty", "No receipt matches the filter.")));
      return;
    }

    const built = buildReceiptTable({
      document,
      vocab,
      rows: list,
      current,
      direction: sort.direction,
      // Selecting keeps the row in place (and the focus on it): only the
      // marked row and the detail change.
      onActivate: (row) => {
        current = row.id;
        for (const [id, node] of built.rows) {
          if (id === current) node.setAttribute("aria-current", "true");
          else node.removeAttribute("aria-current");
        }
        paintDetail(row);
      },
      onSort: () => {
        sort = { direction: sort.direction === "asc" ? "desc" : "asc" };
        renderTable();
      },
    });
    rowElements = built.rows;
    host.append(built.wrap);
    host.append(element("p", "nx-field__help", text("history.row_hint", "Activate a row (Enter) to see its detail.")));
  }

  function renderChain(list) {
    const host = hosts.chain;
    host.replaceChildren();
    if (!rows.length) return;
    host.append(element("p", "nx-receipts__chain-title", text("history.chain", "Chain")));
    // The Chain joins each record with the one before it in the log's order
    // (oldest first), whatever order the table shows.
    host.append(
      renderChainView(chainRecords(list), {
        document,
        vocab,
        filtered: Boolean(filter.trim()),
        current,
      }),
    );
  }

  function paintDetail(row) {
    const host = hosts.detail;
    if (!host) return;
    host.replaceChildren();
    const title = element("h3", null, text("history.detail", "Receipt detail"));
    title.id = "acp-receipt-detail-title";
    host.setAttribute("aria-labelledby", title.id);
    // The region exists before its text changes, so the state is announced (§15).
    const announcement = element("p", "nx-sr-only");
    announcement.setAttribute("aria-live", "polite");
    host.append(title, announcement);
    if (!row) {
      host.append(element("p", "nx-field__help", text("history.detail_empty", "Select a receipt to see its detail.")));
      return;
    }
    const state = receiptState(row);
    const verdict = text(`state.${state}`, SEAL_TEXT[state]);
    host.append(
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
    announcement.textContent = `${text("history.detail", "Receipt detail")}: ${verdict} ${abbreviateHash(row.hash)}`;

    const list = element("dl", "nx-session");
    const field = (label, value, { hash = false } = {}) => {
      if (!value) return;
      const wrapper = document.createElement("div");
      wrapper.append(element("dt", null, label));
      const dd = document.createElement("dd");
      dd.append(hash ? hashElement(abbreviateHash(value), value) : document.createTextNode(value));
      wrapper.append(dd);
      list.append(wrapper);
    };
    const yes = (value) => (value === null ? "" : value ? text("history.yes", "Yes") : text("history.no", "No"));
    field(text("history.detail.kind", "Kind"), row.kind);
    field(text("history.detail.seq", "Sequence"), String(row.seq));
    field(text("history.detail.time", "Sealed at"), row.ts ? formatReceiptTime(row.ts) : "");
    field(text("history.detail.rule", "Rule"), row.rule);
    field(text("history.detail.session", "Session"), row.session);
    field(text("history.detail.kid", "Key id"), row.kid);
    field(text("history.detail.algorithm", "Algorithm"), row.alg);
    field(text("history.detail.hash", "Payload hash"), row.hash, { hash: true });
    field(text("history.detail.prev", "Previous hash"), row.prevHash, { hash: true });
    field(text("history.detail.signature", "Signature"), row.signature, { hash: true });
    field(text("history.detail.public_key", "Public key"), row.publicKey, { hash: true });
    field(text("history.detail.self", "Self-consistent"), yes(row.selfConsistent));
    field(text("history.detail.trusted", "Signed by the trusted key"), yes(row.trusted));
    if (row.problem) {
      const wrapper = document.createElement("div");
      wrapper.append(element("dt", null, text("history.detail.problem", "Problem")));
      const dd = document.createElement("dd");
      dd.append(element("span", "nx-field__error", row.problem));
      wrapper.append(dd);
      list.append(wrapper);
    }
    host.append(list);
  }

  /** Empties the enhanced regions: the dialog is reused for the violations console. */
  function clear() {
    ensure();
    hosts.state.replaceChildren();
    hosts.table.replaceChildren();
    hosts.chain.replaceChildren();
    paintDetail(null);
  }

  return { paintLoading, paintAnswer, paintOffline, paintForbidden, paintError, clear };
}

// ---------------------------------------------------------------- open/close

/**
 * Opens the receipts dialog and loads the history; shared by the widget and
 * the legacy inline wiring.
 *
 * `elements` = `{ dialog, output (pre), title?, view? }`; `api` = `{ listReceipts,
 * vocab? }`. With a `view` the table, the Chain, the detail and the five
 * states are painted too; without one (the legacy caller) only the raw answer
 * is written, exactly as before. Resolves to the gateway response.
 */
export async function openReceipts(elements, api = {}) {
  const { dialog, output, view } = elements;
  const vocab = api.vocab ?? DEFAULT_VOCAB;
  if (output) output.textContent = vocab("history.loading", "Loading receipts...");
  dialog?.showModal?.();
  dialog?.classList?.add("nx-dialog", "nx-dialog--wide");
  // Named by its visible title (§15); set on open so the mount DOM stays exact.
  if (dialog && elements.title?.id) dialog.setAttribute("aria-labelledby", elements.title.id);
  view?.paintLoading();
  let response;
  try {
    response = await api.listReceipts();
  } catch (error) {
    // A thrown request is the offline state: what is loaded stays visible.
    if (output) output.textContent = String(error);
    view?.paintOffline();
    return { ok: false, status: 0, json: null, text: error instanceof Error ? error.message : String(error) };
  }
  if (output) {
    output.textContent =
      response.ok && response.json
        ? JSON.stringify(response.json, null, 2)
        : `HTTP ${response.status}: ${response.text}`;
  }
  view?.paintAnswer(response);
  return response;
}

/** Closes the receipts dialog (the inline close button and the widget share it). */
export function closeReceipts(elements) {
  elements.dialog?.close?.();
}

export function mount(container, ctx = {}) {
  const document = container.ownerDocument;
  const vocab = ctx.vocab ?? DEFAULT_VOCAB;
  const api = ctx.api ?? {};

  const trigger = document.createElement("button");
  trigger.setAttribute("type", "button");
  trigger.setAttribute("id", "acp-receipts-btn");
  trigger.setAttribute("class", "kk-bevel-btn kk-bevel-btn--obsidian");
  trigger.textContent = vocab("receipts", "Ed25519 Receipts");

  const dialog = document.createElement("dialog");
  dialog.setAttribute("id", "acp-receipts-dialog");
  dialog.setAttribute("class", "modal ds-glass-dialog");

  const form = document.createElement("form");
  form.setAttribute("method", "dialog");
  form.setAttribute("class", "modal-form");

  const title = document.createElement("h2");
  title.setAttribute("id", "acp-receipts-title");
  title.textContent = vocab("history.title", "ACP Ed25519 Audit Receipts");

  const output = document.createElement("pre");
  output.setAttribute("id", "acp-receipts-pre");
  output.setAttribute("class", "code-box neo-well-input kk-lcd-glass kk-scanline-screen");
  output.textContent = vocab("history.loading", "Loading receipts...");

  const actions = document.createElement("div");
  actions.setAttribute("class", "modal-actions");

  const close = document.createElement("button");
  close.setAttribute("type", "button");
  close.setAttribute("id", "acp-receipts-close");
  close.setAttribute("class", "kk-bevel-btn kk-bevel-btn--obsidian");
  close.textContent = vocab("history.close", "Close");

  actions.appendChild(close);
  form.append(title, output, actions);
  dialog.appendChild(form);
  container.append(trigger, dialog);

  const onOpen = () => {
    // The violations console reuses this dialog and retitles it; opening the
    // receipts always restores the widget's own title.
    title.textContent = vocab("history.title", "ACP Ed25519 Audit Receipts");
    void openReceipts({ dialog, output, view }, { ...api, vocab });
  };
  const view = createReceiptsView({
    document,
    form,
    output,
    actions,
    vocab,
    canExport: Boolean(ctx.perms?.canExport),
    retry: () => onOpen(),
  });
  const onClose = () => closeReceipts({ dialog });
  trigger.addEventListener("click", onOpen);
  close.addEventListener("click", onClose);

  return {
    /** The dialog elements the legacy violations console shares. */
    elements: { trigger, dialog, title, output, view },
    destroy() {
      trigger.removeEventListener("click", onOpen);
      close.removeEventListener("click", onClose);
      container.replaceChildren();
    },
  };
}
