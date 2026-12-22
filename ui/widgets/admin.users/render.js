// The tenant users widget (capability admin.users): the Users table of the
// administration view (S9, DESIGN.md §13), migrated out of ui/index.html in M2
// and brought to the design contract in step 7b-2.
//
// Renderer contract: see ui/widgets/seal.form/render.js - `mount(container,
// ctx) -> { destroy() }`, container-scoped references only.
//
// §11.6 and §11.11: the users are rows of a table (fixed header, whole-row
// height, a labeled cell per column), the role is a badge (§11.4) and the five
// states are written: loading, empty, error, no permission and offline. The
// row keeps one identity cell and one control cell, in that order.

export const TENANT_ROLES = Object.freeze(["owner", "operator", "verifier", "auditor"]);

const DEFAULT_VOCAB = (key, fallback) => fallback ?? key;

/** The Owner-only rule, shared with app.js's isOwner(). */
export function isOwnerRole(role) {
  return String(role || "").toLowerCase() === "owner";
}

/** Stable error code for a failed tenant-admin request; shared by both paths. */
export function adminErrorCode(res) {
  if (res.status === 403) return "FORBIDDEN - only the Owner can manage users.";
  if (res.status === 404) return "NOT_FOUND";
  if (res.status === 409) return "CONFLICT - the tenant must keep at least one enabled owner.";
  if (res.status === 503) return "AUTHN_UNAVAILABLE";
  return `HTTP_${res.status}`;
}

function setText(el, text) {
  if (el) el.textContent = text;
}

function setError(el, text) {
  if (!el) return;
  el.textContent = text || "";
  el.hidden = !text;
}

/**
 * Renders the user rows into the `tbody#admin-users-list` (§11.6). Container
 * scoped, so the legacy page and the widget cannot touch each other's copy.
 * `handlers` = `{ onChangeRole(userId, role), onRevoke(userId) }` wires the row
 * buttons.
 */
export function renderAdminUsers(list, users, handlers = {}, vocab = DEFAULT_VOCAB) {
  if (!list) return;
  const document = list.ownerDocument;
  list.replaceChildren();
  if (!users.length) {
    const row = document.createElement("tr");
    row.className = "nx-admin__empty";
    const cell = document.createElement("td");
    cell.setAttribute("colspan", "2");
    cell.className = "nx-admin-user__empty";
    cell.textContent = vocab("admin.users.empty", "No users in this tenant.");
    row.append(cell);
    list.appendChild(row);
    return;
  }
  for (const user of users) {
    const row = document.createElement("tr");
    row.className = "nx-admin-user";

    const who = document.createElement("td");
    who.className = "nx-admin-user__who";
    who.dataset.label = vocab("admin.users.col.user", "User");
    const email = document.createElement("strong");
    email.textContent = user.email;
    const role = document.createElement("span");
    role.className = "nx-badge";
    role.textContent = user.role;
    who.append(email, role);
    if (user.disabled) {
      const disabled = document.createElement("span");
      disabled.className = "nx-badge";
      disabled.dataset.tone = "danger";
      disabled.textContent = vocab("admin.users.disabled", "disabled");
      who.appendChild(disabled);
    }

    const controls = document.createElement("td");
    controls.className = "nx-admin-user__controls";
    controls.dataset.label = vocab("admin.users.col.actions", "Actions");
    const select = document.createElement("select");
    select.className = "nx-select";
    select.setAttribute("aria-label", `${vocab("admin.users.role_of", "Role of")} ${user.email}`);
    for (const roleName of TENANT_ROLES) {
      const option = document.createElement("option");
      option.value = roleName;
      option.textContent = roleName;
      option.selected = roleName === user.role;
      select.appendChild(option);
    }
    const apply = document.createElement("button");
    apply.type = "button";
    apply.className = "nx-button";
    apply.dataset.variant = "secondary";
    apply.textContent = vocab("admin.users.apply", "Apply role");
    apply.addEventListener("click", () => handlers.onChangeRole?.(user.id, select.value));
    const revoke = document.createElement("button");
    revoke.type = "button";
    revoke.className = "nx-button";
    revoke.dataset.variant = "ghost";
    revoke.textContent = vocab("admin.users.revoke", "Revoke sessions");
    revoke.addEventListener("click", () => handlers.onRevoke?.(user.id));
    controls.append(select, apply, revoke);

    row.append(who, controls);
    list.appendChild(row);
  }
}

/**
 * Applies one role change and reports it in the section's status/error lines.
 * `section` = `{ status, error }`; `api` = `{ updateTenantUser, onChanged?,
 * vocab? }`.
 */
export async function changeAdminRole(section, api, userId, role) {
  const vocab = api.vocab ?? DEFAULT_VOCAB;
  setText(section.status, `${vocab("admin.users.changing", "Changing the role to")} ${role}...`);
  setError(section.error, "");
  const res = await api.updateTenantUser(userId, { role });
  if (!res.ok) {
    setError(section.error, adminErrorCode(res));
    setText(section.status, "");
    return res;
  }
  setText(section.status, `${vocab("admin.users.changed", "Role changed to")} ${res.json?.role || role}.`);
  await api.onChanged?.();
  return res;
}

