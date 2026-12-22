// The quick navigation widget (capability ui.meta): the Quick Rack of the
// Control Center sidebar, migrated out of ui/index.html in M2.
//
// Renderer contract: see ui/widgets/seal.form/render.js - `mount(container,
// ctx) -> { destroy() }`, container-scoped references only, DOM identical to
// the inline section (checked against the M2 snapshot baseline).

const DEFAULT_VOCAB = (key, fallback) => fallback ?? key;

/**
 * The quick links, in rack order. The legacy rack carries the same targets as
 * inline `onclick` attributes; the widget attaches them with listeners and
 * calls `ctx.navigate(view, label)`.
 */
export const QUICK_LINKS = Object.freeze([
  Object.freeze({ view: "acp-hub", labelKey: "nav.acp_hub", label: "ACP Hub" }),
  Object.freeze({ view: "toon", labelKey: "nav.toon", label: "TOON" }),
  Object.freeze({ view: "chat", labelKey: "nav.chat", label: "Chat" }),
  Object.freeze({ view: "network", labelKey: "nav.network", label: "Network" }),
]);

export function mount(container, ctx = {}) {
  const document = container.ownerDocument;
  const vocab = ctx.vocab ?? DEFAULT_VOCAB;

  const rack = document.createElement("div");
  rack.className = "nx-quick-rack";

  const listeners = [];
  for (const link of QUICK_LINKS) {
    const button = document.createElement("button");
    button.setAttribute("type", "button");
    button.setAttribute("class", "kk-liquid-metal-btn kk-liquid-metal-btn--nav");
    const label = document.createElement("span");
    label.textContent = vocab(link.labelKey, link.label);
    const dot = document.createElement("span");
    dot.className = "nx-led-dot";
    dot.setAttribute("aria-hidden", "true");
    button.append(label, dot);
    const onClick = () => ctx.navigate?.(link.view, label.textContent);
    button.addEventListener("click", onClick);
    listeners.push([button, onClick]);
    rack.appendChild(button);
  }

  container.appendChild(rack);

  return {
    destroy() {
      for (const [button, onClick] of listeners) button.removeEventListener("click", onClick);
      container.replaceChildren();
    },
  };
}
