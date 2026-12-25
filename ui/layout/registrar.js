// S3 Registrar and S4 Resultado (DESIGN.md §13, §24): the capture screen of
// the active profile, generated from its payload schema.
//
// The form is generated from the schema, never hand-written per industry: one
// control per field, chosen by the §11.2 table (`controlFor`). Industry text
// never lives here - field labels are the schema's own field names and every
// fixed string goes through the vocabulary (`ctx.vocab`: the profile's
// `[vocabulary]`, then the generic system text of ui/shell/vocabulary.js).
//
// Sealing uses the typed record endpoint when the shell provides it
// (`createRecord`, POST /v1/records): the schema id and its fields are
// validated by the gateway against the active profile before sealing. Without
// it the free-form path stays (`sealReceipt`, POST /v1/acp/receipt), which is
// what the legacy form has always used. Both follow §10.3: the button reads
// "Sealing" while the symbol turns, then the face seats, the hash appears and
// the aria-live region announces the sealed record. On failure there is no
// closing turn: the error is written and the data stays in the form - a
// field-level server error is written on its own field. A request that never
// reached the gateway (a thrown fetch) is the offline state: the payload is
// queued on this device and retried.
//
// Every data region designs the five states of §11.11: the form region (the
// schema answer) and the result region (the seal answer).

import { SEAL_TEXT, createSeal } from "../design/seal.js";
import { abbreviateHash, formatSealTime, groupHash, localTimeZone } from "../design/format.js";

const DEFAULT_VOCAB = (key, fallback) => fallback ?? key;

/** Where a pending seal waits between an offline attempt and its retry. */
export const QUEUE_STORAGE_KEY = "nexus_zt_seal_queue";

/** Version of the stored queue envelope (a bare array is the legacy form). */
export const QUEUE_VERSION = 2;

/** The integrity algorithm of a stored queue element. */
export const QUEUE_MAC_ALG = "HMAC-SHA-256";

/**
 * Stable JSON of `value`: object keys sorted, so a MAC computed before a reload
 * still matches after one. Values are the JSON ones the queue stores.
 */
export function canonicalJson(value) {
  if (Array.isArray(value)) return `[${value.map(canonicalJson).join(",")}]`;
  if (value && typeof value === "object") {
    const keys = Object.keys(value).sort();
    return `{${keys.map((key) => `${JSON.stringify(key)}:${canonicalJson(value[key])}`).join(",")}}`;
  }
  return JSON.stringify(value) ?? "null";
}

// The imported HMAC key, kept between calls: importKey is the expensive half.
let hmacKey = { material: null, key: null };

/**
 * HMAC-SHA-256 of `text` under `keyMaterial` (the session token), lowercase hex.
 * Resolves to "" when the platform has no WebCrypto (the queue then keeps the
 * legacy behavior: no integrity, see `verifyQueue`).
 */
async function hmacHex(keyMaterial, text) {
  const subtle = globalThis.crypto?.subtle;
  if (!subtle || !keyMaterial) return "";
  try {
    if (hmacKey.material !== keyMaterial) {
      const key = await subtle.importKey(
        "raw",
        new TextEncoder().encode(String(keyMaterial)),
        { name: "HMAC", hash: "SHA-256" },
        false,
        ["sign"],
      );
      hmacKey = { material: keyMaterial, key };
    }
    const mac = await subtle.sign("HMAC", hmacKey.key, new TextEncoder().encode(String(text)));
    return [...new Uint8Array(mac)].map((byte) => byte.toString(16).padStart(2, "0")).join("");
  } catch {
    return "";
  }
}

/** The bytes a queue element's MAC covers: everything but the MAC itself. */
function elementContent(element) {
  const content = {};
  for (const [key, value] of Object.entries(element)) {
    if (key !== "mac") content[key] = value;
  }
  return canonicalJson(content);
}

/** The MAC of one queue element. */
function elementMac(keyMaterial, element) {
  return hmacHex(keyMaterial, `element|${QUEUE_MAC_ALG}|${elementContent(element)}`);
}

/**
 * The MAC of the whole queue: the ordered element MACs and the count, so an
 * element added, removed, duplicated or reordered breaks it even when every
 * kept element is intact.
 */
function queueMac(keyMaterial, count, items) {
  return hmacHex(
    keyMaterial,
    `queue|${QUEUE_MAC_ALG}|${QUEUE_VERSION}|${count}|${items.map((item) => item.mac ?? "").join("|")}`,
  );
}

// Idempotency keys of the queued seals: a replayed element is the same seal.
let idempotencySequence = 0;

/** A fresh idempotency key (printable ASCII, unique per capture attempt). */
function newIdempotencyKey() {
  idempotencySequence += 1;
  const random =
    globalThis.crypto?.randomUUID?.() ??
    `${Date.now().toString(36)}${Math.random().toString(36).slice(2, 10)}`;
  return `seal-${random}-${idempotencySequence}`;
}

/** The seven controls of the §11.2 field table. */
export const CONTROL = Object.freeze({
  NUMBER: "number",
  TEXT: "text",
  SEGMENTED: "segmented",
  SELECT: "select",
  CHECKBOX: "checkbox",
  DATETIME: "datetime",
  FILE: "file",
  UNSUPPORTED: "unsupported",
});

/**
 * The §11.2 control of one schema field:
 * - `int` -> big numeric input (unit suffix, inputmode=decimal, no floats);
 * - `string` -> text with a counter from 80% of max_len;
 * - `enum` with at most 4 values -> segmented radiogroup, more -> select;
 * - `bool` -> affirmative checkbox;
 * - date/time -> the native input (the timezone is shown beside it);
 * - `file` -> drop zone with name, size and hash.
 */
export function controlFor(field = {}) {
  switch (String(field.type ?? "")) {
    case "int":
      return CONTROL.NUMBER;
    case "string":
      return CONTROL.TEXT;
    case "enum":
      return Array.isArray(field.values) && field.values.length > 4 ? CONTROL.SELECT : CONTROL.SEGMENTED;
    case "bool":
      return CONTROL.CHECKBOX;
    case "date":
    case "time":
    case "datetime":
    case "datetime-local":
      return CONTROL.DATETIME;
    case "file":
      return CONTROL.FILE;
    default:
      return CONTROL.UNSUPPORTED;
  }
}

/** §11.2: required by default; only `required: false` is marked "(optional)". */
export function isRequired(field = {}) {
  return field.required !== false;
}

/** A schema field name as a label: `sensor_id` -> "Sensor id" (profile data, never industry text). */
export function humanize(name) {
  const text = String(name ?? "")
    .replace(/[._-]+/g, " ")
    .trim();
  return text ? text[0].toUpperCase() + text.slice(1) : "";
}

/**
 * The integer a numeric field may submit: digits with an optional sign, never a
 * decimal (§11.2 "sin floats en el envío"). Returns `{ ok, value, reason }`.
 */
export function parseInteger(text) {
  const value = String(text ?? "").trim();
  if (!/^[+-]?\d+$/.test(value)) return { ok: false, value: null, reason: "not_an_integer" };
  const number = Number(value);
  if (!Number.isSafeInteger(number)) return { ok: false, value: null, reason: "out_of_range" };
  return { ok: true, value: number, reason: "" };
}

