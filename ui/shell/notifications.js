// Notification region of the shell (blueprint UI §2.1): polite toasts for
// sync errors, anchor alerts and async verification results. The region stays
// in the DOM so a screen reader announces each toast as it is added.

import { icon } from "../design/icons.js";

/** How many toasts are kept at once. */
export const MAX_NOTIFICATIONS = 4;

/** The toast list after one is added: the oldest are dropped past `max`. */
export function trimNotifications(items, max = MAX_NOTIFICATIONS) {
  const keep = Math.max(1, max);
  const overflow = Math.max(0, items.length - keep);
  return overflow ? items.slice(overflow) : [...items];
}

export function createNotifications({
  vocab = (key, fallback) => fallback ?? key,
  max = MAX_NOTIFICATIONS,
} = {}) {
  const element = document.createElement("div");
  element.className = "nx-toasts";
  element.setAttribute("aria-live", "polite");
  element.setAttribute("aria-relevant", "additions");
  element.setAttribute("aria-label", vocab("shell.notifications", "Notifications"));

  const nodes = new Map();
  let items = [];
  let nextId = 1;

  function dismiss(id) {
    items = items.filter((item) => item.id !== id);
    const node = nodes.get(id);
    if (node) {
      node.remove();
      nodes.delete(id);
    }
  }

  function notify({ level = "info", message = "", timeoutMs = 6000 } = {}) {
    const toast = { id: nextId, level, message };
    nextId += 1;
    items = trimNotifications([...items, toast], max);
    for (const [id, node] of nodes) {
      if (!items.some((item) => item.id === id)) {
        node.remove();
        nodes.delete(id);
      }
    }
    const node = document.createElement("p");
    node.className = `nx-toast nx-toast--${level}`;
    node.dataset.toastId = String(toast.id);
    node.setAttribute("role", "status");
    node.textContent = message;
    const close = document.createElement("button");
    close.type = "button";
    close.className = "nx-toast__dismiss";
    close.setAttribute("aria-label", vocab("shell.dismiss", "Dismiss"));
    close.append(icon("close"));
    close.addEventListener("click", () => dismiss(toast.id));
    node.appendChild(close);
    nodes.set(toast.id, node);
    element.appendChild(node);
    if (timeoutMs > 0) setTimeout(() => dismiss(toast.id), timeoutMs);
    return toast.id;
  }

  function clear() {
    items = [];
    nodes.clear();
    element.replaceChildren();
  }

  return { element, notify, dismiss, clear, items: () => [...items] };
}
