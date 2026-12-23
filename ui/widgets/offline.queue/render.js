// The offline queue widget (capability offline.capture): what waits to be sent,
// with its state and a retry per entry (DESIGN.md §12: "lista con estado
// `queued`, reintentar"; compact: the counter).
//
// Renderer contract: see ui/widgets/seal.form/render.js - `mount(container,
// ctx) -> { destroy() }`, container-scoped references only, createElement and
// textContent.
//
// Data: the queue the S3 registrar writes when a seal could not reach the
// gateway (ui/layout/registrar.js: QUEUE_STORAGE_KEY in localStorage, entries
// `{ kindCode, payload, schemaId? }`). A shell with a queue API
// (ctx.api.listQueue / ctx.api.retryQueueItem) overrides the local read; the
// retry reuses ctx.api.sealReceipt (POST /v1/acp/receipt) and removes the
// entry only once the gateway accepted it. Nothing is dropped on failure.

import { QUEUE_STORAGE_KEY } from "../../layout/registrar.js";

const DEFAULT_VOCAB = (key, fallback) => fallback ?? key;

/**
 * The device storage, or null where there is none. Node 22 exposes
 * localStorage as a getter that only warns when no storage file was given:
 * the descriptor check reads it without touching that getter.
 */
function defaultStorage() {
  const descriptor = Object.getOwnPropertyDescriptor(globalThis, "localStorage");
  if (!descriptor) return null;
  if (descriptor.get && typeof process !== "undefined" && !process.execArgv?.some((arg) => arg.includes("localstorage"))) {
    return null;
  }
  return globalThis.localStorage ?? null;
}

/** The queued seals from the device storage (the registrar's own shape). */
export function readLocalQueue(storage = defaultStorage()) {
  try {
    const raw = storage?.getItem(QUEUE_STORAGE_KEY);
    const parsed = raw ? JSON.parse(raw) : [];
    return Array.isArray(parsed) ? parsed : [];
  } catch {
    return [];
  }
}

/** Writes the queue back, keeping an unreadable storage a no-op. */
export function writeLocalQueue(queue, storage = defaultStorage()) {
  try {
    storage?.setItem(QUEUE_STORAGE_KEY, JSON.stringify(queue));
    return true;
  } catch {
    return false;
  }
}

function element(document, tag, className, text) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
}

/** One line naming a queued entry: its schema (or kind) and the payload size. */
export function queueLabel(entry) {
  const schema = entry?.schemaId ?? `kind ${entry?.kindCode ?? "?"}`;
  const size = JSON.stringify(entry?.payload ?? {}).length;
  return `${schema} · ${size} B`;
}

export function mount(container, ctx = {}) {
  const document = container.ownerDocument;
  const vocab = ctx.vocab ?? DEFAULT_VOCAB;
  const api = ctx.api ?? {};
  const text = (key, fallback) => vocab(key, fallback);

  const root = element(document, "section", "nx-offline");
  root.dataset.testid = "offline-queue";
  root.dataset.state = "empty";
  const title = element(document, "h3", "nx-offline__title", text("offline.title", "Waiting to be sent"));
  const counter = element(document, "span", "nx-badge", "0");
  counter.dataset.tone = "info";
  const head = element(document, "div", "nx-panel__head");
  head.append(title, counter);
  const status = element(document, "p", "nx-offline__status");
  status.setAttribute("aria-live", "polite");
  const list = element(document, "ul", "nx-offline__list");
  root.append(head, status, list);
  container.append(root);

  let entries = [];
  let destroyed = false;

  function paintState(state, detail = "") {
    root.dataset.state = state;
    if (state === "loading") status.textContent = text("offline.loading", "Reading the queue...");
    else if (state === "empty") status.textContent = text("offline.empty", "Nothing is waiting to be sent.");
    else if (state === "error") status.textContent = `${text("offline.error", "The queue could not be read")} ${detail}`.trim();
    else if (state === "offline") status.textContent = text("net.offline", "Offline. Saved here and sent when you reconnect");
    else status.textContent = detail;
  }

  function errorFor(response) {
    if (response?.status === 403) return text("offline.forbidden", "No permission to seal. Ask an Owner for access.");
    if (!response?.status) return text("net.offline", "Offline. Saved here and sent when you reconnect");
    return `HTTP ${response?.status}: ${response?.text ?? ""}`;
  }

  /** Sends one entry; removes it only when the gateway accepted it. */
  async function retry(index) {
    const entry = entries[index];
    if (!entry || destroyed) return null;
    paintState("loading", text("offline.sending", "Sending..."));
    let response = null;
    try {
      if (typeof api.sealReceipt !== "function") throw new Error("SEAL_API_MISSING");
      response = await api.sealReceipt(entry.kindCode, entry.payload);
    } catch {
      response = { ok: false, status: 0, json: null, text: "" };
    }
    if (destroyed) return null;
    if (response?.ok) {
      entries.splice(index, 1);
      if (typeof api.listQueue !== "function") writeLocalQueue(entries);
      paint();
      paintState(entries.length ? "data" : "empty", text("offline.sent", "Sent."));
    } else {
      paintState("error", errorFor(response));
    }
    return response;
  }

  function paint() {
    list.replaceChildren();
    counter.textContent = String(entries.length);
    for (const [index, entry] of entries.entries()) {
      const item = element(document, "li", "nx-offline__item");
      item.dataset.state = String(entry?.state ?? "queued");
      const label = element(document, "span", "nx-offline__label", queueLabel(entry));
      const retryButton = element(document, "button", "nx-button", text("offline.retry", "Retry"));
      retryButton.type = "button";
      retryButton.dataset.variant = "secondary";
      retryButton.addEventListener("click", () => void retry(index));
      item.append(label, retryButton);
      list.append(item);
    }
  }

  async function refresh() {
    if (destroyed) return null;
    paintState("loading");
    let loaded = null;
    if (typeof api.listQueue === "function") {
      try {
        loaded = await api.listQueue();
      } catch {
        loaded = null;
      }
      entries = Array.isArray(loaded) ? loaded : [];
    } else {
      entries = readLocalQueue();
    }
    paint();
    paintState(entries.length ? "data" : "empty");
    return entries;
  }

  void refresh();

  return {
    elements: { root, list, counter, status },
    refresh,
    retry,
    entries: () => [...entries],
    destroy() {
      destroyed = true;
      container.replaceChildren();
    },
  };
}