/** Whether a payload carries a float anywhere: the last guard before the wire. */
export function hasFloat(value) {
  if (typeof value === "number") return !Number.isInteger(value);
  if (Array.isArray(value)) return value.some(hasFloat);
  if (value && typeof value === "object") return Object.values(value).some(hasFloat);
  return false;
}

/** A byte count in binary units with the locale's separator (§22: `12,4 KiB`). */
export function formatBytes(size) {
  let value = Number(size);
  if (!Number.isFinite(value) || value < 0) return "—";
  const units = ["B", "KiB", "MiB", "GiB", "TiB"];
  let unit = 0;
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024;
    unit += 1;
  }
  const formatted =
    unit === 0
      ? String(Math.round(value))
      : new Intl.NumberFormat(undefined, { maximumFractionDigits: 1 }).format(value);
  return `${formatted} ${units[unit]}`;
}

/**
 * The §11.11 state of one `GET /v1/profile` answer for this screen:
 * `{ state, schema, profile, code }` with `state` one of `data`, `empty`,
 * `error`, `forbidden`, `offline`. `schemaId` is the binding of the widget
 * (config.schemaId) and falls back to the profile's primary schema.
 */
export function schemaView(response, schemaId = null) {
  if (!response) return { state: "offline", schema: null, profile: null, code: "" };
  if (!response.ok) {
    if (response.status === 403) return { state: "forbidden", schema: null, profile: null, code: "HTTP 403" };
    if (!response.status) return { state: "offline", schema: null, profile: null, code: String(response.text ?? "") };
    return { state: "error", schema: null, profile: null, code: `HTTP ${response.status}: ${response.text ?? ""}` };
  }
  const profile = response.json?.profile ?? null;
  if (!profile) return { state: "empty", schema: null, profile: null, code: "" };
  const schemas = Array.isArray(profile.payload_schemas) ? profile.payload_schemas : [];
  const wanted = schemaId ?? profile.ui?.primary_schema ?? schemas[0]?.id ?? null;
  const schema = wanted ? (schemas.find((entry) => entry?.id === wanted) ?? null) : null;
  if (!schema) return { state: "empty", schema: null, profile, code: wanted ?? "" };
  return { state: "data", schema, profile, code: "" };
}

function element(document, tag, className, text) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
}

/**
 * Builds the S3 Registrar into `options.host`.
 *
 * Options: `host`, `document`, `vocab`, `api` (`{ getProfile, createRecord,
 * sealReceipt }`), `schemaId` (the widget's binding), `profile` (the active
 * profile, when the shell already resolved it), `perms` (`{ canSeal }`),
 * `sessionToken` (key material of the offline queue's integrity check; without
 * it the queue keeps its legacy, unchecked form), `onSealed(entry)` and
 * `onBack()`.
 *
 * Returns `{ element, refresh, seal, flush, pending, destroy }`.
 */
