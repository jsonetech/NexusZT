// Command palette of the shell (blueprint UI §2.1): Ctrl/Cmd+K opens a
// filterable command list with keyboard navigation, Escape closes it.

/**
 * Commands matching `query`, in order. Every whitespace-separated token must
 * appear in the label, id, capability or keywords, so "edit layout" and
 * "layout edit" match the same command.
 */
export function filterCommands(commands, query) {
  const needle = String(query ?? "").trim().toLowerCase();
  if (!needle) return [...commands];
  const tokens = needle.split(/\s+/);
  return commands.filter((command) => {
    const haystack = [command.label, command.id, command.capability, ...(command.keywords ?? [])]
      .filter(Boolean)
      .join(" ")
      .toLowerCase();
    return tokens.every((token) => haystack.includes(token));
  });
}

/**
 * The palette element and its behavior. Commands are
 * `{ id, label, capability?, keywords?, run? }`; `onRun(command)` fires before
 * the command's own `run`.
 */
export function createCommandPalette({
  commands = [],
  vocab = (key, fallback) => fallback ?? key,
  onRun,
  id = "nx-command-palette",
} = {}) {
  const element = document.createElement("div");
  element.className = "nx-palette";
  element.hidden = true;
  element.setAttribute("role", "dialog");
  element.setAttribute("aria-modal", "true");
  element.setAttribute("aria-label", vocab("shell.commands", "Commands"));

  const backdrop = document.createElement("div");
  backdrop.className = "nx-palette__backdrop";

  const panel = document.createElement("div");
  panel.className = "nx-palette__panel";

  const input = document.createElement("input");
  input.type = "search";
  input.className = "nx-palette__input neo-well-input";
  input.placeholder = vocab("shell.command_placeholder", "Search commands");
  input.setAttribute("aria-label", vocab("shell.command_placeholder", "Search commands"));
  input.setAttribute("role", "combobox");
  input.setAttribute("aria-expanded", "true");
  input.setAttribute("aria-controls", `${id}-list`);
  input.setAttribute("aria-autocomplete", "list");

  const list = document.createElement("ul");
  list.className = "nx-palette__list";
  list.id = `${id}-list`;
  list.setAttribute("role", "listbox");

  let available = [...commands];
  let filtered = [];
  let active = 0;
  let open = false;
  let previousFocus = null;

  function optionId(index) {
    return `${id}-option-${index}`;
  }

  function rebuild() {
    filtered = filterCommands(available, input.value);
    active = Math.min(active, Math.max(0, filtered.length - 1));
    list.replaceChildren();
    if (filtered.length === 0) {
      const empty = document.createElement("li");
      empty.className = "nx-palette__empty";
      empty.textContent = vocab("shell.command_empty", "No matching command");
      list.appendChild(empty);
    }
    filtered.forEach((command, index) => {
      const item = document.createElement("li");
      item.className = "nx-palette__option";
      item.id = optionId(index);
      item.setAttribute("role", "option");
      item.setAttribute("aria-selected", String(index === active));
      const label = document.createElement("span");
      label.textContent = command.label;
      item.appendChild(label);
      if (command.capability) {
        const hint = document.createElement("span");
        hint.className = "nx-palette__hint";
        hint.textContent = command.capability;
        item.appendChild(hint);
      }
      item.addEventListener("mousedown", (event) => {
        event.preventDefault();
        run(index);
      });
      list.appendChild(item);
    });
    input.setAttribute("aria-activedescendant", filtered.length ? optionId(active) : "");
  }

  function move(delta) {
    if (filtered.length === 0) return;
    active = (active + delta + filtered.length) % filtered.length;
    rebuild();
  }

  function run(index) {
    const command = filtered[index];
    if (!command) return;
    close();
    onRun?.(command);
    command.run?.();
  }

  function openPalette() {
    if (open) return;
    open = true;
    previousFocus = document.activeElement;
    element.hidden = false;
    input.value = "";
    active = 0;
    rebuild();
    input.focus();
  }

  function close() {
    if (!open) return;
    open = false;
    element.hidden = true;
    if (previousFocus && typeof previousFocus.focus === "function") previousFocus.focus();
    previousFocus = null;
  }

  function toggle() {
    if (open) close();
    else openPalette();
  }

  input.addEventListener("input", () => {
    active = 0;
    rebuild();
  });

  input.addEventListener("keydown", (event) => {
    if (event.key === "ArrowDown") {
      event.preventDefault();
      move(1);
    } else if (event.key === "ArrowUp") {
      event.preventDefault();
      move(-1);
    } else if (event.key === "Home") {
      event.preventDefault();
      active = 0;
      rebuild();
    } else if (event.key === "End") {
      event.preventDefault();
      active = Math.max(0, filtered.length - 1);
      rebuild();
    } else if (event.key === "Enter") {
      event.preventDefault();
      run(active);
    } else if (event.key === "Escape") {
      event.preventDefault();
      close();
    }
  });

  backdrop.addEventListener("click", () => close());

  function onGlobalKeydown(event) {
    if ((event.ctrlKey || event.metaKey) && !event.altKey && String(event.key).toLowerCase() === "k") {
      event.preventDefault();
      toggle();
    }
  }
  document.addEventListener("keydown", onGlobalKeydown);

  panel.append(input, list);
  element.append(backdrop, panel);
  rebuild();

  return {
    element,
    id,
    open: openPalette,
    close,
    toggle,
    isOpen: () => open,
    setCommands(next) {
      available = [...(next ?? [])];
      rebuild();
    },
    destroy() {
      document.removeEventListener("keydown", onGlobalKeydown);
      element.remove();
    },
  };
}
