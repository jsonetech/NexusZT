#!/usr/bin/env node
// Builds ui/registry.json from ui/widgets/*/manifest.json.
//
// The registry is the closed widgetId -> manifest map of blueprint UI §2.3:
// every widget belongs to exactly one capability of the closed enum, every
// capability has at least one widget or is closed by version, and the file is
// consumed by the gateway (include_str!) and by the UI.
//
// The output is deterministic: widgets sorted by id, object keys sorted,
// two-space JSON and a trailing newline. `--check` regenerates in memory and
// fails on a difference instead of writing the file (same contract as
// scripts/docs/render-diagrams.sh --check).
//
// Node builtins only.

import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..", "..");

/** Directory holding one subdirectory per widget. */
export const WIDGETS_DIR = path.join(ROOT, "ui", "widgets");
/** The generated document. */
export const REGISTRY_FILE = path.join(ROOT, "ui", "registry.json");

// The authoritative capability enum is the Rust `Capability` in
// crates/nexus-gateway/src/profile/schema.rs. This list mirrors it, and a
// gateway test asserts that the widgets plus closedByVersion cover the enum
// exactly (so a drift on either side fails).
export const CAPABILITIES = [
  "attestation.seal",
  "attestation.history",
  "bundle.export",
  "bundle.verify",
  "offline.capture",
  "device.enroll",
  "admin.users",
  "admin.profile",
  "audit.export",
  "verify.portal",
  "ui.meta",
];

// Capabilities the v1 catalog deliberately has no widget for (blueprint UI §3
// marks them v2). They are recorded as closed by version, never given a widget.
export const CLOSED_BY_VERSION = {
  "device.enroll": "v2: device keys and enrollment are outside the v1 catalog",
  "verify.portal": "v2: v1 verifies with the bundle.verify widgets and kiosk mode",
};

// data.source ids (blueprint UI §4.1).
export const DATA_SOURCES = [
  "receipts.list",
  "receipts.get",
  "receipts.stats",
  "verify.bundle",
  "anchor.status",
  "offline.queue",
  "profile.active",
  "profile.catalog",
  "users.list",
  "tenant.keys",
];

// Declarative actions a widget may invoke (blueprint UI §4.3).
export const ACTIONS = [
  "receipt.open",
  "receipt.seal",
  "bundle.export",
  "bundle.verify",
  "layout.edit",
  "profile.change",
];

// The mandatory render states (blueprint UI §2.4).
export const REQUIRED_STATES = ["empty", "loading", "error", "data"];

// Manifest roles (the shell's role names).
const ROLES = ["Owner", "Operator", "Verifier", "Auditor"];
// Catalog categories (blueprint UI §3).
const CATEGORIES = ["action", "data", "state", "admin", "nav", "info"];
// data[].refresh values (blueprint UI §4.2).
const REFRESH = ["on-mount", "on-action", "interval"];
// The layout grid is 12 logical columns (blueprint UI §2.2).
const GRID_COLUMNS = 12;

// Widget manifest fields (blueprint UI §2.3 example, plus the optional
// `piiFields` of §7 and `composite` of §3). Anything else is rejected.
const REQUIRED_FIELDS = [
  "id",
  "capability",
  "titleKey",
  "category",
  "defaultSize",
  "minSize",
  "roles",
  "data",
  "actions",
  "configSchema",
  "states",
  "telemetry",
];
const OPTIONAL_FIELDS = ["piiFields", "composite"];

const isPlainObject = (value) =>
  value !== null && typeof value === "object" && !Array.isArray(value);

const relative = (file) => path.relative(ROOT, file).split(path.sep).join("/");

// Every JSON object key is a string; sorting by UTF-16 code units (the default
// Array#sort) keeps the output identical across machines and locales.
const sortKeys = (value) => {
  if (Array.isArray(value)) return value.map(sortKeys);
  if (isPlainObject(value)) {
    return Object.fromEntries(
      Object.keys(value)
        .sort()
        .map((key) => [key, sortKeys(value[key])]),
    );
  }
  return value;
};

// The generated text is always LF, but a Windows checkout may hand the file
// CRLF (core.autocrlf), so line endings are normalized before comparing.
const normalizeEol = (text) => text.replace(/\r\n/g, "\n");

function validateSize(value, name, at) {
  if (!isPlainObject(value)) {
    at(`${name} must be an object {w, h}`);
    return null;
  }
  for (const key of Object.keys(value)) {
    if (key !== "w" && key !== "h") at(`${name} has unknown field ${JSON.stringify(key)}`);
  }
  for (const key of ["w", "h"]) {
    if (!Number.isInteger(value[key]) || value[key] < 1) {
      at(`${name}.${key} must be a positive integer`);
    }
  }
  if (Number.isInteger(value.w) && value.w > GRID_COLUMNS) {
    at(`${name}.w (${value.w}) exceeds the ${GRID_COLUMNS}-column grid`);
  }
  return value;
}

