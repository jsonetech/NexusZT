// The tenant key widget (capability admin.users): the Tenant signing key block
// of the administration view (S9, DESIGN.md §13), migrated out of
// ui/index.html in M2 and brought to the design contract in step 7b-2.
//
// Renderer contract: see ui/widgets/seal.form/render.js - `mount(container,
// ctx) -> { destroy() }`, container-scoped references only.
//
// §11.13: the kid and the fingerprint are data in a well, each with its copy
// button and its confirmation; the whole public key is the code block.

const DEFAULT_VOCAB = (key, fallback) => fallback ?? key;

/**
 * Paints the tenant key fields. `elements` = `{ kid, fingerprint, scope,
 * publicKey (pre) }` (each a `{ value, copy }` pair except the pre); `body` is
 * the `GET /v1/tenant/keys` answer. Shared by the widget and the legacy admin
 * view.
 */
export function renderAdminKey(elements, body = {}) {
  const fields = [
    [elements.kid, body.kid],
    [elements.fingerprint, body.fingerprint],
    [elements.scope, body.scope],
  ];
  for (const [field, value] of fields) {
    if (!field?.value) continue;
    field.value.textContent = value || "--";
    if (field.copy) field.copy.hidden = !value;
  }
  const pre = elements.publicKey;
  if (pre) {
    const parts = [];
    if (body.publicKey) {
      parts.push(`publicKey (hex)\n${body.publicKey}`);
    }
    if (typeof body.doubleSignerActive === "boolean") {
      const algs = Array.isArray(body.signingAlgorithms) && body.signingAlgorithms.length > 0
        ? body.signingAlgorithms.join(", ")
        : "ed25519";
      parts.push(`signingAlgorithms: ${algs} (doubleSignerActive=${body.doubleSignerActive})`);
    }
    if (body.mlDsa65?.keyId || body.mlDsa65?.publicKey) {
      parts.push(`mlDsa65.keyId: ${body.mlDsa65.keyId || "--"}`);
      if (body.mlDsa65.publicKey) {
        parts.push(`mlDsa65.publicKey (hex)\n${body.mlDsa65.publicKey}`);
      }
    }
    pre.hidden = parts.length === 0;
    pre.textContent = parts.join("\n\n");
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
    if (elements.kid?.value) {
      elements.kid.value.textContent = vocab(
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
  list.setAttribute("class", "nx-session");

  const row = (label, id) => {
    const wrapper = document.createElement("div");
    const term = document.createElement("dt");
    term.textContent = label;
    const value = document.createElement("dd");
    value.setAttribute("id", id);
    value.setAttribute("class", "nx-data");
    value.textContent = "--";
    const copy = document.createElement("button");
    copy.setAttribute("type", "button");
    copy.setAttribute("class", "nx-hash__copy");
    copy.textContent = vocab("admin.keys.copy", "Copy");
    copy.hidden = true;
    copy.addEventListener("click", () => {
      void copyField(value.textContent, copy, vocab);
    });
    wrapper.append(term, value, copy);
    list.appendChild(wrapper);
    return { value, copy };
  };

  const elements = {
    kid: row(vocab("admin.keys.kid", "Key id (kid)"), "admin-key-kid"),
    fingerprint: row(vocab("admin.keys.fingerprint", "Fingerprint (SHA-256)"), "admin-key-fingerprint"),
    scope: row(vocab("admin.keys.scope", "Scope"), "admin-key-scope"),
  };

  const publicKey = document.createElement("pre");
  publicKey.setAttribute("id", "admin-key-public");
  publicKey.setAttribute("class", "nx-code");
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

/** Copies one field and confirms on its button (§11.13). */
async function copyField(value, button, vocab) {
  try {
    const clipboard = globalThis.navigator?.clipboard;
    if (!clipboard?.writeText) throw new Error("no clipboard");
    await clipboard.writeText(String(value ?? ""));
    button.textContent = vocab("admin.keys.copied", "Copied");
    button.dataset.copied = "true";
  } catch {
    button.textContent = vocab("admin.keys.copy_failed", "Could not copy");
    button.dataset.copied = "false";
  }
}
