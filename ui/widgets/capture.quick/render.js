// The quick capture widget (capability attestation.seal): the compact sealing
// form of a profile home - two to four fields of the bound payload schema and
// the seal action (DESIGN.md §12: "2-4 campos del esquema principal", one field
// and the button when compact).
//
// Renderer contract: see ui/widgets/seal.form/render.js - `mount(container,
// ctx) -> { destroy() }`, container-scoped references only, createElement and
// textContent, every label through the vocabulary.
//
// Data: the active profile the shell already resolved (ctx.profile) or
// GET /v1/profile through ctx.api.getProfile. Sealing reuses
// ctx.api.sealReceipt (POST /v1/acp/receipt) and the registrar's field helpers,
// so the control per schema field is the same §11.2 table the full form uses.

import {
  CONTROL,
  controlFor,
  humanize,
  parseInteger,
  schemaView,
} from "../../layout/registrar.js";

const DEFAULT_VOCAB = (key, fallback) => fallback ?? key;

/** The manifest's compact promise: never more than four fields. */
export const MAX_QUICK_FIELDS = 4;

/** The first fields of the schema, at most [`MAX_QUICK_FIELDS`]. */
export function quickFields(schema, max = MAX_QUICK_FIELDS) {
  const fields = Array.isArray(schema?.fields) ? schema.fields : [];
  return fields.slice(0, max);
}

function element(document, tag, className, text) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
}

function abbreviated(value) {
  const text = String(value ?? "");
  return text.length > 16 ? `${text.slice(0, 4)}…${text.slice(-4)}` : text;
}

