// The receipt history widget (capability attestation.history): the Ed25519
// Receipts trigger and its dialog, migrated out of ui/index.html in M1.
//
// Renderer contract: see ui/widgets/seal.form/render.js - `mount(container,
// ctx) -> { destroy() }`, container-scoped references only, DOM identical to
// the inline section (checked against the M1 snapshot baseline).

const DEFAULT_VOCAB = (key, fallback) => fallback ?? key;

/**
 * Opens the receipts dialog and loads the history; shared by the widget and
 * the legacy inline wiring.
 *
 * `elements` = `{ dialog, output (pre) }`; `api` = `{ listReceipts, vocab? }`.
 * Resolves to the gateway response.
 */
export async function openReceipts(elements, api = {}) {
  const { dialog, output } = elements;
  const vocab = api.vocab ?? DEFAULT_VOCAB;
  if (output) output.textContent = vocab("history.loading", "Loading receipts...");
  dialog?.showModal?.();
  const response = await api.listReceipts();
  if (output) {
    output.textContent =
      response.ok && response.json
        ? JSON.stringify(response.json, null, 2)
        : `HTTP ${response.status}: ${response.text}`;
  }
  return response;
}

/** Closes the receipts dialog (the inline close button and the widget share it). */
export function closeReceipts(elements) {
  elements.dialog?.close?.();
}

export function mount(container, ctx = {}) {
  const document = container.ownerDocument;
  const vocab = ctx.vocab ?? DEFAULT_VOCAB;
  const api = ctx.api ?? {};

  const trigger = document.createElement("button");
  trigger.setAttribute("type", "button");
  trigger.setAttribute("id", "acp-receipts-btn");
  trigger.setAttribute("class", "kk-bevel-btn kk-bevel-btn--obsidian");
  trigger.textContent = vocab("receipts", "Ed25519 Receipts");

  const dialog = document.createElement("dialog");
  dialog.setAttribute("id", "acp-receipts-dialog");
  dialog.setAttribute("class", "modal ds-glass-dialog");

  const form = document.createElement("form");
  form.setAttribute("method", "dialog");
  form.setAttribute("class", "modal-form");

  const title = document.createElement("h2");
  title.setAttribute("id", "acp-receipts-title");
  title.textContent = vocab("history.title", "ACP Ed25519 Audit Receipts");

  const output = document.createElement("pre");
  output.setAttribute("id", "acp-receipts-pre");
  output.setAttribute("class", "code-box neo-well-input kk-lcd-glass kk-scanline-screen");
  output.textContent = vocab("history.loading", "Loading receipts...");

  const actions = document.createElement("div");
  actions.setAttribute("class", "modal-actions");

  const close = document.createElement("button");
  close.setAttribute("type", "button");
  close.setAttribute("id", "acp-receipts-close");
  close.setAttribute("class", "kk-bevel-btn kk-bevel-btn--obsidian");
  close.textContent = vocab("history.close", "Close");

  actions.appendChild(close);
  form.append(title, output, actions);
  dialog.appendChild(form);
  container.append(trigger, dialog);

  const onOpen = () => {
    // The violations console reuses this dialog and retitles it; opening the
    // receipts always restores the widget's own title.
    title.textContent = vocab("history.title", "ACP Ed25519 Audit Receipts");
    void openReceipts({ dialog, output }, { ...api, vocab });
  };
  const onClose = () => closeReceipts({ dialog });
  trigger.addEventListener("click", onOpen);
  close.addEventListener("click", onClose);

  return {
    /** The dialog elements the legacy violations console shares. */
    elements: { trigger, dialog, title, output },
    destroy() {
      trigger.removeEventListener("click", onOpen);
      close.removeEventListener("click", onClose);
      container.replaceChildren();
    },
  };
}
