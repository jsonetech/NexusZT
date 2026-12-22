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
// serialized subtree against tests/ui/fixtures/legacy-home.baseline.txt.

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
 * `elements` = `{ kind (select), payload (textarea), output (pre) }`;
 * `api` = `{ sealReceipt(kindCode, payload), vocab? }`. Resolves to the gateway
 * response, or null when the payload is not JSON (the output then carries the
 * error text).
 */
export async function sealAttestation(elements, api = {}) {
  const { kind, payload, output } = elements;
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
  const response = await api.sealReceipt(kindCode, body);
  if (pre) {
    pre.textContent = response.json
      ? JSON.stringify(response.json, null, 2)
      : `HTTP ${response.status}: ${response.text}`;
  }
  return response;
}

export function mount(container, ctx = {}) {
  const document = container.ownerDocument;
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

  const onClick = () => void sealAttestation({ kind, payload, output }, { ...api, vocab });
  seal.addEventListener("click", onClick);

  container.append(row, output);

  return {
    destroy() {
      seal.removeEventListener("click", onClick);
      container.replaceChildren();
    },
  };
}
