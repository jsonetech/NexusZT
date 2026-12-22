// The tenant key widget (capability admin.users): the Tenant signing key block
// of the Tenant administration view (S7), migrated out of ui/index.html in M2.
//
// Renderer contract: see ui/widgets/seal.form/render.js - `mount(container,
// ctx) -> { destroy() }`, container-scoped references only, DOM identical to
// the inline section (checked against the M2 snapshot baseline).

const DEFAULT_VOCAB = (key, fallback) => fallback ?? key;

/**
 * Paints the tenant key fields. `elements` = `{ kid, fingerprint, scope,
 * publicKey (pre) }`; `body` is the `GET /v1/tenant/keys` answer. Shared by the
 * widget and the legacy admin view.
 */
export function renderAdminKey(elements, body = {}) {
  if (elements.kid) elements.kid.textContent = body.kid || "--";
  if (elements.fingerprint) elements.fingerprint.textContent = body.fingerprint || "--";
  if (elements.scope) elements.scope.textContent = body.scope || "--";
  const pre = elements.publicKey;
  if (pre) {
    pre.hidden = !body.publicKey;
    pre.textContent = body.publicKey ? `publicKey (hex)\n${body.publicKey}` : "";
  }
}

/**
 * Loads and paints the tenant key; a 404 means the gateway was never set up, so
 * the key id carries the explanation instead of an error code. `api` =
 * `{ getTenantKeys, vocab? }`. Other failures are returned for the caller to
 * report where its error line lives.
 */
export async function loadTenantKey(elements, api = {}) {
  const vocab = api.vocab ?? DEFAULT_VOCAB;
  const res = await api.getTenantKeys();
  if (res.ok && res.json) {
    renderAdminKey(elements, res.json);
  } else if (res.status === 404) {
    renderAdminKey(elements);
    if (elements.kid) {
      elements.kid.textContent = vocab(
        "admin.keys.no_signing_key",
        "NO_SIGNING_KEY - run `nexus-gateway --setup`",
      );
    }
  }
  return res;
}

export function mount(container, ctx = {}) {
  const document = container.ownerDocument;
  const vocab = ctx.vocab ?? DEFAULT_VOCAB;

  const title = document.createElement("h3");
  title.textContent = vocab("admin.keys.title", "Tenant signing key");

  const list = document.createElement("dl");
  list.setAttribute("class", "kv-list");

  const row = (label, id) => {
    const wrapper = document.createElement("div");
    const term = document.createElement("dt");
    term.textContent = label;
    const value = document.createElement("dd");
    value.setAttribute("id", id);
    value.textContent = "--";
    wrapper.append(term, value);
    list.appendChild(wrapper);
    return value;
  };

  const elements = {
    kid: row("Key id (kid)", "admin-key-kid"),
    fingerprint: row("Fingerprint (SHA-256)", "admin-key-fingerprint"),
    scope: row("Scope", "admin-key-scope"),
  };

  const publicKey = document.createElement("pre");
  publicKey.setAttribute("id", "admin-key-public");
  publicKey.setAttribute("class", "code-box neo-well-input kk-lcd-glass kk-scanline-screen");
  publicKey.hidden = true;
  elements.publicKey = publicKey;

  container.append(title, list, publicKey);

  return {
    elements,
    /** Paints a key answer the shell resolved (ctx.data tenant.keys). */
    paint(body) {
      renderAdminKey(elements, body);
    },
    destroy() {
      container.replaceChildren();
    },
  };
}
