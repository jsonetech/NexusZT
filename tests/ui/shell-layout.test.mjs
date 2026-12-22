// The widget home shell (DESIGN.md §13, §11.7): the top bar (brand, org ▸
// space, link state), the capability nav (side rail on desktop, four entries
// plus More on mobile), the main region and the overlays, built by the
// existing shell modules. The snapshot is captured mechanically by
// tests/ui/helpers/capture-shell.mjs and is never edited by hand (§19.4).

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { capabilityIcon, linkStateLevel } from "../../ui/shell/app-shell.js";

import { SHELL_BASELINE, SHELL_NAV, captureShell, withShell } from "./helpers/capture-shell.mjs";

const asLf = (text) => String(text).replace(/\r\n/g, "\n");
const baseline = asLf(readFileSync(SHELL_BASELINE, "utf8")).trimEnd();

/** The element children of `node`, as a plain array. */
const children = (node) => [...node.children];

/** The one child of `node` whose class list contains `name`. */
const byClass = (node, name) => children(node).find((child) => child.classList.contains(name));

const navItems = (nav) => children(nav).filter((child) => child.classList.contains("nx-nav__item"));

test("the shell is exactly the committed snapshot", () => {
  assert.equal(captureShell(), `${baseline}\n`);
});

test("the top bar carries the brand, the org ▸ space and the link state", () => {
  withShell((shell) => {
    const topbar = children(shell.element)[0];
    assert.equal(topbar.className, "nx-shell__topbar nx-topbar");
    const [brand, context, state, actions] = children(topbar);
    assert.equal(brand.children[0].className, "nx-topbar__plate");
    assert.equal(brand.children[0].children[0].textContent, "NexusZT");
    assert.deepEqual(children(context).map((child) => child.textContent), [
      "Acme Foods",
      "›",
      "HACCP",
    ]);
    assert.equal(state.getAttribute("role"), "status");
    assert.equal(state.dataset.state, "online");
    assert.equal(children(state)[1].textContent, "Gateway link: online");
    assert.ok(byClass(actions, "nx-shell__user"), "the top bar keeps the user actions");
  });
});

test("the capability nav renders one entry per capability, with icon and label", () => {
  withShell((shell) => {
    const nav = children(shell.element)[1];
    assert.equal(nav.getAttribute("aria-label"), "Sections");
    const items = navItems(nav);
    assert.deepEqual(
      items.map((item) => item.dataset.capability),
      SHELL_NAV.map((entry) => entry.capability),
    );
    for (const item of items) {
      const [glyph, label] = children(item);
      assert.equal(glyph.localName, "svg");
      assert.equal(glyph.getAttribute("aria-hidden"), "true");
      assert.equal(label.className, "nx-nav__label");
      assert.ok(label.textContent.length > 0, "a nav entry always has a visible name");
    }
  });
});

test("More appears past four entries and expands the bar", () => {
  withShell((shell) => {
    const nav = children(shell.element)[1];
    const more = byClass(nav, "nx-nav__more");
    assert.equal(more.hidden, false);
    assert.equal(more.getAttribute("aria-expanded"), "false");
    assert.equal(nav.dataset.expanded, "false");
    more.click();
    assert.equal(more.getAttribute("aria-expanded"), "true");
    assert.equal(nav.dataset.expanded, "true");
    more.click();
    assert.equal(nav.dataset.expanded, "false");
  });
});

test("More is hidden when four entries already fit", () => {
  withShell((shell) => {
    shell.setNav(SHELL_NAV.slice(0, 4));
    const nav = children(shell.element)[1];
    assert.equal(byClass(nav, "nx-nav__more").hidden, true);
    assert.equal(navItems(nav).length, 4);
  });
});

test("an empty capability nav leaves the shell instead of reserving its rail", () => {
  withShell((shell) => {
    shell.setNav([]);
    assert.equal(children(shell.element)[1].hidden, true);
  });
});

test("the side rail collapses through data-collapsed and reports it", () => {
  withShell((shell) => {
    const nav = children(shell.element)[1];
    const collapse = byClass(nav, "nx-nav__collapse");
    assert.equal(nav.dataset.collapsed, "false");
    assert.equal(collapse.getAttribute("aria-expanded"), "true");
    collapse.click();
    assert.equal(nav.dataset.collapsed, "true");
    assert.equal(collapse.getAttribute("aria-expanded"), "false");
    collapse.click();
    assert.equal(nav.dataset.collapsed, "false");
  });
});

test("the active entry is aria-current=page, and only it", () => {
  withShell((shell) => {
    const nav = children(shell.element)[1];
    shell.setActiveNav("attestation.verify");
    assert.deepEqual(
      navItems(nav).map((item) => item.getAttribute("aria-current")),
      SHELL_NAV.map((entry) => (entry.capability === "attestation.verify" ? "page" : null)),
    );
    assert.deepEqual(
      navItems(nav).map((item) => item.classList.contains("active")),
      SHELL_NAV.map((entry) => entry.capability === "attestation.verify"),
    );
    shell.setActiveNav(null);
    assert.ok(navItems(nav).every((item) => item.getAttribute("aria-current") === null));
  });
});

test("a nav click activates its entry and reports the item", () => {
  withShell((shell) => {
    const nav = children(shell.element)[1];
    navItems(nav)[1].click();
    assert.equal(navItems(nav)[1].getAttribute("aria-current"), "page");
    assert.equal(navItems(nav)[0].getAttribute("aria-current"), null);
  });
});

test("setProfile, setIdentity and setLinkState repaint their regions", () => {
  withShell((shell) => {
    shell.setProfile("Retail", "Acme Stores");
    shell.setIdentity({ email: "auditor@example.com", role: "auditor" });
    shell.setLinkState("offline");
    const [topbar] = children(shell.element);
    const [, context, state, actions] = children(topbar);
    assert.deepEqual(children(context).map((child) => child.textContent), [
      "Acme Stores",
      "›",
      "Retail",
    ]);
    assert.equal(state.dataset.state, "offline");
    assert.equal(children(state)[1].textContent, "Gateway link: offline");
    const user = byClass(actions, "nx-shell__user");
    assert.equal(user.children[0].textContent, "auditor@example.com");
    assert.equal(user.children[1].textContent, "auditor");
  });
});

test("the link state never claims a state it was not given", () => {
  assert.equal(linkStateLevel("online"), "online");
  assert.equal(linkStateLevel("offline"), "offline");
  assert.equal(linkStateLevel(undefined), "unknown");
  assert.equal(linkStateLevel("healthy"), "unknown");
  withShell((shell) => {
    shell.setLinkState("made-up");
    const state = children(children(shell.element)[0])[2];
    assert.equal(state.dataset.state, "unknown");
    assert.equal(children(state)[1].textContent, "Gateway link: unknown");
  });
});

test("the main region is the shell's content area", () => {
  withShell((shell) => {
    assert.equal(shell.main.className, "nx-main");
    assert.equal(shell.main.getAttribute("role"), "region");
    assert.equal(children(shell.element)[2], shell.main);
  });
});

test("a capability maps to a documented icon, and to the generic one when unknown", () => {
  assert.equal(capabilityIcon("attestation.seal"), "record");
  assert.equal(capabilityIcon("bundle.export"), "export");
  assert.equal(capabilityIcon("admin.users"), "admin");
  assert.equal(capabilityIcon("not-a-capability"), "file");
  assert.equal(capabilityIcon(undefined), "file");
});
