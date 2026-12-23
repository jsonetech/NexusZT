// The per-widget contract and accessibility checks (F1 exit criterion: 100 %
// of the registered widgets with a renderer, a contract test and an a11y test).
//
// Contract (DESIGN.md §12): `mount(container, ctx) -> { destroy() }`, renders
// into its own container, reads or writes no element outside it, and destroy
// empties the container.
//
// A11y: static checks over the mounted mini DOM (no axe, no new dependency):
// every button has a name, every form control has a label, every aria
// reference points at a real id, ids are unique, nothing hidden from assistive
// technology holds a focusable descendant, and anything listening to a
// pointer/key event is reachable by keyboard. These are the mistakes a static
// tree can prove; contrast, focus order and screen-reader output stay manual
// (DESIGN.md §19.3).

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { createAllRenderers } from "../../ui/widgets/renderers.js";

import { createDocument } from "./helpers/mini-dom.mjs";

const REGISTRY = JSON.parse(
  readFileSync(new URL("../../ui/registry.json", import.meta.url), "utf8"),
);
const WIDGET_IDS = Object.keys(REGISTRY.widgets).sort();
const NATIVE_INTERACTIVE = new Set(["button", "a", "input", "select", "textarea", "option"]);
const INTERACTIVE_ROLES = new Set([
  "button",
  "link",
  "tab",
  "menuitem",
  "option",
  "checkbox",
  "radio",
  "switch",
  "treeitem",
  "row",
]);

const tick = () => new Promise((resolve) => setTimeout(resolve, 0));

/** The context the grid hands a widget (ui/layout/home.js mountCard). */
function standardContext(widgetId) {
  return {
    widgetId,
    widget: { widgetId, config: {} },
    config: {},
    vocab: (key, fallback) => fallback ?? key,
    api: {},
    profile: null,
    perms: { role: "Owner", canSeal: true, canExport: true, canAdmin: true, canViewPii: true },
    actions: {},
    navigate() {},
    telemetry: { emit() {} },
  };
}

/** Mounts one widget in a fresh document; returns the document, container and handle. */
async function mountWidget(widgetId) {
  const document = createDocument();
  const container = document.createElement("div");
  document.body.appendChild(container);
  const mount = createAllRenderers().get(widgetId);
  assert.equal(typeof mount, "function", `${widgetId} has a renderer`);
  const handle = mount(container, standardContext(widgetId));
  await tick();
  return { document, container, handle };
}

/** Every element of a subtree, depth first. */
function elementsOf(node, out = []) {
  if (node?.nodeType === 1) out.push(node);
  for (const child of node?.childNodes ?? []) elementsOf(child, out);
  return out;
}

function isInside(node, ancestor) {
  for (let current = node; current; current = current.parentNode) {
    if (current === ancestor) return true;
  }
  return false;
}

function hasLabel(document, control) {
  if (control.getAttribute("aria-label")) return true;
  const labelledBy = control.getAttribute("aria-labelledby");
  if (labelledBy) return labelledBy.split(/\s+/).every((id) => document.getElementById(id));
  const id = control.getAttribute("id");
  if (id && elementsOf(document.body).some((node) => node.localName === "label" && node.getAttribute("for") === id)) {
    return true;
  }
  for (let parent = control.parentNode; parent; parent = parent.parentNode) {
    if (parent.localName === "label") return true;
  }
  return false;
}

function listensToInteraction(node) {
  const listeners = node._listeners;
  if (!listeners) return false;
  return ["click", "keydown", "keyup", "pointerdown"].some(
    (type) => (listeners.get(type)?.length ?? 0) > 0,
  );
}

function keyboardReachable(node) {
  if (NATIVE_INTERACTIVE.has(node.localName)) return true;
  if (node.hasAttribute("tabindex")) return true;
  const role = node.getAttribute("role");
  return Boolean(role && INTERACTIVE_ROLES.has(role));
}

// ---------------------------------------------------------------- contract

for (const widgetId of WIDGET_IDS) {
  test(`contract: ${widgetId} mounts into its container and destroys cleanly`, async () => {
    const { container, handle } = await mountWidget(widgetId);
    assert.equal(typeof handle?.destroy, "function", `${widgetId}: mount returns { destroy() }`);
    assert.ok(container.childNodes.length > 0, `${widgetId}: rendered into the container`);
    handle.destroy();
    assert.equal(container.childNodes.length, 0, `${widgetId}: destroy empties the container`);
  });

  test(`contract: ${widgetId} creates its ids inside its own container`, async () => {
    const { document, container, handle } = await mountWidget(widgetId);
    const outside = [...document._byId.entries()].filter(
      ([, element]) => !isInside(element, container),
    );
    assert.deepEqual(outside, [], `${widgetId}: id(s) registered outside the container`);
    handle.destroy();
  });

  test(`a11y: ${widgetId} passes the static checks`, async () => {
    const { document, container, handle } = await mountWidget(widgetId);
    const elements = elementsOf(container);
    assert.ok(elements.length > 0, `${widgetId}: nothing rendered to check`);

    // Unique ids: a duplicate silently steals every reference to the first.
    const ids = elements.map((node) => node.getAttribute("id")).filter(Boolean);
    assert.deepEqual([...new Set(ids)].sort(), [...ids].sort(), `${widgetId}: duplicate ids`);

    for (const node of elements) {
      const name = node.localName;
      // Every button has an accessible name.
      if (name === "button") {
        const text = node.textContent.trim();
        assert.ok(
          text || node.getAttribute("aria-label") || node.getAttribute("title"),
          `${widgetId}: a button has no name`,
        );
      }
      // Every form control has a label.
      if (["input", "select", "textarea"].includes(name)) {
        assert.ok(hasLabel(document, node), `${widgetId}: ${name}#${node.getAttribute("id") ?? "?"} has no label`);
      }
      // Every aria reference resolves.
      for (const attribute of ["aria-labelledby", "aria-controls", "aria-describedby", "aria-owns", "aria-activedescendant", "for"]) {
        const value = node.getAttribute(attribute);
        if (!value || attribute === "for" && name !== "label") continue;
        for (const id of value.split(/\s+/).filter(Boolean)) {
          assert.ok(document.getElementById(id), `${widgetId}: ${attribute}="${id}" points to no element`);
        }
      }
      // No positive tabindex.
      const tabindex = node.getAttribute("tabindex");
      assert.ok(tabindex === null || Number(tabindex) <= 0, `${widgetId}: positive tabindex`);
      // A hidden subtree holds nothing focusable.
      if (node.getAttribute("aria-hidden") === "true") {
        for (const descendant of elementsOf(node)) {
          assert.equal(
            keyboardReachable(descendant) && descendant !== node,
            false,
            `${widgetId}: aria-hidden holds a focusable ${descendant.localName}`,
          );
        }
      }
      // Anything that listens to a pointer/key event is keyboard reachable.
      if (listensToInteraction(node)) {
        assert.ok(keyboardReachable(node), `${widgetId}: ${name} listens to interaction but is not keyboard reachable`);
      }
      // A live region is polite unless it is an alert.
      if (node.getAttribute("aria-live") === "assertive") {
        assert.equal(node.getAttribute("role"), "alert", `${widgetId}: assertive live region without role=alert`);
      }
    }
    handle.destroy();
  });
}