/**
 * Revokes every session of one user. `section` = `{ status, error }`;
 * `api` = `{ revokeTenantUserSessions, onChanged?, vocab? }`.
 */
export async function revokeAdminSessions(section, api, userId) {
  const vocab = api.vocab ?? DEFAULT_VOCAB;
  setText(section.status, vocab("admin.users.revoking", "Revoking sessions..."));
  setError(section.error, "");
  const res = await api.revokeTenantUserSessions(userId);
  if (!res.ok) {
    setError(section.error, adminErrorCode(res));
    setText(section.status, "");
    return res;
  }
  setText(section.status, `${res.json?.revoked ?? 0} ${vocab("admin.users.revoked", "session(s) revoked.")}`);
  await api.onChanged?.();
  return res;
}

export function mount(container, ctx = {}) {
  const document = container.ownerDocument;
  const vocab = ctx.vocab ?? DEFAULT_VOCAB;
  const api = ctx.api ?? {};

  const header = document.createElement("div");
  header.className = "nx-panel__head";
  const title = document.createElement("h3");
  title.textContent = vocab("admin.users.title", "Users");
  const reload = document.createElement("button");
  reload.setAttribute("type", "button");
  reload.setAttribute("id", "admin-refresh-btn");
  reload.setAttribute("class", "nx-button");
  reload.dataset.variant = "secondary";
  reload.textContent = vocab("admin.users.reload", "Reload");
  header.append(title, reload);

  const table = document.createElement("table");
  table.className = "nx-table nx-admin-users__table";
  const thead = document.createElement("thead");
  const headRow = document.createElement("tr");
  for (const [key, fallback] of [
    ["admin.users.col.user", "User"],
    ["admin.users.col.actions", "Actions"],
  ]) {
    const th = document.createElement("th");
    th.setAttribute("scope", "col");
    th.textContent = vocab(key, fallback);
    headRow.append(th);
  }
  thead.append(headRow);

  const list = document.createElement("tbody");
  list.setAttribute("id", "admin-users-list");
  list.setAttribute("class", "nx-admin-users");
  table.append(thead, list);

  const status = document.createElement("p");
  status.setAttribute("id", "admin-status");
  status.setAttribute("class", "nx-field__help");
  status.setAttribute("aria-live", "polite");

  const error = document.createElement("p");
  error.setAttribute("id", "admin-error");
  error.setAttribute("class", "nx-field__error");
  error.setAttribute("role", "alert");
  error.hidden = true;

  const section = { list, status, error };
  let lastUsers = [];
  const handlers = {
    onChangeRole: (userId, role) => void changeAdminRole(section, { ...api, vocab }, userId, role),
    onRevoke: (userId) => void revokeAdminSessions(section, { ...api, vocab }, userId),
  };

  const onReload = async () => {
    if (!isOwnerRole(ctx.perms?.role)) {
      // §11.11 no permission: say who can grant it.
      setError(error, vocab("admin.forbidden", "FORBIDDEN - only the Owner can manage users."));
      return;
    }
    setError(error, "");
    setText(status, vocab("admin.users.loading", "Loading users..."));
    // §11.11 loading: a skeleton with the shape of the final table.
    list.replaceChildren();
    const loadingRow = document.createElement("tr");
    const loadingCell = document.createElement("td");
    loadingCell.setAttribute("colspan", "2");
    const bar = document.createElement("div");
    bar.className = "nx-skeleton";
    loadingCell.append(bar);
    loadingRow.append(loadingCell);
    list.append(loadingRow);
    let res;
    try {
      res = await api.listTenantUsers?.();
    } catch {
      // §11.11 offline: the last loaded copy stays, and the reason is written.
      renderAdminUsers(list, lastUsers, handlers, vocab);
      setError(
        error,
        vocab("admin.users.offline", "Offline: the last loaded list stays visible; reload when the connection returns."),
      );
      setText(status, "");
      return;
    }
    if (!res) return;
    if (res.ok && Array.isArray(res.json)) {
      lastUsers = res.json;
      renderAdminUsers(list, res.json, handlers, vocab);
      setText(status, vocab("admin.users.loaded", "Loaded."));
    } else {
      renderAdminUsers(list, [], handlers, vocab);
      setError(error, adminErrorCode(res));
      setText(status, "");
    }
  };
  reload.addEventListener("click", onReload);

  container.append(header, table, status, error);

  return {
    section,
    /** Paints a user list the shell resolved (ctx.data users.list). */
    render(users) {
      renderAdminUsers(list, users, handlers, vocab);
    },
    destroy() {
      reload.removeEventListener("click", onReload);
      container.replaceChildren();
    },
  };
}
