// Native zero-bundler Ctrl+K Command Palette mirroring `nexus-harness-core::commands`.
// Strictly textContent-only (zero innerHTML), full keyboard navigation (ArrowUp/Down, Enter, Escape).

function el(doc, tag, className, text) {
  const node = doc.createElement(tag);
  if (className) node.className = className;
  if (typeof text === "string") node.textContent = text;
  return node;
}

export function scoreCommand(label, category, query) {
  const q = String(query || "").trim().toLowerCase();
  if (!q) return 1;
  const l = label.toLowerCase();
  const c = category.toLowerCase();
  if (l === q) return 200;
  if (l.startsWith(q)) return 140;
  if (l.includes(q)) return 100;
  if (c.includes(q)) return 60;
  let qi = 0;
  let s = 0;
  for (let i = 0; i < l.length && qi < q.length; i += 1) {
    if (l[i] === q[qi]) {
      qi += 1;
      s += 5;
    }
  }
  return qi === q.length ? s : 0;
}

/**
 * Create and mount a keyboard-driven Command Palette dialog into `doc.body`.
 * `commands`: Array<{ id, label, category, shortcut?, run: () => void }>
 */
export function createCommandPalette(doc, commands) {
  const dialog = el(doc, "dialog", "nx-palette-dialog");
  dialog.setAttribute("aria-label", "Command palette");

  const shell = el(doc, "div", "nx-palette-shell");
  const core = el(doc, "div", "nx-palette-core");

  const inputRow = el(doc, "div", "nx-palette-input-row");
  const input = el(doc, "input", "nx-palette-input");
  input.type = "search";
  input.placeholder = "Type a command, widget, view, or 8K material...";
  input.setAttribute("aria-label", "Search commands");
  const kbd = el(doc, "span", "pill pill-muted nx-palette-kbd", "ESC");
  inputRow.appendChild(input);
  inputRow.appendChild(kbd);

  const list = el(doc, "div", "nx-palette-list");
  list.setAttribute("role", "listbox");

  const footer = el(doc, "div", "nx-palette-footer", "Enter: run · Up/Down: navigate · Esc: close");

  core.appendChild(inputRow);
  core.appendChild(list);
  core.appendChild(footer);
  shell.appendChild(core);
  dialog.appendChild(shell);
  doc.body.appendChild(dialog);

  let results = [];
  let selectedIdx = 0;

  function runAt(idx) {
    const item = results[idx];
    if (!item) return;
    close();
    if (typeof item.run === "function") item.run();
  }

  function render() {
    list.replaceChildren();
    if (results.length === 0) {
      list.appendChild(el(doc, "p", "nx-palette-empty", "No matching commands."));
      return;
    }
    results.forEach((cmd, idx) => {
      const btn = el(doc, "button", idx === selectedIdx ? "nx-palette-item is-selected" : "nx-palette-item");
      btn.type = "button";
      btn.setAttribute("role", "option");
      btn.setAttribute("aria-selected", idx === selectedIdx ? "true" : "false");

      const left = el(doc, "span", "nx-palette-item__label", cmd.label);
      const right = el(doc, "span", "nx-palette-item__meta", cmd.shortcut ? `${cmd.category} · ${cmd.shortcut}` : cmd.category);
      btn.appendChild(left);
      btn.appendChild(right);
      btn.addEventListener("mouseenter", () => {
        selectedIdx = idx;
        renderSelection();
      });
      btn.addEventListener("click", () => runAt(idx));
      list.appendChild(btn);
    });
  }

  function renderSelection() {
    Array.from(list.children).forEach((child, idx) => {
      const active = idx === selectedIdx;
      child.classList.toggle("is-selected", active);
      child.setAttribute("aria-selected", active ? "true" : "false");
    });
  }

  function refresh() {
    const q = input.value;
    results = commands
      .map((cmd) => ({ cmd, s: scoreCommand(cmd.label, cmd.category, q) }))
      .filter((entry) => entry.s > 0)
      .sort((a, b) => b.s - a.s || a.cmd.id.localeCompare(b.cmd.id))
      .slice(0, 24)
      .map((entry) => entry.cmd);
    selectedIdx = 0;
    render();
  }

  function open() {
    input.value = "";
    refresh();
    if (typeof dialog.showModal === "function") {
      if (!dialog.open) dialog.showModal();
    } else {
      dialog.setAttribute("open", "");
    }
    input.focus();
  }

  function close() {
    if (typeof dialog.close === "function" && dialog.open) {
      dialog.close();
    } else {
      dialog.removeAttribute("open");
    }
  }

  input.addEventListener("input", refresh);
  input.addEventListener("keydown", (ev) => {
    if (ev.key === "ArrowDown") {
      ev.preventDefault();
      if (results.length > 0) {
        selectedIdx = (selectedIdx + 1) % results.length;
        renderSelection();
      }
    } else if (ev.key === "ArrowUp") {
      ev.preventDefault();
      if (results.length > 0) {
        selectedIdx = (selectedIdx - 1 + results.length) % results.length;
        renderSelection();
      }
    } else if (ev.key === "Enter") {
      ev.preventDefault();
      runAt(selectedIdx);
    } else if (ev.key === "Escape") {
      ev.preventDefault();
      close();
    }
  });
  dialog.addEventListener("click", (ev) => {
    if (ev.target === dialog) close();
  });

  return { open, close, toggle: () => (dialog.open ? close() : open()) };
}
