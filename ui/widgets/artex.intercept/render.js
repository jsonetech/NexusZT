// ARTEX Intercept Rules widget: vanilla-JS XSS-safe view over /api/artex/*.
// Uses textContent exclusively (zero innerHTML).

function clearChildren(node) {
  if (typeof node.replaceChildren === "function") {
    node.replaceChildren();
    return;
  }
  while (node.firstChild) {
    node.removeChild(node.firstChild);
  }
}

function makeEl(doc, tag, className, text) {
  const el = doc.createElement(tag);
  if (className) el.className = className;
  if (typeof text === "string") el.textContent = text;
  return el;
}

function shortId(value) {
  return typeof value === "string" && value.length > 0 ? value.slice(0, 8) : "--";
}

function defaultEndpoint(taskId) {
  const id = (taskId || "").trim();
  if (!id) return "";
  return `/api/artex/tasks/${encodeURIComponent(id)}/intercept-rules`;
}

function requestFn(api) {
  return (
    api.gwRequest ??
    ((path, opts) =>
      fetch(path, opts).then(async (r) => ({
        ok: r.ok,
        status: r.status,
        json: r.headers.get("content-type")?.includes("application/json") ? await r.json() : null,
        text: r.ok ? "" : await r.text(),
      })))
  );
}

export function renderItems(container, state) {
  const doc = container.ownerDocument;
  clearChildren(container);

  if (state.status === "loading") {
    container.appendChild(makeEl(doc, "p", "artex-state artex-loading", "Loading ARTEX Intercept Rules..."));
    return;
  }
  if (state.status === "error") {
    container.appendChild(
      makeEl(doc, "p", "artex-state artex-error", `Error: ${state.message || "request failed"}`)
    );
    return;
  }
  const items = Array.isArray(state.items) ? state.items : [];
  if (items.length === 0) {
    container.appendChild(makeEl(doc, "p", "artex-state artex-empty", "No records yet."));
    return;
  }

  const table = makeEl(doc, "table", "artex-table");
  const thead = makeEl(doc, "thead");
  const headRow = makeEl(doc, "tr");
  for (const label of ["ID", "Priority", "Action", "Subject"]) {
    headRow.appendChild(makeEl(doc, "th", "", label));
  }
  thead.appendChild(headRow);
  table.appendChild(thead);

  const tbody = makeEl(doc, "tbody");
  for (const item of items) {
    const tr = makeEl(doc, "tr");
    for (const cell of [shortId(item.id), String(item.priority ?? 0), String(item.action ?? ""), String(item.subject ?? "")]) {
      tr.appendChild(makeEl(doc, "td", "mono", cell));
    }
    tbody.appendChild(tr);
  }
  table.appendChild(tbody);
  container.appendChild(table);
}

export function mount(container, ctx = {}) {
  const doc = container.ownerDocument;
  clearChildren(container);

  const root = makeEl(doc, "section", "widget-artex-intercept");
  const header = makeEl(doc, "header", "artex-header");
  header.appendChild(makeEl(doc, "h3", "", "ARTEX Intercept Rules"));
  const refreshBtn = makeEl(doc, "button", "artex-refresh", "Refresh");
  refreshBtn.type = "button";
  header.appendChild(refreshBtn);
  root.appendChild(header);

  const taskLabel = makeEl(doc, "label", "artex-label", "Task ID");
  taskLabel.setAttribute("for", "artex-intercept-task-id");
  const taskInput = makeEl(doc, "input", "artex-input");
  taskInput.id = "artex-intercept-task-id";
  taskInput.type = "text";
  taskInput.placeholder = "Task UUID";
  taskInput.value = ctx.config?.taskId ?? "";
  taskInput.setAttribute("aria-label", "Task ID");
  root.appendChild(taskLabel);
  root.appendChild(taskInput);

  const listEl = makeEl(doc, "div", "artex-list");
  root.appendChild(listEl);
  container.appendChild(root);

  const refresh = async () => {
    const endpoint = ctx.config?.endpoint || defaultEndpoint(taskInput.value);
    if (!endpoint) {
      renderItems(listEl, { status: "data", items: [] });
      return null;
    }
    renderItems(listEl, { status: "loading" });
    try {
      const res = await requestFn(ctx)(endpoint, { method: "GET" });
      if (!res.ok) {
        renderItems(listEl, { status: "error", message: `HTTP ${res.status}` });
        return res;
      }
      renderItems(listEl, { status: "data", items: res.json?.rules ?? [] });
      return res;
    } catch (err) {
      renderItems(listEl, { status: "error", message: err?.message ?? String(err) });
      return null;
    }
  };

  const onRefresh = () => void refresh();
  refreshBtn.addEventListener("click", onRefresh);

  if (ctx.config?.endpoint || ctx.config?.taskId) {
    void refresh();
  } else {
    renderItems(listEl, { status: "data", items: [] });
  }

  return {
    refresh,
    destroy() {
      refreshBtn.removeEventListener("click", onRefresh);
      clearChildren(container);
    },
  };
}
