// Shared receipt content of S5 Historial and S6 Detalle (DESIGN.md §13): the
// data mapping of a receipts answer, the table of §11.6, the records of the
// Chain (§10.4), the hash element of §11.13 and the five states of §11.11.
//
// The history.table widget (its dialog) and the History screen
// (ui/layout/history.js) both build on this module, so the two renderings of
// the same contract cannot drift apart. Pure view helpers: createElement and
// textContent only (no HTML strings), container-scoped references only.

import { abbreviateHash, groupHash } from "../../design/format.js";
import { SEAL_TEXT } from "../../design/seal.js";

export { abbreviateHash, groupHash };

const DEFAULT_VOCAB = (key, fallback) => fallback ?? key;

/** Badge tone of a seal state (§15: the tone only reinforces the written state). */
export const STATE_TONE = Object.freeze({
  verified: "ok",
  not_anchored: "warn",
  unknown_issuer: "warn",
  invalid: "danger",
  queued: "info",
  sealing: "info",
});

// ---------------------------------------------------------------- the data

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

/** A plain JSON object, or null: payloads are objects, never arrays or scalars. */
function objectOrNull(value) {
  return value && typeof value === "object" && !Array.isArray(value) ? value : null;
}

/**
 * The table's view of one signed receipt. Every field is optional and stays
 * empty when absent: nothing is invented (§11.12), and the id is the payload
 * hash when there is one.
 *
 * `payload` is the attested payload when the answer carries it (the receipt
 * log keeps only a commitment, so it usually does not); `commitment` and
 * `kindCode` come from the receipt's `finalOutcome`, the only place the log
 * names them. `raw` keeps the entry for the detail's technical section.
 */
export function receiptRow(entry, index = 0) {
  const receipt = entry?.receipt && typeof entry.receipt === "object" ? entry.receipt : {};
  const hash = String(entry?.payloadSha256 ?? receipt.payloadSha256 ?? entry?.id ?? receipt.id ?? "");
  const seq = Number(receipt.seq);
  const outcome = objectOrNull(receipt.finalOutcome) ?? {};
  const gap = objectOrNull(receipt.gap) ?? {};
  const payload = objectOrNull(entry?.payload) ?? objectOrNull(receipt.payload);
  const kindCode = Number(outcome.kindCode);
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
    signingAlgorithms: Array.isArray(entry?.signingAlgorithms)
      ? entry.signingAlgorithms.map((a) => String(a))
      : entry?.alg || receipt.alg
        ? [String(entry?.alg ?? receipt.alg).toLowerCase()]
        : [],
    signatureSlots: Array.isArray(entry?.signatureSlots) ? entry.signatureSlots : [],
    signature: String(entry?.signatureHex ?? ""),
    publicKey: String(entry?.publicKeyHex ?? ""),
    valid: entry?.valid === true,
    selfConsistent: typeof entry?.selfConsistent === "boolean" ? entry.selfConsistent : null,
    trusted: typeof entry?.signedByTrustedKey === "boolean" ? entry.signedByTrustedKey : null,
    problem: entry?.error ? String(entry.error) : "",
    hash,
    kindCode: Number.isFinite(kindCode) ? kindCode : null,
    commitment: String(outcome.attestationCommitment ?? gap.attestationCommitment ?? entry?.commitment ?? ""),
    redaction: String(receipt.redaction ?? ""),
    payload,
    raw: entry,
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

/** Local date and time (§14); the raw value when it is not a date. */
export function formatReceiptTime(ts, locales) {
  if (!ts) return "—";
  const date = new Date(ts);
  if (Number.isNaN(date.getTime())) return ts;
  return new Intl.DateTimeFormat(locales, { dateStyle: "medium", timeStyle: "short" }).format(date);
}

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

/** The Chain's view of the rows, in the log's own order (oldest first). */
export function chainRecords(rows) {
  return [...rows]
    .sort((a, b) => a.seq - b.seq)
    .map((row) => ({
      id: row.id,
      seq: row.seq,
      hash: row.hash,
      prevHash: row.prevHash,
      logId: row.session,
      label: `#${row.seq} ${abbreviateHash(row.hash)}`.trim(),
    }));
}

// ---------------------------------------------------------------- elements

export function element(document, tag, className, content) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (content !== undefined) node.textContent = content;
  return node;
}

export function button(document, label, variant, onClick) {
  const node = element(document, "button", "nx-button", label);
  node.type = "button";
  node.dataset.variant = variant;
  if (onClick) node.addEventListener("click", onClick);
  return node;
}

/** Copies `value` and confirms it on the button (§11.13). */
export async function copyText(value, buttonElement, vocab = DEFAULT_VOCAB) {
  try {
    const clipboard = globalThis.navigator?.clipboard;
    if (!clipboard?.writeText) throw new Error("no clipboard");
    await clipboard.writeText(String(value ?? ""));
    if (buttonElement) {
      buttonElement.textContent = vocab("history.copied", "Copied");
      buttonElement.dataset.copied = "true";
    }
    return true;
  } catch {
    if (buttonElement) {
      buttonElement.textContent = vocab("history.copy_failed", "Could not copy");
      buttonElement.dataset.copied = "false";
    }
    return false;
  }
}

/**
 * A `span.nx-hash` (§11.13): the shown text, the full value in the title when
 * it differs, and the copy button that copies the full value.
 */
