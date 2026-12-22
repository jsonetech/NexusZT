import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

// Shared helpers for the DESIGN.md gates (tests/ui/design-*.test.mjs). Every gate runs in
// REPORT mode for now: it collects violations and prints them as test diagnostics without
// failing. See the comment at the top of each test file for how to flip it to enforcing.

export const ROOT = fileURLToPath(new URL("../../../", import.meta.url));
export const UI = join(ROOT, "ui");
export const DESIGN = join(UI, "design");

function walk(dir, prefix, accept, out) {
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const rel = prefix ? `${prefix}/${entry.name}` : entry.name;
    if (entry.isDirectory()) walk(join(dir, entry.name), rel, accept, out);
    else if (accept(rel)) out.push(rel);
  }
  return out;
}

/** Files under ui/design/, relative to it, with forward slashes. */
export function designFiles(ext = ".css") {
  return walk(DESIGN, "", (rel) => !ext || rel.endsWith(ext), []).sort();
}

/** Files under ui/, relative to it, with forward slashes. */
export function uiFiles(ext) {
  return walk(UI, "", (rel) => !ext || rel.endsWith(ext), []).sort();
}

export function readDesign(rel) {
  return readFileSync(join(DESIGN, rel), "utf8");
}

export function stripComments(css) {
  return css.replace(/\/\*[\s\S]*?\*\//g, "");
}

// WCAG relative luminance and contrast ratio, exactly as §19.1 defines them.
export const luminance = (hex) => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255)
  .map((c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4))
  .reduce((sum, c, i) => sum + c * [0.2126, 0.7152, 0.0722][i], 0);

export const contrastRatio = (a, b) => {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (hi + 0.05) / (lo + 0.05);
};

/** Lines without their terminator, so CRLF checkouts and LF files behave the same. */
export function lines(source) {
  return source.split(/\r?\n/);
}

/**
 * REPORT mode: a violation is a diagnostic, never a failure. To enforce, delete this helper and
 * assert deepEqual(violations, []) at the call site.
 */
export function report(t, label, violations) {
  t.diagnostic(`${label}: ${violations.length} violation(s)${violations.length ? " - REPORT mode, not failing" : ""}`);
  for (const violation of violations) t.diagnostic(`  ${violation}`);
  return violations.length;
}
