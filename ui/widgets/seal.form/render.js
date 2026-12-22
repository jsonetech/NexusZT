// The seal form widget (capability attestation.seal): the Receipt Verification
// form of the Control Center, migrated out of ui/index.html in M1.
//
// Renderer contract (M1, shared by every ui/widgets/<id>/render.js):
//
//   mount(container, ctx) -> { destroy() }
//
// - `container` is the element the widget owns (the grid card body, behind the
//   shell error boundary). The widget appends its nodes there and reads or
//   writes no element outside it: while the legacy page coexists with the
//   widgets (blueprint UI section 12, M1), ids repeat across the two paths and
//   only container-scoped references are safe.
// - `ctx` carries: `widgetId`, `widget` (the normalized layout entry),
//   `config` (validated against the manifest's configSchema), `vocab(key,
//   fallback)` (profile vocabulary, then the generic system text), `api` (the
//   gateway helpers, here `gwRequest`), `perms` (`{role, canSeal, canExport,
//   canAdmin, canViewPii}`), `actions`, `navigate(viewId, label)` and
//   `telemetry.emit(event, payload)`.
// - `destroy()` removes the listeners and empties the container.
//
// The DOM must stay identical to the inline section it replaces: the M1
// snapshot test (tests/ui/legacy-home-snapshot.test.mjs) compares the
// serialized subtree against tests/ui/fixtures/legacy-home.baseline.txt. The
// Seal and its live region therefore appear with the first seal, never at
// mount (DESIGN.md §19.4: snapshots are not edited to fit new UI).

import { abbreviateHash, formatSealTime } from "../../design/format.js";
import { SEAL_TEXT, createSeal } from "../../design/seal.js";
import { createRegistrar, registrarContext } from "../../layout/registrar.js";

// Kept exported from here: the seal tests import the fingerprint helpers from
// this module, and the shared implementation lives in design/format.js.
export { abbreviateHash, formatSealTime };

/**
 * The ReceiptKind wire codes the dashboard offers (crates/nexus-acp receipt.rs:
 * 1 Decision, 3 AuditGap, 6 VerifiedCook, 7 DomainAttestation). A caller may
 * pass its own table as `ctx.receiptKinds`, e.g. when a profile binds other
 * kinds.
 */
export const RECEIPT_KINDS = Object.freeze([
  Object.freeze({ code: 1, name: "Decision" }),
  Object.freeze({ code: 3, name: "AuditGap" }),
  Object.freeze({ code: 6, name: "VerifiedCook" }),
  Object.freeze({ code: 7, name: "DomainAttestation" }),
]);

const DEFAULT_VOCAB = (key, fallback) => fallback ?? key;

/**
 * Seals one attestation from the given controls; shared by the widget and the
 * legacy inline wiring so the two paths cannot drift.
 *
 * `elements` = `{ kind (select), payload (textarea), output (pre) }`, plus the
 * optional sequence targets `button`, `sealHost` (where the Seal is painted),
 * `resultHost` (the S4 result: hash with copy, time, next step) and `live`
 * (the aria-live region); `api` = `{ sealReceipt(kindCode, payload),
 * vocab? }`. Resolves to the gateway response, or null when the payload is not
 * JSON or the request failed (the output then carries the error text).
 *
 * The sequence is the §10.3 one: the button reads "Sealing" while the symbol
 * turns in 60-degree steps, then it seats, the abbreviated hash appears and the
 * live region announces the sealed record. On failure there is no closing
 * turn: the error is shown and the form keeps its data.
 */
