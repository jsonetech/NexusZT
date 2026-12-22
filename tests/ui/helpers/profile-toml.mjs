// Reads the shipped industry profiles (config/profiles/*.toml) for the UI
// tests. The gateway owns the real TOML parser (crates/nexus-gateway/src/
// profile); this helper only extracts the sections the wizard and home tests
// compare against, and fails loudly when one of them is missing.

import { readFileSync } from "node:fs";

/** Bracket depth of a TOML fragment, ignoring brackets inside strings. */
function bracketDepth(text) {
  let depth = 0;
  let quote = null;
  for (const char of text) {
    if (quote) {
      if (char === quote) quote = null;
    } else if (char === '"' || char === "'") {
      quote = char;
    } else if (char === "[") {
      depth += 1;
    } else if (char === "]") {
      depth -= 1;
    }
  }
  return depth;
}

/** Splits a TOML array body on the commas that are not nested. */
function splitItems(text) {
  const items = [];
  let current = "";
  let depth = 0;
  let quote = null;
  for (const char of text) {
    if (quote) {
      current += char;
      if (char === quote) quote = null;
      continue;
    }
    if (char === '"' || char === "'") {
      quote = char;
      current += char;
      continue;
    }
    if (char === "{" || char === "[") depth += 1;
    if (char === "}" || char === "]") depth -= 1;
    if (char === "," && depth === 0) {
      items.push(current);
      current = "";
      continue;
    }
    current += char;
  }
  if (current.trim()) items.push(current);
  return items.map((item) => item.trim()).filter(Boolean);
}

/** The raw items of `key = [...]` inside `[section]` of a TOML document. */
export function tomlArray(text, section, key) {
  let inSection = false;
  let body = null;
  let depth = 0;
  for (const raw of text.split("\n")) {
    const line = raw.trim();
    if (!line || line.startsWith("#")) continue;
    if (body === null) {
      const header = /^\[([^[\]]+)\]$/.exec(line);
      if (header) {
        inSection = header[1] === section;
        continue;
      }
      if (!inSection) continue;
      const match = new RegExp(`^${key}\\s*=\\s*\\[(.*)$`).exec(line);
      if (!match) continue;
      body = match[1];
      depth = 1 + bracketDepth(match[1]);
    } else {
      body += ` ${line}`;
      depth += bracketDepth(line);
    }
    if (body !== null && depth <= 0) break;
  }
  if (body === null) throw new Error(`${key} not found in [${section}]`);
  return splitItems(body.replace(/\]\s*$/, ""));
}

/** A quoted TOML string list, unquoted. */
function stringList(text, section, key) {
  return tomlArray(text, section, key).map((item) => item.replace(/^"|"$/g, ""));
}

/**
 * The shipped profile `id`, normalized to LF, as the UI reads it:
 * `{ id, name, version, questions, vocabulary, capabilities, home }` where
 * `home` entries keep the gateway's serialized shape (a widget id, or
 * `{ widget, schema_id }` for a schema-bound entry).
 */
export function readProfile(id) {
  const text = readFileSync(
    new URL(`../../../config/profiles/${id}.toml`, import.meta.url),
    "utf8",
  ).replace(/\r\n/g, "\n");
  const scalar = (key) =>
    new RegExp(`^${key}\\s*=\\s*"?([^"\\n]+?)"?\\s*$`, "m").exec(text)?.[1]?.trim() ?? null;

  const questions = [];
  for (const block of text.split("[[questions]]").slice(1)) {
    const body = block.split(/\n\[/)[0];
    questions.push({
      id: /^id\s*=\s*"([^"]+)"/m.exec(body)?.[1] ?? null,
      text: /^text\s*=\s*"([^"]+)"/m.exec(body)?.[1] ?? null,
      choices: (/^choices\s*=\s*\[([^\]]*)\]/m.exec(body)?.[1] ?? "")
        .split(",")
        .map((choice) => choice.trim().replace(/^"|"$/g, ""))
        .filter(Boolean),
    });
  }

  const vocabulary = {};
  const vocabularyBody = /\[vocabulary\]([\s\S]*?)(?=\n\[)/.exec(text)?.[1] ?? "";
  for (const line of vocabularyBody.split("\n")) {
    const match = /^\s*"?([A-Za-z0-9_.]+)"?\s*=\s*"([^"]*)"/.exec(line);
    if (match) vocabulary[match[1]] = match[2];
  }

  const home = tomlArray(text, "ui", "home")
    .map((item) => {
      const widget = /widget\s*=\s*"([^"]+)"/.exec(item)?.[1] ?? /^"([^"]+)"$/.exec(item)?.[1];
      const schemaId = /schema_id\s*=\s*"([^"]+)"/.exec(item)?.[1] ?? null;
      if (!widget) return null;
      return schemaId ? { widget, schema_id: schemaId } : widget;
    })
    .filter(Boolean);

  return {
    id,
    name: scalar("name") ?? id,
    version: Number(scalar("version") ?? 0),
    questions,
    vocabulary,
    capabilities: stringList(text, "capabilities", "items"),
    home,
  };
}
