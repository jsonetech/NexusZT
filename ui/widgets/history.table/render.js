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

const DEFAULT_VOCAB = (key, fallback) => fallback ?? key;

// ---------------------------------------------------------------- the data

/** 4 first … 4 last (§22): the abbreviated fingerprint, never cut at the end of the full value. */
export function abbreviateHash(hash) {
  const value = String(hash ?? "");
  return value.length > 8 ? `${value.slice(0, 4)}…${value.slice(-4)}` : value;
}

/**
 * The receipts of either answer shape: the gateway answers
 * `{ count, receipts: [...] }`; a bare array is accepted too (the widget
 * contract is the list, the envelope is the gateway's).
 */
export function receiptsFrom(answer) {
  if (Array.isArray(answer)) return answer;
  if (Array.isArray(answer?.receipts)) return answer.receipts;
  return [];
}

/**
 * The table's view of one signed receipt. Every field is optional and stays
 * empty when absent: nothing is invented (§11.12), and the id is the payload
 * hash when there is one.
 */
export function receiptRow(entry, index = 0) {
  const receipt = entry?.receipt && typeof entry.receipt === "object" ? entry.receipt : {};
  const hash = String(entry?.payloadSha256 ?? receipt.payloadSha256 ?? entry?.id ?? receipt.id ?? "");
  const seq = Number(receipt.seq);
  return {
    id: hash || `#${index + 1}`,
    seq: Number.isFinite(seq) ? seq : index + 1,
    kind: String(receipt.kind ?? entry?.kind ?? ""),
    rule: String(receipt.ruleId ?? ""),
    ts: String(receipt.ts ?? ""),
    session: String(receipt.sessionId ?? ""),
    prevHash: String(receipt.prevHash ?? ""),
    kid: String(entry?.kid ?? receipt.kid ?? ""),
    alg: String(entry?.alg ?? receipt.alg ?? ""),
    signature: String(entry?.signatureHex ?? ""),
    publicKey: String(entry?.publicKeyHex ?? ""),
    valid: entry?.valid === true,
    selfConsistent: typeof entry?.selfConsistent === "boolean" ? entry.selfConsistent : null,
    trusted: typeof entry?.signedByTrustedKey === "boolean" ? entry.signedByTrustedKey : null,
    problem: entry?.error ? String(entry.error) : "",
    hash,
  };
}

/**
 * The §10.2 state of a row: `verified` only when the receipt is valid AND
 * signed by the trusted key; a consistent but untrusted one is
 * `unknown_issuer`; an inconsistent one is `invalid`; the rest stays neutral.
 */
export function receiptState(row) {
  if (row.valid && row.trusted === true) return "verified";
  if (row.selfConsistent === false) return "invalid";
  if (row.selfConsistent === true && row.trusted === false) return "unknown_issuer";
  if (row.problem) return "invalid";
  if (row.valid) return "sealed";
  return "draft";
}

const STATE_TONE = Object.freeze({
  verified: "ok",
  not_anchored: "warn",
  unknown_issuer: "warn",
  invalid: "danger",
  queued: "info",
  sealing: "info",
});

/** Local date and time (§14); the raw value when it is not a date. */
export function formatReceiptTime(ts, locales) {
  if (!ts) return "—";
  const date = new Date(ts);
  if (Number.isNaN(date.getTime())) return ts;
  return new Intl.DateTimeFormat(locales, { dateStyle: "medium", timeStyle: "short" }).format(date);
}

// ---------------------------------------------------------------- the view

/**
 * The enhanced contents of the receipts dialog. `form` is the dialog form and
 * `output` the raw-answer pre; the new hosts are appended before them on the
 * first call, so nothing exists at mount. `retry` reloads the dialog.
 */
