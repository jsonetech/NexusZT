import assert from "node:assert/strict";
import { test } from "node:test";

import { readDesign, stripComments } from "./helpers/design.mjs";

// §18 step 4 (button, field, badge, panel, table): the normative blocks of
// DESIGN.md §27.3 - and §11.1 for the button - are copied into their component
// file. These tests pin the exact selectors, states and tokens of the contract:
// reformatting is fine (whitespace is normalized), a changed value or a dropped
// state is not.

const flat = (text) => String(text).replace(/\s+/g, " ").trim();

/** Every normative rule must appear verbatim (whitespace-normalized) in its component file. */
function expectRules(component, rules) {
  const source = flat(stripComments(readDesign(`components/${component}.css`)));
  for (const rule of rules) {
    assert.ok(source.includes(flat(rule)), `${component}.css omits the normative rule: ${flat(rule)}`);
  }
}

test("botón: variantes, estados y foco (§11.1, §27.3)", () => {
  expectRules("button", [
    // §11.1
    `.nx-button { min-height: var(--cmp-control-height, 36px); padding-inline: var(--sys-space-4);
      border: 1px solid transparent; border-radius: var(--sys-radius-control); font: var(--sys-type-ui); }`,
    `.nx-button[data-variant="primary"] { background: var(--sys-action); color: var(--sys-on-action); }`,
    `.nx-button[data-variant="primary"]:hover { background: var(--sys-action-hover); }`,
    `.nx-button[data-variant="secondary"] { background: var(--sys-surface); color: var(--sys-text); border-color: var(--sys-border-control); }`,
    `.nx-button:focus-visible { outline: 2px solid var(--sys-focus); outline-offset: 2px; }`,
    // §27.3
    `.nx-button { display: inline-flex; align-items: center; justify-content: center; gap: var(--sys-space-2); min-height: var(--cmp-control-height);
      padding-inline: var(--sys-space-4); border: 1px solid transparent; border-radius: var(--sys-radius-control); background: transparent; font: var(--sys-type-ui); cursor: pointer; }`,
    `.nx-button[data-variant="primary"]:active { background: var(--sys-action-press); }`,
    `.nx-button[data-variant="secondary"] { background: var(--sys-surface); border-color: var(--sys-border-control); }`,
    `.nx-button[data-variant="secondary"]:hover { background: var(--sys-raised); }`,
    `.nx-button[data-variant="ghost"] { color: var(--sys-link); }`,
    `.nx-button[data-variant="danger"] { color: var(--sys-danger); border-color: var(--sys-danger); }`,
    `.nx-button:is(:disabled, [aria-disabled="true"]) { background: var(--sys-disabled-bg); color: var(--sys-disabled-text); border-color: var(--sys-line); cursor: not-allowed; }`,
    `.nx-button[aria-busy="true"] { cursor: progress; }`,
  ]);
});

test("campo: etiqueta, ayuda, caja, foco, unidad, inválido y error (§27.3)", () => {
  expectRules("field", [
    `.nx-field { display: grid; gap: var(--sys-space-1); }`,
    `.nx-field__label { font: var(--sys-type-ui); }`,
    `.nx-field__help { font: var(--sys-type-meta); color: var(--sys-text-2); }`,
    `.nx-field__box { display: flex; align-items: center; min-height: var(--cmp-control-height); background: var(--sys-well); border: 1px solid var(--sys-border-control); border-radius: var(--sys-radius-control); }`,
    `.nx-field__box:focus-within { outline: 2px solid var(--sys-focus); outline-offset: 2px; }`,
    `.nx-field__box > :where(input, select) { flex: 1; min-width: 0; border: 0; background: transparent; padding-inline: var(--sys-space-3); font-size: 1rem; }`,
    `.nx-field__box > :where(input, select):focus-visible { outline: 0; }`,
    `.nx-field__unit { padding-inline: var(--sys-space-3); color: var(--sys-text-2); }`,
    `.nx-field:has([aria-invalid="true"]) .nx-field__box { border: 2px solid var(--sys-danger); }`,
    `.nx-field__error { display: flex; gap: var(--sys-space-1); align-items: center; font: var(--sys-type-meta); color: var(--sys-danger); }`,
  ]);
});

test("insignia: base neutral y las cuatro tonalidades (§27.3)", () => {
  expectRules("badge", [
    `.nx-badge { display: inline-flex; align-items: center; gap: var(--sys-space-1); min-height: 24px; padding-inline: var(--sys-space-2); border-radius: var(--sys-radius-pill); border: 1px solid currentColor; font: var(--sys-type-meta); color: var(--sys-text-2); }`,
    `.nx-badge[data-tone="ok"] { color: var(--sys-ok); }`,
    `.nx-badge[data-tone="warn"] { color: var(--sys-warn); }`,
    `.nx-badge[data-tone="danger"] { color: var(--sys-danger); }`,
    `.nx-badge[data-tone="info"] { color: var(--sys-info); }`,
  ]);
});

test("panel: superficie, contención y cabecera (§27.3)", () => {
  expectRules("panel", [
    `.nx-panel { container-type: inline-size; min-width: 0; display: grid; gap: var(--sys-space-4); align-content: start; padding: var(--sys-space-5); background: var(--sys-surface); border: 1px solid var(--sys-line); border-radius: var(--sys-radius-panel); }`,
    `.nx-panel__head { display: flex; justify-content: space-between; align-items: center; gap: var(--sys-space-3); }`,
  ]);
});

test("tabla: cabecera, filas, números y lista etiquetada por debajo de 420 px (§27.3)", () => {
  expectRules("table", [
    `.nx-table { width: 100%; border-collapse: collapse; font: var(--sys-type-ui); }`,
    `.nx-table th { text-align: start; color: var(--sys-text-2); font: var(--sys-type-meta); }`,
    `.nx-table :where(th, td) { height: var(--cmp-row-height); padding-inline: var(--sys-space-2); border-block-end: 1px solid var(--sys-line); }`,
    `.nx-table [data-num] { text-align: end; font-variant-numeric: tabular-nums; }`,
    `.nx-table tbody tr:hover { background: var(--sys-raised); }`,
    `@container (max-width: 419px) {`,
    `.nx-table thead { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }`,
    `.nx-table, .nx-table tbody, .nx-table tr, .nx-table td { display: block; width: 100%; }`,
    `.nx-table tr { padding-block: var(--sys-space-2); border-block-end: 1px solid var(--sys-line); }`,
    `.nx-table td { display: flex; justify-content: space-between; height: auto; border: 0; }`,
    `.nx-table td::before { content: attr(data-label); color: var(--sys-text-2); }`,
  ]);
});

test("components.css importa los cinco componentes migrados", () => {
  const source = stripComments(readDesign("components.css"));
  for (const component of ["button", "field", "badge", "panel", "table"]) {
    assert.match(source, new RegExp(`@import url\\("\\./components/${component}\\.css"\\);`), component);
  }
});
