// Clean-room ScopeSentry orchestration widget over /api/scope/*.
// Strictly textContent-only (zero innerHTML) for XSS safety.

const STATUS_ENDPOINT = "/api/scope/status";
const VALIDATE_ENDPOINT = "/api/scope/validate";
const PREPARE_ENDPOINT = "/api/scope/prepare";

function clearChildren(node) {
  if (typeof node.replaceChildren === "function") {
    node.replaceChildren();
    return;
  }
  while (node.firstChild) node.removeChild(node.firstChild);
}

function makeEl(doc, tag, className, text) {
  const el = doc.createElement(tag);
  if (className) el.className = className;
  if (typeof text === "string") el.textContent = text;
  return el;
}

function defaultGwRequest(path, opts) {
  return fetch(path, opts).then(async (r) => ({
    ok: r.ok,
    status: r.status,
    json: r.headers.get("content-type")?.includes("application/json") ? await r.json() : null,
    text: r.ok ? "" : await r.text(),
  }));
}

/** Mounts the ScopeSentry orchestration widget into `container`. */
export function mount(container, ctx = {}) {
  const doc = container.ownerDocument;
  clearChildren(container);

  const root = makeEl(doc, "div", "scope-scans-widget");
  const statusEl = makeEl(doc, "p", "mono scope-status", "Loading scope scanner status...");

  const form = makeEl(doc, "form", "artex-toolbar");
  const domainInput = makeEl(doc, "input", "neo-well-input mono");
  domainInput.type = "text";
  domainInput.placeholder = "allowed domain (e.g. example.com)";
  domainInput.setAttribute("aria-label", "Allowed domain");

  const targetInput = makeEl(doc, "input", "neo-well-input mono");
  targetInput.type = "text";
  targetInput.placeholder = "target host (e.g. api.example.com)";
  targetInput.setAttribute("aria-label", "Target host");

  const scannerSelect = makeEl(doc, "select", "neo-well-input");
  scannerSelect.setAttribute("aria-label", "Scanner adapter");
  for (const s of ["subfinder", "httpx", "nuclei", "fingerprintx"]) {
    const opt = makeEl(doc, "option", "", s);
    opt.value = s;
    scannerSelect.appendChild(opt);
  }

  const validateBtn = makeEl(doc, "button", "btn btn-sm", "Validate");
  validateBtn.type = "submit";
  const previewBtn = makeEl(doc, "button", "btn btn-sm", "Preview CLI");
  previewBtn.type = "button";

  form.appendChild(domainInput);
  form.appendChild(targetInput);
  form.appendChild(scannerSelect);
  form.appendChild(validateBtn);
  form.appendChild(previewBtn);

  const output = makeEl(doc, "pre", "mono scope-output", "");
  output.setAttribute("aria-live", "polite");

  root.appendChild(statusEl);
  root.appendChild(form);
  root.appendChild(output);
  container.appendChild(root);

  async function refresh() {
    const gwRequest = ctx.gwRequest ?? defaultGwRequest;
    try {
      const res = await gwRequest(STATUS_ENDPOINT, { method: "GET" });
      if (!res.ok) {
        statusEl.textContent = `Scope status error (HTTP ${res.status})`;
        return;
      }
      const d = res.json || {};
      const stageCount = Array.isArray(d.stages) ? d.stages.length : 0;
      const scannerCount = Array.isArray(d.scanners) ? d.scanners.length : 0;
      statusEl.textContent = `Stages: ${stageCount} | Adapters: ${scannerCount} (default disabled, preview-only)`;
    } catch (err) {
      statusEl.textContent = `Scope status error: ${err?.message || String(err)}`;
    }
  }

  async function runValidate() {
    const gwRequest = ctx.gwRequest ?? defaultGwRequest;
    const domain = domainInput.value.trim();
    const target = targetInput.value.trim();
    if (!domain || !target) {
      output.textContent = "Enter both an allowed domain and a target host.";
      return;
    }
    const res = await gwRequest(VALIDATE_ENDPOINT, {
      method: "POST",
      body: JSON.stringify({ allowed_domains: [domain], target }),
    });
    output.textContent = res.json ? JSON.stringify(res.json, null, 2) : (res.text || `HTTP ${res.status}`);
  }

  async function runPreview() {
    const gwRequest = ctx.gwRequest ?? defaultGwRequest;
    const domain = domainInput.value.trim();
    const target = targetInput.value.trim();
    const scanner = scannerSelect.value;
    if (!domain || !target) {
      output.textContent = "Enter both an allowed domain and a target host.";
      return;
    }
    const res = await gwRequest(PREPARE_ENDPOINT, {
      method: "POST",
      body: JSON.stringify({
        allowed_domains: [domain],
        enabled_scanners: [scanner],
        scanner,
        target,
      }),
    });
    output.textContent = res.json ? JSON.stringify(res.json, null, 2) : (res.text || `HTTP ${res.status}`);
  }

  form.addEventListener("submit", (e) => {
    e.preventDefault();
    void runValidate();
  });
  previewBtn.addEventListener("click", () => {
    void runPreview();
  });

  void refresh();
  return {
    refresh,
    destroy: () => {
      clearChildren(container);
    },
  };
}