export async function sealAttestation(elements, api = {}) {
  const { kind, payload, output, button, sealHost, resultHost, live } = elements;
  const vocab = api.vocab ?? DEFAULT_VOCAB;
  const pre = output;
  const kindCode = Number(kind?.value ?? 1);
  let body;
  try {
    body = JSON.parse(payload?.value || "{}");
  } catch {
    if (pre) pre.textContent = vocab("seal.invalid_payload", "Invalid JSON: the payload must be one JSON object.");
    return null;
  }

  const action = button?.textContent ?? "";
  if (button) {
    button.textContent = vocab("seal.busy", "Sealing");
    button.setAttribute("aria-busy", "true");
  }
  if (live) live.textContent = "";
  paintSeal(sealHost, {
    state: "sealing",
    verdict: vocab("state.sealing", SEAL_TEXT.sealing),
  });

  let response = null;
  try {
    response = await api.sealReceipt(kindCode, body);
  } catch (error) {
    // A thrown request is a failure too: no closing turn, the error is shown
    // and the form keeps its data.
    failSeal(elements, vocab, error instanceof Error ? error.message : String(error));
    return null;
  } finally {
    if (button) {
      button.textContent = action;
      button.removeAttribute("aria-busy");
    }
  }

  if (pre) {
    pre.textContent = response.json
      ? JSON.stringify(response.json, null, 2)
      : `HTTP ${response.status}: ${response.text}`;
  }
  if (response.ok) {
    // A 200 at sealing is `sealed`, never `verified` (§10.2): only a real
    // verification turns the LED green.
    const receiptId = response.json?.receiptId ?? "";
    paintSeal(sealHost, {
      state: "sealed",
      verdict: vocab("state.sealed", SEAL_TEXT.sealed),
      hash: abbreviateHash(receiptId),
    });
    renderResult(elements, vocab, { hash: receiptId, ts: response.json?.ts ?? response.json?.timestamp });
    if (live) live.textContent = vocab("seal.done", "Record sealed");
  } else {
    renderResult(elements, vocab, null);
    failSeal(elements, vocab, `HTTP ${response.status}: ${response.text}`);
  }
  return response;
}

// abbreviateHash (§22) and formatSealTime (§14) moved to design/format.js:
// they are re-exported above for the seal tests that import them from here.

/**
 * S4 Resultado (§13, §24): the hash with copy, the local time and the next
 * step. Rendered on demand into `resultHost`, so the initial form (and its
 * frozen snapshot) does not change. A null `result` clears it (a failure).
 */
function renderResult({ resultHost, payload, sealHost, live }, vocab, result) {
  if (!resultHost) return;
  resultHost.replaceChildren();
  resultHost.hidden = !result;
  if (!result) return;
  const hashRow = node(resultHost.ownerDocument, "div", "nx-result__hash");
  const label = node(resultHost.ownerDocument, "span", "nx-result__label", vocab("seal.hash", "Receipt hash"));
  const shown = node(resultHost.ownerDocument, "span", "nx-hash");
  const text = node(resultHost.ownerDocument, "span", "nx-hash__text", abbreviateHash(result.hash));
  text.title = result.hash;
  const copy = node(resultHost.ownerDocument, "button", "nx-hash__copy", vocab("seal.copy", "Copy"));
  copy.type = "button";
  copy.addEventListener("click", () => void copyText(result.hash, copy, vocab, "seal"));
  shown.append(text, copy);
  hashRow.append(label, shown);

  const time = node(
    resultHost.ownerDocument,
    "p",
    "nx-result__label",
    `${vocab("seal.sealed_at", "Sealed")} ${formatSealTime(result.ts)}`,
  );

  const actions = node(resultHost.ownerDocument, "div", "nx-result__actions");
  const again = node(resultHost.ownerDocument, "button", "nx-button", vocab("seal.again", "Seal another"));
  again.type = "button";
  again.dataset.variant = "primary";
  again.addEventListener("click", () => {
    if (payload) payload.value = "";
    if (live) live.textContent = "";
    sealHost?.replaceChildren();
    resultHost.replaceChildren();
    resultHost.hidden = true;
    payload?.focus?.();
  });
  const next = node(resultHost.ownerDocument, "span", "nx-result__label", vocab("seal.next", "Next: find it in History or open its detail."));
  actions.append(again, next);
  resultHost.append(hashRow, time, actions);
}

function node(doc, tag, className, text) {
  const element = doc.createElement(tag);
  if (className) element.className = className;
  if (text !== undefined) element.textContent = text;
  return element;
}

/**
 * Copies `text` and confirms it on the button (§11.13). The confirmation is a
 * data attribute, so the button keeps its width and the state is written too.
 */
export async function copyText(text, button, vocab, prefix = "seal") {
  const done = () => button?.setAttribute("data-copied", "true");
  const failed = () => button?.setAttribute("data-copied", "false");
  try {
    const clipboard = globalThis.navigator?.clipboard;
    if (!clipboard?.writeText) throw new Error("no clipboard");
    await clipboard.writeText(String(text ?? ""));
    if (button) button.textContent = vocab(`${prefix}.copied`, "Copied");
    done();
  } catch {
    if (button) button.textContent = vocab(`${prefix}.copy_failed`, "Could not copy");
    failed();
  }
}

/** Repaints the Seal of the sequence; a missing host is a no-op. */
function paintSeal(host, fields) {
  if (!host) return;
  // S4 Resultado: the result Seal is the large one (§13).
  host.replaceChildren(createSeal({ ...fields, size: "lg" }, host.ownerDocument));
}

