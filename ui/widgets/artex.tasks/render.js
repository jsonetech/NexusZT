// ARTEX tasks widget: vanilla-JS view over /api/artex/tasks (GET/POST).
// Uses textContent exclusively (zero innerHTML) to stay XSS-safe.

const DEFAULT_ENDPOINT = "/api/artex/tasks";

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

/** Renders the task list or explicit loading/empty/error state. */
export function renderTaskList(container, state) {
  const doc = container.ownerDocument;
  clearChildren(container);

  if (state.status === "loading") {
    container.appendChild(makeEl(doc, "p", "artex-state artex-loading", "Loading ARTEX tasks..."));
    return;
  }

  if (state.status === "error") {
    container.appendChild(
      makeEl(doc, "p", "artex-state artex-error", `Error: ${state.message || "request failed"}`)
    );
    return;
  }

  const tasks = Array.isArray(state.tasks) ? state.tasks : [];
  if (tasks.length === 0) {
    container.appendChild(makeEl(doc, "p", "artex-state artex-empty", "No ARTEX tasks yet."));
    return;
  }

  const table = makeEl(doc, "table", "artex-tasks-table");
  const thead = makeEl(doc, "thead");
  const headRow = makeEl(doc, "tr");
  for (const label of ["ID", "Goal", "Scope", "Status"]) {
    headRow.appendChild(makeEl(doc, "th", "", label));
  }
  thead.appendChild(headRow);
  table.appendChild(thead);

  const tbody = makeEl(doc, "tbody");
  for (const task of tasks) {
    const tr = makeEl(doc, "tr");
    const shortId = typeof task.id === "string" ? task.id.slice(0, 8) : "--";
    tr.appendChild(makeEl(doc, "td", "mono", shortId));
    tr.appendChild(makeEl(doc, "td", "", String(task.goal ?? "")));
    tr.appendChild(makeEl(doc, "td", "mono", String(task.scope ?? "")));
    tr.appendChild(makeEl(doc, "td", "artex-badge", String(task.status ?? "open")));
    tbody.appendChild(tr);
  }
  table.appendChild(tbody);
  container.appendChild(table);
}

/** Fetches tasks via `ctx.gwRequest` and updates the list element. */
export async function refreshArtexTasks(listEl, api = {}, endpoint = DEFAULT_ENDPOINT) {
  renderTaskList(listEl, { status: "loading" });
  const gwRequest = api.gwRequest ?? ((path, opts) => fetch(path, opts).then(async (r) => ({
    ok: r.ok,
    status: r.status,
    json: r.headers.get("content-type")?.includes("application/json") ? await r.json() : null,
    text: r.ok ? "" : await r.text(),
  })));
  try {
    const res = await gwRequest(endpoint, { method: "GET" });
    if (!res.ok) {
      renderTaskList(listEl, { status: "error", message: `HTTP ${res.status}` });
      return res;
    }
    const tasks = res.json?.tasks ?? [];
    renderTaskList(listEl, { status: "data", tasks });
    return res;
  } catch (err) {
    renderTaskList(listEl, { status: "error", message: err?.message ?? String(err) });
    return null;
  }
}

/** Creates a task via `POST /api/artex/tasks` and refreshes the table. */
export async function submitArtexTask(form, listEl, api = {}, endpoint = DEFAULT_ENDPOINT) {
  const goal = form.goalInput.value.trim();
  const scope = form.scopeInput.value.trim();
  if (!goal || !scope) {
    renderTaskList(listEl, { status: "error", message: "goal and scope are required" });
    return null;
  }
  const gwRequest = api.gwRequest ?? ((path, opts) => fetch(path, opts).then(async (r) => ({
    ok: r.ok,
    status: r.status,
    json: r.headers.get("content-type")?.includes("application/json") ? await r.json() : null,
    text: r.ok ? "" : await r.text(),
  })));
  const res = await gwRequest(endpoint, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ goal, scope }),
  });
  if (!res.ok) {
    renderTaskList(listEl, { status: "error", message: `HTTP ${res.status}` });
    return res;
  }
  form.goalInput.value = "";
  form.scopeInput.value = "";
  await refreshArtexTasks(listEl, api, endpoint);
  return res;
}

/** Standard widget mount entrypoint (`mount(container, ctx)`). */
export function mount(container, ctx = {}) {
  const doc = container.ownerDocument;
  const endpoint = ctx.config?.endpoint || DEFAULT_ENDPOINT;
  clearChildren(container);

  const root = makeEl(doc, "section", "widget-artex-tasks");
  const header = makeEl(doc, "header", "artex-header");
  header.appendChild(makeEl(doc, "h3", "", "ARTEX Tasks"));
  const refreshBtn = makeEl(doc, "button", "artex-refresh", "Refresh");
  refreshBtn.type = "button";
  header.appendChild(refreshBtn);
  root.appendChild(header);

  const formEl = makeEl(doc, "form", "artex-form");
  const goalLabel = makeEl(doc, "label", "artex-label", "Goal");
  goalLabel.setAttribute("for", "artex-tasks-goal");
  const goalInput = makeEl(doc, "input", "artex-input");
  goalInput.id = "artex-tasks-goal";
  goalInput.type = "text";
  goalInput.placeholder = "Goal (e.g. audit auth)";
  goalInput.setAttribute("aria-label", "Goal");
  const scopeLabel = makeEl(doc, "label", "artex-label", "Scope");
  scopeLabel.setAttribute("for", "artex-tasks-scope");
  const scopeInput = makeEl(doc, "input", "artex-input");
  scopeInput.id = "artex-tasks-scope";
  scopeInput.type = "text";
  scopeInput.placeholder = "Scope (e.g. example.com)";
  scopeInput.setAttribute("aria-label", "Scope");
  const submitBtn = makeEl(doc, "button", "artex-submit", "Create");
  submitBtn.type = "submit";
  formEl.appendChild(goalLabel);
  formEl.appendChild(goalInput);
  formEl.appendChild(scopeLabel);
  formEl.appendChild(scopeInput);
  formEl.appendChild(submitBtn);
  root.appendChild(formEl);

  const listEl = makeEl(doc, "div", "artex-list");
  root.appendChild(listEl);
  container.appendChild(root);

  const formRefs = { goalInput, scopeInput };
  const onRefresh = () => {
    void refreshArtexTasks(listEl, ctx.api, endpoint);
  };
  const onSubmit = (event) => {
    event.preventDefault();
    void submitArtexTask(formRefs, listEl, ctx.api, endpoint);
  };
  refreshBtn.addEventListener("click", onRefresh);
  formEl.addEventListener("submit", onSubmit);

  renderTaskList(listEl, { status: "empty" });
  return {
    refresh: () => refreshArtexTasks(listEl, ctx.api, endpoint),
    destroy: () => {
      refreshBtn.removeEventListener("click", onRefresh);
      formEl.removeEventListener("submit", onSubmit);
      clearChildren(container);
    },
  };
}
