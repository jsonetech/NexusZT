// Data formatting shared by the Seal views (DESIGN.md §22): the abbreviated
// fingerprint and the local date/time. Small on purpose - it is the one source
// of truth for the two rules, so the legacy seal form and the S3 Registrar
// cannot drift apart.

/** 4 first … 4 last (§22): the abbreviated fingerprint, never cut at the end of the full value. */
export function abbreviateHash(hash) {
  const value = String(hash ?? "");
  return value.length > 8 ? `${value.slice(0, 4)}…${value.slice(-4)}` : value;
}

/** The full fingerprint in groups of 4 (§22), for the detail view. */
export function groupHash(hash) {
  const value = String(hash ?? "").replace(/\s+/g, "");
  if (!value) return "";
  return value.match(/.{1,4}/g)?.join(" ") ?? value;
}

/** The local date and time of a seal (§14): no relative time without the absolute. */
export function formatSealTime(ts, locales) {
  const date = ts ? new Date(ts) : new Date();
  if (Number.isNaN(date.getTime())) return String(ts ?? "");
  return new Intl.DateTimeFormat(locales, { dateStyle: "medium", timeStyle: "short" }).format(date);
}

/** The local time zone of the browser, for a date or time field's help line (§11.2). */
export function localTimeZone() {
  try {
    return Intl.DateTimeFormat().resolvedOptions().timeZone || "UTC";
  } catch {
    return "UTC";
  }
}
