// Thin vanilla-JS Slot runtime mirroring `nexus-harness-core::slots`.
// Strictly zero innerHTML, zero bundler. Enforces clean mount/destroy teardown.

export class SlotRuntime {
  constructor(renderers) {
    this.renderers = renderers;
    this.active = new Map();
  }

  /** Mount `widgetId` into `container`, replacing any previous occupant cleanly. */
  mountInto(slotKey, widgetId, container, ctx = {}) {
    this.unmount(slotKey);
    const fn = this.renderers.get(widgetId);
    if (typeof fn !== "function") {
      const p = container.ownerDocument.createElement("p");
      p.className = "mono artex-state artex-empty";
      p.textContent = `Widget unavailable: ${widgetId}`;
      container.replaceChildren(p);
      return false;
    }
    const handle = fn(container, ctx);
    this.active.set(slotKey, { widgetId, handle });
    return true;
  }

  unmount(slotKey) {
    const prev = this.active.get(slotKey);
    if (!prev) return;
    if (typeof prev.handle?.destroy === "function") {
      prev.handle.destroy();
    }
    this.active.delete(slotKey);
  }

  destroyAll() {
    for (const key of Array.from(this.active.keys())) {
      this.unmount(key);
    }
  }
}