// The configSchema subset of blueprint UI §5: type, properties, required,
// enum, minimum, maximum, additionalProperties (plus items inside arrays).
function validateConfigProperty(property, name, at) {
  if (!isPlainObject(property)) {
    at(`configSchema.${name} must be an object`);
    return;
  }
  for (const key of Object.keys(property)) {
    if (!["type", "enum", "minimum", "maximum", "items"].includes(key)) {
      at(`configSchema.${name} has unknown field ${JSON.stringify(key)}`);
    }
  }
  const types = ["string", "integer", "boolean", "array"];
  if (!types.includes(property.type)) {
    at(`configSchema.${name}.type must be one of ${types.join(", ")}`);
  }
  if (property.enum !== undefined) {
    if (!Array.isArray(property.enum) || property.enum.length === 0) {
      at(`configSchema.${name}.enum must be a non-empty array`);
    }
  }
  for (const bound of ["minimum", "maximum"]) {
    if (property[bound] !== undefined && typeof property[bound] !== "number") {
      at(`configSchema.${name}.${bound} must be a number`);
    }
  }
  if (property.type === "array") {
    if (property.items === undefined) at(`configSchema.${name}.items is required for an array`);
    else validateConfigProperty(property.items, `${name}.items`, at);
  }
}

function validateConfigSchema(schema, at) {
  if (!isPlainObject(schema)) {
    at("configSchema must be an object");
    return;
  }
  for (const key of Object.keys(schema)) {
    if (!["type", "properties", "required", "additionalProperties"].includes(key)) {
      at(`configSchema has unknown field ${JSON.stringify(key)}`);
    }
  }
  if (schema.type !== "object") at('configSchema.type must be "object"');
  if (schema.additionalProperties !== false) at("configSchema.additionalProperties must be false");
  if (!isPlainObject(schema.properties)) {
    at("configSchema.properties must be an object");
    return;
  }
  for (const [name, property] of Object.entries(schema.properties)) {
    validateConfigProperty(property, `properties.${name}`, at);
  }
  if (schema.required !== undefined) {
    if (!Array.isArray(schema.required)) at("configSchema.required must be an array");
    else {
      for (const name of schema.required) {
        if (!(name in schema.properties)) {
          at(`configSchema.required names ${JSON.stringify(name)}, which is not a property`);
        }
      }
    }
  }
}

