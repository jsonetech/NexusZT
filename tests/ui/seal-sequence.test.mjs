import assert from "node:assert/strict";
import { test } from "node:test";

import { createVocab } from "../../ui/shell/vocabulary.js";
import { abbreviateHash, mount } from "../../ui/widgets/seal.form/render.js";
import { createDocument } from "./helpers/mini-dom.mjs";

// §18 step 6 (Seal and Chain): the sealing sequence of DESIGN.md §10.3 in the
// seal.form widget - "Sellando" -> 60-degree steps -> seated -> hash -> the
// aria-live announcement - and its failure path: no closing turn, the error is
// written and the form keeps its data.

const tick = () => new Promise((resolve) => setTimeout(resolve, 0));

function mountWidget(overrides = {}) {
  const document = createDocument();
  const container = document.createElement("div");
  document.body.appendChild(container);
  const handle = mount(container, {
    widgetId: "seal.form",
    widget: null,
    config: {},
    vocab: createVocab({}),
    api: {},
    perms: {},
    actions: {},
    navigate() {},
    telemetry: { emit() {} },
    ...overrides,
  });
  return { document, container, handle };
}

/** The first descendant element with `className`, depth first. */
function find(node, className) {
  if (node.nodeType === 1 && node.classList?.contains(className)) return node;
  for (const child of node.childNodes ?? []) {
    const found = find(child, className);
    if (found) return found;
  }
  return null;
}

function deferred() {
  let resolve;
  const promise = new Promise((settle) => {
    resolve = settle;
  });
  return { promise, resolve };
}

/** Mounts the widget, types a payload and clicks the seal button. */
function startSeal(api, payloadText = '{"note":"reviewed"}', vocab = createVocab({})) {
  const mounted = mountWidget({ api, vocab });
  const button = mounted.document.getElementById("acp-receipt-append-btn");
  const payload = mounted.document.getElementById("acp-receipt-payload");
  payload.value = payloadText;
  button.click();
  return { ...mounted, button, payload };
}

test("la secuencia: Sellando, cara de sellado y región viva ya presente", () => {
  const pending = deferred();
  const { container, button, payload } = startSeal({ sealReceipt: () => pending.promise });

  // While the request runs: the busy verb, the sealing face, and an aria-live
  // region that already exists (empty until the answer).
  assert.equal(button.textContent, "Sealing");
  assert.equal(button.getAttribute("aria-busy"), "true");
  const sealHost = find(container, "nx-seal-host");
  const live = find(container, "nx-seal-live");
  assert.ok(sealHost && live, "the Seal and its live region appear with the first seal");
  assert.equal(live.getAttribute("aria-live"), "polite");
  assert.equal(live.textContent, "");
  const seal = find(sealHost, "nx-seal");
  assert.equal(seal.dataset.state, "sealing");
  assert.equal(find(seal, "nx-seal__verdict").textContent, "Sealing");
  assert.equal(payload.value, '{"note":"reviewed"}');
  pending.resolve({ ok: true, status: 200, json: {}, text: "" });
});

test("al sellar: asiento, huella abreviada y anuncio 'Registro sellado'", async () => {
  const response = { receiptId: "a3f91c2e90ab77b0", leafIndex: 3, treeSize: 4 };
  const { document, container, button, payload } = startSeal({
    sealReceipt: async () => ({ ok: true, status: 200, json: response, text: "" }),
  });
  await tick();

  // Seated: the turn stops on a face and the button returns to its verb.
  assert.equal(button.textContent, "Seal Attestation");
  assert.equal(button.hasAttribute("aria-busy"), false);
  const seal = find(container, "nx-seal");
  assert.equal(seal.dataset.state, "sealed");
  assert.equal(find(seal, "nx-seal__verdict").textContent, "Sealed, not verified");
  assert.equal(find(seal, "nx-seal__hash").textContent, "a3f9…77b0");
  // The announcement lands in the region that existed before the change.
  assert.equal(find(container, "nx-seal-live").textContent, "Record sealed");
  // The output keeps the answer and the form keeps its data.
  assert.equal(
    document.getElementById("acp-verify-pre").textContent,
    JSON.stringify(response, null, 2),
  );
  assert.equal(payload.value, '{"note":"reviewed"}');
});

test("el anuncio usa el vocabulario activo", async () => {
  // The profile vocabulary (or a locale catalog, §23) supplies the text; the
  // widget never hardcodes it.
  const vocab = createVocab({
    "seal.done": "Registro sellado",
    "state.sealed": "Sellado, sin verificar",
  });
  const { container } = startSeal(
    { sealReceipt: async () => ({ ok: true, status: 200, json: { receiptId: "ab" }, text: "" }) },
    '{"note":"ok"}',
    vocab,
  );
  await tick();
  assert.equal(find(container, "nx-seal-live").textContent, "Registro sellado");
  assert.equal(find(find(container, "nx-seal"), "nx-seal__verdict").textContent, "Sellado, sin verificar");
});

test("un fallo no da giro de cierre: cara partida, error escrito y datos conservados", async () => {
  const { document, container, button, payload } = startSeal({
    sealReceipt: async () => ({ ok: false, status: 500, json: null, text: "boom" }),
  });
  await tick();

  assert.equal(button.textContent, "Seal Attestation");
  const seal = find(container, "nx-seal");
  assert.equal(seal.dataset.state, "invalid");
  assert.equal(find(seal, "nx-seal__verdict").textContent, "Does not match");
  assert.equal(find(seal, "nx-seal__meta").textContent, "HTTP 500: boom");
  assert.equal(document.getElementById("acp-verify-pre").textContent, "HTTP 500: boom");
  assert.equal(find(container, "nx-seal-live").textContent, "Does not match: HTTP 500: boom");
  assert.equal(payload.value, '{"note":"reviewed"}', "the data stays in the form");
});

test("una petición que lanza también falla el sello sin perder datos", async () => {
  const { container, payload } = startSeal({
    sealReceipt: async () => {
      throw new Error("offline");
    },
  });
  await tick();

  const seal = find(container, "nx-seal");
  assert.equal(seal.dataset.state, "invalid");
  assert.equal(find(seal, "nx-seal__meta").textContent, "offline");
  assert.equal(payload.value, '{"note":"reviewed"}');
});

test("un payload que no es JSON no arranca la secuencia", () => {
  let called = false;
  const { container, button } = startSeal(
    {
      sealReceipt: async () => {
        called = true;
        return { ok: true, status: 200, json: {}, text: "" };
      },
    },
    "{not json",
  );
  assert.equal(called, false);
  assert.equal(find(container, "nx-seal"), null, "no turn without a seal");
  assert.equal(button.textContent, "Seal Attestation");
});

test("la huella se abrevia a 4 primeros … 4 últimos (§22)", () => {
  assert.equal(abbreviateHash("a3f91c2e90ab77b0"), "a3f9…77b0");
  assert.equal(abbreviateHash("abcd"), "abcd");
  assert.equal(abbreviateHash(""), "");
  assert.equal(abbreviateHash(undefined), "");
});
