// The Seal (DESIGN.md §10): one symbol per state, drawn as real SVG nodes so the
// state is recognisable without colour, plus the written verdict and the
// abbreviated hash. DESIGN.md §27.4 is the normative reference implementation;
// the only adaptations here are the injected `document` (widgets run in tests
// without a browser global) and the optional `hash` and `size` fields.
//
// `createSeal` never announces anything: the view writes the result into an
// aria-live region that already existed before the change (§27.4).

const NS = "http://www.w3.org/2000/svg";

/** Cavidad hexalobular centrada en (12, 12). */
export function hexalobe(radius = 6.1, depth = 1.35) {
  const points = [];
  for (let i = 0; i < 72; i += 1) {
    const t = (2 * Math.PI * i) / 72;
    const r = radius + depth * Math.cos(6 * t);
    points.push(`${(12 + r * Math.cos(t - Math.PI / 2)).toFixed(2)} ${(12 + r * Math.sin(t - Math.PI / 2)).toFixed(2)}`);
  }
  return `M${points.join("L")}Z`;
}

const DISC = "M12 1a11 11 0 1 0 0 22a11 11 0 1 0 0-22Z";
const RING = "M12 2a10 10 0 1 0 0 20a10 10 0 1 0 0-20Z";
const line = (d, extra = {}) => ({ d, fill: "none", stroke: "currentColor", "stroke-width": "2", "stroke-linecap": "round", ...extra });
const solid = (d) => ({ d, fill: "currentColor", "fill-rule": "evenodd" });

const SYMBOLS = {
  draft: [line(RING, { "stroke-dasharray": "3 4" })],
  queued: [line(RING), line("M12 7v5l3.5 2")],
  sealing: [solid(DISC + hexalobe())],
  sealed: [solid(DISC + hexalobe()), solid("M12 9.8a2.2 2.2 0 1 0 0 4.4a2.2 2.2 0 1 0 0-4.4Z")],
  not_anchored: [line("M20.7 7a10 10 0 1 1-4.2-4", {}), solid(hexalobe(4.2, 0.9))],
  verified: [line(RING), line("M7.5 12.5l3 3l6-6.5", { "stroke-width": "2.5", "stroke-linejoin": "round" })],
  invalid: [line("M10 2.2a10 10 0 0 0 0 19.6L12 15l-3-3l3-4Z"), line("M15 3a10 10 0 0 1 0 18l1-6l-3-3l3-4Z")],
  unknown_issuer: [line(RING), line("M9.3 9.3a2.8 2.8 0 1 1 3.9 2.6c-.8.4-1.2 1-1.2 1.9"), line("M12 17.2v.1")],
  erased: [line(hexalobe(8.4, 1.8), { "stroke-dasharray": "2 3" })],
};

export const SEAL_STATES = Object.freeze(Object.keys(SYMBOLS));

/**
 * The written verdict of every state (§10.2), in the generic system language:
 * the seal never relies on its colour or its shape alone. A profile vocabulary
 * or a locale catalog overrides them key by key (`state.*`, §23).
 */
export const SEAL_TEXT = Object.freeze({
  draft: "Not sealed",
  queued: "Queued on this device",
  sealing: "Sealing",
  sealed: "Sealed, not verified",
  not_anchored: "Signature valid, date not externally backed",
  verified: "Verified",
  invalid: "Does not match",
  unknown_issuer: "Issuer not confirmed",
  erased: "Data erased; the record exists",
});

function node(doc, tag, className, text) {
  const element = doc.createElement(tag);
  if (className) element.className = className;
  if (text !== undefined) element.textContent = text;
  return element;
}

export function sealSymbol(state, doc = globalThis.document) {
  const svg = doc.createElementNS(NS, "svg");
  svg.setAttribute("viewBox", "0 0 24 24");
  svg.setAttribute("class", "nx-seal__mark");
  svg.setAttribute("aria-hidden", "true");
  for (const attributes of SYMBOLS[state] ?? SYMBOLS.draft) {
    const path = doc.createElementNS(NS, "path");
    for (const [name, value] of Object.entries(attributes)) path.setAttribute(name, value);
    svg.append(path);
  }
  return svg;
}

/** Un estado desconocido se muestra como "draft": nunca puede parecer verificado. */
export function createSeal({ state, verdict, meta = "", hash = "", size = "" }, doc = globalThis.document) {
  const safe = SEAL_STATES.includes(state) ? state : "draft";
  const root = node(doc, "div", "nx-seal");
  root.dataset.state = safe;
  if (size) root.dataset.size = size;
  for (const pos of ["tl", "tr", "bl", "br"]) {
    const screw = node(doc, "span", "nx-seal__screw");
    screw.dataset.pos = pos;
    screw.setAttribute("aria-hidden", "true");
    root.append(screw);
  }
  const body = node(doc, "div");
  body.append(
    node(doc, "p", "nx-seal__verdict", verdict ?? SEAL_TEXT[safe]),
    node(doc, "p", "nx-seal__meta", meta),
  );
  if (hash) body.append(node(doc, "p", "nx-seal__hash", hash));
  root.append(sealSymbol(safe, doc), body);
  return root;
}
