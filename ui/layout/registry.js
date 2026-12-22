// Client view of the generated widget registry (ui/registry.json): the closed
// widgetId -> manifest map the layout validator and the grid read.

let cached = null;

/** Installs a registry (tests, or a caller that already fetched it). */
export function setRegistry(registry) {
  cached = registry ?? null;
  return cached;
}

/** The registry loaded so far, or null. */
export function getRegistry() {
  return cached;
}

/** One widget manifest, from a registry document or a bare widget map. */
export function manifestFor(registry, widgetId) {
  if (!registry || !widgetId) return null;
  const widgets = registry.widgets ?? registry;
  return widgets?.[widgetId] ?? null;
}

/** Fetches and caches `ui/registry.json`; the caller decides how to fail. */
export async function loadRegistry(url = "./registry.json", fetchImpl = globalThis.fetch) {
  if (cached) return cached;
  const response = await fetchImpl(url);
  if (!response?.ok) throw new Error(`HTTP ${response?.status ?? "?"} loading ${url}`);
  cached = await response.json();
  return cached;
}

/** Forgets the cached registry (a profile switch never needs this; tests do). */
export function clearRegistryCache() {
  cached = null;
}