export function hashElement(document, { shown, full, vocab = DEFAULT_VOCAB } = {}) {
  const root = element(document, "span", "nx-hash");
  const value = element(document, "span", "nx-hash__text", shown);
  if (full && full !== shown) value.title = full;
  const copyButton = element(document, "button", "nx-hash__copy", vocab("history.copy", "Copy"));
  copyButton.type = "button";
  copyButton.addEventListener("click", (event) => {
    event?.stopPropagation?.();
    void copyText(full ?? shown, copyButton, vocab);
  });
  root.append(value, copyButton);
  return root;
}

/** Downloads `data` as a JSON file (the shape the gateway returned, kept exact). */
export function downloadJson(document, filename, data) {
  const blob = new Blob([JSON.stringify(data, null, 2)], { type: "application/json" });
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

/** The filter field of S5 (§11.6): a labelled search input. */
export function createFilterField({ document, vocab = DEFAULT_VOCAB, id = "acp-receipts-filter", onInput } = {}) {
  const field = element(document, "div", "nx-field");
  const label = element(document, "label", "nx-field__label", vocab("history.filter", "Filter receipts"));
  label.setAttribute("for", id);
  const box = element(document, "div", "nx-field__box");
  const input = document.createElement("input");
  input.type = "search";
  input.id = id;
  input.addEventListener("input", () => onInput?.(input.value));
  box.append(input);
  field.append(label, box);
  return { field, input };
}

/**
 * The key figure of S5 (§11.12): the receipt count. Without data it is an em
 * dash and a reason, never an invented zero.
 */
export function createCountFigure({ document, vocab = DEFAULT_VOCAB } = {}) {
  const root = element(document, "p", "nx-stat nx-receipts__count");
  const value = element(document, "span", "nx-stat__value", "—");
  const label = element(document, "span", "nx-stat__label", vocab("history.count", "receipts"));
  root.append(value, label);
  return { root, value, label };
}

// ---------------------------------------------------------------- the table

/**
 * The receipts table of §11.6: fixed header, right-aligned tabular sequence,
 * abbreviated hashes with copy, whole-row keyboard activation (Enter or
 * Space), `↑ ↓` between rows (§21) and `aria-sort` on the sequence column.
 *
 * `onActivate(row, tr)` opens one row; `onSort` toggles the sequence order
 * (the caller owns the state and re-renders). Returns `{ wrap, table, rows }`
 * where `rows` maps a receipt id to its `tr`, in table order.
 */
export function buildReceiptTable({
  document,
  vocab = DEFAULT_VOCAB,
  rows = [],
  current = null,
  direction = "desc",
  onActivate = () => {},
  onSort = null,
} = {}) {
  const wrap = element(document, "div", "nx-table-wrap");
  const table = element(document, "table", "nx-table");
  table.append(element(document, "caption", "nx-sr-only", vocab("history.title", "ACP Ed25519 Audit Receipts")));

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
      th.setAttribute("aria-sort", direction === "asc" ? "ascending" : "descending");
    }
    if (sortable && onSort) {
      const sortButton = element(document, "button", "nx-table__sort", vocab(key, fallback));
      sortButton.type = "button";
      sortButton.setAttribute("aria-label", vocab("history.sort", "Sort by sequence"));
      sortButton.addEventListener("click", onSort);
      th.append(sortButton);
    } else {
      th.textContent = vocab(key, fallback);
    }
    headRow.append(th);
  }
  thead.append(headRow);

  const body = document.createElement("tbody");
  const rowElements = new Map();
  for (const row of rows) {
    const state = receiptState(row);
    const tr = document.createElement("tr");
    tr.setAttribute("tabindex", "0");
    tr.setAttribute("data-receipt", row.id);
    if (current === row.id) tr.setAttribute("aria-current", "true");
    rowElements.set(row.id, tr);
    tr.addEventListener("click", () => onActivate(row, tr));
    tr.addEventListener("keydown", (event) => {
      // Enter or Space on the row itself: a control inside the row keeps its own keys.
      if (event.target !== tr) return;
      if (event.key === "ArrowDown" || event.key === "ArrowUp") {
        event.preventDefault();
        const list = [...rowElements.values()];
        const at = list.indexOf(tr);
        const step = event.key === "ArrowDown" ? 1 : -1;
        list[(at + step + list.length) % list.length]?.focus();
        return;
      }
      if (event.key === "Enter" || event.key === " ") {
        event.preventDefault();
        onActivate(row, tr);
      }
    });

    const seq = element(document, "td", null, String(row.seq));
    seq.dataset.num = "";
    seq.dataset.label = vocab("history.col.seq", "#");
    const kind = element(document, "td", null, row.kind || "—");
    kind.dataset.label = vocab("history.col.kind", "Kind");
    const hashCell = document.createElement("td");
    hashCell.dataset.label = vocab("history.col.hash", "Hash");
    hashCell.append(hashElement(document, { shown: abbreviateHash(row.hash) || "—", full: row.hash, vocab }));
    const time = element(document, "td", null, formatReceiptTime(row.ts));
    time.dataset.label = vocab("history.col.time", "Time");
    if (row.ts) time.title = row.ts;
    const stateCell = document.createElement("td");
    stateCell.dataset.label = vocab("history.col.state", "State");
    const badge = element(document, "span", "nx-badge", vocab(`state.${state}`, SEAL_TEXT[state]));
    if (STATE_TONE[state]) badge.dataset.tone = STATE_TONE[state];
    stateCell.append(badge);

    tr.append(seq, kind, hashCell, time, stateCell);
    body.append(tr);
  }

  table.append(thead, body);
  wrap.append(table);
  return { wrap, table, rows: rowElements };
}
