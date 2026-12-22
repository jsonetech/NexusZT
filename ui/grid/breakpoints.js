// Breakpoint classes of the layout grid (blueprint UI §2.2): the layout is
// stored once per class, and only the desktop class stores exact positions.

/** The three classes, narrowest first. */
export const BREAKPOINT_CLASSES = Object.freeze(["mobile", "tablet", "desktop"]);

const CLASSES = Object.freeze({
  mobile: Object.freeze({ id: "mobile", minWidth: 0, columns: 1 }),
  tablet: Object.freeze({ id: "tablet", minWidth: 768, columns: 6 }),
  desktop: Object.freeze({ id: "desktop", minWidth: 1200, columns: 12 }),
});

/** The class for a viewport width: desktop >= 1200px, tablet 768-1199, mobile below 768. */
export function breakpointFor(width) {
  const px = Number(width);
  if (!Number.isFinite(px) || px < CLASSES.tablet.minWidth) return "mobile";
  if (px < CLASSES.desktop.minWidth) return "tablet";
  return "desktop";
}

/** The logical column count of a class (12 / 6 / 1). */
export function columnsFor(breakpoint) {
  return CLASSES[breakpoint]?.columns ?? CLASSES.desktop.columns;
}

/** Whether the class stores exact grid positions (desktop only). */
export function storesPositions(breakpoint) {
  return breakpoint === "desktop";
}
