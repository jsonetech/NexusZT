// Shell of the widget home (blueprint UI §2.1): the topbar (tenant, active
// profile, user and role, logout, settings), the capability-driven navigation
// built from the profile's `[ui] nav`, the command palette and the
// notification region. The shell renders no domain data.

import { createCommandPalette } from "./command-palette.js";
import { createNotifications } from "./notifications.js";

/**
 * Builds the shell element. Options:
 * - `vocab(key, fallback)`: label resolution
 * - `tenantName`, `profileName`: topbar identity
 * - `identity`: `{ email, role }` of the signed-in user
 * - `navItems`: `[{ capability, label_key }]` from the profile
 * - `commands`: palette commands
 * - `onNavigate(item)`, `onLogout()`, `onSettings()`, `onCommand(command)`
 */
export function createShell(options = {}) {
  const vocab = options.vocab ?? ((key, fallback) => fallback ?? key);

  const element = document.createElement("header");
  element.className = "nx-shell";

  const topbar = document.createElement("div");
  topbar.className = "nx-shell__topbar";

  const brand = document.createElement("div");
  brand.className = "nx-shell__brand";
  const brandTitle = document.createElement("strong");
  brandTitle.className = "nx-shell__brand-title";
  brandTitle.textContent = vocab("shell.brand", "NEXUS-ZT");
  const brandTenant = document.createElement("span");
  brandTenant.className = "nx-shell__brand-sub";
  brandTenant.textContent = options.tenantName ?? "";
  brand.append(brandTitle, brandTenant);

  const profilePill = document.createElement("span");
  profilePill.className = "pill pill-muted nx-shell__profile";
  profilePill.textContent = options.profileName ?? "";

  const nav = document.createElement("nav");
  nav.className = "nx-shell__nav";
  nav.setAttribute("aria-label", vocab("shell.nav", "Sections"));

  const actions = document.createElement("div");
  actions.className = "nx-shell__actions";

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
  topbar.append(brand, profilePill, nav, actions);

  const palette = createCommandPalette({
    commands: options.commands ?? [],
    vocab,
    onRun: (command) => options.onCommand?.(command),
  });
  paletteButton.addEventListener("click", () => palette.open());

  const notifications = createNotifications({ vocab });

  element.append(topbar, notifications.element, palette.element);

  function renderNav(items = []) {
    nav.replaceChildren();
    for (const item of items) {
      const button = document.createElement("button");
      button.type = "button";
      button.className = "nx-shell__nav-btn";
      button.dataset.capability = item.capability;
      button.textContent = vocab(item.label_key ?? item.labelKey, item.capability);
      button.addEventListener("click", () => {
        setActiveNav(item.capability);
        options.onNavigate?.(item);
      });
      nav.appendChild(button);
    }
  }

  function setActiveNav(capability) {
    for (const button of nav.children) {
      button.classList.toggle("active", button.dataset.capability === capability);
    }
  }

  function setIdentity(identity) {
    userEmail.textContent = identity?.email ?? "";
    userRole.textContent = identity?.role ?? "";
  }

  function setProfile(profileName, tenantName) {
    profilePill.textContent = profileName ?? "";
    if (tenantName !== undefined) brandTenant.textContent = tenantName;
  }

  renderNav(options.navItems ?? []);

  return {
    element,
    palette,
    notifications,
    setNav: renderNav,
    setActiveNav,
    setIdentity,
    setProfile,
    setCommands: (commands) => palette.setCommands(commands),
    destroy() {
      palette.destroy();
      notifications.clear();
      element.replaceChildren();
    },
  };
}
