// The tenant users widget (capability admin.users): the Users block of the
// Tenant administration view (S7), migrated out of ui/index.html in M2.
//
// Renderer contract: see ui/widgets/seal.form/render.js - `mount(container,
// ctx) -> { destroy() }`, container-scoped references only, DOM identical to
// the inline section (checked against the M2 snapshot baseline).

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
 * Renders the user rows into `list` (container-scoped, so the legacy page and
 * the widget cannot touch each other's copy). `handlers` = `{ onChangeRole
 * (userId, role), onRevoke(userId) }` wires the row buttons.
 */
export function renderAdminUsers(list, users, handlers = {}) {
  if (!list) return;
  const document = list.ownerDocument;
  list.replaceChildren();
  if (!users.length) {
    const empty = document.createElement("p");
    empty.className = "muted";
    empty.textContent = "No users in this tenant.";
    list.appendChild(empty);
    return;
  }
  for (const user of users) {
    const row = document.createElement("div");
    row.className = "nx-admin-user";

    const who = document.createElement("div");
    who.className = "nx-admin-user__who";
    const email = document.createElement("strong");
    email.textContent = user.email;
    const role = document.createElement("span");
    role.className = "pill pill-muted";
    role.textContent = user.role;
    who.append(email, role);
    if (user.disabled) {
      const disabled = document.createElement("span");
      disabled.className = "pill pill-err";
      disabled.textContent = "disabled";
      who.appendChild(disabled);
    }

    const controls = document.createElement("div");
    controls.className = "actions-row";
    // The inline code sets controls.style.margin = "0"; the attribute form keeps
    // the same rendering and also works in the mini DOM the tests use.
    controls.setAttribute("style", "margin:0");
    const select = document.createElement("select");
    select.className = "neo-well-input";
    select.setAttribute("aria-label", `Role of ${user.email}`);
    for (const roleName of TENANT_ROLES) {
      const option = document.createElement("option");
      option.value = roleName;
      option.textContent = roleName;
      option.selected = roleName === user.role;
      select.appendChild(option);
    }
    const apply = document.createElement("button");
    apply.type = "button";
    apply.className = "kk-bevel-btn kk-bevel-btn--cobalt";
    apply.textContent = "Apply role";
    apply.addEventListener("click", () => handlers.onChangeRole?.(user.id, select.value));
    const revoke = document.createElement("button");
    revoke.type = "button";
    revoke.className = "kk-bevel-btn kk-bevel-btn--obsidian";
    revoke.textContent = "Revoke sessions";
    revoke.addEventListener("click", () => handlers.onRevoke?.(user.id));
    controls.append(select, apply, revoke);

    row.append(who, controls);
    list.appendChild(row);
  }
}

/**
 * Applies one role change and reports it in the section's status/error lines.
 * `section` = `{ status, error }`; `api` = `{ updateTenantUser, onChanged? }`.
 */
export async function changeAdminRole(section, api, userId, role) {
  setText(section.status, `Changing the role to ${role}...`);
  setError(section.error, "");
  const res = await api.updateTenantUser(userId, { role });
  if (!res.ok) {
    setError(section.error, adminErrorCode(res));
    setText(section.status, "");
    return res;
  }
  setText(section.status, `Role changed to ${res.json?.role || role}.`);
  await api.onChanged?.();
  return res;
}

/**
 * Revokes every session of one user. `section` = `{ status, error }`;
 * `api` = `{ revokeTenantUserSessions, onChanged? }`.
 */
export async function revokeAdminSessions(section, api, userId) {
  setText(section.status, "Revoking sessions...");
  setError(section.error, "");
  const res = await api.revokeTenantUserSessions(userId);
  if (!res.ok) {
    setError(section.error, adminErrorCode(res));
    setText(section.status, "");
    return res;
  }
  setText(section.status, `${res.json?.revoked ?? 0} session(s) revoked.`);
  await api.onChanged?.();
  return res;
}

export function mount(container, ctx = {}) {
  const document = container.ownerDocument;
  const vocab = ctx.vocab ?? DEFAULT_VOCAB;
  const api = ctx.api ?? {};

  const header = document.createElement("div");
  header.className = "card-header";
  header.setAttribute("style", "margin-top:0.75rem;");
  const title = document.createElement("h3");
  title.textContent = vocab("admin.users.title", "Users");
  const actions = document.createElement("div");
  actions.className = "actions-row";
  actions.setAttribute("style", "margin:0;");
  const reload = document.createElement("button");
  reload.setAttribute("type", "button");
  reload.setAttribute("id", "admin-refresh-btn");
  reload.setAttribute("class", "kk-bevel-btn kk-bevel-btn--cobalt");
  reload.textContent = vocab("admin.users.reload", "Reload");
  actions.appendChild(reload);
  header.append(title, actions);

  const list = document.createElement("div");
  list.setAttribute("id", "admin-users-list");
  list.setAttribute("class", "nx-admin-users");

  const status = document.createElement("p");
  status.setAttribute("id", "admin-status");
  status.setAttribute("class", "muted");
  status.setAttribute("aria-live", "polite");

  const error = document.createElement("p");
  error.setAttribute("id", "admin-error");
  error.setAttribute("class", "muted");
  error.setAttribute("role", "alert");
  error.hidden = true;

  const section = { list, status, error };
  const handlers = {
    onChangeRole: (userId, role) => void changeAdminRole(section, api, userId, role),
    onRevoke: (userId) => void revokeAdminSessions(section, api, userId),
  };

  const onReload = async () => {
    if (!isOwnerRole(ctx.perms?.role)) {
      setError(error, vocab("admin.forbidden", "FORBIDDEN - only the Owner can manage users."));
      return;
    }
    setError(error, "");
    setText(status, "Loading users...");
    const res = await api.listTenantUsers?.();
    if (!res) return;
    if (res.ok && Array.isArray(res.json)) {
      renderAdminUsers(list, res.json, handlers);
      setText(status, "Loaded.");
    } else {
      renderAdminUsers(list, [], handlers);
      setError(error, adminErrorCode(res));
      setText(status, "");
    }
  };
  reload.addEventListener("click", onReload);

  container.append(header, list, status, error);

  return {
    section,
    /** Paints a user list the shell resolved (ctx.data users.list). */
    render(users) {
      renderAdminUsers(list, users, handlers);
    },
    destroy() {
      reload.removeEventListener("click", onReload);
      container.replaceChildren();
    },
  };
}
