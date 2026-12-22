import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { SEAL_STATES, SEAL_TEXT, createSeal, hexalobe } from "../../ui/design/seal.js";
import { readDesign, stripComments } from "./helpers/design.mjs";
import { createDocument, serialize } from "./helpers/mini-dom.mjs";

// §18 step 6 (Seal and Chain): the normative blocks of DESIGN.md §10.3 and
// §27.4 are concatenated into ui/design/seal.css, the nine states of §10.2 are
// implemented and the Seal markup is pinned per state. A changed value or a
// dropped state fails; reformatting does not.

const flat = (text) => String(text).replace(/\s+/g, " ").trim();
const SEAL_CSS = stripComments(readDesign("seal.css"));
const FLAT_CSS = flat(SEAL_CSS);

function expectRules(rules) {
  for (const rule of rules) {
    assert.ok(FLAT_CSS.includes(flat(rule)), `seal.css omits the normative rule: ${flat(rule)}`);
  }
}

// ------------------------------------------------------------------ CSS contract

test("el Sello y la Cadena: bloques normativos de §10.3 y §27.4", () => {
  expectRules([
    // §10.3
    `.nx-seal { --cmp-seal-tone: var(--sys-text-2);
      position: relative; display: grid; grid-template-columns: auto 1fr; gap: var(--sys-space-4);
      padding: var(--sys-space-5); background: var(--sys-raised);
      border: 1px solid var(--cmp-seal-tone); border-radius: var(--sys-radius-panel); }`,
    `.nx-seal__screw { position: absolute; width: 10px; height: 10px; border-radius: 50%;
      background: var(--sys-well); border: 1px solid var(--sys-border-control); }`,
    `.nx-seal__screw[data-pos="tl"] { inset: 6px auto auto 6px; }`,
    `.nx-seal__screw[data-pos="tr"] { inset: 6px 6px auto auto; }`,
    `.nx-seal__screw[data-pos="bl"] { inset: auto auto 6px 6px; }`,
    `.nx-seal__screw[data-pos="br"] { inset: auto 6px 6px auto; }`,
    `.nx-seal[data-state="verified"] { --cmp-seal-tone: var(--sys-ok); }`,
    `.nx-seal[data-state="invalid"] { --cmp-seal-tone: var(--sys-danger); border-width: 2px; }`,
    `.nx-seal:is([data-state="not_anchored"], [data-state="unknown_issuer"]) { --cmp-seal-tone: var(--sys-warn); }`,
    `.nx-seal:is([data-state="queued"], [data-state="sealing"]) { --cmp-seal-tone: var(--sys-info); }`,
    `.nx-seal__mark { width: 48px; height: 48px; color: var(--cmp-seal-tone); }`,
    `.nx-seal__hash { font: var(--sys-type-meta); font-family: var(--sys-font-data); color: var(--sys-text-2); }`,
    `@keyframes nx-turn { to { rotate: 60deg; } }`,
    // §27.4
    `.nx-seal { --cmp-seal-tone: var(--sys-text-2); position: relative; display: grid; grid-template-columns: auto minmax(0, 1fr); align-items: center; gap: var(--sys-space-4);
      padding: var(--sys-space-5); background: var(--sys-raised); border: 1px solid var(--cmp-seal-tone); border-radius: var(--sys-radius-panel); }`,
    `.nx-seal__verdict { font: var(--sys-type-heading); }`,
    `.nx-seal__meta { font: var(--sys-type-meta); color: var(--sys-text-2); overflow-wrap: anywhere; }`,
    `.nx-chain { list-style: none; margin: 0; padding: 0; }`,
    `.nx-chain li { position: relative; padding: var(--sys-space-2) 0 var(--sys-space-2) var(--sys-space-6); min-height: var(--cmp-row-height); }`,
    `.nx-chain li::before { content: ""; position: absolute; inset-block: 0; inset-inline-start: 7px; border-inline-start: 2px solid var(--sys-border-control); }`,
    `.nx-chain li:first-child::before { inset-block-start: 50%; } .nx-chain li:last-child::before { inset-block-end: 50%; }`,
    `.nx-chain li::after { content: ""; position: absolute; inset-inline-start: 2px; inset-block-start: calc(50% - 6px); width: 12px; height: 12px; border-radius: 50%; background: var(--sys-surface); border: 2px solid var(--sys-text-2); }`,
    `.nx-chain li[aria-current="true"]::after { background: var(--sys-link); border-color: var(--sys-link); }`,
    `.nx-chain li[data-link="gap"]::before { border-inline-start-style: dashed; }`,
    `.nx-chain li[data-link="broken"]::after { border-color: var(--sys-danger); border-radius: 0; rotate: 45deg; }`,
    `@media (forced-colors: active) { .nx-seal__screw { background: CanvasText; } .nx-chain li::after { background: Canvas; } .nx-chain li[aria-current="true"]::after { background: Highlight; } }`,
  ]);
});