/** The failure face: the turn stops at once (no closing step) and the reason is written. */
function failSeal({ sealHost, live }, vocab, reason) {
  const verdict = vocab("state.invalid", SEAL_TEXT.invalid);
  paintSeal(sealHost, { state: "invalid", verdict, meta: reason });
  if (live) live.textContent = `${verdict}: ${reason}`;
}

/**
 * S3 Registrar (DESIGN.md §13, §24) in place of the legacy JSON form: a
 * profile tenant binds a payload schema (config.schemaId) or hands the active
 * profile in, so the capture form is generated from it (ui/layout/registrar.js).
 * The legacy tenants keep the form below unchanged.
 */
function mountRegistrar(container, ctx) {
  const registrar = createRegistrar({
    host: container,
    document: container.ownerDocument,
    ...registrarContext(ctx),
  });
  void registrar.refresh();
  return {
    registrar,
    destroy() {
      registrar.destroy();
    },
  };
}

export function mount(container, ctx = {}) {
  const document = container.ownerDocument;
  if (ctx.config?.schemaId || ctx.profile) return mountRegistrar(container, ctx);
  const vocab = ctx.vocab ?? DEFAULT_VOCAB;
  const api = ctx.api ?? {};
  const kinds = ctx.receiptKinds ?? RECEIPT_KINDS;

  const row = document.createElement("div");
  row.className = "form-row";

  const kindLabel = document.createElement("label");
  const kind = document.createElement("select");
  kind.setAttribute("id", "acp-receipt-kind");
  kind.setAttribute("class", "neo-well-input");
  for (const entry of kinds) {
    const option = document.createElement("option");
    option.setAttribute("value", String(entry.code));
    option.textContent = `${entry.code} - ${entry.name}`;
    kind.appendChild(option);
  }
  kindLabel.append(`${vocab("seal.kind", "Seal Kind")} `, kind);

  const payloadLabel = document.createElement("label");
  const payload = document.createElement("textarea");
  payload.setAttribute("id", "acp-receipt-payload");
  payload.setAttribute("class", "neo-well-input");
  payload.setAttribute("rows", "3");
  payload.setAttribute("placeholder", '{"note":"reviewed"}');
  payloadLabel.append(`${vocab("seal.payload", "Payload (JSON: integers and strings only)")} `, payload);

  const seal = document.createElement("button");
  seal.setAttribute("type", "button");
  seal.setAttribute("id", "acp-receipt-append-btn");
  seal.setAttribute("class", "kk-bevel-btn kk-bevel-btn--cobalt");
  seal.textContent = vocab("seal.action", "Seal Attestation");

  row.append(kindLabel, payloadLabel, seal);

  const output = document.createElement("pre");
  output.setAttribute("id", "acp-verify-pre");
  output.setAttribute("class", "code-box neo-well-input kk-lcd-glass kk-scanline-screen");
  output.textContent = vocab(
    "seal.result",
    "Checks the newest stored receipt's signature, chain and trusted key.",
  );

  let sealHost = null;
  let resultHost = null;
  let live = null;

  const onClick = () => {
    // The Seal, its result and the live region join the widget on the first
    // seal, so the frozen M1 snapshot of the mount stays exact. The region is
    // created before the request starts: the announcement after the await
    // lands in a region that already existed (§27.4).
    if (!sealHost) {
      sealHost = document.createElement("div");
      sealHost.className = "nx-seal-host";
      resultHost = document.createElement("div");
      resultHost.className = "nx-result";
      resultHost.hidden = true;
      live = document.createElement("p");
      live.className = "nx-seal-live";
      live.setAttribute("aria-live", "polite");
      live.setAttribute("aria-atomic", "true");
      container.append(sealHost, resultHost, live);
    }
    void sealAttestation({ kind, payload, output, button: seal, sealHost, resultHost, live }, { ...api, vocab });
  };
  seal.addEventListener("click", onClick);

  // §11.1: a disabled control keeps its reason visible.
  if (ctx.perms?.canSeal === false) {
    seal.disabled = true;
    const reason = document.createElement("p");
    reason.className = "nx-field__help";
    reason.textContent = vocab("seal.no_permission", "Your role cannot seal records.");
    row.append(reason);
  }

  container.append(row, output);

  return {
    destroy() {
      seal.removeEventListener("click", onClick);
      container.replaceChildren();
    },
  };
}