export function mount(container, ctx = {}) {
  const document = container.ownerDocument;
  const vocab = ctx.vocab ?? DEFAULT_VOCAB;
  const api = ctx.api ?? {};
  const text = (key, fallback) => vocab(key, fallback);

  const root = element(document, "section", "nx-capture");
  root.dataset.testid = "capture-quick";
  root.dataset.state = "empty";
  const title = element(document, "h3", "nx-capture__title", text("capture.title", "Quick capture"));
  const status = element(document, "p", "nx-capture__status");
  status.setAttribute("aria-live", "polite");
  const form = document.createElement("form");
  form.className = "nx-capture__form";
  form.setAttribute("aria-label", text("capture.title", "Quick capture"));
  const fieldsHost = element(document, "div", "nx-capture__fields");
  const submit = element(document, "button", "nx-button", text("seal.action", "Seal record"));
  submit.type = "submit";
  submit.dataset.variant = "primary";
  const result = element(document, "div", "nx-capture__result");
  form.append(fieldsHost, submit);
  root.append(title, status, form, result);
  container.append(root);

  let schema = null;
  let controls = [];
  let busy = false;
  let destroyed = false;

  /** Paints one §11.11 state; `data` keeps the form, the others overlay it. */
  function paintState(state, detail = "") {
    root.dataset.state = state;
    if (state === "loading") status.textContent = text("capture.loading", "Loading the capture form...");
    else if (state === "empty")
      status.textContent = detail || text("capture.empty", "No payload schema is available for this profile.");
    else if (state === "error") status.textContent = `${text("capture.error", "The capture form could not be loaded")} ${detail}`.trim();
    else if (state === "forbidden")
      status.textContent = text("capture.forbidden", "No permission to seal with this profile. Ask an Owner for access.");
    else if (state === "offline")
      status.textContent = text("net.offline", "Offline. Saved here and sent when you reconnect");
    else status.textContent = detail;
    submit.disabled = state !== "data" || busy;
  }

  function paintFields(next, profile = null) {
    schema = next;
    controls = [];
    fieldsHost.replaceChildren();
    result.replaceChildren();
    if (!schema) {
      paintState("empty");
      return;
    }
    paintState("data");
    for (const field of quickFields(schema)) {
      const control = controlFor(field);
      const id = `nx-capture-${field.name}`;
      const wrapper = element(document, "div", "nx-field");
      const label = element(document, "label", "nx-field__label", humanize(field.name));
      label.setAttribute("for", id);
      let input;
      if (control === CONTROL.CHECKBOX) {
        input = document.createElement("input");
        input.type = "checkbox";
      } else if (control === CONTROL.SEGMENTED || control === CONTROL.SELECT) {
        input = document.createElement("select");
        for (const value of field.values ?? []) {
          const option = document.createElement("option");
          option.value = String(value);
          option.textContent = String(value);
          input.append(option);
        }
      } else {
        input = document.createElement("input");
        input.type = control === CONTROL.NUMBER ? "number" : "text";
        if (control === CONTROL.NUMBER) {
          input.setAttribute("inputmode", "decimal");
          input.setAttribute("step", "1");
        }
        if (field.max_len) input.setAttribute("maxlength", String(field.max_len));
      }
      input.id = id;
      input.className = "neo-well-input";
      if (field.required !== false) input.setAttribute("aria-required", "true");
      wrapper.append(label, input);
      fieldsHost.append(wrapper);
      controls.push({ field, input, control });
    }
    if (profile) {
      title.textContent = `${text("capture.title", "Quick capture")} · ${profile.name ?? profile.id ?? ""}`.trim();
    }
  }

  /** Loads the profile through the gateway when the shell did not hand it in. */
  async function refresh() {
    if (destroyed) return null;
    if (ctx.profile) {
      paintFields(schemaView({ ok: true, json: { profile: ctx.profile } }, ctx.config?.schemaId).schema, ctx.profile);
      return schema;
    }
    paintState("loading");
    let response = null;
    if (typeof api.getProfile === "function") {
      try {
        response = await api.getProfile();
      } catch {
        response = { ok: false, status: 0, json: null, text: "" };
      }
    }
    if (destroyed) return null;
    const view = schemaView(response, ctx.config?.schemaId);
    if (view.state === "data") {
      paintFields(view.schema, view.profile);
    } else {
      paintFields(null);
      paintState(view.state === "empty" ? "empty" : view.state, view.code);
    }
    return schema;
  }

  /** Reads the controls into a payload; `{ ok, payload, reason }`. */
  function readPayload() {
    const payload = {};
    for (const { field, input, control } of controls) {
      if (control === CONTROL.CHECKBOX) {
        payload[field.name] = Boolean(input.checked);
        continue;
      }
      const raw = String(input.value ?? "").trim();
      if (!raw) {
        if (field.required !== false) return { ok: false, payload: null, reason: `${humanize(field.name)}: ${text("field.required", "required")}` };
        continue;
      }
      if (control === CONTROL.NUMBER) {
        const parsed = parseInteger(raw);
        if (!parsed.ok) return { ok: false, payload: null, reason: `${humanize(field.name)}: ${text("field.integer", "enter a whole number")}` };
        payload[field.name] = parsed.value;
      } else {
        payload[field.name] = raw;
      }
    }
    return { ok: true, payload, reason: "" };
  }

  async function seal() {
    if (busy || destroyed || !schema) return null;
    const read = readPayload();
    if (!read.ok) {
      // A validation error keeps the form usable: state stays `data`, the
      // reason is written next to it.
      root.dataset.state = "data";
      status.textContent = read.reason;
      return null;
    }
    busy = true;
    paintState("loading");
    status.textContent = text("seal.busy", "Sealing");
    submit.setAttribute("aria-busy", "true");
    let response = null;
    let missingApi = false;
    try {
      if (typeof api.sealReceipt !== "function") {
        missingApi = true;
        throw new Error("SEAL_API_MISSING");
      }
      response = await api.sealReceipt(schema.kind_code, read.payload);
    } catch {
      response = { ok: false, status: 0, json: null, text: "" };
    } finally {
      busy = false;
      submit.removeAttribute("aria-busy");
    }
    if (destroyed) return null;
    if (response?.ok) {
      const receiptId = String(response.json?.receiptId ?? response.json?.receipt_id ?? "");
      paintState("data", text("seal.done", "Record sealed"));
      const hash = element(document, "p", "nx-capture__hash", `${text("seal.hash", "Receipt hash")} ${abbreviated(receiptId)}`);
      if (receiptId) hash.title = receiptId;
      result.replaceChildren(hash);
    } else if (response?.status === 403) {
      paintState("forbidden");
    } else if (missingApi) {
      paintState("error", "SEAL_API_MISSING");
    } else if (!response?.status) {
      paintState("offline");
    } else {
      paintState("error", `HTTP ${response.status}: ${response.text ?? ""}`);
    }
    return response;
  }

  const onSubmit = (event) => {
    event.preventDefault();
    void seal();
  };
  form.addEventListener("submit", onSubmit);

  paintFields(schemaView({ ok: true, json: { profile: ctx.profile } }, ctx.config?.schemaId).schema, ctx.profile);

  return {
    elements: { root, form, fieldsHost, status, submit, result },
    refresh,
    seal,
    readPayload,
    destroy() {
      destroyed = true;
      form.removeEventListener("submit", onSubmit);
      container.replaceChildren();
    },
  };
}
