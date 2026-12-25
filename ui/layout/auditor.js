// S11 Auditor (DESIGN.md §13): the read-only screen of the Auditor role -
// receipt browsing with a range filter, the evidence package export
// (audit.export) and the verification of a bundle against the public verifier.
//
// Read-only is a property of the rendered tree, not of a hidden flag: this
// screen only creates range inputs, one export action and one bundle input,
// and every control it creates carries a `data-action` from the read-only set
// (`range`, `refresh`, `export`, `verify`). A write control (a seal, an
// invitation, a role change, a key) is never built here for any role, so there
// is nothing to disable or hide - and the API refuses the writes anyway:
// every tenant write route answers 403 to an Auditor (see
// crates/nexus-gateway/tests/audit_regression.rs).
//
// The data is the tenant's own receipt log (GET /v1/acp/receipts, any role) and
// the public verifier (POST /v1/verify, no account): both routes the Auditor
// really has. The evidence package is composed from the receipts already loaded
// for the selected range - the gateway has no separate export route - and the
// bundle verification posts the chosen bundle to the public verifier.
//
// Pure view: createElement and textContent only (no HTML strings), nx-*
// components, every label through the vocabulary.

import { renderChain } from "../design/chain.js";
import { createSeal, SEAL_TEXT } from "../design/seal.js";
import {
  STATE_TONE,
  abbreviateHash,
  element,
  formatReceiptTime,
  receiptState,
  receiptsView,
} from "../widgets/history.table/view.js";
import { CHECK_ORDER, verifierView } from "./verify.js";

const DEFAULT_VOCAB = (key, fallback) => fallback ?? key;

/** Human label of each verifier check (the gateway's fixed check ids). */
const CHECK_TEXT = Object.freeze({
  receipt_signature: ["verify.check.signature", "Receipt signature"],
  chain_prev_hash: ["verify.check.chain", "Chain link"],
  merkle_inclusion: ["verify.check.inclusion", "Included in the tree"],
  checkpoint_root: ["verify.check.root", "Checkpoint root"],
  tsa_token: ["verify.check.tsa", "Timestamp (TSA)"],
  pq_signature: ["verify.check.pq_signature", "Post-quantum signature (ML-DSA)"],
  witness_quorum: ["verify.check.witness_quorum", "Witness quorum (D2)"],
});

/** Written form of each check status (never colour alone, §15). */
const STATUS_TEXT = Object.freeze({
  ok: ["verify.status.ok", "Passed"],
  failed: ["verify.status.failed", "Failed"],
  not_checked: ["verify.status.not_checked", "Not checked"],
  not_present: ["verify.status.not_present", "Not in the bundle"],
});

const STATUS_TONE = Object.freeze({
  ok: "ok",
  failed: "danger",
  not_checked: "warn",
  not_present: "neutral",
});

/** The package version this screen writes; a bundle keeps its own version. */
export const EVIDENCE_PACKAGE_VERSION = 1;

/**
 * Whether one receipt falls in a `[from, to]` day range (`YYYY-MM-DD`).
 * Days are local, like every date the person reads (§14); a receipt without
 * a usable date is outside any range, never silently kept.
 */
export function inRange(row, from = "", to = "") {
  if (!from && !to) return true;
  const time = row?.ts ? new Date(row.ts).getTime() : NaN;
  if (!Number.isFinite(time)) return false;
  if (from) {
    const start = new Date(`${from}T00:00:00`).getTime();
    if (Number.isFinite(start) && time < start) return false;
  }
  if (to) {
    const end = new Date(`${to}T23:59:59.999`).getTime();
    if (Number.isFinite(end) && time > end) return false;
  }
  return true;
}

/**
 * The evidence package of one range: the signed receipts exactly as the
 * gateway returned them, plus what they are and when the package was made.
 * Nothing is summarized away: an auditor re-verifies the entries themselves.
 */
export function buildEvidencePackage(rows, options = {}) {
  const receipts = rows.map((row) => row.raw);
  return {
    packageVersion: EVIDENCE_PACKAGE_VERSION,
    generatedAt: options.generatedAt ?? new Date().toISOString(),
    tenantId: options.tenantId ?? null,
    range: { from: options.from || null, to: options.to || null },
    count: receipts.length,
    receipts,
  };
}

