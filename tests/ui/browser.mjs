// Stand-ins for the few browser globals that ui/api.js and ui/wasm_bridge.js touch.
// They are installed per test, because both modules read the globals when a function runs.

export function memoryStorage() {
  const items = new Map();
  return {
    getItem: (key) => (items.has(key) ? items.get(key) : null),
    setItem: (key, value) => void items.set(key, String(value)),
    removeItem: (key) => void items.delete(key),
    clear: () => items.clear(),
    key: (index) => [...items.keys()][index] ?? null,
    get length() {
      return items.size;
    },
  };
}

function define(name, value) {
  // defineProperty, not assignment: newer Node versions ship `localStorage` as a getter.
  Object.defineProperty(globalThis, name, { value, configurable: true, writable: true });
}

/** A fresh browser: empty storage, a page at `href`, and `fetch` answered by `respond`. */
export function installBrowser({ href = "http://127.0.0.1:3002/ui/", respond } = {}) {
  const url = new URL(href);
  const calls = [];
  define("window", {
    location: { protocol: url.protocol, pathname: url.pathname, origin: url.origin },
  });
  define("localStorage", memoryStorage());
  define("sessionStorage", memoryStorage());
  define("fetch", async (target, init = {}) => {
    calls.push({ url: String(target), init });
    if (!respond) throw new Error(`unexpected fetch of ${target}`);
    return respond(String(target), init);
  });
  return { calls };
}

/** What `fetch` resolves to, as far as ui/api.js looks at it. */
export function reply(status, body, extra = {}) {
  const text = typeof body === "string" ? body : JSON.stringify(body);
  return {
    ok: status >= 200 && status < 300,
    status,
    text: async () => text,
    ...extra,
  };
}
