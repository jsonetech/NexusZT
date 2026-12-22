// The widget renderer map wired into the grid (blueprint UI §2.4): widgetId ->
// `mount(container, ctx)`. The map is injectable so a profile can be composed
// from the widgets this build ships, and a widget without one falls back to the
// manifest's empty state.

import { mount as mountHistoryTable } from "./history.table/render.js";
import { mount as mountSealForm } from "./seal.form/render.js";

/** A fresh map of the widget renderers this build ships. */
export function createWidgetRenderers() {
  return new Map([
    ["seal.form", mountSealForm],
    ["history.table", mountHistoryTable],
  ]);
}
