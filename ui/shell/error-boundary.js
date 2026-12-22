// Per-widget error boundary (blueprint UI §2.1): a widget whose render throws
// (or rejects) becomes an error card with a retry action, and the rest of the
// dashboard stays operative.

/** The text of an error, tolerant of thrown non-errors. */
export function errorMessage(error) {
  if (error instanceof Error && error.message) return error.message;
  if (typeof error === "string" && error) return error;
  return "Unexpected error";
}

/**
 * Mounts one widget into `container` behind an error boundary.
 *
 * `render` may return a node, a promise of one, a mount handle
 * (`{ destroy }` from a widget renderer) or nothing (it then writes into the
 * container itself). On failure the container shows
 * `data-testid="widget-error-<widgetId>"` and a retry button that mounts again.
 */
export function mountWidget({
  container,
  widgetId,
  render,
  vocab = (key, fallback) => fallback ?? key,
  onError,
}) {
  const body = document.createElement("div");
  body.className = "nx-widget-boundary";
  container.replaceChildren(body);
  let destroyed = false;
  let handle = null;

  function disposeHandle() {
    handle?.destroy?.();
    handle = null;
  }

  function showError(error) {
    const state = document.createElement("div");
    state.className = "nx-widget-error";
    state.dataset.testid = `widget-error-${widgetId}`;
    const title = document.createElement("p");
    title.className = "nx-widget-error__title";
    title.textContent = vocab("widget.error", "This widget failed to render");
    const detail = document.createElement("p");
    detail.className = "nx-widget-error__detail";
    detail.textContent = errorMessage(error);
    const retry = document.createElement("button");
    retry.type = "button";
    retry.className = "kk-bevel-btn kk-bevel-btn--obsidian";
    retry.textContent = vocab("widget.retry", "Retry");
    retry.addEventListener("click", () => void run());
    state.append(title, detail, retry);
    body.replaceChildren(state);
  }

  async function run() {
    if (destroyed) return;
    disposeHandle();
    body.setAttribute("aria-busy", "true");
    body.replaceChildren();
    try {
      const result = await render({ container: body });
      if (destroyed) {
        result?.destroy?.();
        return;
      }
      if (result && typeof result.destroy === "function") {
        handle = result;
      } else if (result) {
        body.replaceChildren(result);
      }
      body.setAttribute("aria-busy", "false");
    } catch (error) {
      if (destroyed) return;
      body.setAttribute("aria-busy", "false");
      showError(error);
      onError?.(error);
    }
  }

  void run();

  return {
    refresh: run,
    /** The mounted widget's own handle (e.g. `{ set }` of kpi.counter), or null. */
    getHandle: () => handle,
    destroy() {
      destroyed = true;
      disposeHandle();
      container.replaceChildren();
    },
  };
}
