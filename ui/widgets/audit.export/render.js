// The evidence-package widget (capability audit.export): range, filters,
// summary and the package action (DESIGN.md §12: "rango, filtros, resumen,
// generar paquete"; compact: stacked).
//
// Renderer contract: see ui/widgets/seal.form/render.js - `mount(container,
// ctx) -> { destroy() }`, container-scoped references only, createElement and
// textContent.
//
// Data: this tenant's receipt log (ctx.api.listTenantReceipts, falling back to
// ctx.api.listReceipts). The package is the S11 auditor's one
// (ui/layout/auditor.js: inRange + buildEvidencePackage) so the widget and the
// screen cannot drift: the signed receipts exactly as the gateway returned
// them, plus the range and when it was made. The download is offered when the
// host has a blob URL; the package is always exposed on the handle.

import { buildEvidencePackage, inRange } from "../../layout/auditor.js";
import { receiptRow, receiptState, receiptsFrom } from "../history.table/render.js";

const DEFAULT_VOCAB = (key, fallback) => fallback ?? key;

function element(document, tag, className, text) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
}

/** The schema id a receipt declares, if any (never invented). */
export function receiptSchemaId(row) {
  return row?.schemaId ?? row?.raw?.schemaId ?? row?.raw?.receipt?.schemaId ?? null;
}

/**
 * The audit package: the auditor's evidence package plus the chosen filters.
 * A receipt that declares no schema id is never dropped by a schema filter -
 * an evidence package does not silently lose entries - and is counted instead.
 */
export function buildAuditPackage(rows, options = {}) {
  const schemaIds = options.schemaIds ?? [];
  const filtered = rows.filter((row) => {
    if (!inRange(row, options.from ?? "", options.to ?? "")) return false;
    if (!schemaIds.length) return true;
    const declared = receiptSchemaId(row);
    return declared === null || schemaIds.includes(declared);
  });
  const base = buildEvidencePackage(filtered, {
    from: options.from,
    to: options.to,
    tenantId: options.tenantId,
    generatedAt: options.generatedAt,
  });
  return {
    ...base,
    format: options.format === "csv" ? "csv" : "json",
    schemaIds: [...schemaIds],
  };
}

/** The receipts as CSV rows (the human columns of the history table). */
export function packageCsv(rows) {
  const lines = ["seq,hash,kind,ts,state"];
  for (const row of rows) {
    lines.push(
      [row.seq, row.hash, row.kind, row.ts, row.state]
        .map((value) => `"${String(value ?? "").replace(/"/g, '""')}"`)
        .join(","),
    );
  }
  return lines.join("\n");
}

