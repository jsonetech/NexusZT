// The widget renderer map wired into the grid (blueprint UI §2.4): widgetId ->
// `mount(container, ctx)`. The map is injectable so a profile can be composed
// from the widgets this build ships, and a widget without one falls back to the
// manifest's empty state.

import { mount as mountAdminUsers } from "./admin.users/render.js";
import { mount as mountAnchorStatus } from "./anchor.status/render.js";
import { mount as mountHistoryTable } from "./history.table/render.js";
import { mount as mountKpiCounter } from "./kpi.counter/render.js";
import { mount as mountQuickNav } from "./nav.quick/render.js";
import { mount as mountSealForm } from "./seal.form/render.js";
import { mount as mountTenantKeys } from "./tenant.keys/render.js";

/** A fresh map of the widget renderers this build ships. */
export function createWidgetRenderers() {
  return new Map([
    ["seal.form", mountSealForm],
    ["history.table", mountHistoryTable],
    ["kpi.counter", mountKpiCounter],
    ["anchor.status", mountAnchorStatus],
    ["nav.quick", mountQuickNav],
    ["admin.users", mountAdminUsers],
    ["tenant.keys", mountTenantKeys],
  ]);
}