export function createRegistrar(options = {}) {
  const document = options.document ?? globalThis.document;
  const vocab = options.vocab ?? DEFAULT_VOCAB;
  const api = options.api ?? {};
  const perms = options.perms ?? {};
  const schemaId = options.schemaId ?? null;
  const integrityKey = String(options.sessionToken ?? "");
  const text = (key, fallback) => vocab(key, fallback);

  let profile = options.profile ?? null;
  let schema = null;
  let lastSchema = null;
  let controls = [];
  let busy = false;
  let destroyed = false;
  let { items: queue, meta: queueMeta } = loadQueue();
  const verifiedElements = new WeakSet();
  let lastSealed = null;

  // ------------------------------------------------------------- the frame

  const root = element(document, "section", "nx-registrar");
  root.dataset.testid = "registrar";

  const head = element(document, "header", "nx-registrar__head");
  const heading = element(document, "div", "nx-registrar__heading");
  const title = element(document, "h2", "nx-registrar__title", text("registrar.title", "Register a record"));
  title.id = "nx-registrar-title";
  const context = element(document, "p", "nx-registrar__context");
  heading.append(title, context);
  head.append(heading);
  if (typeof options.onBack === "function") {
    const back = element(document, "button", "nx-button", text("registrar.back", "Back"));
    back.type = "button";
    back.dataset.variant = "ghost";
    back.addEventListener("click", () => options.onBack());
    head.append(back);
  }

  const form = document.createElement("form");
  form.className = "nx-registrar__form";
  form.setAttribute("aria-labelledby", title.id);
  const formStateHost = element(document, "div", "nx-state-host");
  const fieldsHost = element(document, "div", "nx-registrar__fields");
  const summary = element(document, "div", "nx-registrar__summary");
  summary.setAttribute("role", "alert");
  summary.hidden = true;

  const actions = element(document, "div", "nx-registrar__actions");
  const sealButton = element(document, "button", "nx-button", text("seal.submit", "Seal record"));
  sealButton.type = "submit";
  sealButton.dataset.variant = "primary";
  sealButton.dataset.action = "seal";
  const sealReason = element(document, "p", "nx-field__help");
  sealReason.hidden = true;
  actions.append(sealButton, sealReason);
  form.append(formStateHost, fieldsHost, summary, actions);

  const sealHost = element(document, "div", "nx-registrar__seal");
  const resultHost = element(document, "section", "nx-registrar__result");
  resultHost.setAttribute("role", "region");
  resultHost.setAttribute("aria-label", text("result.region", "Result"));
  const live = element(document, "p", "nx-seal-live nx-registrar__live");
  live.setAttribute("aria-live", "polite");
  live.setAttribute("aria-atomic", "true");

  root.append(head, form, sealHost, resultHost, live);
  options.host?.append(root);

  // ------------------------------------------------------------- the schema

  async function refresh() {
    if (destroyed) return null;
    // A reload keeps the last generated form on screen: the five states are
    // about the answer, not about losing typed data.
    paintFormState("loading", { keep: Boolean(lastSchema) });
    let response = null;
    if (typeof api.getProfile === "function") {
      try {
        response = await api.getProfile();
      } catch {
        response = { ok: false, status: 0, json: null, text: "" };
      }
    } else if (profile) {
      // The shell already resolved the profile: no second request is needed.
      response = { ok: true, status: 200, json: { profile }, text: "" };
    } else {
      response = { ok: false, status: 0, json: null, text: "PROFILE_API_MISSING" };
    }
    if (destroyed) return null;
    const view = schemaView(response, schemaId);
    if (view.state === "data") {
      if (view.profile) profile = view.profile;
      paintSchema(view.schema);
      return view;
    }
    if (view.state === "offline" && lastSchema) {
      // §11.11 offline: the last copy stays usable and the reason is written.
      paintFormState("offline", { keep: true });
      return view;
    }
    paintFormState(view.state, { code: view.code });
    return view;
  }

  /** Paints the generated form of one schema (the `data` state). */
  function paintSchema(next) {
    schema = next;
    lastSchema = next;
    title.textContent = schema.id;
    context.textContent = profile?.name ?? profile?.id ?? "";
    fieldsHost.replaceChildren();
    summary.hidden = true;
    summary.replaceChildren();
    controls = [];
    for (const [index, field] of (schema.fields ?? []).entries()) {
      const control = buildField(field, index);
      controls.push(control);
      fieldsHost.append(control.root);
    }
    formStateHost.replaceChildren();
    sealButton.disabled = controls.length === 0 || perms.canSeal === false;
    if (perms.canSeal === false) {
      sealReason.hidden = false;
      sealReason.textContent = text("seal.no_permission", "Your role cannot seal records.");
    } else {
      sealReason.hidden = true;
      sealReason.textContent = "";
    }
    paintSeal({ state: "draft", verdict: text("state.draft", SEAL_TEXT.draft) }, "md");
    paintResult({ state: "empty" });
  }

  /**
   * The five states of the form region (§11.11). `keep` leaves the last
   * generated fields on screen (offline); any other state clears them.
   */
  function paintFormState(state, { code = "", keep = false } = {}) {
    formStateHost.replaceChildren();
    if (state === "data") return;
    if (!keep) {
      fieldsHost.replaceChildren();
      controls = [];
    }
    sealButton.disabled =
      perms.canSeal === false ||
      state === "loading" ||
      state === "empty" ||
      state === "error" ||
      state === "forbidden" ||
      (state === "offline" && !keep);

    const block = element(document, "div", "nx-state");
    block.dataset.state = state;
    if (state === "loading") {
      block.append(element(document, "p", "nx-state__title", text("registrar.loading", "Loading the capture schema...")));
      for (let line = 0; line < 3; line += 1) block.append(element(document, "div", "nx-skeleton"));
    } else if (state === "empty") {
      block.append(
        element(document, "p", "nx-state__title", text("registrar.empty", "This profile declares no capture schema.")),
        element(document, "p", "nx-state__body", text("registrar.empty_body", "The form appears when the active profile declares one.")),
        stateActions([stateButton(text("registrar.reload", "Reload"), () => void refresh())]),
      );
    } else if (state === "forbidden") {
      block.append(
        element(document, "p", "nx-state__title", text("error.forbidden", "No permission. Ask the owner")),
        element(document, "p", "nx-state__body", text("registrar.forbidden_body", "An Owner of this tenant can grant the seal permission.")),
      );
    } else if (state === "offline") {
      block.append(
        element(document, "p", "nx-state__title", text("net.offline", "Offline. Saved here and sent when you reconnect")),
        element(document, "p", "nx-state__body", text("registrar.offline_body", "The form keeps the last loaded schema; a seal is queued on this device.")),
        stateActions([stateButton(text("registrar.retry", "Retry"), () => void refresh())]),
      );
    } else {
      block.append(
        element(document, "p", "nx-state__title", text("registrar.error", "The capture schema could not be loaded")),
        element(document, "p", "nx-state__body", text("error.generic", "Not completed. Retry or copy the code")),
      );
      if (code) block.append(codeHash(code));
      block.append(stateActions([stateButton(text("registrar.retry", "Retry"), () => void refresh())]));
    }
    formStateHost.append(block);
  }

  function stateActions(buttons) {
    const row = element(document, "div", "nx-state__actions");
    row.append(...buttons);
    return row;
  }

  function stateButton(label, onClick, variant = "secondary") {
    const button = element(document, "button", "nx-button", label);
    button.type = "button";
    button.dataset.variant = variant;
    button.addEventListener("click", onClick);
    return button;
  }

  // ------------------------------------------------------------- the fields

  function fieldLabel(field) {
    const required = isRequired(field);
    const suffix = required ? "" : ` (${text("field.optional", "optional")})`;
    return `${humanize(field.name)}${suffix}`;
  }

  function requiredError() {
    return text("field.error.required", "This field is required.");
  }

  /**
   * One field of the schema as a control: label -> help -> control -> error
   * (§11.2). `read()` returns `{ include, value, error }`; `focus()` and
   * `reset()` round it out.
   */
  function buildField(field, index) {
    const type = controlFor(field);
    const safeName = String(field.name ?? "field").replace(/[^\w-]+/g, "-");
    const id = `nx-registrar-field-${index}-${safeName}`;
    const labelId = `${id}-label`;
    const helpId = `${id}-help`;
    const errorId = `${id}-error`;

    const root = element(document, "div", "nx-field");
    root.dataset.field = String(field.name ?? "");
    root.dataset.control = type;

    const error = element(document, "p", "nx-field__error");
    error.id = errorId;
    error.hidden = true;

    const help = element(document, "p", "nx-field__help");
    help.id = helpId;
    help.hidden = true;

    let describedBy = errorId;
    let focusTarget = null;
    let setInvalid = () => {};
    let read = () => ({ include: false });
    let reset = () => {};

    function setError(message) {
      error.textContent = message ?? "";
      error.hidden = !message;
      root.dataset.invalid = message ? "true" : "false";
      setInvalid(Boolean(message));
    }

    /** Validates on leaving the field, and again while typing once an error is shown (§20). */
    function watch(input) {
      input.addEventListener("blur", () => setError(read().error ?? ""));
      input.addEventListener("input", () => {
        if (!error.hidden) setError(read().error ?? "");
      });
    }

    if (type === CONTROL.NUMBER || type === CONTROL.TEXT) {
      const label = element(document, "label", "nx-field__label", fieldLabel(field));
      label.setAttribute("for", id);
      const box = element(document, "div", "nx-field__box");
      const input = document.createElement("input");
      input.id = id;
      input.type = "text";
      input.setAttribute("autocomplete", "off");
      input.setAttribute("aria-describedby", errorId);
      input.setAttribute("aria-required", String(isRequired(field)));
      if (type === CONTROL.NUMBER) {
        input.className = "nx-registrar__number";
        // §11.2: the numeric keyboard may carry a decimal key, but a decimal
        // value never reaches the payload (`parseInteger`).
        input.setAttribute("inputmode", "decimal");
        box.append(input);
        if (field.unit) box.append(element(document, "span", "nx-field__unit", String(field.unit)));
      } else {
        box.append(input);
      }
      root.append(label, box);

      let counter = null;
      const max = Number(field.max_len);
      if (type === CONTROL.TEXT && Number.isFinite(max) && max > 0) {
        input.maxLength = max;
        help.hidden = true;
        counter = element(document, "span", "nx-registrar__counter");
        counter.hidden = true;
        help.append(counter);
        input.addEventListener("input", () => {
          const length = input.value.length;
          // §11.2: the counter appears from 80% of the maximum.
          counter.hidden = length < Math.ceil(max * 0.8);
          help.hidden = counter.hidden;
          counter.textContent = `${length}/${max}`;
        });
      }
      if (type === CONTROL.NUMBER && field.unit) {
        help.hidden = false;
        help.textContent = text("field.unit_help", "Whole number in the declared unit.");
      }
      if (!help.hidden || counter) {
        root.append(help);
        describedBy = `${helpId} ${errorId}`;
        input.setAttribute("aria-describedby", describedBy);
      }
      root.append(error);

      read = () => {
        const value = input.value;
        if (type === CONTROL.TEXT && Number.isFinite(max) && max > 0 && value.length > max) {
          return { include: false, error: `${text("field.error.max", "At most")} ${max} ${text("field.error.max_suffix", "characters.")}` };
        }
        if (!value.trim()) return isRequired(field) ? { include: false, error: requiredError() } : { include: false };
        if (type === CONTROL.NUMBER) {
          const parsed = parseInteger(value);
          if (!parsed.ok) {
            return {
              include: false,
              error:
                parsed.reason === "out_of_range"
                  ? text("field.error.range", "The number is out of range.")
                  : text("field.error.integer", "Use a whole number: no decimals."),
            };
          }
          return { include: true, value: parsed.value };
        }
        return { include: true, value };
      };
      focusTarget = input;
      setInvalid = (invalid) => input.setAttribute("aria-invalid", String(invalid));
      reset = () => {
        input.value = "";
        if (counter) {
          counter.hidden = true;
          counter.textContent = "";
        }
        setError("");
      };
      watch(input);
    } else if (type === CONTROL.SEGMENTED) {
      const label = element(document, "span", "nx-field__label", fieldLabel(field));
      label.id = labelId;
      const group = element(document, "div", "nx-segmented nx-registrar__segmented");
      group.setAttribute("role", "radiogroup");
      group.setAttribute("aria-labelledby", labelId);
      group.setAttribute("aria-describedby", errorId);
      group.setAttribute("aria-required", String(isRequired(field)));
      let selected = "";
      const buttons = [];
      for (const value of field.values ?? []) {
        const option = element(document, "button", "nx-button nx-registrar__option", humanize(value));
        option.type = "button";
        option.setAttribute("role", "radio");
        option.setAttribute("aria-checked", "false");
        option.dataset.value = String(value);
        const choose = () => {
          selected = String(value);
          for (const button of buttons) button.setAttribute("aria-checked", String(button.dataset.value === selected));
        };
        option.addEventListener("click", choose);
        // §21: arrows move through a segmented control and select as they go.
        option.addEventListener("keydown", (event) => {
          if (event.key !== "ArrowRight" && event.key !== "ArrowLeft") return;
          event.preventDefault();
          const at = buttons.indexOf(option);
          const step = event.key === "ArrowRight" ? 1 : -1;
          const next = buttons[(at + step + buttons.length) % buttons.length];
          next?.focus();
          next?.click();
        });
        buttons.push(option);
        group.append(option);
      }
      root.append(label, group, error);
      read = () => {
        if (!selected) return isRequired(field) ? { include: false, error: requiredError() } : { include: false };
        return { include: true, value: selected };
      };
      focusTarget = buttons[0] ?? null;
      setInvalid = (invalid) => group.setAttribute("aria-invalid", String(invalid));
      reset = () => {
        selected = "";
        for (const button of buttons) button.setAttribute("aria-checked", "false");
        setError("");
      };
    } else if (type === CONTROL.SELECT) {
      const label = element(document, "label", "nx-field__label", fieldLabel(field));
      label.setAttribute("for", id);
      const box = element(document, "div", "nx-field__box");
      const select = document.createElement("select");
      select.id = id;
      select.setAttribute("aria-describedby", errorId);
      select.setAttribute("aria-required", String(isRequired(field)));
      const placeholder = document.createElement("option");
      placeholder.setAttribute("value", "");
      placeholder.textContent = text("field.choose", "Choose…");
      select.append(placeholder);
      for (const value of field.values ?? []) {
        const option = document.createElement("option");
        option.setAttribute("value", String(value));
        option.textContent = humanize(value);
        select.append(option);
      }
      box.append(select);
      root.append(label, box, error);
      read = () => {
        if (!select.value) return isRequired(field) ? { include: false, error: requiredError() } : { include: false };
        return { include: true, value: select.value };
      };
      focusTarget = select;
      setInvalid = (invalid) => select.setAttribute("aria-invalid", String(invalid));
      reset = () => {
        select.value = "";
        setError("");
      };
      watch(select);
    } else if (type === CONTROL.CHECKBOX) {
      const label = element(document, "label", "nx-registrar__check");
      const input = document.createElement("input");
      input.type = "checkbox";
      input.id = id;
      input.setAttribute("aria-describedby", errorId);
      label.append(input, element(document, "span", null, humanize(field.name)));
      root.append(label, error);
      read = () => ({ include: true, value: Boolean(input.checked) });
      focusTarget = input;
      reset = () => {
        input.checked = false;
        setError("");
      };
    } else if (type === CONTROL.DATETIME) {
      const label = element(document, "label", "nx-field__label", fieldLabel(field));
      label.setAttribute("for", id);
      const box = element(document, "div", "nx-field__box");
      const input = document.createElement("input");
      input.id = id;
      input.type =
        String(field.type) === "date" ? "date" : String(field.type) === "time" ? "time" : "datetime-local";
      input.setAttribute("aria-describedby", `${helpId} ${errorId}`);
      input.setAttribute("aria-required", String(isRequired(field)));
      box.append(input);
      // §11.2: the timezone is shown beside a date or time field.
      help.hidden = false;
      help.textContent = `${text("field.timezone", "Time zone")}: ${localTimeZone()}`;
      root.append(label, box, help, error);
      read = () => {
        const value = input.value;
        if (!value) return isRequired(field) ? { include: false, error: requiredError() } : { include: false };
        // datetime-local is submitted as an absolute instant; date and time
        // stay the literal local value they name.
        if (input.type === "datetime-local") {
          const date = new Date(value);
          return { include: true, value: Number.isNaN(date.getTime()) ? value : date.toISOString() };
        }
        return { include: true, value };
      };
      focusTarget = input;
      setInvalid = (invalid) => input.setAttribute("aria-invalid", String(invalid));
      reset = () => {
        input.value = "";
        setError("");
      };
      watch(input);
    } else if (type === CONTROL.FILE) {
      const label = element(document, "span", "nx-field__label", fieldLabel(field));
      label.id = labelId;
      const drop = element(document, "div", "nx-registrar__drop");
      drop.setAttribute("role", "group");
      drop.setAttribute("aria-labelledby", labelId);
      drop.setAttribute("aria-describedby", errorId);
      drop.tabIndex = 0;
      const input = document.createElement("input");
      input.type = "file";
      input.id = id;
      input.hidden = true;
      const choose = stateButton(text("field.file.choose", "Choose file"), () => input.click());
      const info = element(document, "p", "nx-field__help nx-registrar__file", text("field.file.none", "No file chosen."));
      const trouble = element(document, "p", "nx-field__help");
      drop.append(info, choose, trouble, input);
      let file = null;
      let hash = "";
      const paintFile = () => {
        if (!file) {
          info.textContent = text("field.file.none", "No file chosen.");
          return;
        }
        const shown = hash ? abbreviateHash(hash) : text("field.file.hash_pending", "hash pending");
        info.textContent = `${file.name ?? "file"} · ${formatBytes(file.size)} · ${shown}`;
        info.title = hash;
      };
      const select = (next) => {
        file = next ?? null;
        hash = file?.sha256 ? String(file.sha256) : "";
        paintFile();
        if (file && !hash) {
          void hashFile(file).then((digest) => {
            if (file === next && digest) {
              hash = digest;
              paintFile();
            }
          });
        }
        if (!error.hidden) setError(read().error ?? "");
      };
      input.addEventListener("change", () => select(input.files?.[0] ?? null));
      drop.addEventListener("dragover", (event) => {
        event.preventDefault?.();
        drop.dataset.dragging = "true";
      });
      drop.addEventListener("dragleave", () => {
        drop.dataset.dragging = "false";
      });
      drop.addEventListener("drop", (event) => {
        event.preventDefault?.();
        drop.dataset.dragging = "false";
        select(event.dataTransfer?.files?.[0] ?? null);
      });
      root.append(label, drop, error);
      read = () => {
        if (!file) return isRequired(field) ? { include: false, error: requiredError() } : { include: false };
        return {
          include: true,
          value: { name: String(file.name ?? ""), size: Number(file.size ?? 0), sha256: hash },
        };
      };
      focusTarget = drop;
      reset = () => {
        file = null;
        hash = "";
        input.value = "";
        paintFile();
        setError("");
      };
    } else {
      // A type this build cannot draw is said, not guessed: the form cannot
      // seal while it stays unknown.
      const label = element(document, "span", "nx-field__label", humanize(field.name));
      root.append(
        label,
        element(document, "p", "nx-field__error", `${text("field.error.unsupported", "Unsupported field type")}: ${field.type}`),
      );
      read = () => ({ include: false, error: `${text("field.error.unsupported", "Unsupported field type")}: ${field.type}` });
    }

    return {
      field,
      root,
      read,
      reset,
      setError,
      focus() {
        focusTarget?.focus?.();
      },
    };
  }

  /** The SHA-256 of a file, when the platform can compute it. */
  async function hashFile(file) {
    if (file?.sha256) return String(file.sha256);
    const subtle = globalThis.crypto?.subtle;
    if (!subtle || typeof file?.arrayBuffer !== "function") return "";
    try {
      const digest = await subtle.digest("SHA-256", await file.arrayBuffer());
      return [...new Uint8Array(digest)].map((byte) => byte.toString(16).padStart(2, "0")).join("");
    } catch {
      return "";
    }
  }

  /** The typed values as the payload: required fields checked, no floats ever. */
  function collect() {
    const payload = {};
    const errors = [];
    for (const control of controls) {
      const answer = control.read();
      if (answer.error) {
        control.setError(answer.error);
        errors.push({ control, label: humanize(control.field.name), error: answer.error });
        continue;
      }
      control.setError("");
      if (answer.include) payload[control.field.name] = answer.value;
    }
    if (!errors.length && hasFloat(payload)) {
      errors.push({
        control: null,
        label: text("form.summary", "Payload"),
        error: text("field.error.integer", "Use a whole number: no decimals."),
      });
    }
    return { payload, errors };
  }

  function paintSummary(errors) {
    summary.replaceChildren();
    summary.hidden = errors.length === 0;
    if (!errors.length) return;
    summary.append(element(document, "p", "nx-registrar__summary-title", text("form.summary", "Review the marked fields:")));
    const list = document.createElement("ul");
    for (const entry of errors) {
      const item = document.createElement("li");
      const link = element(document, "button", "nx-registrar__summary-link", `${entry.label}: ${entry.error}`);
      link.type = "button";
      link.addEventListener("click", () => entry.control?.focus());
      item.append(link);
      list.append(item);
    }
    summary.append(list);
  }

  // ------------------------------------------------------------- the seal

  const kindCode = () => Number(schema?.kind_code ?? 1);

  /**
   * The seal call for `payload`: the typed record endpoint when the shell
   * provides it (the schema is bound), else the free-form receipt path.
   * `null` when the shell provides neither.
   */
  function sealCall(payload, schemaId = schema?.id, idempotencyKey) {
    if (schemaId && typeof api.createRecord === "function") {
      return () => api.createRecord(schemaId, payload, idempotencyKey);
    }
    if (typeof api.sealReceipt === "function") {
      return () => api.sealReceipt(kindCode(), payload);
    }
    return null;
  }

  /**
   * The message of one server field error. The vocabulary carries the wording
   * of the codes this build knows; the server detail is the fallback.
   */
  function serverErrorMessage(entry) {
    const code = String(entry?.code ?? "");
    const detail = entry?.detail ? String(entry.detail) : "";
    if (code === "float_forbidden") return text("field.error.integer", "Use a whole number: no decimals.");
    if (code === "missing_required") return text("field.error.required", "This field is required.");
    if (code === "not_in_enum") return text("field.error.enum", "Choose one of the listed values.");
    if (code === "unknown_field") return text("field.error.unknown", "This field is not in the schema.");
    if (code === "wrong_type") return text("field.error.type", "Check the value's type.");
    return detail || text("error.generic", "Not completed. Retry or copy the code");
  }

  /**
   * Writes the gateway's field-level errors on their fields (§11.2: the error
   * is part of the field, linked with aria-describedby), summarizes them and
   * focuses the first one. Returns whether any was shown.
   */
  function showServerErrors(response) {
    const entries = Array.isArray(response?.json?.fields) ? response.json.fields : [];
    const errors = [];
    for (const entry of entries) {
      const name = String(entry?.field ?? "");
      const control = controls.find((candidate) => String(candidate.field?.name ?? "") === name) ?? null;
      const message = serverErrorMessage(entry);
      control?.setError(message);
      errors.push({ control, label: name ? humanize(name) : text("form.summary", "Payload"), error: message });
    }
    if (!errors.length) return false;
    paintSummary(errors);
    errors[0].control?.focus();
    return true;
  }

  function paintSeal(fields, size) {
    sealHost.replaceChildren(createSeal({ ...fields, size }, document));
  }

  function restoreButton(label) {
    sealButton.textContent = label;
    sealButton.removeAttribute("aria-busy");
  }

  async function seal() {
    if (busy || destroyed) return null;
    if (!schema) {
      paintFormState("empty");
      return null;
    }
    const { payload, errors } = collect();
    if (errors.length) {
      paintSummary(errors);
      errors[0].control?.focus();
      return null;
    }
    paintSummary([]);
    // One key per capture attempt: a queued replay of a lost answer is the
    // same seal, never a second one.
    const idempotencyKey = newIdempotencyKey();
    const call = sealCall(payload, schema.id, idempotencyKey);
    if (!call) {
      paintResult({ state: "error", code: "SEAL_API_MISSING", retry: false });
      return null;
    }

    busy = true;
    const label = sealButton.textContent;
    sealButton.textContent = text("seal.busy", "Sealing");
    sealButton.setAttribute("aria-busy", "true");
    live.textContent = "";
    // §10.3: the turning face while the request runs; the seated face or the
    // broken one replaces it, never the other way round.
    paintSeal({ state: "sealing", verdict: text("state.sealing", SEAL_TEXT.sealing) }, "md");
    paintResult({ state: "loading" });

    let response;
    try {
      response = await call();
    } catch {
      busy = false;
      restoreButton(label);
      await enqueue({
        schemaId: schema.id,
        kindCode: kindCode(),
        payload,
        at: new Date().toISOString(),
        idempotencyKey,
      });
      paintSeal({ state: "queued", verdict: text("state.queued", SEAL_TEXT.queued), meta: text("net.offline", "Offline") }, "md");
      paintResult({ state: "offline" });
      live.textContent = text("net.offline", "Offline. Saved here and sent when you reconnect");
      return null;
    }
    busy = false;
    restoreButton(label);

    if (response?.ok) {
      const receiptId = String(response.json?.receiptId ?? response.json?.receipt_id ?? "");
      if (!receiptId) {
        paintSeal({ state: "invalid", verdict: text("state.invalid", SEAL_TEXT.invalid), meta: "MALFORMED_RESPONSE" }, "md");
        paintResult({
          state: "error",
          code: "MALFORMED_RESPONSE: the gateway answered without a receipt id.",
          retry: true,
        });
        return response;
      }
      const signingAlgorithms = Array.isArray(response.json?.signingAlgorithms)
        ? response.json.signingAlgorithms.map((a) => String(a))
        : ["ed25519"];
      lastSealed = {
        hash: receiptId,
        at: new Date().toISOString(),
        schemaId: schema.id,
        kindCode: kindCode(),
        signingAlgorithms,
        payload,
      };
      paintSeal({ state: "sealed", verdict: text("state.sealed", SEAL_TEXT.sealed), hash: abbreviateHash(receiptId) }, "lg");
      paintResult({ state: "data", entry: lastSealed });
      live.textContent = text("seal.done", "Record sealed");
      options.onSealed?.(lastSealed);
      return response;
    }

    const reason = response ? `HTTP ${response.status}: ${response.text ?? ""}` : "no answer";
    showServerErrors(response);
    paintSeal({ state: "invalid", verdict: text("state.invalid", SEAL_TEXT.invalid), meta: reason }, "md");
    if (response?.status === 403) paintResult({ state: "forbidden", code: "HTTP 403" });
    else paintResult({ state: "error", code: reason, retry: true });
    return response;
  }

  // ------------------------------------------------------------- the result

  function paintResult(view) {
    resultHost.replaceChildren();
    resultHost.dataset.state = view.state;
    if (view.state === "empty") {
      const block = element(document, "div", "nx-state");
      block.dataset.state = "empty";
      block.append(
        element(document, "p", "nx-state__title", text("result.empty", "No record sealed yet")),
        element(document, "p", "nx-state__body", text("result.empty_body", "Fill the form and seal it: the receipt and its hash appear here.")),
        stateActions([stateButton(text("result.to_form", "Go to the form"), () => controls[0]?.focus())]),
      );
      resultHost.append(block);
      return;
    }
    if (view.state === "loading") {
      const block = element(document, "div", "nx-state");
      block.dataset.state = "loading";
      block.append(element(document, "p", "nx-state__title", text("result.sealing", "Sealing the record...")));
      for (let line = 0; line < 2; line += 1) block.append(element(document, "div", "nx-skeleton"));
      resultHost.append(block);
      return;
    }
    if (view.state === "data") {
      renderSealed(view.entry);
      return;
    }
    if (view.state === "forbidden") {
      const block = element(document, "div", "nx-state");
      block.dataset.state = "forbidden";
      block.append(
        element(document, "p", "nx-state__title", text("error.forbidden", "No permission. Ask the owner")),
        element(document, "p", "nx-state__body", text("registrar.forbidden_body", "An Owner of this tenant can grant the seal permission.")),
      );
      if (view.code) block.append(codeHash(view.code));
      resultHost.append(block);
      return;
    }
    if (view.state === "offline") {
      const block = element(document, "div", "nx-state");
      block.dataset.state = "offline";
      block.append(
        element(document, "p", "nx-state__title", text("state.queued", SEAL_TEXT.queued)),
        element(
          document,
          "p",
          "nx-state__body",
          `${text("net.offline", "Offline. Saved here and sent when you reconnect")} ${text("sync.pending", "Pending")}: ${queue.length}.`,
        ),
        stateActions([stateButton(text("registrar.retry", "Retry"), () => void flushQueue())]),
      );
      resultHost.append(block);
      return;
    }
    // error: what happened, what to do, a retry and a copyable code.
    const block = element(document, "div", "nx-state");
    block.dataset.state = "error";
    block.append(
      element(document, "p", "nx-state__title", text("result.error", "The record was not sealed")),
      element(document, "p", "nx-state__body", text("error.generic", "Not completed. Retry or copy the code")),
    );
    if (view.code) block.append(codeHash(view.code));
    block.append(
      stateActions([
        ...(view.retry ? [stateButton(text("registrar.retry", "Retry"), () => void seal(), "primary")] : []),
        stateButton(text("result.to_form", "Go to the form"), () => controls[0]?.focus()),
      ]),
    );
    resultHost.append(block);
  }

  /** S4 Resultado: the Seal is already above; here the hash, the time and the next step. */
  function renderSealed(entry) {
    const block = element(document, "div", "nx-registrar__sealed");
    const hashRow = element(document, "div", "nx-registrar__hash");
    hashRow.append(
      element(document, "span", "nx-field__label", text("seal.hash", "Receipt hash")),
      hashElement(entry.hash),
    );
    const when = element(document, "p", "nx-field__help", `${text("seal.sealed_at", "Sealed")} ${formatSealTime(entry.at)}`);
    const claim = element(document, "p", "nx-field__help", text("claim.integrity", "Proves it has not changed, not that it is true"));

    const row = element(document, "div", "nx-registrar__actions-row");
    const again = stateButton(text("seal.again", "Seal another"), () => resetForm(), "primary");
    const detail = stateButton(text("result.detail", "See detail"), () => toggleDetail());
    detail.setAttribute("aria-expanded", "false");
    row.append(again, detail);

    const details = element(document, "div", "nx-registrar__details");
    details.hidden = true;
    const list = element(document, "dl", "nx-session");
    const rowOf = (label, value, mono = false) => {
      const wrapper = document.createElement("div");
      wrapper.append(element(document, "dt", null, label));
      const dd = document.createElement("dd");
      if (mono) dd.append(element(document, "span", "nx-hash__text", value));
      else dd.textContent = value;
      wrapper.append(dd);
      list.append(wrapper);
    };
    rowOf(text("result.schema", "Schema"), entry.schemaId, true);
    rowOf(text("result.kind", "Kind code"), String(entry.kindCode));
    if (Array.isArray(entry.signingAlgorithms) && entry.signingAlgorithms.length > 0) {
      rowOf(text("result.algorithms", "Signing algorithms"), entry.signingAlgorithms.join(" + "), true);
    }
    rowOf(text("result.hash", "Full hash"), groupHash(entry.hash), true);
    rowOf(text("result.payload", "Payload"), JSON.stringify(entry.payload));
    details.append(list);

    function toggleDetail() {
      details.hidden = !details.hidden;
      detail.setAttribute("aria-expanded", String(!details.hidden));
      detail.textContent = details.hidden ? text("result.detail", "See detail") : text("result.hide_detail", "Hide detail");
    }

    block.append(hashRow, when, row, details, claim);
    resultHost.append(block);
  }

  /** "Register another": the form clears, the result returns to its empty state. */
  function resetForm() {
    for (const control of controls) control.reset();
    paintSummary([]);
    paintSeal({ state: "draft", verdict: text("state.draft", SEAL_TEXT.draft) }, "md");
    paintResult({ state: "empty" });
    live.textContent = "";
    controls[0]?.focus();
  }

  function hashElement(full) {
    const root = element(document, "span", "nx-hash");
    const shown = element(document, "span", "nx-hash__text", abbreviateHash(full));
    shown.title = full;
    const copy = element(document, "button", "nx-hash__copy", text("seal.copy", "Copy"));
    copy.type = "button";
    copy.addEventListener("click", () => void copyValue(full, copy));
    root.append(shown, copy);
    return root;
  }

  function codeHash(code) {
    const root = element(document, "span", "nx-hash");
    root.append(
      element(document, "span", "nx-hash__text", code),
      copyButton(code),
    );
    return root;
  }

  function copyButton(value) {
    const copy = element(document, "button", "nx-hash__copy", text("seal.copy", "Copy"));
    copy.type = "button";
    copy.addEventListener("click", () => void copyValue(value, copy));
    return copy;
  }

  async function copyValue(value, button) {
    try {
      const clipboard = globalThis.navigator?.clipboard;
      if (!clipboard?.writeText) throw new Error("no clipboard");
      await clipboard.writeText(String(value));
      button.textContent = text("seal.copied", "Copied");
      button.dataset.copied = "true";
    } catch {
      button.textContent = text("seal.copy_failed", "Could not copy");
      button.dataset.copied = "false";
    }
  }

  // ------------------------------------------------------------- the queue

  function loadQueue() {
    try {
      const raw = globalThis.localStorage?.getItem(QUEUE_STORAGE_KEY);
      if (!raw) return { items: [], meta: null };
      const parsed = JSON.parse(raw);
      // The legacy form is the bare array; with integrity it is an envelope.
      if (Array.isArray(parsed)) return { items: parsed, meta: null };
      if (parsed && Array.isArray(parsed.items)) {
        return {
          items: parsed.items,
          meta: { version: parsed.v ?? 0, count: parsed.count ?? -1, mac: String(parsed.mac ?? "") },
        };
      }
      return { items: [], meta: null };
    } catch {
      return { items: [], meta: null };
    }
  }

  async function saveQueue() {
    const mac = integrityKey ? await queueMac(integrityKey, queue.length, queue) : "";
    queueMeta = { version: QUEUE_VERSION, count: queue.length, mac };
    try {
      globalThis.localStorage?.setItem(
        QUEUE_STORAGE_KEY,
        JSON.stringify({ v: QUEUE_VERSION, count: queue.length, mac, items: queue }),
      );
    } catch {
      // Storage may be unavailable (private mode, tests): the queue lives in memory.
    }
  }

  async function enqueue(entry) {
    const element = {
      schemaId: entry.schemaId,
      kindCode: entry.kindCode,
      payload: entry.payload,
      at: entry.at,
      idempotencyKey: entry.idempotencyKey,
      mac: "",
    };
    // The MAC covers the element with the session token as key material: a
    // later edit of the stored JSON no longer matches it.
    if (integrityKey) element.mac = await elementMac(integrityKey, element);
    queue.push(element);
    await saveQueue();
  }

  /**
   * Whether the stored queue is intact: every element matches its MAC and the
   * envelope MAC covers the count and order. Without a session token there is
   * no key material, so the legacy queue is accepted unchecked.
   */
  async function verifyQueue() {
    if (!integrityKey || queue.length === 0) return { ok: true, reason: "" };
    if (!queueMeta) return { ok: false, reason: "the stored queue carries no integrity envelope" };
    if (queueMeta.version !== QUEUE_VERSION) {
      return { ok: false, reason: `unknown queue version ${queueMeta.version}` };
    }
    if (queueMeta.count !== queue.length) {
      return { ok: false, reason: `the stored count ${queueMeta.count} does not match the ${queue.length} stored elements` };
    }
    for (const [index, element] of queue.entries()) {
      if (!element || typeof element !== "object" || !element.mac) {
        return { ok: false, reason: `element ${index} carries no integrity check` };
      }
      // A queued element is immutable while it waits: its MAC is checked once.
      if (verifiedElements.has(element)) continue;
      if ((await elementMac(integrityKey, element)) !== element.mac) {
        return { ok: false, reason: `element ${index} does not match its integrity check` };
      }
      verifiedElements.add(element);
    }
    if ((await queueMac(integrityKey, queueMeta.count, queue)) !== queueMeta.mac) {
      return { ok: false, reason: "the queue does not match its integrity check: an element was added, removed or reordered" };
    }
    return { ok: true, reason: "" };
  }

  /** The QUEUE_TAMPERED answer: nothing of the queue is sent. */
  function paintTampered(reason) {
    paintSeal({ state: "invalid", verdict: text("state.invalid", SEAL_TEXT.invalid), meta: "QUEUE_TAMPERED" }, "md");
    paintResult({ state: "error", code: `QUEUE_TAMPERED: ${reason}`, retry: false });
    live.textContent = text("queue.tampered", "The saved queue was altered on this device: nothing is sent.");
  }

  /**
   * Sends the queued seals in order, until the queue is empty or a send fails
   * (a failure keeps the rest waiting). A replayed element carries the
   * idempotency key of its first attempt, so the gateway answers the first
   * receipt instead of sealing a second one.
   */
  async function flushQueue() {
    if (busy || destroyed || queue.length === 0) return;
    const integrity = await verifyQueue();
    if (!integrity.ok) {
      paintTampered(integrity.reason);
      return;
    }
    busy = true;
    const label = sealButton.textContent;
    sealButton.textContent = text("seal.busy", "Sealing");
    sealButton.setAttribute("aria-busy", "true");
    let sealed = null;
    let failure = null;
    try {
      while (queue.length > 0) {
        const entry = queue[0];
        const call = sealCall(entry.payload, entry.schemaId, entry.idempotencyKey);
        if (!call) {
          failure = { state: "error", code: "SEAL_API_MISSING", retry: false };
          break;
        }
        const response = await call();
        if (response?.ok) {
          queue.shift();
          await saveQueue();
          const receiptId = String(response.json?.receiptId ?? response.json?.receipt_id ?? "");
          sealed = { hash: receiptId, at: new Date().toISOString(), schemaId: entry.schemaId, kindCode: entry.kindCode, payload: entry.payload };
        } else if (response?.status === 403) {
          failure = { state: "forbidden", code: "HTTP 403" };
          break;
        } else {
          showServerErrors(response);
          failure = { state: "error", code: `HTTP ${response?.status}: ${response?.text ?? ""}`, retry: true };
          break;
        }
      }
    } catch {
      failure = { state: "offline" };
    } finally {
      busy = false;
      sealButton.textContent = label;
      sealButton.removeAttribute("aria-busy");
    }
    if (sealed) {
      lastSealed = sealed;
      // A queued seal is a seal: the face seats, but it is still not verified.
      paintSeal({ state: "sealed", verdict: text("state.sealed", SEAL_TEXT.sealed), hash: abbreviateHash(sealed.hash) }, "lg");
      paintResult({ state: "data", entry: lastSealed });
      live.textContent = text("seal.done", "Record sealed");
      options.onSealed?.(lastSealed);
    }
    if (failure) {
      paintResult(failure);
      if (failure.state === "offline") {
        live.textContent = text("net.offline", "Offline. Saved here and sent when you reconnect");
      }
    }
  }

  // ------------------------------------------------------------- salted commitments

  function buildSaltedCommitmentsPanel() {
    if (typeof api.createSaltedCommitment !== "function" && typeof api.verifySaltedCommitment !== "function") {
      return null;
    }
    const panel = element(document, "section", "nx-panel nx-registrar__salted");
    panel.dataset.testid = "salted-commitments-panel";
    const head = element(document, "div", "nx-panel__head");
    head.append(element(document, "h2", "nx-panel__title", text("salted.title", "Salted evidence commitments")));

    const body = element(document, "div", "nx-registrar__salted-body");
    const makeInput = (id, labelText, placeholder = "") => {
      const f = element(document, "div", "nx-field");
      const l = element(document, "label", "nx-field__label", labelText);
      l.setAttribute("for", id);
      const box = element(document, "div", "nx-field__box");
      const input = document.createElement("input");
      input.id = id;
      input.type = "text";
      input.placeholder = placeholder;
      box.append(input);
      f.append(l, box);
      return { field: f, input };
    };

    const secretField = makeInput("nx-salted-secret", text("salted.secret", "Evidence secret"), "secret or digest");
    const saltField = makeInput("nx-salted-salt", text("salted.salt", "Salt (64 hex chars)"), "auto-generated if blank");
    const receiptIdField = makeInput("nx-salted-receipt", text("salted.receipt_id", "Receipt id (optional)"), "64 hex chars");
    const commitmentField = makeInput("nx-salted-commitment", text("salted.commitment", "Commitment hex (for verify)"), "64 hex chars");
    const statusLine = element(document, "p", "nx-field__help", "");
    statusLine.setAttribute("role", "status");
    const listHost = element(document, "div", "nx-registrar__salted-list");

    const actionsRow = element(document, "div", "nx-registrar__actions-row");
    const genSalt = () => {
      const bytes = new Uint8Array(32);
      globalThis.crypto?.getRandomValues?.(bytes);
      return Array.from(bytes, (b) => b.toString(16).padStart(2, "0")).join("");
    };
    const commitBtn = stateButton(
      text("salted.create", "Create commitment"),
      async () => {
        const secret = secretField.input.value;
        if (!secret) {
          statusLine.textContent = text("salted.need_secret", "Enter the evidence secret first.");
          return;
        }
        const saltHex = saltField.input.value.trim() || genSalt();
        saltField.input.value = saltHex;
        const receiptId = receiptIdField.input.value.trim() || undefined;
        try {
          const res = await api.createSaltedCommitment(secret, saltHex, receiptId);
          if (res?.ok && res.json) {
            commitmentField.input.value = String(res.json.commitment ?? "");
            statusLine.textContent = `${text("salted.created", "Commitment persisted")}: ${abbreviateHash(String(res.json.commitment ?? ""))}`;
            void loadCommitments();
          } else {
            statusLine.textContent = res?.status ? `HTTP ${res.status}: ${res.json?.detail ?? res.text ?? ""}` : text("net.offline", "Offline");
          }
        } catch {
          statusLine.textContent = text("net.offline", "Offline");
        }
      },
      "primary",
    );
    const verifyBtn = stateButton(
      text("salted.verify", "Verify commitment"),
      async () => {
        const secret = secretField.input.value;
        const salt = saltField.input.value.trim();
        const commitment = commitmentField.input.value.trim();
        if (!secret || !salt || !commitment) {
          statusLine.textContent = text("salted.need_verify_fields", "Enter secret, salt hex, and commitment hex to verify.");
          return;
        }
        try {
          const res = await api.verifySaltedCommitment({ salt, commitment }, secret);
          if (res?.ok && res.json) {
            statusLine.textContent = res.json.verified
              ? text("salted.verified_ok", "Verified: secret opens this commitment.")
              : text("salted.verified_fail", "Mismatch: secret does not open this commitment.");
          } else {
            statusLine.textContent = res?.status ? `HTTP ${res.status}: ${res.text ?? ""}` : text("net.offline", "Offline");
          }
        } catch {
          statusLine.textContent = text("net.offline", "Offline");
        }
      },
    );
    const refreshBtn = stateButton(text("salted.refresh", "Refresh list"), () => void loadCommitments());
    actionsRow.append(commitBtn, verifyBtn, refreshBtn);

    async function loadCommitments() {
      if (typeof api.listSaltedCommitments !== "function") return;
      listHost.replaceChildren();
      let res;
      try {
        res = await api.listSaltedCommitments({ limit: 20 });
      } catch {
        listHost.append(element(document, "p", "nx-field__help", text("net.offline", "Offline")));
        return;
      }
      if (!res?.ok) {
        listHost.append(element(document, "p", "nx-field__help", `HTTP ${res?.status ?? 0}`));
        return;
      }
      const rows = Array.isArray(res.json?.commitments) ? res.json.commitments : [];
      if (rows.length === 0) {
        listHost.append(element(document, "p", "nx-field__help", text("salted.empty", "No salted commitments stored yet.")));
        return;
      }
      for (const item of rows) {
        const line = element(document, "div", "nx-registrar__salted-row");
        const meta = element(
          document,
          "span",
          "nx-hash__text",
          `${abbreviateHash(String(item.commitmentHex ?? ""))} · salt ${abbreviateHash(String(item.saltHex ?? ""))}${item.receiptId ? ` · rcpt ${abbreviateHash(String(item.receiptId))}` : ""}`,
        );
        const loadBtn = stateButton(text("salted.load", "Load"), () => {
          saltField.input.value = String(item.saltHex ?? "");
          commitmentField.input.value = String(item.commitmentHex ?? "");
          receiptIdField.input.value = String(item.receiptId ?? "");
        });
        line.append(meta, loadBtn);
        listHost.append(line);
      }
    }

    body.append(secretField.field, saltField.field, receiptIdField.field, commitmentField.field, actionsRow, statusLine, listHost);
    panel.append(head, body);
    root.append(panel);
    void loadCommitments();
    return { panel, loadCommitments };
  }

  buildSaltedCommitmentsPanel();

  // ------------------------------------------------------------- the wiring

  const onSubmit = (event) => {
    event.preventDefault();
    void seal();
  };
  form.addEventListener("submit", onSubmit);

  // The mount starts in the loading state: the first answer paints the form.
  paintFormState("loading");
  paintSeal({ state: "draft", verdict: text("state.draft", SEAL_TEXT.draft) }, "md");
  paintResult({ state: "empty" });

  return {
    element: root,
    refresh,
    seal,
    flush: flushQueue,
    pending: () => queue.length,
    destroy() {
      destroyed = true;
      form.removeEventListener("submit", onSubmit);
      // The widget contract: destroy empties the container it was given.
      root.remove();
    },
  };
}

/**
 * The Registrar as the widget body of a profile tenant: the S3 screen replaces
 * the legacy JSON form when the profile binds a schema (config.schemaId) or the
 * shell hands the active profile in. The legacy path is untouched.
 */
export function registrarContext(ctx = {}) {
  return {
    schemaId: ctx.config?.schemaId ?? null,
    profile: ctx.profile ?? null,
    perms: ctx.perms ?? {},
    api: ctx.api ?? {},
    // Key material of the offline queue's integrity check (never sent).
    sessionToken: ctx.sessionToken ?? null,
    vocab: ctx.vocab,
    onSealed: ctx.onSealed,
    onBack: ctx.onBack,
  };
}
