// Shell of the widget home (DESIGN.md §13): the top bar (brand, org ▸ space,
// gateway link state and the user actions), the capability navigation (§11.7:
// a side rail on desktop, four entries plus More on mobile), the main region
// where the grid mounts, the command palette (§11.8) and the notification
// region (§11.10). The shell renders no domain data.

import { icon } from "../design/icons.js";
import { createCommandPalette } from "./command-palette.js";
import { createNotifications } from "./notifications.js";

/** Entries the mobile bottom bar shows before More (§11.7). */
export const MOBILE_NAV_SLOTS = 4;

/**
 * The icon of a capability entry, by the first segment of its name. It is a
 * presentation choice of the shell, not a profile contract: an unknown
 * capability gets the generic file shape, never nothing.
 */
const CAPABILITY_ICONS = Object.freeze({
  attestation: "record",
  bundle: "export",
  admin: "admin",
  integrations: "integrations",
  custody: "key",
});

export function capabilityIcon(capability) {
  const [head] = String(capability ?? "").split(".");
  return CAPABILITY_ICONS[head] ?? "file";
}

/** The level of a link state; anything else is unknown, never a guess (§1). */
export function linkStateLevel(level) {
  return level === "online" || level === "offline" ? level : "unknown";
}

/**
 * Builds the shell. Options:
 * - `vocab(key, fallback)`: label resolution
 * - `tenantName`, `profileName`: the org ▸ space of the top bar
 * - `identity`: `{ email, role }` of the signed-in user
 * - `navItems`: `[{ capability, label_key }]` from the profile
 * - `commands`: palette commands
 * - `linkState`: `online`, `offline` or unknown
 * - `onNavigate(item)`, `onLogout()`, `onSettings()`, `onCommand(command)`
 */