export function createReceiptsView({ document, form, output, actions, vocab, retry, canExport = false }) {
  const text = (key, fallback) => vocab(key, fallback);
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

  function element(tag, className, content) {
    const node = document.createElement(tag);
    if (className) node.className = className;
    if (content !== undefined) node.textContent = content;
    return node;
  }

  function button(label, variant, onClick) {
    const node = element("button", "nx-button", label);
    node.type = "button";
    node.dataset.variant = variant;
    node.addEventListener("click", onClick);
    return node;
  }

  async function copy(value, buttonEl) {
    try {
      const clipboard = globalThis.navigator?.clipboard;
      if (!clipboard?.writeText) throw new Error("no clipboard");
      await clipboard.writeText(String(value ?? ""));
      buttonEl.textContent = text("history.copied", "Copied");
      buttonEl.dataset.copied = "true";
    } catch {
      buttonEl.textContent = text("history.copy_failed", "Could not copy");
      buttonEl.dataset.copied = "false";
    }
  }

  /** A `span.nx-hash` (§11.13): the shown text, the full value, and the copy button. */
  function hashElement(shown, full) {
    const root = element("span", "nx-hash");
    const value = element("span", "nx-hash__text", shown);
    if (full && full !== shown) value.title = full;
    const copyButton = element("button", "nx-hash__copy", text("history.copy", "Copy"));
    copyButton.type = "button";
    copyButton.addEventListener("click", (event) => {
      event?.stopPropagation?.();
      void copy(full ?? shown, copyButton);
    });
    root.append(value, copyButton);
    return root;
  }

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
    const field = element("div", "nx-field");
    const label = element("label", "nx-field__label", text("history.filter", "Filter receipts"));
    label.setAttribute("for", "acp-receipts-filter");
    const box = element("div", "nx-field__box");
    const filterInput = document.createElement("input");
    filterInput.type = "search";
    filterInput.id = "acp-receipts-filter";
    // The form has method="dialog": Enter in the filter would close it.
    filterInput.addEventListener("keydown", (event) => {
      if (event.key === "Enter") event.preventDefault();
    });
    filterInput.addEventListener("input", () => {
      filter = filterInput.value;
      renderTable();
      renderChain(matchingRows());
    });
    box.append(filterInput);
    field.append(label, box);
    // §11.12: the receipt count is the view's key figure. Without data it is an
    // em dash with a reason, never an invented zero.
    countEl = element("p", "nx-stat nx-receipts__count");
    countValue = element("span", "nx-stat__value", "—");
    countLabel = element("span", "nx-stat__label", text("history.count", "receipts"));
    countEl.append(countValue, countLabel);
    hosts.tools.append(field, countEl);
    // §13 S5: Export is the region's primary action; the raw answer is what leaves.
    if (canExport) {
      hosts.tools.append(button(text("history.export", "Export"), "primary", exportAnswer));
    }
  }

  /** Downloads the loaded answer as JSON (the same shape the gateway returned). */
  function exportAnswer() {
    if (lastAnswer === null) return;
    const blob = new Blob([JSON.stringify(lastAnswer, null, 2)], { type: "application/json" });
    const url = URL.createObjectURL(blob);
    const link = document.createElement("a");
    link.href = url;
    link.download = "nexus-receipts.json";
    link.textContent = "nexus-receipts.json";
    document.body.appendChild(link);
    link.click();
    link.remove();
    setTimeout(() => URL.revokeObjectURL(url), 0);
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

    const wrap = element("div", "nx-table-wrap");
    const table = element("table", "nx-table");
    table.append(element("caption", "nx-sr-only", text("history.title", "ACP Ed25519 Audit Receipts")));
    const thead = document.createElement("thead");
    const headRow = document.createElement("tr");
    const columns = [
      ["history.col.seq", "#", true],
      ["history.col.kind", "Kind", false],
      ["history.col.hash", "Hash", false],
      ["history.col.time", "Time", false],
      ["history.col.state", "State", false],
    ];
    for (const [key, fallback, sortable] of columns) {
      const th = document.createElement("th");
      th.setAttribute("scope", "col");
      if (key === "history.col.seq") {
        th.dataset.num = "";
        th.setAttribute("aria-sort", sort.direction === "asc" ? "ascending" : "descending");
      }
      if (sortable) {
        const sortButton = element("button", "nx-table__sort", text(key, fallback));
        sortButton.type = "button";
        sortButton.setAttribute("aria-label", text("history.sort", "Sort by sequence"));
        sortButton.addEventListener("click", () => {
          sort = { direction: sort.direction === "asc" ? "desc" : "asc" };
          renderTable();
        });
        th.append(sortButton);
      } else {
        th.textContent = text(key, fallback);
      }
      headRow.append(th);
    }
    thead.append(headRow);

    const body = document.createElement("tbody");
    rowElements = new Map();
    for (const row of list) {
      const state = receiptState(row);
      const tr = document.createElement("tr");
      tr.setAttribute("tabindex", "0");
      tr.setAttribute("data-receipt", row.id);
      if (current === row.id) tr.setAttribute("aria-current", "true");
      rowElements.set(row.id, tr);
      // Selecting keeps the row in place (and the focus on it): only the
      // marked row and the detail change.
      const activate = () => {
        current = row.id;
        for (const [id, element] of rowElements) {
          if (id === current) element.setAttribute("aria-current", "true");
          else element.removeAttribute("aria-current");
        }
        paintDetail(row);
      };
      tr.addEventListener("click", activate);
      tr.addEventListener("keydown", (event) => {
        // Enter or Space on the row itself: a control inside the row keeps its own keys.
        if (event.target !== tr) return;
        if (event.key === "Enter" || event.key === " ") {
          event.preventDefault();
          activate();
        }
      });

      const seq = element("td", null, String(row.seq));
      seq.dataset.num = "";
      seq.dataset.label = text("history.col.seq", "#");
      const kind = element("td", null, row.kind || "—");
      kind.dataset.label = text("history.col.kind", "Kind");
      const hashCell = document.createElement("td");
      hashCell.dataset.label = text("history.col.hash", "Hash");
      hashCell.append(hashElement(abbreviateHash(row.hash) || "—", row.hash));
      const time = element("td", null, formatReceiptTime(row.ts));
      time.dataset.label = text("history.col.time", "Time");
      if (row.ts) time.title = row.ts;
      const stateCell = document.createElement("td");
      stateCell.dataset.label = text("history.col.state", "State");
      const badge = element("span", "nx-badge", text(`state.${state}`, SEAL_TEXT[state]));
      if (STATE_TONE[state]) badge.dataset.tone = STATE_TONE[state];
      stateCell.append(badge);

      tr.append(seq, kind, hashCell, time, stateCell);
      body.append(tr);
    }
    table.append(thead, body);
    wrap.append(table);
    host.append(wrap);
    host.append(element("p", "nx-field__help", text("history.row_hint", "Activate a row (Enter) to see its detail.")));
  }

  function renderChain(list) {
    const host = hosts.chain;
    host.replaceChildren();
    if (!rows.length) return;
    host.append(element("p", "nx-receipts__chain-title", text("history.chain", "Chain")));
    // `list` is already in log order (oldest first): the Chain joins each
    // record with the one before it.
    const records = list.map((row) => ({
      id: row.id,
      seq: row.seq,
      hash: row.hash,
      prevHash: row.prevHash,
      logId: row.session,
    }));
    host.append(renderChainView(records, { document, vocab, filtered: Boolean(filter.trim()), current }));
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
