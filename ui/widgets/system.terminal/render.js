// Opt-in, Owner-only local terminal widget over GET /api/terminal/status and
// POST /api/terminal/exec. Strictly textContent-only (zero innerHTML).

const STATUS_ENDPOINT = "/api/terminal/status";
const EXEC_ENDPOINT = "/api/terminal/exec";

function clearChildren(node) {
  if (typeof node.replaceChildren === "function") {
    node.replaceChildren();
    return;
  }
  while (node.firstChild) node.removeChild(node.firstChild);
}

function makeEl(doc, tag, className, text) {
  const el = doc.createElement(tag);
  if (className) el.className = className;
  if (typeof text === "string") el.textContent = text;
  return el;
}

function defaultGwRequest(path, opts) {
  return fetch(path, opts).then(async (r) => ({
    ok: r.ok,
    status: r.status,
    json: r.headers.get("content-type")?.includes("application/json") ? await r.json() : null,
    text: r.ok ? "" : await r.text(),
  }));
}

/** Mounts the Owner-only local terminal widget into `container`. */
export function mount(container, ctx = {}) {
  const doc = container.ownerDocument;
  clearChildren(container);

  const history = [];
  let historyIdx = -1;
  let activeAbort = null;

  const root = makeEl(doc, "div", "system-terminal-widget");
  const banner = makeEl(doc, "p", "mono terminal-banner", "Checking terminal status...");
  const cwdInput = makeEl(doc, "input", "neo-well-input");
  cwdInput.type = "text";
  cwdInput.placeholder = "cwd (optional)";
  cwdInput.setAttribute("aria-label", "Working directory");

  const output = makeEl(doc, "pre", "mono terminal-output", "");
  output.setAttribute("aria-live", "polite");

  const form = makeEl(doc, "form", "terminal-composer");
  const cmdInput = makeEl(doc, "input", "neo-well-input mono");
  cmdInput.type = "text";
  cmdInput.placeholder = "Enter command (requires NEXUS_ZT_TERMINAL_ENABLED=1)...";
  cmdInput.setAttribute("aria-label", "Terminal command");

  const runBtn = makeEl(doc, "button", "btn btn-sm", "Run");
  runBtn.type = "submit";
  const stopBtn = makeEl(doc, "button", "btn btn-sm", "Stop");
  stopBtn.type = "button";
  stopBtn.hidden = true;
  const clearBtn = makeEl(doc, "button", "btn btn-sm", "Clear");
  clearBtn.type = "button";

  form.appendChild(cmdInput);
  form.appendChild(runBtn);
  form.appendChild(stopBtn);
  form.appendChild(clearBtn);

  const meta = makeEl(doc, "p", "mono terminal-meta", "");

  root.appendChild(banner);
  root.appendChild(cwdInput);
  root.appendChild(output);
  root.appendChild(form);
  root.appendChild(meta);
  container.appendChild(root);

  async function refreshStatus() {
    const gwRequest = ctx.gwRequest ?? defaultGwRequest;
    try {
      const res = await gwRequest(STATUS_ENDPOINT, { method: "GET" });
      if (!res.ok) {
        banner.textContent = `Terminal status unavailable (HTTP ${res.status})`;
        return;
      }
      const d = res.json || {};
      banner.textContent = d.enabled
        ? `ENABLED (${d.platform} / ${d.defaultShell}, max ${d.maxTimeoutSecs}s)`
        : "DISABLED (set NEXUS_ZT_TERMINAL_ENABLED=1 on gateway host)";
    } catch (err) {
      banner.textContent = `Terminal status error: ${err?.message || String(err)}`;
    }
  }

  async function runCmd() {
    const command = cmdInput.value.trim();
    if (!command) return;
    history.push(command);
    historyIdx = history.length;
    cmdInput.value = "";
    const gwRequest = ctx.gwRequest ?? defaultGwRequest;
    activeAbort?.abort();
    activeAbort = new AbortController();
    stopBtn.hidden = false;
    meta.textContent = "Running...";
    try {
      const payload = { command };
      const cwd = cwdInput.value.trim();
      if (cwd) payload.cwd = cwd;
      const res = await gwRequest(EXEC_ENDPOINT, {
        method: "POST",
        signal: activeAbort.signal,
        body: JSON.stringify(payload),
      });
      if (!res.ok) {
        output.textContent = res.json?.detail || res.text || `HTTP ${res.status}`;
        meta.textContent = `HTTP ${res.status}`;
        return;
      }
      const d = res.json || {};
      let text = `$ ${command}\n`;
      if (d.stdout) text += d.stdout;
      if (d.stderr) text += `\n[stderr]\n${d.stderr}`;
      if (d.truncated) text += "\n[output truncated]";
      output.textContent = text;
      meta.textContent = `exit=${d.exitCode} ${d.elapsedMs}ms stdout=${String(d.stdoutSha256 || "").slice(0, 12)}`;
    } catch (err) {
      if (err?.name === "AbortError") {
        meta.textContent = "Aborted";
      } else {
        output.textContent = err?.message || String(err);
        meta.textContent = "Error";
      }
    } finally {
      if (doc.activeElement === stopBtn) runBtn.focus();
      stopBtn.hidden = true;
    }
  }

  form.addEventListener("submit", (e) => {
    e.preventDefault();
    void runCmd();
  });
  cmdInput.addEventListener("keydown", (e) => {
    if (e.key === "ArrowUp" && history.length > 0 && historyIdx > 0) {
      historyIdx -= 1;
      cmdInput.value = history[historyIdx];
    } else if (e.key === "ArrowDown" && history.length > 0) {
      historyIdx = Math.min(history.length, historyIdx + 1);
      cmdInput.value = historyIdx < history.length ? history[historyIdx] : "";
    }
  });
  stopBtn.addEventListener("click", () => activeAbort?.abort());
  clearBtn.addEventListener("click", () => {
    output.textContent = "";
    meta.textContent = "";
  });

  void refreshStatus();
  return {
    refresh: refreshStatus,
    destroy: () => {
      activeAbort?.abort();
      clearChildren(container);
    },
  };
}
