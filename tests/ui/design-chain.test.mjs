import assert from "node:assert/strict";
import { test } from "node:test";

import { LINK, linkKind, renderChain } from "../../ui/design/chain.js";
import { createDocument } from "./helpers/mini-dom.mjs";

// §18 step 6 (Seal and Chain): the Chain of DESIGN.md §10.4. The line joins
// genuinely consecutive records of one log; a gap, a correction and a cut are
// drawn AND written; a filter turns the chain into loose dots.

const document = createDocument();

const record = (seq, overrides = {}) => ({
  id: `r${seq}`,
  seq,
  hash: `h${seq}`,
  prevHash: seq === 1 ? "genesis" : `h${seq - 1}`,
  logId: "log-a",
  ...overrides,
});

const consecutive = () => [record(1), record(2), record(3)];

/** The ordered list inside the fragment. */
function listOf(fragment) {
  return fragment.childNodes[0];
}

test("registros consecutivos: cadena continua, sin marcas ni notas", () => {
  const records = consecutive();
  assert.equal(linkKind(records[0], records[1]), LINK.consecutive);
  assert.equal(linkKind(records[1], records[2]), LINK.consecutive);

  const list = listOf(renderChain(records, { document }));
  assert.equal(list.localName, "ol");
  assert.equal(list.children.length, 3);
  for (const item of list.children) {
    assert.equal(item.hasAttribute("data-link"), false);
    assert.equal(item.children.length, 1, "a consecutive record has no written note");
  }
});

test("un hueco se dibuja discontinuo y se escribe con cuántos faltan", () => {
  const records = [record(1), record(4)];
  assert.equal(linkKind(records[0], records[1]), LINK.gap);

  const item = listOf(renderChain(records, { document })).children[1];
  assert.equal(item.dataset.link, "gap");
  assert.equal(item.children[1].className, "nx-chain__note");
  assert.equal(item.children[1].textContent, "Gap: 2");
});

test("un hueco escribe la nota en el vocabulario activo", () => {
  const vocab = (key, fallback) => (key === "chain.gap" ? "Hueco" : fallback);
  const item = listOf(renderChain([record(1), record(3)], { document, vocab })).children[1];
  assert.equal(item.children[1].textContent, "Hueco: 1");
});

test("una corrección se dibuja como rama y se escribe con el registro corregido", () => {
  const records = [record(1), record(2, { corrects: "r1" })];
  assert.equal(linkKind(records[0], records[1]), LINK.correction);

  const item = listOf(renderChain(records, { document })).children[1];
  assert.equal(item.dataset.link, "correction");
  assert.equal(item.children[1].textContent, "Correction: r1");
});

test("un corte por prevHash roto se dibuja y se escribe", () => {
  const records = [record(1), record(2, { prevHash: "other" })];
  assert.equal(linkKind(records[0], records[1]), LINK.cut);

  const item = listOf(renderChain(records, { document })).children[1];
  assert.equal(item.dataset.link, "cut");
  assert.equal(item.children[1].textContent, "Chain cut");
});

test("un corte por cambio de log también es cut", () => {
  assert.equal(linkKind(record(1), record(2, { logId: "log-b" })), LINK.cut);
});

test("con filtro activo: puntos sueltos, ninguna línea ni relación inventada", () => {
  // Un hueco real entre los dos registros: sin filtro se dibujaría; con filtro
  // los registros visibles ya no son adyacentes y no se afirma ningún enlace.
  const records = [record(1), record(9)];
  const list = listOf(renderChain(records, { document, filtered: true }));
  assert.equal(list.hasAttribute("data-filtered"), true);
  assert.equal(list.children.length, 2);
  for (const item of list.children) assert.equal(item.hasAttribute("data-link"), false);
});

test("el registro actual se marca con aria-current, y solo él", () => {
  const list = listOf(renderChain(consecutive(), { document, current: "r2" }));
  assert.deepEqual(
    list.children.map((item) => item.getAttribute("aria-current")),
    [null, "true", null],
  );
});

test("la etiqueta de cada registro: label, id o número", () => {
  const records = [
    record(1, { label: "Cocción del lote" }),
    record(2, { id: "abc" }),
    { seq: 7 },
    {},
  ];
  const labels = listOf(renderChain(records, { document })).children.map(
    (item) => item.children[0].textContent,
  );
  assert.deepEqual(labels, ["Cocción del lote", "abc", "#7", "#4"]);
});

test("la lista vacía es una cadena vacía, no un error", () => {
  const list = listOf(renderChain([], { document }));
  assert.equal(list.localName, "ol");
  assert.equal(list.children.length, 0);
});