export function mount(container, ctx = {}) {
  const document = container.ownerDocument;
  const vocab = ctx.vocab ?? DEFAULT_VOCAB;
  const api = ctx.api ?? {};
  const config = ctx.config ?? {};
  const text = (key, fallback) => vocab(key, fallback);
  const canExport = ctx.perms?.canExport !== false;

  const root = element(document, "section", "nx-audit-export");
  root.dataset.testid = "audit-export";
  root.dataset.state = "empty";
  const title = element(document, "h3", "nx-audit-export__title", text("audit.export_title", "Evidence package"));
  const status = element(document, "p", "nx-audit-export__status");
  status.setAttribute("aria-live", "polite");

  const filters = element(document, "div", "nx-audit-export__filters");
  const field = (id, key, fallback, type = "date") => {
    const label = element(document, "label", "nx-field__label", text(key, fallback));
    label.setAttribute("for", id);
    const input = document.createElement("input");
    input.type = type;
    input.id = id;
    input.className = "neo-well-input";
    return { label, input };
  };
  const from = field("nx-audit-from", "auditor.from", "From");
  const to = field("nx-audit-to", "auditor.to", "To");
  from.input.value = config.from ?? "";
  to.input.value = config.to ?? "";
  const schema = field("nx-audit-schemas", "auditor.schemas", "Schemas (comma separated)", "text");
  schema.input.value = (config.schemaIds ?? []).join(", ");
  const formatLabel = element(document, "label", "nx-field__label", text("auditor.format", "Format"));
  formatLabel.setAttribute("for", "nx-audit-format");
  const format = document.createElement("select");
  format.id = "nx-audit-format";
  format.className = "neo-well-input";
  for (const value of ["json", "csv"]) {
    const option = document.createElement("option");
    option.value = value;
    option.textContent = value;
    format.append(option);
  }
  format.value = config.format === "csv" ? "csv" : "json";
  filters.append(from.label, from.input, to.label, to.input, schema.label, schema.input, formatLabel, format);

  const summary = element(document, "p", "nx-audit-export__summary");
  const action = element(document, "button", "nx-button", text("auditor.export", "Generate package"));
  action.type = "button";
  action.dataset.variant = "primary";
  const preview = element(document, "pre", "nx-audit-export__preview");
  root.append(title, status, filters, summary, action, preview);
  container.append(root);

  let rows = [];
  let lastPackage = null;
  let destroyed = false;

  const schemaIds = () =>
    schema.input.value
      .split(",")
      .map((entry) => entry.trim())
      .filter(Boolean);

  function paintState(state, detail = "") {
    root.dataset.state = state;
    if (state === "loading") status.textContent = text("auditor.loading", "Loading receipts...");
    else if (state === "empty") status.textContent = text("auditor.empty", "No sealed record in this range");
    else if (state === "error") status.textContent = `${text("auditor.error", "The receipts could not be loaded")} ${detail}`.trim();
    else if (state === "forbidden") status.textContent = text("auditor.export_forbidden", "Your role cannot export the evidence package.");
    else if (state === "offline") status.textContent = text("net.offline", "Offline. Saved here and sent when you reconnect");
    else status.textContent = detail;
    action.disabled = state !== "data" || !canExport;
  }

  function summarize() {
    const filtered = rows.filter((row) => inRange(row, from.input.value, to.input.value));
    const range = from.input.value || to.input.value ? `${from.input.value || "…"} – ${to.input.value || "…"}` : text("auditor.range_all", "all loaded receipts");
    const unclassified = filtered.filter((row) => !receiptSchemaId(row)).length;
    summary.textContent =
      `${filtered.length} ${text("auditor.count", "receipts")} · ${range}` +
      (unclassified ? ` · ${unclassified} ${text("auditor.unclassified", "without a schema")}` : "");
    return filtered;
  }

  async function refresh() {
    if (destroyed) return null;
    paintState("loading");
    const load = api.listTenantReceipts ?? api.listReceipts;
    if (typeof load !== "function") {
      rows = [];
      paintState("empty");
      return [];
    }
    let response = null;
    try {
      response = await load();
    } catch {
      response = { ok: false, status: 0, json: null, text: "" };
    }
    if (destroyed) return null;
    if (!response?.ok) {
      paintState(response?.status === 403 ? "forbidden" : !response?.status ? "offline" : "error", `HTTP ${response?.status}: ${response?.text ?? ""}`.trim());
      return null;
    }
    rows = receiptsFrom(response.json).map(receiptRow);
    paintState(rows.length ? "data" : "empty");
    summarize();
    return rows;
  }

  async function exportPackage() {
    if (destroyed || !canExport) return null;
    const loaded = rows.length ? rows : (await refresh()) ?? [];
    if (!loaded.length) {
      paintState("empty");
      return null;
    }
    lastPackage = buildAuditPackage(loaded, {
      from: from.input.value,
      to: to.input.value,
      schemaIds: schemaIds(),
      format: format.value,
      tenantId: ctx.identity?.tenantId ?? null,
    });
    const body = format.value === "csv" ? packageCsv(lastPackage.receipts.map((raw) => {
      const row = receiptRow(raw);
      return { ...row, state: receiptState(row) };
    })) : JSON.stringify(lastPackage, null, 2);
    preview.textContent = body;
    if (typeof Blob !== "undefined" && typeof URL !== "undefined" && typeof URL.createObjectURL === "function") {
      const blob = new Blob([body], { type: format.value === "csv" ? "text/csv" : "application/json" });
      const url = URL.createObjectURL(blob);
      const link = document.createElement("a");
      link.href = url;
      link.download = `nexus-evidence-package.${format.value}`;
      link.textContent = link.download;
      document.body.appendChild(link);
      link.click();
      link.remove();
      setTimeout(() => URL.revokeObjectURL(url), 0);
    }
    paintState("data", `${text("auditor.exported", "Package generated")}: ${lastPackage.count}`);
    return lastPackage;
  }

  const onGenerate = () => void exportPackage();
  action.addEventListener("click", onGenerate);
  for (const input of [from.input, to.input, schema.input]) input.addEventListener("input", summarize);

  paintState("empty");

  return {
    elements: { root, from: from.input, to: to.input, schema: schema.input, format, summary, action, status, preview },
    refresh,
    exportPackage,
    summarize,
    lastPackage: () => lastPackage,
    destroy() {
      destroyed = true;
      action.removeEventListener("click", onGenerate);
      container.replaceChildren();
    },
  };
}