function validateManifest(directory, manifest, file, errors) {
  const at = (message) => errors.push(`${relative(file)}: ${message}`);

  if (!isPlainObject(manifest)) {
    at("the manifest must be a JSON object");
    return;
  }
  for (const key of Object.keys(manifest)) {
    if (!REQUIRED_FIELDS.includes(key) && !OPTIONAL_FIELDS.includes(key)) {
      at(`unknown field ${JSON.stringify(key)}`);
    }
  }
  for (const key of REQUIRED_FIELDS) {
    if (!(key in manifest)) at(`missing required field ${JSON.stringify(key)}`);
  }

  if (typeof manifest.id !== "string" || !/^[a-z][a-z0-9]*(\.[a-z][a-z0-9]*)+$/.test(manifest.id)) {
    at(`id must be dot-separated lowercase segments, got ${JSON.stringify(manifest.id)}`);
  } else if (manifest.id !== directory) {
    at(`id ${JSON.stringify(manifest.id)} does not match its directory ${JSON.stringify(directory)}`);
  }

  if (typeof manifest.capability !== "string" || !manifest.capability) {
    at("capability must be a non-empty string");
  } else if (!CAPABILITIES.includes(manifest.capability)) {
    at(`capability ${JSON.stringify(manifest.capability)} is not in the capability enum`);
  } else if (manifest.capability in CLOSED_BY_VERSION) {
    at(`capability ${JSON.stringify(manifest.capability)} is closed by version and has no v1 widget`);
  }

  if (typeof manifest.titleKey !== "string" || !/^[a-z][a-z0-9_]*(\.[a-z][a-z0-9_]*)+$/.test(manifest.titleKey)) {
    at(`titleKey must be a generic dotted key, got ${JSON.stringify(manifest.titleKey)}`);
  }

  if (!CATEGORIES.includes(manifest.category)) {
    at(`category must be one of ${CATEGORIES.join(", ")}, got ${JSON.stringify(manifest.category)}`);
  }

  const defaultSize = validateSize(manifest.defaultSize, "defaultSize", at);
  const minSize = validateSize(manifest.minSize, "minSize", at);
  if (defaultSize && minSize && Number.isInteger(minSize.w) && Number.isInteger(defaultSize.w)) {
    if (minSize.w > defaultSize.w) at("minSize.w exceeds defaultSize.w");
    if (minSize.h > defaultSize.h) at("minSize.h exceeds defaultSize.h");
  }

  if (!Array.isArray(manifest.roles) || manifest.roles.length === 0) {
    at("roles must be a non-empty array");
  } else {
    if (new Set(manifest.roles).size !== manifest.roles.length) at("roles has duplicates");
    for (const role of manifest.roles) {
      if (!ROLES.includes(role)) at(`role ${JSON.stringify(role)} is not one of ${ROLES.join(", ")}`);
    }
  }

  if (!Array.isArray(manifest.data)) {
    at("data must be an array (possibly empty)");
  } else {
    manifest.data.forEach((entry, index) => {
      const where = `data[${index}]`;
      if (!isPlainObject(entry)) {
        at(`${where} must be an object`);
        return;
      }
      for (const key of Object.keys(entry)) {
        if (!["source", "params", "refresh"].includes(key)) at(`${where} has unknown field ${JSON.stringify(key)}`);
      }
      if (!DATA_SOURCES.includes(entry.source)) {
        at(`${where}.source ${JSON.stringify(entry.source)} is not a known data source`);
      }
      if (entry.params !== undefined && !isPlainObject(entry.params)) at(`${where}.params must be an object`);
      if (entry.refresh !== undefined && !REFRESH.includes(entry.refresh)) {
        at(`${where}.refresh must be one of ${REFRESH.join(", ")}`);
      }
    });
  }

  if (!Array.isArray(manifest.actions)) {
    at("actions must be an array (possibly empty)");
  } else {
    if (new Set(manifest.actions).size !== manifest.actions.length) at("actions has duplicates");
    for (const action of manifest.actions) {
      if (!ACTIONS.includes(action)) at(`action ${JSON.stringify(action)} is not a known action`);
    }
  }

  validateConfigSchema(manifest.configSchema, at);

  if (!Array.isArray(manifest.states)) {
    at("states must be an array");
  } else {
    if (new Set(manifest.states).size !== manifest.states.length) at("states has duplicates");
    for (const state of manifest.states) {
      if (!REQUIRED_STATES.includes(state)) at(`state ${JSON.stringify(state)} is not one of ${REQUIRED_STATES.join(", ")}`);
    }
    for (const state of REQUIRED_STATES) {
      if (!manifest.states.includes(state)) at(`missing required state ${JSON.stringify(state)}`);
    }
  }

  if (!Array.isArray(manifest.telemetry) || manifest.telemetry.length === 0) {
    at("telemetry must be a non-empty array");
  } else if (!manifest.telemetry.every((event) => typeof event === "string" && event)) {
    at("telemetry entries must be non-empty strings");
  }

  if (manifest.piiFields !== undefined) {
    if (!Array.isArray(manifest.piiFields) || !manifest.piiFields.every((field) => typeof field === "string" && field)) {
      at("piiFields must be an array of non-empty strings");
    } else if (new Set(manifest.piiFields).size !== manifest.piiFields.length) {
      at("piiFields has duplicates");
    }
  }
  if (manifest.composite !== undefined && typeof manifest.composite !== "boolean") {
    at("composite must be a boolean");
  }
}

/**
 * Reads and validates every widget manifest and builds the registry document.
 * Throws one error whose message lists every violation found.
 */