test("el giro del Sello existe solo sin movimiento reducido", () => {
  // §9: with prefers-reduced-motion: reduce the change is instantaneous and the
  // written state says the same. The animation is therefore only declared
  // inside the no-preference query - never unconditionally.
  const guarded =
    /@media \(prefers-reduced-motion: no-preference\) \{([\s\S]*?)\n\}/.exec(SEAL_CSS)?.[1] ?? "";
  assert.match(
    guarded,
    /\.nx-seal\[data-state="sealing"\] \.nx-seal__mark \{ animation: nx-turn var\(--sys-dur-seal\) var\(--sys-ease-settle\) infinite; \}/,
  );
  const unguarded = SEAL_CSS.replace(/@media \(prefers-reduced-motion: no-preference\) \{[\s\S]*?\n\}/g, "");
  assert.doesNotMatch(unguarded, /animation:\s*nx-turn/, "the turn must never run with reduced motion");
});

// The tone of each row of the §10.2 table. An unknown state stays on the base
// tone, so it can never look verified.
const TONES = {
  draft: "--sys-text-3",
  queued: "--sys-info",
  sealing: "--sys-info",
  sealed: "--sys-text",
  not_anchored: "--sys-warn",
  verified: "--sys-ok",
  invalid: "--sys-danger",
  unknown_issuer: "--sys-warn",
  erased: "--sys-text-2",
};

/** The effective --cmp-seal-tone of a state: the last matching declaration wins. */
function sealTone(state) {
  let tone = null;
  for (const [, selector, body] of SEAL_CSS.matchAll(/([^{}]+)\{([^{}]*)\}/g)) {
    const declared = /--cmp-seal-tone:\s*var\((--sys-[\w-]+)\)/.exec(body);
    if (!declared) continue;
    const sel = selector.trim();
    if (sel === ".nx-seal" || sel.includes(`[data-state="${state}"]`)) tone = declared[1];
  }
  return tone;
}

test("la tabla de §10.2: nueve estados con su tono documentado", () => {
  assert.deepEqual([...SEAL_STATES].sort(), Object.keys(TONES).sort());
  for (const [state, tone] of Object.entries(TONES)) {
    assert.equal(sealTone(state), tone, `tone of ${state}`);
  }
});

// ------------------------------------------------------------------ the module

const document = createDocument();

/** The first descendant element with `className`, depth first. */
function find(node, className) {
  if (node.nodeType === 1 && node.classList?.contains(className)) return node;
  for (const child of node.childNodes ?? []) {
    const found = find(child, className);
    if (found) return found;
  }
  return null;
}

