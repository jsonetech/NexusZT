// The widget renderer maps wired into the grid (blueprint UI §2.4): widgetId ->
// `mount(container, ctx)`. The maps are injectable so a profile can be composed
// from the widgets this build ships, and a widget without one falls back to the
// manifest's empty state.
//
// Three maps on purpose: `createWidgetRenderers` is the M1/M2 migration set, and
// the legacy-home and migrated-sections baselines pin it exactly (one renderer
// per migrated inline section). The S2 Hoy widgets that were never inline
// sections live in `createS2Renderers`, and the widgets the shipped industry
// profiles compose (F1 closure) in `createProfileRenderers`, so adding one never
// rewrites that invariant. The app wires all of them with `createAllRenderers`.
//
// Registry truth (F1 exit criterion): every widget of ui/registry.json has a
// renderer in `createAllRenderers` - a widget is not announced without one -
// and tests/ui/widget-registry.test.mjs fails on either side of that equality.

import { mount as mountAdminUsers } from "./admin.users/render.js";
import { mount as mountAgentChat } from "./agent.chat/render.js";
import { mount as mountAiGuard } from "./aiguard.scan/render.js";
import { mount as mountAnchorStatus } from "./anchor.status/render.js";
import { mount as mountArtexAssets } from "./artex.assets/render.js";
import { mount as mountArtexCapabilities } from "./artex.capabilities/render.js";
import { mount as mountArtexFindings } from "./artex.findings/render.js";
import { mount as mountArtexGoals } from "./artex.goals/render.js";
import { mount as mountArtexIntercept } from "./artex.intercept/render.js";
import { mount as mountArtexLessons } from "./artex.lessons/render.js";
import { mount as mountArtexTasks } from "./artex.tasks/render.js";
import { mount as mountArtexTraffic } from "./artex.traffic/render.js";
import { mount as mountAuditExport } from "./audit.export/render.js";
import { mount as mountCaptureQuick } from "./capture.quick/render.js";
import { mount as mountEvidenceAnnex4 } from "./evidence.annex4/render.js";
import { mount as mountEvidenceInventory } from "./evidence.inventory/render.js";
import { mount as mountEvidenceOversight } from "./evidence.oversight/render.js";
import { mount as mountEvidenceTimeline } from "./evidence.timeline/render.js";
import { mount as mountExportButton } from "./export.button/render.js";
import { mount as mountHarnessInspector } from "./harness.inspector/render.js";
import { mount as mountHistoryTable } from "./history.table/render.js";
import { mount as mountHistoryTimeline } from "./history.timeline/render.js";
import { mount as mountKpiCounter } from "./kpi.counter/render.js";
import { mount as mountQuickNav } from "./nav.quick/render.js";
import { mount as mountOfflineQueue } from "./offline.queue/render.js";
import { mount as mountProfileSummary } from "./profile.summary/render.js";
import { mount as mountSealForm } from "./seal.form/render.js";
import { mount as mountScopeScans } from "./scope.scans/render.js";
import { mount as mountSystemTerminal } from "./system.terminal/render.js";
import { mount as mountTenantKeys } from "./tenant.keys/render.js";
import { mount as mountVerifyUpload } from "./verify.upload/render.js";

/** The M1/M2 migration renderers: exactly the widgets with a legacy baseline. */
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

/** S2 Hoy's widgets (DESIGN.md §13): the compact history and the context. */
export function createS2Renderers() {
  return new Map([
    ["history.timeline", mountHistoryTimeline],
    ["profile.summary", mountProfileSummary],
  ]);
}

/** The widgets the shipped profiles compose (their homes, plus the two
 *  capabilities their nav enables): capture, verify, export, the auditor's
 *  package and the offline queue. */
export function createProfileRenderers() {
  return new Map([
    ["capture.quick", mountCaptureQuick],
    ["verify.upload", mountVerifyUpload],
    ["export.button", mountExportButton],
    ["audit.export", mountAuditExport],
    ["offline.queue", mountOfflineQueue],
  ]);
}

/** The Evidence Plane widgets (EU AI Act Art. 6(3), 12, 14, Annex IV 2(f)/2(g)). */
export function createEvidenceRenderers() {
  return new Map([
    ["evidence.inventory", mountEvidenceInventory],
    ["evidence.oversight", mountEvidenceOversight],
    ["evidence.timeline", mountEvidenceTimeline],
    ["evidence.annex4", mountEvidenceAnnex4],
  ]);
}

/** The clean-room ARTEX widgets. */
export function createArtexRenderers() {
  return new Map([
    ["agent.chat", mountAgentChat],
    ["aiguard.scan", mountAiGuard],
    ["harness.inspector", mountHarnessInspector],
    ["scope.scans", mountScopeScans],
    ["system.terminal", mountSystemTerminal],
    ["artex.assets", mountArtexAssets],
    ["artex.capabilities", mountArtexCapabilities],
    ["artex.findings", mountArtexFindings],
    ["artex.goals", mountArtexGoals],
    ["artex.intercept", mountArtexIntercept],
    ["artex.lessons", mountArtexLessons],
    ["artex.tasks", mountArtexTasks],
    ["artex.traffic", mountArtexTraffic],
  ]);
}

/** Every renderer this build ships; what the application wires. */
export function createAllRenderers() {
  return new Map([
    ...createWidgetRenderers(),
    ...createS2Renderers(),
    ...createProfileRenderers(),
    ...createEvidenceRenderers(),
    ...createArtexRenderers(),
  ]);
}