export function buildRegistry() {
  const errors = [];
  const directories = readdirSync(WIDGETS_DIR, { withFileTypes: true })
    .filter((entry) => entry.isDirectory())
    .map((entry) => entry.name)
    .sort();
  if (directories.length === 0) errors.push("ui/widgets: no widget directories");

  const manifests = new Map();
  for (const directory of directories) {
    const file = path.join(WIDGETS_DIR, directory, "manifest.json");
    let text;
    try {
      text = readFileSync(file, "utf8");
    } catch {
      errors.push(`${relative(file)}: missing manifest.json`);
      continue;
    }
    let manifest;
    try {
      manifest = JSON.parse(text);
    } catch (error) {
      errors.push(`${relative(file)}: invalid JSON (${error.message})`);
      continue;
    }
    validateManifest(directory, manifest, file, errors);
    if (isPlainObject(manifest) && typeof manifest.id === "string") {
      if (manifests.has(manifest.id)) {
        errors.push(`${relative(file)}: duplicate widget id ${JSON.stringify(manifest.id)}`);
      } else {
        manifests.set(manifest.id, manifest);
      }
    }
  }

  // §2.3: each capability has at least one widget, unless it is closed by
  // version (the v2 capabilities with no v1 widget).
  for (const capability of CAPABILITIES) {
    const covered = [...manifests.values()].some((manifest) => manifest.capability === capability);
    const closed = capability in CLOSED_BY_VERSION;
    if (covered === closed) {
      errors.push(
        `capability ${JSON.stringify(capability)}: ` +
          (covered
            ? "has a v1 widget but is listed as closed by version"
            : "has no widget and is not closed by version"),
      );
    }
  }

  if (errors.length > 0) {
    const error = new Error(`${errors.length} registry violation(s)`);
    error.errors = errors;
    throw error;
  }

  const ids = [...manifests.keys()].sort();
  const widgets = Object.fromEntries(ids.map((id) => [id, manifests.get(id)]));
  const closedByVersion = Object.fromEntries(
    Object.entries(CLOSED_BY_VERSION).sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0)),
  );
  const document = {
    _comment:
      "Generated by scripts/ui/build-registry.mjs from ui/widgets/*/manifest.json. " +
      "Do not edit by hand: run `node scripts/ui/build-registry.mjs` instead.",
    closedByVersion,
    widgets,
  };
  return {
    document,
    ids,
    json: `${JSON.stringify(sortKeys(document), null, 2)}\n`,
  };
}

// What changed, from the parsed documents: a line locator alone is unreadable
// when one widget is added and every later line shifts.
function diffSummary(actualText, expectedText) {
  const summary = [];
  const actual = JSON.parse(actualText);
  const expected = JSON.parse(expectedText);
  const actualWidgets = actual.widgets ?? {};
  const expectedWidgets = expected.widgets ?? {};
  const added = Object.keys(expectedWidgets).filter((id) => !(id in actualWidgets));
  const removed = Object.keys(actualWidgets).filter((id) => !(id in expectedWidgets));
  const changed = Object.keys(expectedWidgets).filter(
    (id) => id in actualWidgets && JSON.stringify(actualWidgets[id]) !== JSON.stringify(expectedWidgets[id]),
  );
  if (added.length) summary.push(`widgets missing from the file: ${added.join(", ")}`);
  if (removed.length) summary.push(`widgets only in the file: ${removed.join(", ")}`);
  if (changed.length) summary.push(`widgets with a different manifest: ${changed.join(", ")}`);
  for (const key of Object.keys(expected)) {
    if (key !== "widgets" && JSON.stringify(actual[key]) !== JSON.stringify(expected[key])) {
      summary.push(`different ${key}`);
    }
  }
  const actualLines = actualText.split("\n");
  const expectedLines = expectedText.split("\n");
  const index = [...Array(Math.max(actualLines.length, expectedLines.length)).keys()].find(
    (i) => actualLines[i] !== expectedLines[i],
  );
  if (index !== undefined) {
    summary.push(
      `first difference at line ${index + 1}:\n` +
        `- ${actualLines[index] ?? "<end of file>"}\n` +
        `+ ${expectedLines[index] ?? "<end of file>"}`,
    );
  }
  return summary.join("\n");
}

function main(argv) {
  const check = argv.includes("--check");
  let built;
  try {
    built = buildRegistry();
  } catch (error) {
    for (const line of error.errors ?? [String(error)]) console.error(`build-registry: ${line}`);
    process.exitCode = 1;
    return;
  }

  if (!check) {
    writeFileSync(REGISTRY_FILE, built.json);
    console.log(`ui/registry.json written from ${built.ids.length} widgets`);
    return;
  }

  let current;
  try {
    current = readFileSync(REGISTRY_FILE, "utf8");
  } catch {
    console.error("build-registry --check: ui/registry.json is missing; run `node scripts/ui/build-registry.mjs`");
    process.exitCode = 1;
    return;
  }
  if (current === built.json) {
    console.log(`ui/registry.json is up to date (${built.ids.length} widgets)`);
    return;
  }
  if (normalizeEol(current) === built.json) {
    console.log(`ui/registry.json is up to date (${built.ids.length} widgets; CRLF checkout)`);
    return;
  }
  console.error("build-registry --check: ui/registry.json is stale; run `node scripts/ui/build-registry.mjs`");
  console.error(diffSummary(normalizeEol(current), built.json));
  process.exitCode = 1;
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main(process.argv.slice(2));
}