export function createShell(options = {}) {
  const vocab = options.vocab ?? ((key, fallback) => fallback ?? key);

  const element = document.createElement("div");
  element.className = "nx-shell";

  // ---------------------------------------------------------------- top bar

  const topbar = document.createElement("header");
  topbar.className = "nx-shell__topbar nx-topbar";

  const brand = document.createElement("div");
  brand.className = "nx-shell__brand nx-topbar__brand";
  const plate = document.createElement("span");
  plate.className = "nx-topbar__plate";
  const brandTitle = document.createElement("strong");
  brandTitle.className = "nx-shell__brand-title";
  brandTitle.textContent = vocab("shell.brand", "NexusZT");
  plate.append(brandTitle);
  brand.append(plate);

  const context = document.createElement("p");
  context.className = "nx-topbar__context";
  const org = document.createElement("span");
  org.className = "nx-topbar__org";
  org.textContent = options.tenantName ?? "";
  const separator = document.createElement("span");
  separator.className = "nx-topbar__sep";
  separator.setAttribute("aria-hidden", "true");
  separator.textContent = "›";
  const space = document.createElement("span");
  space.className = "nx-shell__profile nx-topbar__space";
  space.textContent = options.profileName ?? "";
  context.append(org, separator, space);

  const state = document.createElement("span");
  state.className = "nx-topbar__state";
  state.setAttribute("role", "status");
  const led = document.createElement("span");
  led.className = "nx-topbar__led";
  led.setAttribute("aria-hidden", "true");
  const stateText = document.createElement("span");
  stateText.className = "nx-topbar__state-text";
  state.append(led, stateText);

  function setLinkState(level, text) {
    const next = linkStateLevel(level);
    state.dataset.state = next;
    stateText.textContent =
      text ??
      (next === "online"
        ? vocab("shell.link_online", "Gateway link: online")
        : next === "offline"
          ? vocab("shell.link_offline", "Gateway link: offline")
          : vocab("shell.link_unknown", "Gateway link: unknown"));
  }
  setLinkState(options.linkState);

  const actions = document.createElement("div");
  actions.className = "nx-shell__actions nx-topbar__actions";

  const paletteButton = document.createElement("button");
  paletteButton.type = "button";
  paletteButton.className = "kk-bevel-btn kk-bevel-btn--obsidian nx-shell__commands";
  paletteButton.textContent = vocab("shell.commands", "Commands");
  paletteButton.setAttribute("aria-haspopup", "dialog");
  paletteButton.setAttribute("aria-keyshortcuts", "Control+K Meta+K");

  const user = document.createElement("div");
  user.className = "nx-shell__user";
  const userEmail = document.createElement("span");
  userEmail.className = "nx-shell__email";
  userEmail.textContent = options.identity?.email ?? "";
  const userRole = document.createElement("span");
  userRole.className = "pill pill-muted nx-shell__role";
  userRole.textContent = options.identity?.role ?? "";
  user.append(userEmail, userRole);

  const settingsButton = document.createElement("button");
  settingsButton.type = "button";
  settingsButton.className = "kk-bevel-btn kk-bevel-btn--obsidian";
  settingsButton.textContent = vocab("shell.settings", "Settings");
  settingsButton.addEventListener("click", () => options.onSettings?.());

  const logoutButton = document.createElement("button");
  logoutButton.type = "button";
  logoutButton.className = "kk-bevel-btn kk-bevel-btn--obsidian";
  logoutButton.textContent = vocab("shell.logout", "Sign out");
  logoutButton.addEventListener("click", () => options.onLogout?.());

  actions.append(paletteButton, user, settingsButton, logoutButton);
  topbar.append(brand, context, state, actions);

  // ---------------------------------------------------------------- nav

  const nav = document.createElement("nav");
  nav.id = "nx-capability-nav";
  nav.className = "nx-shell__nav nx-nav";
  nav.setAttribute("aria-label", vocab("shell.nav", "Sections"));
  nav.dataset.collapsed = "false";
  nav.dataset.expanded = "false";

  const more = document.createElement("button");
  more.type = "button";
  more.className = "nx-nav__more";
  more.textContent = vocab("shell.more", "More");
  more.setAttribute("aria-expanded", "false");
  more.setAttribute("aria-controls", nav.id);
  more.addEventListener("click", () => {
    const expanded = more.getAttribute("aria-expanded") !== "true";
    more.setAttribute("aria-expanded", String(expanded));
    nav.dataset.expanded = String(expanded);
  });

  const collapse = document.createElement("button");
  collapse.type = "button";
  collapse.className = "nx-nav__collapse";
  collapse.setAttribute("aria-expanded", "true");
  collapse.setAttribute("aria-controls", nav.id);
  collapse.setAttribute("aria-label", vocab("shell.collapse", "Collapse navigation"));
  collapse.title = vocab("shell.collapse", "Collapse navigation");
  collapse.append(icon("chevron"));
  collapse.addEventListener("click", () => {
    const collapsed = nav.dataset.collapsed !== "true";
    nav.dataset.collapsed = String(collapsed);
    collapse.setAttribute("aria-expanded", String(!collapsed));
  });

  let itemButtons = [];

  function renderNav(items = []) {
    for (const button of itemButtons) button.remove();
    itemButtons = [];
    for (const item of items) {
      const button = document.createElement("button");
      button.type = "button";
      button.className = "nx-shell__nav-btn nx-nav__item";
      if (item.capability) button.dataset.capability = item.capability;
      const glyph = icon(capabilityIcon(item.capability));
      glyph.classList.add("nx-nav__icon");
      const label = document.createElement("span");
      label.className = "nx-nav__label";
      label.textContent = vocab(item.label_key ?? item.labelKey, item.capability);
      button.append(glyph, label);
      button.addEventListener("click", () => {
        setActiveNav(item.capability);
        options.onNavigate?.(item);
      });
      nav.appendChild(button);
      itemButtons.push(button);
    }
    more.hidden = items.length <= MOBILE_NAV_SLOTS;
    collapse.hidden = items.length === 0;
    // A tenant without a profile has no capability nav: an empty rail would
    // still reserve its column, so the whole nav leaves the shell.
    nav.hidden = items.length === 0;
    // Appending an existing node moves it: More and the collapse stay last.
    nav.appendChild(more);
    nav.appendChild(collapse);
  }

  function setActiveNav(capability) {
    for (const button of itemButtons) {
      const active =
        capability !== null && capability !== undefined && button.dataset.capability === capability;
      button.classList.toggle("active", active);
      if (active) button.setAttribute("aria-current", "page");
      else button.removeAttribute("aria-current");
    }
  }

  // ---------------------------------------------------------------- main

  const main = document.createElement("div");
  main.className = "nx-main";
  main.setAttribute("role", "region");
  main.setAttribute("aria-label", vocab("shell.main", "Main"));

  // ---------------------------------------------------------------- overlays

  const palette = createCommandPalette({
    commands: options.commands ?? [],
    vocab,
    onRun: (command) => options.onCommand?.(command),
  });
  paletteButton.addEventListener("click", () => palette.open());

  const notifications = createNotifications({ vocab });

  element.append(topbar, nav, main, notifications.element, palette.element);

  function setIdentity(identity) {
    userEmail.textContent = identity?.email ?? "";
    userRole.textContent = identity?.role ?? "";
  }

  function setProfile(profileName, tenantName) {
    space.textContent = profileName ?? "";
    if (tenantName !== undefined) org.textContent = tenantName;
  }

  renderNav(options.navItems ?? []);

  return {
    element,
    main,
    palette,
    notifications,
    setNav: renderNav,
    setActiveNav,
    setIdentity,
    setProfile,
    setLinkState,
    setCommands: (commands) => palette.setCommands(commands),
    destroy() {
      palette.destroy();
      notifications.clear();
      element.replaceChildren();
    },
  };
}