/** Downloads `data` as a JSON file through the browser's blob URL. */
function downloadJson(document, filename, data) {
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

/**
 * Builds S11 into the element it returns. Options: `document`, `vocab`,
 * `profile`, `identity` (`{ role, tenantId, tenantName }`), `api`
 * (`{ listTenantReceipts, verifyBundle, gwRequest }`), `download(filename,
 * data)` and `readFile(file)` (both injectable for tests).
 *
 * Returns `{ element, refresh, setActive, applyRange, exportPackage, verify,
 * filteredRows, lastPackage, destroy }`.
 */
export function createAuditor(options = {}) {
  const document = options.document ?? globalThis.document;
  const vocab = options.vocab ?? DEFAULT_VOCAB;
  const api = options.api ?? {};
  const profile = options.profile ?? null;
  const identity = options.identity ?? null;
  const role = String(identity?.role ?? "").toLowerCase();
  const canExport = role === "owner" || role === "auditor";
  const download = options.download ?? ((filename, data) => downloadJson(document, filename, data));
  const readFile = options.readFile ?? ((file) => file.text());
  const text = (key, fallback) => vocab(key, fallback);

  let destroyed = false;
  let rows = [];
  let lastAnswer = null;
  let lastView = null;
  let from = "";
  let to = "";
  let lastPackage = null;
  let lastBundle = null;
  let verifyState = "empty";

  const root = element(document, "section", "nx-auditor");
  root.dataset.testid = "auditor-screen";
  root.dataset.role = role;
  root.hidden = true;
  root.setAttribute("aria-labelledby", "nx-auditor-title");

  // ------------------------------------------------------------- title row

  const head = element(document, "header", "nx-auditor__head");
  const heading = element(document, "div", "nx-auditor__heading");
  const title = element(document, "h1", "nx-auditor__title", text("auditor.title", "Auditor"));
  title.id = "nx-auditor-title";
  const context = element(document, "div", "nx-auditor__context");
  context.append(
    element(document, "span", "nx-badge", text("auditor.read_only", "Read-only")),
    element(document, "span", "nx-field__help", profile?.name ?? options.profileId ?? ""),
  );
  heading.append(title, context);
  const exportAction = element(document, "button", "nx-button", text("auditor.export", "Generate package"));
  exportAction.type = "button";
  exportAction.dataset.variant = "primary";
  exportAction.dataset.action = "export";
  if (!canExport) {
    // §11.11 no permission: the control says why instead of disappearing silently.
    exportAction.disabled = true;
    exportAction.title = text("auditor.export_forbidden", "Your role cannot export the evidence package.");
  }
  exportAction.addEventListener("click", () => void exportPackage());
  head.append(heading, exportAction);

  // ------------------------------------------------------------- range

  const rangeSection = element(document, "section", "nx-panel nx-auditor__range");
  rangeSection.dataset.testid = "auditor-range";
  rangeSection.setAttribute("aria-label", text("auditor.range", "Range"));
  const rangeHead = element(document, "div", "nx-panel__head");
  rangeHead.append(element(document, "h2", "nx-panel__title", text("auditor.range", "Range")));
  const rangeRow = element(document, "div", "nx-auditor__range-row");
  const rangeField = (id, key, fallback) => {
    const field = element(document, "div", "nx-field");
    const label = element(document, "label", "nx-field__label", text(key, fallback));
    label.setAttribute("for", id);
    const box = element(document, "div", "nx-field__box");
    const input = document.createElement("input");
    input.type = "date";
    input.id = id;
    input.dataset.action = "range";
    input.addEventListener("input", () => {
      if (id === "nx-auditor-from") from = input.value;
      else to = input.value;
      renderList();
    });
    box.append(input);
    field.append(label, box);
    return { field, input };
  };
  const fromField = rangeField("nx-auditor-from", "auditor.from", "From");
  const toField = rangeField("nx-auditor-to", "auditor.to", "To");
  rangeRow.append(fromField.field, toField.field);
  rangeSection.append(
    rangeHead,
    rangeRow,
    element(
      document,
      "p",
      "nx-field__help",
      text("auditor.range_help", "Days in your local time: a record outside the range is not listed or packaged."),
    ),
  );

  // ------------------------------------------------------------- receipts

  const listSection = element(document, "section", "nx-panel nx-auditor__list");
  listSection.setAttribute("aria-labelledby", "nx-auditor-list-title");
  const listHead = element(document, "div", "nx-panel__head");
  const listTitle = element(document, "h2", "nx-panel__title", text("auditor.receipts", "Receipts"));
  listTitle.id = "nx-auditor-list-title";
  const count = element(document, "p", "nx-stat nx-auditor__count");
  const countValue = element(document, "span", "nx-stat__value", "—");
  const countLabel = element(document, "span", "nx-stat__label", text("auditor.count", "receipts"));
  count.append(countValue, countLabel);
  listHead.append(listTitle, count);

  const listState = element(document, "div", "nx-state-host");
  const tableHost = element(document, "div");
  const chainHost = element(document, "section", "nx-auditor__chain");
  listSection.append(listHead, listState, tableHost, chainHost);

  // ------------------------------------------------------------- export

  const exportPanel = element(document, "section", "nx-panel nx-auditor__export");
  exportPanel.dataset.testid = "auditor-export";
  exportPanel.setAttribute("aria-labelledby", "nx-auditor-export-title");
  const exportHead = element(document, "div", "nx-panel__head");
  const exportTitle = element(document, "h2", "nx-panel__title", text("auditor.export_title", "Evidence package"));
  exportTitle.id = "nx-auditor-export-title";
  exportHead.append(exportTitle);
  const exportBody = element(document, "div", "nx-auditor__export-body");
  exportBody.append(
    element(
      document,
      "p",
      "nx-field__help",
      text(
        "auditor.export_contents",
        "The package carries the range, the date and the signed receipts exactly as the gateway returned them.",
      ),
    ),
  );
  const exportPreview = element(document, "p", "nx-auditor__preview");
  const exportState = element(document, "div", "nx-state-host");
  exportPanel.append(exportHead, exportBody, exportPreview, exportState);

  // ------------------------------------------------------------- verify

  const verifyPanel = element(document, "section", "nx-panel nx-auditor__verify");
  verifyPanel.dataset.testid = "auditor-verify";
  verifyPanel.setAttribute("aria-labelledby", "nx-auditor-verify-title");
  const verifyHead = element(document, "div", "nx-panel__head");
  const verifyTitle = element(document, "h2", "nx-panel__title", text("auditor.verify_title", "Verify a bundle"));
  verifyTitle.id = "nx-auditor-verify-title";
  verifyHead.append(verifyTitle);
  const verifyBody = element(document, "div", "nx-auditor__verify-body");
  const fileField = element(document, "div", "nx-field");
  const fileLabel = element(document, "label", "nx-field__label", text("auditor.verify_choose", "Choose bundle"));
  fileLabel.setAttribute("for", "nx-auditor-bundle");
  const fileBox = element(document, "div", "nx-field__box");
  const fileInput = document.createElement("input");
  fileInput.type = "file";
  fileInput.accept = "application/json,.json";
  fileInput.id = "nx-auditor-bundle";
  fileInput.dataset.action = "verify";
  fileInput.addEventListener("change", () => {
    const file = fileInput.files?.[0];
    if (file) void loadBundle(file);
  });
  fileBox.append(fileInput);
  fileField.append(fileLabel, fileBox, element(document, "p", "nx-field__help", text("auditor.verify_help", "The bundle is checked by the public verifier of the gateway; nothing is stored.")));
  const verifyHost = element(document, "div", "nx-state-host");
  const verdictHost = element(document, "div", "nx-auditor__verdict");
  verifyBody.append(fileField);
  verifyPanel.append(verifyHead, verifyBody, verifyHost, verdictHost);

  const live = element(document, "p", "nx-sr-only");
  live.setAttribute("aria-live", "polite");

  root.append(head, rangeSection, listSection, exportPanel, verifyPanel, live);

  // ------------------------------------------------------------- the list

  /** The loaded rows inside the current range. */
  function filteredRows() {
    return rows.filter((row) => inRange(row, from, to));
  }

  function renderList() {
    tableHost.replaceChildren();
    chainHost.replaceChildren();
    const list = filteredRows();
    countValue.textContent = rows.length ? String(list.length) : "—";
    countLabel.textContent = from || to
      ? `${text("auditor.count", "receipts")} (${rows.length})`
      : text("auditor.count", "receipts");
    renderExportPreview(list);
    if (!rows.length) return;
    if (!list.length) {
      tableHost.append(
        element(document, "p", "nx-state__body", text("auditor.range_empty", "No receipt in this range.")),
      );
      return;
    }
    tableHost.append(receiptTable(list));
    chainHost.append(element(document, "p", "nx-receipts__chain-title", text("history.chain", "Chain")));
    chainHost.append(
      renderChain(chainOf(list), {
        document,
        vocab,
        filtered: Boolean(from || to),
      }),
    );
  }

  /** The Chain's view of the rows, oldest first. */
  function chainOf(list) {
    return [...list]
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

  /** The §11.6 table, read-only: no row activation, no copy, no sort control. */
  function receiptTable(list) {
    const wrap = element(document, "div", "nx-table-wrap");
    const table = element(document, "table", "nx-table");
    table.dataset.testid = "auditor-table";
    table.append(element(document, "caption", "nx-sr-only", text("auditor.receipts", "Receipts")));
    const thead = document.createElement("thead");
    const headRow = document.createElement("tr");
    for (const [key, fallback] of [
      ["history.col.seq", "#"],
      ["history.col.kind", "Kind"],
      ["history.col.hash", "Hash"],
      ["history.col.time", "Time"],
      ["history.col.state", "State"],
    ]) {
      const th = document.createElement("th");
      th.setAttribute("scope", "col");
      th.textContent = text(key, fallback);
      if (key === "history.col.seq") {
        th.dataset.num = "";
        th.setAttribute("aria-sort", "descending");
      }
      headRow.append(th);
    }
    thead.append(headRow);
    const tbody = document.createElement("tbody");
    for (const row of [...list].sort((a, b) => b.seq - a.seq)) {
      const tr = document.createElement("tr");
      tr.dataset.receipt = row.id;
      const cell = (value, label, { num = false } = {}) => {
        const td = element(document, "td", null, value);
        td.dataset.label = label;
        if (num) td.dataset.num = "";
        return td;
      };
      const seq = cell(String(row.seq), text("history.col.seq", "#"), { num: true });
      const kind = cell(row.kind || "—", text("history.col.kind", "Kind"));
      const hash = cell(abbreviateHash(row.hash) || "—", text("history.col.hash", "Hash"));
      if (row.hash) hash.title = row.hash;
      const time = cell(formatReceiptTime(row.ts), text("history.col.time", "Time"));
      if (row.ts) time.title = row.ts;
      const state = receiptState(row);
      const stateCell = element(document, "td");
      stateCell.dataset.label = text("history.col.state", "State");
      const badge = element(document, "span", "nx-badge", text(`state.${state}`, SEAL_TEXT[state]));
      if (STATE_TONE[state]) badge.dataset.tone = STATE_TONE[state];
      stateCell.append(badge);
      tr.append(seq, kind, hash, time, stateCell);
      tbody.append(tr);
    }
    table.append(thead, tbody);
    wrap.append(table);
    return wrap;
  }

  /** Paints one of the five list states (§11.11); `keep` leaves the last copy. */
  function paintListState(state, { code = "", keep = false } = {}) {
    listState.replaceChildren();
    if (!keep) {
      tableHost.replaceChildren();
      chainHost.replaceChildren();
    }
    const block = element(document, "div", "nx-state");
    block.dataset.state = state;
    block.setAttribute("role", "status");
    const actions = element(document, "div", "nx-state__actions");
    if (state === "loading") {
      block.append(element(document, "p", "nx-state__title", text("auditor.loading", "Loading receipts...")));
      for (let line = 0; line < 6; line += 1) block.append(element(document, "div", "nx-skeleton"));
      countValue.textContent = "—";
    } else if (state === "empty") {
      countValue.textContent = "0";
      block.append(element(document, "p", "nx-state__title", text("auditor.empty", "No sealed record in this range")));
      block.append(element(document, "p", "nx-state__body", text("auditor.empty_body", "Widen the range or refresh: everything you can read appears here.")));
      actions.append(refreshButton());
    } else if (state === "error") {
      countValue.textContent = "—";
      block.append(element(document, "p", "nx-state__title", text("auditor.error", "The receipts could not be loaded")));
      block.append(element(document, "p", "nx-state__body", text("error.generic", "Not completed. Retry or copy the code")));
      if (code) block.append(element(document, "code", "nx-code", code));
      actions.append(refreshButton());
    } else if (state === "forbidden") {
      countValue.textContent = "—";
      block.append(element(document, "p", "nx-state__title", text("error.forbidden", "No permission. Ask the owner")));
      block.append(element(document, "p", "nx-state__body", text("auditor.forbidden_body", "Ask an Owner for access to this tenant's receipts.")));
    } else if (state === "offline") {
      countValue.textContent = rows.length ? String(rows.length) : "—";
      block.append(element(document, "p", "nx-state__title", text("auditor.offline", "Offline")));
      block.append(element(document, "p", "nx-state__body", text("auditor.offline_body", "The last loaded copy stays visible; new receipts load when the connection returns.")));
      actions.append(refreshButton());
    }
    if (actions.childNodes.length) block.append(actions);
    listState.append(block);
  }

  function refreshButton() {
    const node = element(document, "button", "nx-button", text("auditor.refresh", "Refresh"));
    node.type = "button";
    node.dataset.variant = "secondary";
    node.dataset.action = "refresh";
    node.addEventListener("click", () => void refresh());
    return node;
  }

  /** Applies one receipts answer to the list. */
  function applyView(next) {
    lastView = next;
    if (next.state === "data" || next.state === "empty") {
      rows = next.rows;
      lastAnswer = next;
    }
    if (next.state === "data") {
      listState.replaceChildren();
      renderList();
      return next;
    }
    if (next.state === "empty") {
      rows = [];
      paintListState("empty");
      renderExportPreview([]);
      return next;
    }
    if (next.state === "offline") {
      paintListState("offline", { keep: rows.length > 0 });
      if (rows.length) renderList();
      return next;
    }
    paintListState(next.state, { code: next.code });
    return next;
  }

  async function refresh() {
    if (destroyed) return null;
    paintListState("loading");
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
    return applyView(receiptsView(response));
  }

  // ------------------------------------------------------------- export

  function renderExportPreview(list) {
    if (!rows.length) {
      exportPreview.textContent = "";
      return;
    }
    const range = from || to ? `${from || "…"} – ${to || "…"}` : text("auditor.range_all", "all loaded receipts");
    exportPreview.textContent = `${list.length} ${text("auditor.count", "receipts")} · ${range}`;
  }

  /** Generates and downloads the evidence package of the current range. */
  async function exportPackage() {
    const list = filteredRows();
    if (!canExport) {
      paintExportState("forbidden");
      return;
    }
    if (!list.length) {
      paintExportState("empty");
      return;
    }
    paintExportState("loading");
    try {
      lastPackage = buildEvidencePackage(list, {
        from,
        to,
        tenantId: identity?.tenantId ?? null,
        generatedAt: options.now ?? new Date().toISOString(),
      });
      download("nexus-evidence-package.json", lastPackage);
      paintExportState("data");
    } catch {
      paintExportState("offline");
    }
  }

  function paintExportState(state) {
    exportState.replaceChildren();
    if (state === "loading") {
      exportState.append(
        stateBlock("loading", { title: text("auditor.exporting", "Generating the package..."), skeletons: 2 }),
      );
    } else if (state === "empty") {
      exportState.append(
        stateBlock("empty", {
          title: text("auditor.export_empty", "No receipt in the range: nothing to package."),
          body: text("auditor.export_empty_body", "Widen the range: the package carries the receipts you can read."),
        }),
      );
    } else if (state === "forbidden") {
      exportState.append(
        stateBlock("forbidden", {
          title: text("auditor.export_forbidden", "Your role cannot export the evidence package."),
          body: text("auditor.export_forbidden_body", "An Owner or an Auditor can: ask an Owner for the role."),
        }),
      );
    } else if (state === "offline") {
      exportState.append(
        stateBlock("offline", {
          title: text("auditor.offline", "Offline"),
          body: text("auditor.export_offline_body", "The package is built from the loaded receipts: the download did not complete."),
        }),
      );
    } else if (state === "data") {
      const block = stateBlock("data", {
        title: `${text("auditor.exported", "Package generated")}: ${lastPackage?.count ?? 0} ${text("auditor.count", "receipts")}.`,
        body: `nexus-evidence-package.json · ${lastPackage?.range?.from || "…"} – ${lastPackage?.range?.to || "…"}`,
      });
      block.dataset.testid = "export-result";
      exportState.append(block);
    }
  }

  // ------------------------------------------------------------- verify

  async function loadBundle(file) {
    let raw;
    try {
      raw = await readFile(file);
    } catch {
      paintVerify("error", { code: "FILE_UNREADABLE", detail: text("auditor.verify_unreadable", "The file could not be read.") });
      return;
    }
    let bundle;
    try {
      bundle = JSON.parse(raw);
    } catch {
      paintVerify("error", { code: "INVALID_JSON", detail: text("auditor.verify_invalid_json", "The file is not a JSON evidence bundle.") });
      return;
    }
    await verify(bundle);
  }

  /** Posts one parsed bundle to the verifier and paints the verdict. */
  async function verify(bundle) {
    lastBundle = bundle;
    paintVerify("loading");
    let response = null;
    if (typeof api.verifyBundle === "function") {
      try {
        response = await api.verifyBundle(bundle);
      } catch {
        response = { ok: false, status: 0, json: null, text: "" };
      }
    } else if (typeof api.gwRequest === "function") {
      try {
        response = await api.gwRequest("/v1/verify", { method: "POST", body: JSON.stringify(bundle) });
      } catch {
        response = { ok: false, status: 0, json: null, text: "" };
      }
    } else {
      response = { ok: false, status: 0, json: null, text: "VERIFY_API_MISSING" };
    }
    if (destroyed) return verifyState;
    const view = verifierView(response);
    if (view.state === "data") {
      paintVerify("data", { verdict: view.verdict });
    } else {
      paintVerify(view.state, view);
    }
    return verifyState;
  }

  function paintVerify(state, payload = {}) {
    verifyState = state;
    verifyHost.replaceChildren();
    if (state !== "data") verdictHost.replaceChildren();
    if (state === "empty") {
      live.textContent = "";
      return;
    }
    if (state === "loading") {
      live.textContent = text("auditor.verify_loading", "Checking the bundle...");
      const block = stateBlock("loading", { title: text("auditor.verify_loading", "Checking the bundle...") });
      const list = element(document, "ol", "nx-verify__checks nx-verify__checks--pending");
      for (const id of CHECK_ORDER) {
        const item = element(document, "li", "nx-verify__check");
        item.dataset.check = id;
        item.dataset.status = "pending";
        item.append(element(document, "span", "nx-verify__check-label", checkLabel(id)));
        item.append(element(document, "span", "nx-badge", text("verify.status.pending", "Checking")));
        list.append(item);
      }
      block.append(list);
      verifyHost.append(block);
      return;
    }
    if (state === "data") {
      renderVerdict(payload.verdict);
      live.textContent = payload.verdict?.valid
        ? text("verify.done_valid", "Bundle checked: every check passed, the issuer is not confirmed.")
        : text("verify.done_invalid", "Bundle checked: at least one check failed.");
      return;
    }
    if (state === "offline") {
      live.textContent = text("auditor.offline", "Offline");
      verifyHost.append(
        stateBlock("offline", {
          title: text("auditor.offline", "Offline"),
          body: text("verify.offline_body", "The verifier needs the gateway: check the connection and retry."),
          actions: lastBundle ? [verifyRetry()] : [],
        }),
      );
    } else if (state === "forbidden") {
      live.textContent = text("verify.limited", "Too many attempts");
      verifyHost.append(
        stateBlock("forbidden", {
          title: text("verify.limited", "Too many attempts from this address"),
          body: text("verify.limited_body", "The verifier is rate limited like sign-in. Wait for the window to end and retry."),
          actions: lastBundle ? [verifyRetry()] : [],
        }),
      );
    } else {
      live.textContent = text("auditor.verify_error", "The bundle could not be checked");
      verifyHost.append(
        stateBlock("error", {
          title: text("auditor.verify_error", "The bundle could not be checked"),
          body: payload.detail || text("error.generic", "Not completed. Retry or copy the code"),
          code: payload.code,
          actions: lastBundle ? [verifyRetry()] : [],
        }),
      );
    }
  }

  function verifyRetry() {
    const retry = element(document, "button", "nx-button", text("verify.retry", "Retry"));
    retry.type = "button";
    retry.dataset.variant = "secondary";
    retry.dataset.action = "verify";
    retry.addEventListener("click", () => {
      if (lastBundle) void verify(lastBundle);
    });
    return retry;
  }

  function checkLabel(id) {
    const [key, fallback] = CHECK_TEXT[id] ?? ["verify.check.other", id];
    return text(key, fallback);
  }

  /** The verdict: Seal `lg`, each check, and what the bundle proves or not. */
  function renderVerdict(verdict) {
    verdictHost.replaceChildren();
    const sealState = verdict.valid ? "unknown_issuer" : "invalid";
    const sealText = text(`state.${sealState}`, SEAL_TEXT[sealState]);
    const passed = verdict.checks.filter((check) => check.status === "ok").length;
    verdictHost.append(
      createSeal(
        {
          state: sealState,
          verdict: sealText,
          meta: `${passed}/${verdict.checks.length} ${text("verify.checks_passed", "checks passed")}`,
          size: "lg",
        },
        document,
      ),
    );
    const list = element(document, "ol", "nx-verify__checks");
    for (const check of verdict.checks) {
      const status = String(check.status ?? "not_checked");
      const item = element(document, "li", "nx-verify__check");
      item.dataset.check = String(check.id ?? "");
      item.dataset.status = status;
      item.append(element(document, "span", "nx-verify__check-label", checkLabel(String(check.id ?? ""))));
      const [key, fallback] = STATUS_TEXT[status] ?? STATUS_TEXT.not_checked;
      const badge = element(document, "span", "nx-badge", text(key, fallback));
      if (STATUS_TONE[status]) badge.dataset.tone = STATUS_TONE[status];
      item.append(badge);
      if (check.detail) item.append(element(document, "p", "nx-verify__check-detail", String(check.detail)));
      list.append(item);
    }
    const claims = element(document, "div", "nx-verify__claims");
    claims.append(
      claimList("proves", text("verify.proves", "What it proves"), verdict.proves),
      claimList("not-proves", text("verify.not_proves", "What it does not prove"), verdict.doesNotProve),
    );
    verdictHost.append(list, claims);
  }

  function claimList(kind, heading, items) {
    const block = element(document, "section", "nx-verify__claim");
    block.dataset.claim = kind;
    block.append(element(document, "h3", "nx-verify__claim-title", heading));
    const list = element(document, "ul");
    for (const item of Array.isArray(items) ? items : []) list.append(element(document, "li", null, String(item)));
    block.append(list);
    return block;
  }

  // ------------------------------------------------------------- helpers

  /** A `div.nx-state` of §11.11 (see ui/layout/integrations.js). */
  function stateBlock(state, { title, body, code, actions = [], skeletons = 0 } = {}) {
    const block = element(document, "div", "nx-state");
    block.dataset.state = state;
    block.setAttribute("role", "status");
    if (title) block.append(element(document, "p", "nx-state__title", title));
    if (body) block.append(element(document, "p", "nx-state__body", body));
    if (code) block.append(element(document, "code", "nx-code", code));
    for (let line = 0; line < skeletons; line += 1) block.append(element(document, "div", "nx-skeleton"));
    if (actions.length) {
      const row = element(document, "div", "nx-state__actions");
      for (const action of actions) row.append(action);
      block.append(row);
    }
    return block;
  }

  /** Sets the range from the outside (the date inputs are the user's path). */
  function applyRange(nextFrom = "", nextTo = "") {
    from = nextFrom;
    to = nextTo;
    fromField.input.value = from;
    toField.input.value = to;
    renderList();
    return filteredRows();
  }

  /** Shows or hides the screen as a shell view; showing it loads the log. */
  function setActive(active) {
    const wasActive = !root.hidden;
    root.hidden = !active;
    if (active && !wasActive) void refresh();
  }

  paintListState("loading");
  paintExportState("empty");
  paintVerify("empty");

  return {
    element: root,
    refresh,
    setActive,
    applyRange,
    exportPackage,
    verify,
    filteredRows,
    lastPackage: () => lastPackage,
    lastView: () => lastView,
    lastAnswer: () => lastAnswer,
    verifyState: () => verifyState,
    range: () => ({ from, to }),
    destroy() {
      destroyed = true;
      rows = [];
      lastAnswer = null;
      lastPackage = null;
      lastBundle = null;
      root.remove();
    },
  };
}