test("cada estado se dibuja con su forma y escribe su veredicto (§10.2)", () => {
  for (const state of SEAL_STATES) {
    const seal = createSeal({ state }, document);
    assert.equal(seal.dataset.state, state);
    assert.equal(find(seal, "nx-seal__verdict").textContent, SEAL_TEXT[state], `written verdict of ${state}`);
    const mark = find(seal, "nx-seal__mark");
    assert.ok(mark, `missing mark for ${state}`);
    assert.equal(mark.getAttribute("aria-hidden"), "true");
    assert.ok(mark.children.length >= 1, `the ${state} symbol needs at least one path`);
  }
});

test("un estado desconocido se muestra como draft: nunca puede parecer verificado", () => {
  const seal = createSeal({ state: "totally-verified" }, document);
  assert.equal(seal.dataset.state, "draft");
  assert.equal(find(seal, "nx-seal__verdict").textContent, SEAL_TEXT.draft);
});

test("cuatro tornillos decorativos, uno por esquina", () => {
  const seal = createSeal({ state: "sealed" }, document);
  const screws = seal.children.filter((child) => child.classList?.contains("nx-seal__screw"));
  assert.deepEqual(screws.map((screw) => screw.dataset.pos), ["tl", "tr", "bl", "br"]);
  for (const screw of screws) assert.equal(screw.getAttribute("aria-hidden"), "true");
});

test("el Sello no anuncia nada: la región aria-live es de la vista", () => {
  const seal = createSeal({ state: "sealed", verdict: "Sealed" }, document);
  const walk = (node) => [
    ...(node.children ?? []).flatMap((child) => [child, ...walk(child)]),
  ];
  for (const element of [seal, ...walk(seal)]) {
    assert.equal(element.hasAttribute?.("aria-live"), false);
    assert.notEqual(element.getAttribute?.("role"), "status");
  }
});

test("la huella va al final del cuerpo, en su propio párrafo, y el tamaño es un dato", () => {
  const seal = createSeal(
    { state: "sealed", verdict: "Sealed", meta: "22 dic, 09:30", hash: "a3f9…77b0", size: "lg" },
    document,
  );
  assert.equal(seal.dataset.size, "lg");
  const body = seal.children[seal.children.length - 1];
  const texts = body.children.map((child) => [child.className, child.textContent]);
  assert.deepEqual(texts, [
    ["nx-seal__verdict", "Sealed"],
    ["nx-seal__meta", "22 dic, 09:30"],
    ["nx-seal__hash", "a3f9…77b0"],
  ]);
});

test("la cavidad hexalobular es un polígono cerrado de 72 puntos", () => {
  const path = hexalobe();
  assert.match(path, /^M[\d. L-]+Z$/);
  assert.equal(path.slice(1, -1).split("L").length, 72);
  assert.notEqual(hexalobe(6.1, 1.35), hexalobe(4.2, 0.9));
});

// ------------------------------------------------------------------ snapshot

const SNAPSHOT = readFileSync(new URL("./fixtures/seal-states.baseline.txt", import.meta.url), "utf8");

/** `[state]` sections of the baseline, exactly as the generator wrote them. */
function parseSections(text) {
  const sections = new Map();
  let current = null;
  for (const line of text.split(/\r?\n/)) {
    const match = /^\[([a-z_]+)\]$/.exec(line);
    if (match) {
      current = match[1];
      sections.set(current, []);
    } else if (current) {
      sections.get(current).push(line);
    }
  }
  return new Map([...sections].map(([name, body]) => [name, body.join("\n").trim()]));
}

const baseline = parseSections(SNAPSHOT);

for (const state of SEAL_STATES) {
  test(`snapshot del estado ${state}: tono y texto`, () => {
    assert.ok(baseline.has(state), `the baseline has a ${state} section`);
    const seal = createSeal(
      { state, verdict: SEAL_TEXT[state], meta: "22 dic, 09:30", hash: "a3f9…77b0" },
      document,
    );
    assert.equal(serialize(seal), baseline.get(state));
    assert.equal(sealTone(state), TONES[state]);
    assert.ok(baseline.get(state).includes(SEAL_TEXT[state]), `the snapshot writes ${SEAL_TEXT[state]}`);
  });
}
