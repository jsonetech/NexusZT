// A minimal DOM for the widget tests: the surface the widget renderers, the
// shell and the grid touch - createElement, append, textContent, attributes,
// classList, style, dataset, document fragments, id lookup and document-level
// listeners - plus a deterministic serializer. It is not a browser: there is
// no HTML parsing, no layout, no event bubbling and no CSS.

/** Escapes the characters that end a text run in the serialized form. */
function escapeText(value) {
  return String(value).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
}

/** Text escaping plus the quote, for attribute values. */
function escapeAttribute(value) {
  return escapeText(value).replace(/"/g, "&quot;");
}

/** HTML whitespace semantics: collapse runs and trim. */
function normalizeText(value) {
  return String(value).replace(/\s+/g, " ").trim();
}

class MiniText {
  constructor(ownerDocument, data) {
    this.ownerDocument = ownerDocument;
    this.parentNode = null;
    this.nodeType = 3;
    this.data = String(data);
  }

  get textContent() {
    return this.data;
  }

  set textContent(value) {
    this.data = String(value);
  }
}

class MiniClassList {
  constructor(element) {
    this._element = element;
  }

  _tokens() {
    return (this._element.getAttribute("class") ?? "").split(/\s+/).filter(Boolean);
  }

  _set(tokens) {
    this._element.setAttribute("class", tokens.join(" "));
  }

  add(...names) {
    const tokens = this._tokens();
    for (const name of names) {
      if (name && !tokens.includes(name)) tokens.push(name);
    }
    this._set(tokens);
  }

  remove(...names) {
    this._set(this._tokens().filter((token) => !names.includes(token)));
  }

  contains(name) {
    return this._tokens().includes(name);
  }

  toggle(name, force) {
    const has = this.contains(name);
    const next = force === undefined ? !has : Boolean(force);
    if (next && !has) this.add(name);
    if (!next && has) this.remove(name);
    return next;
  }

  get value() {
    return this._tokens().join(" ");
  }
}

const REFLECTED_STRING_PROPERTIES = [
  "title",
  "type",
  "placeholder",
  "href",
  "name",
  "method",
  "rel",
  "target",
];

/** The attribute behind a `dataset` key: `widgetId` <-> `data-widget-id`. */
function datasetAttribute(key) {
  return `data-${String(key).replace(/[A-Z]/g, (letter) => `-${letter.toLowerCase()}`)}`;
}

/** A document fragment: appended children are flattened into its parent. */
class MiniFragment {
  constructor(ownerDocument) {
    this.ownerDocument = ownerDocument;
    this.nodeType = 11;
    this.parentNode = null;
    this.childNodes = [];
  }

  appendChild(node) {
    if (node && node.nodeType === 11) {
      for (const child of [...node.childNodes]) this.appendChild(child);
      return this;
    }
    if (node.parentNode) node.parentNode.removeChild(node);
    this.childNodes.push(node);
    node.parentNode = this;
    return node;
  }

  append(...nodes) {
    for (const node of nodes) this.appendChild(node);
  }

  removeChild(node) {
    const index = this.childNodes.indexOf(node);
    if (index >= 0) {
      this.childNodes.splice(index, 1);
      node.parentNode = null;
    }
    return node;
  }
}

class MiniElement {
  constructor(ownerDocument, tagName) {
    this.ownerDocument = ownerDocument;
    this.tagName = String(tagName).toUpperCase();
    this.localName = String(tagName).toLowerCase();
    this.nodeType = 1;
    this.parentNode = null;
    this.childNodes = [];
    this._attributes = new Map();
    this._listeners = new Map();
    this._classList = new MiniClassList(this);
    // `dataset` is a live view over the data-* attributes; `style` only needs
    // to accept assignments (the mini DOM has no layout).
    const element = this;
    this.dataset = new Proxy(
      {},
      {
        get: (_, key) => element.getAttribute(datasetAttribute(key)) ?? undefined,
        set: (_, key, value) => {
          element.setAttribute(datasetAttribute(key), String(value));
          return true;
        },
        has: (_, key) => element.hasAttribute(datasetAttribute(key)),
        deleteProperty: (_, key) => {
          element.removeAttribute(datasetAttribute(key));
          return true;
        },
      },
    );
    this.style = {
      setProperty(name, value) {
        this[name] = String(value);
      },
    };
  }

  get attributes() {
    return this._attributes;
  }

  get children() {
    return this.childNodes.filter((node) => node.nodeType === 1);
  }

  get classList() {
    return this._classList;
  }

  get id() {
    return this.getAttribute("id") ?? "";
  }

  set id(value) {
    this.setAttribute("id", value);
  }

  get className() {
    return this.getAttribute("class") ?? "";
  }

  set className(value) {
    this.setAttribute("class", value);
  }

  get hidden() {
    return this.hasAttribute("hidden");
  }

  set hidden(value) {
    if (value) this.setAttribute("hidden", "");
    else this.removeAttribute("hidden");
  }

  get open() {
    return this.hasAttribute("open");
  }

  set open(value) {
    if (value) this.setAttribute("open", "");
    else this.removeAttribute("open");
  }

  get disabled() {
    return this.hasAttribute("disabled");
  }

  set disabled(value) {
    if (value) this.setAttribute("disabled", "");
    else this.removeAttribute("disabled");
  }

  get selected() {
    return this.hasAttribute("selected");
  }

  set selected(value) {
    if (value) this.setAttribute("selected", "");
    else this.removeAttribute("selected");
  }

  get checked() {
    return this.hasAttribute("checked");
  }

  set checked(value) {
    if (value) this.setAttribute("checked", "");
    else this.removeAttribute("checked");
  }

  // `value` is the one property whose meaning depends on the element, as in a
  // browser: a textarea holds text, a select holds the selected option's value.
  get value() {
    if (this.localName === "textarea") return this.textContent;
    if (this.localName === "select") {
      const options = this.children.filter((child) => child.localName === "option");
      const selected = options.find((option) => option.selected);
      return (selected ?? options[0])?.value ?? "";
    }
    if (this.localName === "option") {
      return this.getAttribute("value") ?? this.textContent;
    }
    return this.getAttribute("value") ?? "";
  }

  set value(next) {
    if (this.localName === "textarea") {
      this.textContent = String(next);
      return;
    }
    if (this.localName === "select") {
      for (const option of this.children.filter((child) => child.localName === "option")) {
        option.selected = option.value === String(next);
      }
      return;
    }
    this.setAttribute("value", next);
  }

  get textContent() {
    return this.childNodes.map((child) => child.textContent).join("");
  }

  set textContent(value) {
    this.replaceChildren();
    const text = String(value ?? "");
    if (text !== "") this.appendChild(this.ownerDocument.createTextNode(text));
  }

  setAttribute(name, value) {
    const key = String(name);
    const previous = this._attributes.get(key);
    this._attributes.set(key, String(value));
    if (key === "id") {
      const registry = this.ownerDocument._byId;
      if (previous && registry.get(previous) === this) registry.delete(previous);
      if (String(value) !== "" && !registry.has(String(value))) registry.set(String(value), this);
    }
  }

  getAttribute(name) {
    const key = String(name);
    return this._attributes.has(key) ? this._attributes.get(key) : null;
  }

  hasAttribute(name) {
    return this._attributes.has(String(name));
  }

  removeAttribute(name) {
    const key = String(name);
    const previous = this._attributes.get(key);
    this._attributes.delete(key);
    if (key === "id" && previous && this.ownerDocument._byId.get(previous) === this) {
      this.ownerDocument._byId.delete(previous);
    }
  }

  appendChild(node) {
    if (node && node.nodeType === 11) {
      for (const child of [...node.childNodes]) this.appendChild(child);
      return this;
    }
    if (node.parentNode) node.parentNode.removeChild(node);
    this.childNodes.push(node);
    node.parentNode = this;
    return node;
  }

  append(...nodes) {
    for (const node of nodes) {
      this.appendChild(
        typeof node === "string" || typeof node === "number"
          ? this.ownerDocument.createTextNode(node)
          : node,
      );
    }
  }

  replaceChildren(...nodes) {
    for (const child of this.childNodes) child.parentNode = null;
    this.childNodes = [];
    this.append(...nodes);
  }

  removeChild(node) {
    const index = this.childNodes.indexOf(node);
    if (index >= 0) {
      this.childNodes.splice(index, 1);
      node.parentNode = null;
    }
    return node;
  }

  remove() {
    this.parentNode?.removeChild(this);
  }

  addEventListener(type, listener) {
    const key = String(type);
    const listeners = this._listeners.get(key) ?? [];
    if (!listeners.includes(listener)) listeners.push(listener);
    this._listeners.set(key, listeners);
  }

  removeEventListener(type, listener) {
    const key = String(type);
    const listeners = this._listeners.get(key) ?? [];
    this._listeners.set(
      key,
      listeners.filter((entry) => entry !== listener),
    );
  }

  dispatchEvent(event) {
    const dispatched = {
      target: this,
      currentTarget: this,
      defaultPrevented: false,
      preventDefault() {
        this.defaultPrevented = true;
      },
      ...event,
    };
    for (const listener of [...(this._listeners.get(String(dispatched.type)) ?? [])]) {
      listener.call(this, dispatched);
    }
    return !dispatched.defaultPrevented;
  }

  click() {
    return this.dispatchEvent({ type: "click" });
  }

  // The dialog surface the widgets use; a dialog is "open" while the
  // attribute is present, like the browser's modal state for our purposes.
  showModal() {
    this.setAttribute("open", "");
  }

  close() {
    this.removeAttribute("open");
  }

  focus() {
    this.ownerDocument.activeElement = this;
  }
}

for (const name of REFLECTED_STRING_PROPERTIES) {
  Object.defineProperty(MiniElement.prototype, name, {
    configurable: true,
    get() {
      return this.getAttribute(name) ?? "";
    },
    set(value) {
      this.setAttribute(name, value);
    },
  });
}

/**
 * Creates a document: element/text factories, `body`, and id lookup. Id
 * lookup returns the first element that ever set the id (creation order
 * stands in for document order).
 */
export function createDocument() {
  const byId = new Map();
  const documentListeners = new Map();
  const document = {
    _byId: byId,
    activeElement: null,
    createElement(tagName) {
      return new MiniElement(document, tagName);
    },
    createElementNS(namespace, tagName) {
      const element = new MiniElement(document, tagName);
      element.namespaceURI = namespace;
      return element;
    },
    createTextNode(data) {
      return new MiniText(document, data);
    },
    createDocumentFragment() {
      return new MiniFragment(document);
    },
    getElementById(id) {
      return byId.get(String(id)) ?? null;
    },
    addEventListener(type, listener) {
      const key = String(type);
      const listeners = documentListeners.get(key) ?? [];
      if (!listeners.includes(listener)) listeners.push(listener);
      documentListeners.set(key, listeners);
    },
    removeEventListener(type, listener) {
      const key = String(type);
      documentListeners.set(
        key,
        (documentListeners.get(key) ?? []).filter((entry) => entry !== listener),
      );
    },
    dispatchEvent(event) {
      for (const listener of [...(documentListeners.get(String(event.type)) ?? [])]) {
        listener.call(document, event);
      }
      return true;
    },
  };
  document.body = document.createElement("body");
  return document;
}

/**
 * The serialized children of `parent`, one node per block:
 *
 * - `<tag attr="value">` with children indented two spaces, then `</tag>`;
 * - an element whose only content is text stays on one line;
 * - an element with no content is `<tag attr="value"></tag>`;
 * - text runs are collapsed with HTML whitespace semantics and skipped when
 *   they become empty; consecutive text nodes are merged;
 * - attributes keep insertion order, and `&`, `<`, `>` (plus `"` inside
 *   attributes) are escaped.
 *
 * Two DOMs serialize equal exactly when they have the same elements,
 * attributes (same order), text and nesting.
 */
export function serializeChildren(parent) {
  const entries = [];
  for (const child of parent.childNodes) {
    if (child.nodeType === 3) {
      const text = normalizeText(child.data);
      if (!text) continue;
      const last = entries[entries.length - 1];
      if (last?.kind === "text") {
        last.text = normalizeText(`${last.text} ${text}`);
      } else {
        entries.push({ kind: "text", text });
      }
    } else {
      entries.push({ kind: "element", node: child });
    }
  }
  return entries.flatMap((entry) => renderEntry(entry, 0)).join("\n");
}

/** Serializes one node (element or text) with the same rules. */
export function serialize(node) {
  const holder = { childNodes: [node] };
  return serializeChildren(holder);
}

function renderEntry(entry, depth) {
  const indent = "  ".repeat(depth);
  if (entry.kind === "text") return [`${indent}${escapeText(entry.text)}`];
  const node = entry.node;
  const attributes = [...node._attributes]
    .map(([name, value]) => ` ${name}="${escapeAttribute(value)}"`)
    .join("");
  const open = `<${node.localName}${attributes}>`;
  const close = `</${node.localName}>`;
  const children = [];
  for (const child of node.childNodes) {
    if (child.nodeType === 3) {
      const text = normalizeText(child.data);
      if (!text) continue;
      const last = children[children.length - 1];
      if (last?.kind === "text") last.text = normalizeText(`${last.text} ${text}`);
      else children.push({ kind: "text", text });
    } else {
      children.push({ kind: "element", node: child });
    }
  }
  if (children.length === 0) return [`${indent}${open}${close}`];
  if (children.every((child) => child.kind === "text")) {
    const text = children.map((child) => child.text).join(" ");
    return [`${indent}${open}${escapeText(text)}${close}`];
  }
  const lines = [`${indent}${open}`];
  for (const child of children) lines.push(...renderEntry(child, depth + 1));
  lines.push(`${indent}${close}`);
  return lines;
}
