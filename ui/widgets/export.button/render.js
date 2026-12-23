// The export widget (capability bundle.export): format, scope and the preview
// of what leaves, then one export action (DESIGN.md §12: "formato, alcance,
// vista previa de lo que sale"; compact: just the button).
//
// Renderer contract: see ui/widgets/seal.form/render.js - `mount(container,
// ctx) -> { destroy() }`, container-scoped references only, createElement and
// textContent.
//
// Data: this tenant's receipt log (ctx.api.listTenantReceipts, falling back to
// ctx.api.listReceipts) - GET /v1/acp/receipts. The package is composed in the
// browser from the stored receipts; there is no server export route, so the
// preview is the truth: it names the count and the range the package carries.
// PII redaction is declared in the package, and the payload field the gateway
// may include is dropped from each receipt when it is on.

const DEFAULT_VOCAB = (key, fallback) => fallback ?? key;

/** Version of the exported package document. */
export const EXPORT_PACKAGE_VERSION = 1;

function element(document, tag, className, text) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
}

/** The receipts of a gateway answer: the envelope or a bare array. */
export function exportedReceipts(answer) {
  if (Array.isArray(answer)) return answer;
  if (answer && Array.isArray(answer.receipts)) return answer.receipts;
  return [];
}

/** The export package of the loaded receipts (pure, so it is testable alone). */
export function buildExportPackage(rows, options = {}) {
  const redacted = options.redactPii === true;
  const receipts = rows.map((row) => {
    if (!redacted || !row || typeof row !== "object") return row;
    const copy = { ...row };
    delete copy.payload;
    return copy;
  });
  return {
    packageVersion: EXPORT_PACKAGE_VERSION,
    generatedAt: options.generatedAt ?? new Date().toISOString(),
    scope: options.scope === "range" ? "range" : "receipt",
    redacted,
    count: receipts.length,
    receipts,
  };
}

/** Downloads through a blob URL when the host has one; returns the JSON text. */
function offerDownload(document, filename, data) {
  const text = JSON.stringify(data, null, 2);
  if (typeof Blob === "undefined" || typeof URL === "undefined" || typeof URL.createObjectURL !== "function") return text;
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
  return text;
}

export function mount(container, ctx = {}) {
  const document = container.ownerDocument;
  const vocab = ctx.vocab ?? DEFAULT_VOCAB;
  const api = ctx.api ?? {};
  const config = ctx.config ?? {};
  const text = (key, fallback) => vocab(key, fallback);

  const root = element(document, "section", "nx-export");
  root.dataset.testid = "export-button";
  root.dataset.state = "empty";
  const title = element(document, "h3", "nx-export__title", text("export.title", "Export"));
  const status = element(document, "p", "nx-export__status");
  status.setAttribute("aria-live", "polite");
  const controls = element(document, "div", "nx-export__controls");

  const scopeLabel = element(document, "label", "nx-field__label", text("export.scope", "Scope"));
  scopeLabel.setAttribute("for", "nx-export-scope");
  const scope = document.createElement("select");
  scope.id = "nx-export-scope";
  scope.className = "neo-well-input";
  for (const value of ["receipt", "range"]) {
    const option = document.createElement("option");
    option.value = value;
    option.textContent = value === "receipt" ? text("export.scope_receipt", "One receipt") : text("export.scope_range", "Every loaded receipt");
    scope.append(option);
  }
  scope.value = config.scope === "range" ? "range" : "receipt";

  const redactLabel = element(document, "label", "nx-field__label", text("export.redact", "Remove the payload before exporting"));
  redactLabel.setAttribute("for", "nx-export-redact");
  const redact = document.createElement("input");
  redact.type = "checkbox";
  redact.id = "nx-export-redact";
  redact.checked = config.redactPii === true;

  const action = element(document, "button", "nx-button", text("export.action", "Export"));
  action.type = "button";
  action.dataset.variant = "primary";

  const preview = element(document, "p", "nx-export__preview");
  const result = element(document, "div", "nx-export__result");
  controls.append(scopeLabel, scope, redactLabel, redact, action);
  root.append(title, status, controls, preview, result);
  container.append(root);

  let rows = null;
  let lastExport = null;
  let destroyed = false;

  function paintState(state, detail = "") {
    root.dataset.state = state;
    if (state === "loading") status.textContent = text("export.loading", "Loading the receipts...");
    else if (state === "empty") status.textContent = text("export.empty", "No sealed record to export yet.");
    else if (state === "error") status.textContent = `${text("export.error", "The receipts could not be loaded")} ${detail}`.trim();
    else if (state === "forbidden") status.textContent = text("export.forbidden", "No permission to export. Ask an Owner for the role.");
    else if (state === "offline") status.textContent = text("net.offline", "Offline. Saved here and sent when you reconnect");
    else status.textContent = detail;
    action.disabled = state !== "data";
  }

  function paintPreview() {
    if (!rows?.length) {
      preview.textContent = "";
      return;
    }
    const count = scope.value === "receipt" ? 1 : rows.length;
    preview.textContent = `${count} ${text("export.count", "record(s) in the package")} · ${text("export.no_upload", "composed in this browser, nothing is uploaded")}`;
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
      rows = null;
      paintState(response?.status === 403 ? "forbidden" : !response?.status ? "offline" : "error", `HTTP ${response?.status}: ${response?.text ?? ""}`.trim());
      preview.textContent = "";
      return null;
    }
    rows = exportedReceipts(response.json);
    if (!rows.length) paintState("empty");
    else paintState("data");
    paintPreview();
    return rows;
  }

  async function exportPackage() {
    if (destroyed) return null;
    const loaded = rows ?? (await refresh());
    if (!loaded?.length) return null;
    const selected = scope.value === "receipt" ? loaded.slice(0, 1) : loaded;
    lastExport = buildExportPackage(selected, {
      scope: scope.value,
      redactPii: redact.checked,
    });
    const packageText = offerDownload(document, "nexus-export.json", lastExport);
    paintState("data", `${text("export.done", "Package ready")}: ${lastExport.count}`);
    const shown = element(document, "pre", "nx-export__package", packageText);
    result.replaceChildren(shown);
    return lastExport;
  }

  const onScopeChange = () => paintPreview();
  const onExport = () => void exportPackage();
  scope.addEventListener("change", onScopeChange);
  action.addEventListener("click", onExport);

  paintState("empty");

  return {
    elements: { root, scope, redact, action, status, preview, result },
    refresh,
    exportPackage,
    lastExport: () => lastExport,
    destroy() {
      destroyed = true;
      scope.removeEventListener("change", onScopeChange);
      action.removeEventListener("click", onExport);
      container.replaceChildren();
    },
  };
}
