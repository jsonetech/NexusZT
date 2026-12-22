// NexusZT icon set (DESIGN.md §8): a 24 grid, stroke 1.75, round caps and joins,
// currentColor, no fill. Each entry is the path data of one icon; the shapes are
// the ones drawn in DESIGN.md §27.5, plus the four shapes the dashboard chrome
// needs and the documented minimum does not cover (home, chat, network, grip,
// resize). The stroke properties live in `.nx-icon` (ui/styles.css).
//
// Icons are built as real SVG nodes with createElementNS and attributes only:
// there is no HTML string anywhere, so a name can never become markup. The
// documented sprite (<use href="icons.svg#name">) is replaced by the path data
// below: one source of truth, no second asset to serve, and the icon is an
// inspectable node instead of an external reference.

const NS = "http://www.w3.org/2000/svg";

/** The path data of every icon, by name. */
export const ICONS = Object.freeze({
  // The documented minimum (DESIGN.md §8).
  today: Object.freeze(["M5 5h14v15H5zM5 10h14M8 3v4M16 3v4"]),
  record: Object.freeze(["M12 5v14M5 12h14"]),
  history: Object.freeze(["M4 12a8 8 0 1 0 2.5-5.8M4 4v4h4M12 8v4l3 2"]),
  verify: Object.freeze(["M4 12a8 8 0 1 0 16 0a8 8 0 1 0-16 0M8.5 12.5l2.5 2.5l4.5-5"]),
  export: Object.freeze(["M12 15V4M8 8l4-4l4 4M5 14v6h14v-6"]),
  integrations: Object.freeze(["M9 8l-5 4l5 4M15 8l5 4l-5 4"]),
  admin: Object.freeze(["M4 7h10M18 7h2M4 17h4M12 17h8M14 4v6M8 14v6"]),
  search: Object.freeze(["M4 11a7 7 0 1 0 14 0a7 7 0 1 0-14 0M16 16l4 4"]),
  notify: Object.freeze(["M6 17V11a6 6 0 0 1 12 0v6M4 17h16M10 20h4"]),
  user: Object.freeze(["M8 8a4 4 0 1 0 8 0a4 4 0 1 0-8 0M5 20a7 7 0 0 1 14 0"]),
  offline: Object.freeze(["M4 4l16 16M8 16a6 6 0 0 1 8 0M5 12a10 10 0 0 1 4-2.4M13 9a10 10 0 0 1 6 3M12 20h.01"]),
  sync: Object.freeze(["M5 9a7 7 0 0 1 12-2l2 2M19 4v5h-5M19 15a7 7 0 0 1-12 2l-2-2M5 20v-5h5"]),
  anchor: Object.freeze(["M10 5a2 2 0 1 0 4 0a2 2 0 1 0-4 0M12 7v14M5 13a7 8 0 0 0 14 0M8 11h8"]),
  key: Object.freeze(["M4 15a4 4 0 1 0 8 0a4 4 0 1 0-8 0M11 12l8-8M16 7l3 3"]),
  correct: Object.freeze(["M5 19l1-4L16 5l3 3L9 18zM14 7l3 3"]),
  share: Object.freeze(["M10 14l4-4M9 11l-3 3a3 3 0 0 0 4 4l3-3M15 13l3-3a3 3 0 0 0-4-4l-3 3"]),
  print: Object.freeze(["M7 8V4h10v4M7 17H4V8h16v9h-3M7 14h10v6H7z"]),
  filter: Object.freeze(["M4 6h16M7 12h10M10 18h4"]),
  add: Object.freeze(["M12 6v12M6 12h12"]),
  close: Object.freeze(["M6 6l12 12M18 6L6 18"]),
  chevron: Object.freeze(["M9 6l6 6l-6 6"]),
  lock: Object.freeze(["M6 11h12v9H6zM9 11V8a3 3 0 0 1 6 0v3"]),
  device: Object.freeze(["M7 3h10v18H7zM11 18h2"]),
  file: Object.freeze(["M6 3h8l4 4v14H6zM14 3v4h4"]),
  custody: Object.freeze(["M4 9h13l-3-3M20 15H7l3 3"]),
  alert: Object.freeze(["M12 4l9 16H3zM12 10v4M12 17h.01"]),
  // Needed by the chrome: the seal head is not a navigation, chat or network
  // shape, and the grid card has a drag handle and a resize corner.
  home: Object.freeze(["M4 11l8-7l8 7M6 10v10h12V10M10 20v-6h4v6"]),
  chat: Object.freeze(["M4 5h16v11H8l-4 4z"]),
  network: Object.freeze([
    "M3 12a9 9 0 1 0 18 0a9 9 0 1 0-18 0M3 12h18",
    "M12 3c3.5 3.5 3.5 14.5 0 18M12 3c-3.5 3.5-3.5 14.5 0 18",
  ]),
  grip: Object.freeze(["M9 6h.01M15 6h.01M9 12h.01M15 12h.01M9 18h.01M15 18h.01"]),
  resize: Object.freeze(["M7 17L17 7M17 7h-6M17 7v6M7 17h6M7 17v-6"]),
});

/** Every icon name, in declaration order. */
export const ICON_NAMES = Object.freeze(Object.keys(ICONS));

/**
 * The SVG node of one icon. A `label` makes it an image with an accessible
 * name; without one it is decorative and hidden from assistive technology.
 * An unknown name renders an empty icon instead of throwing.
 */
export function icon(name, label) {
  const svg = document.createElementNS(NS, "svg");
  svg.setAttribute("class", "nx-icon");
  svg.setAttribute("viewBox", "0 0 24 24");
  svg.setAttribute("focusable", "false");
  if (label) {
    svg.setAttribute("role", "img");
    svg.setAttribute("aria-label", label);
  } else {
    svg.setAttribute("aria-hidden", "true");
  }
  for (const d of ICONS[name] ?? []) {
    const path = document.createElementNS(NS, "path");
    path.setAttribute("d", d);
    svg.append(path);
  }
  return svg;
}
