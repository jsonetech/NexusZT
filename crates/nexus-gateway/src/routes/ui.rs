//! Embedded Web UI static asset handler (`/ui`, `/fonts`, `/brand`, `/assets`, and `/`).

use axum::{
    extract::Path,
    http::{header, StatusCode},
    response::{IntoResponse, Redirect, Response},
};

const INDEX_HTML: &str = include_str!("../../../../ui/index.html");
const STYLES_CSS: &str = include_str!("../../../../ui/styles.css");
const APP_JS: &str = include_str!("../../../../ui/app.js");
const API_JS: &str = include_str!("../../../../ui/api.js");
const WASM_BRIDGE_JS: &str = include_str!("../../../../ui/wasm_bridge.js");
const MANIFEST_JSON: &str = include_str!("../../../../ui/manifest.webmanifest");
const CONTEXT_WASM: &[u8] = include_bytes!("../../../../ui/wasm/nexus_context_wasm.wasm");
const VERIFY_WASM: &[u8] = include_bytes!("../../../../ui/wasm/nexus_verify_wasm.wasm");

// KitKraft v6/v7 Design System CSS Stack
const DS_TOKENS_CSS: &str =
    include_str!("../../../../ui/app/core/design-system/tokens/material-tokens.css");
const DS_TOKENS_V5_CSS: &str =
    include_str!("../../../../ui/app/core/design-system/tokens/material-tokens.v5.css");
const DS_TOKENS_V6_CSS: &str =
    include_str!("../../../../ui/app/core/design-system/tokens/material-tokens.v6.css");
const DS_TOKENS_V7_CSS: &str =
    include_str!("../../../../ui/app/core/design-system/tokens/material-tokens.v7.css");
const DS_CONSOLE_SHELL_CSS: &str =
    include_str!("../../../../ui/app/core/design-system/tokens/console-shell.css");
const DS_HARDWARE_SHELLS_CSS: &str =
    include_str!("../../../../ui/app/core/design-system/styles/hardware-shells.css");
const DS_WIDGET_CHROME_CSS: &str =
    include_str!("../../../../ui/app/core/design-system/widgets/widget-chrome.css");
const DS_WORKBENCH_LAYOUT_CSS: &str =
    include_str!("../../../../ui/app/core/design-system/widgets/workbench-layout.css");
const DS_MATERIALS_PACK_CSS: &str =
    include_str!("../../../../ui/app/core/design-system/materials/materials-pack.css");

// NexusZT design system (§3 of DESIGN.md). Every file under ui/design/ is registered here.
const DESIGN_LAYERS_CSS: &str = include_str!("../../../../ui/design/layers.css");
const DESIGN_TOKENS_REF_CSS: &str = include_str!("../../../../ui/design/tokens.ref.css");
const DESIGN_TOKENS_SYS_CSS: &str = include_str!("../../../../ui/design/tokens.sys.css");
const DESIGN_BASE_CSS: &str = include_str!("../../../../ui/design/base.css");
const DESIGN_LAYOUT_CSS: &str = include_str!("../../../../ui/design/layout.css");
const DESIGN_COMPONENTS_CSS: &str = include_str!("../../../../ui/design/components.css");
const DESIGN_SEAL_CSS: &str = include_str!("../../../../ui/design/seal.css");
const DESIGN_PRINT_CSS: &str = include_str!("../../../../ui/design/print.css");
const DESIGN_BUTTON_CSS: &str = include_str!("../../../../ui/design/components/button.css");
const DESIGN_FIELD_CSS: &str = include_str!("../../../../ui/design/components/field.css");
const DESIGN_SEGMENTED_CSS: &str = include_str!("../../../../ui/design/components/segmented.css");
const DESIGN_BADGE_CSS: &str = include_str!("../../../../ui/design/components/badge.css");
const DESIGN_PANEL_CSS: &str = include_str!("../../../../ui/design/components/panel.css");
const DESIGN_TABLE_CSS: &str = include_str!("../../../../ui/design/components/table.css");
const DESIGN_NAV_CSS: &str = include_str!("../../../../ui/design/components/nav.css");
const DESIGN_PALETTE_CSS: &str = include_str!("../../../../ui/design/components/palette.css");
const DESIGN_DIALOG_CSS: &str = include_str!("../../../../ui/design/components/dialog.css");
const DESIGN_TOAST_CSS: &str = include_str!("../../../../ui/design/components/toast.css");
const DESIGN_FEEDBACK_CSS: &str = include_str!("../../../../ui/design/components/feedback.css");
const DESIGN_STAT_CSS: &str = include_str!("../../../../ui/design/components/stat.css");
const DESIGN_HASH_CSS: &str = include_str!("../../../../ui/design/components/hash.css");
const DESIGN_STEPS_CSS: &str = include_str!("../../../../ui/design/components/steps.css");
const DESIGN_GRIDCARD_CSS: &str = include_str!("../../../../ui/design/components/gridcard.css");
const DESIGN_TODAY_CSS: &str = include_str!("../../../../ui/design/components/today.css");
const DESIGN_REGISTRAR_CSS: &str = include_str!("../../../../ui/design/components/registrar.css");
const DESIGN_ICONS_JS: &str = include_str!("../../../../ui/design/icons.js");
const DESIGN_SEAL_JS: &str = include_str!("../../../../ui/design/seal.js");
const DESIGN_CHAIN_JS: &str = include_str!("../../../../ui/design/chain.js");
const DESIGN_FORMAT_JS: &str = include_str!("../../../../ui/design/format.js");

// Dashboard application modules: the whole ui/app.js import graph (plus what index.html
// references), so no module the Control Center imports can answer 404 in the browser.
const GRID_BREAKPOINTS_JS: &str = include_str!("../../../../ui/grid/breakpoints.js");
const GRID_DRAG_RESIZE_JS: &str = include_str!("../../../../ui/grid/drag-resize.js");
const GRID_GEOMETRY_JS: &str = include_str!("../../../../ui/grid/geometry.js");
const GRID_GRID_ENGINE_JS: &str = include_str!("../../../../ui/grid/grid-engine.js");
const LAYOUT_HOME_JS: &str = include_str!("../../../../ui/layout/home.js");
const LAYOUT_PERSISTENCE_JS: &str = include_str!("../../../../ui/layout/persistence.js");
const LAYOUT_REGISTRY_JS: &str = include_str!("../../../../ui/layout/registry.js");
const LAYOUT_RESOLVER_JS: &str = include_str!("../../../../ui/layout/resolver.js");
const LAYOUT_TODAY_JS: &str = include_str!("../../../../ui/layout/today.js");
const LAYOUT_HISTORY_JS: &str = include_str!("../../../../ui/layout/history.js");
const LAYOUT_INTEGRATIONS_JS: &str = include_str!("../../../../ui/layout/integrations.js");
const LAYOUT_AUDITOR_JS: &str = include_str!("../../../../ui/layout/auditor.js");
const LAYOUT_REGISTRAR_JS: &str = include_str!("../../../../ui/layout/registrar.js");
const LAYOUT_VALIDATOR_JS: &str = include_str!("../../../../ui/layout/validator.js");
const LAYOUT_VERIFY_JS: &str = include_str!("../../../../ui/layout/verify.js");
const SHELL_APP_SHELL_JS: &str = include_str!("../../../../ui/shell/app-shell.js");
const SHELL_COMMAND_PALETTE_JS: &str = include_str!("../../../../ui/shell/command-palette.js");
const SHELL_ERROR_BOUNDARY_JS: &str = include_str!("../../../../ui/shell/error-boundary.js");
const SHELL_NOTIFICATIONS_JS: &str = include_str!("../../../../ui/shell/notifications.js");
const SHELL_VOCABULARY_JS: &str = include_str!("../../../../ui/shell/vocabulary.js");
const WIDGETS_ADMIN_USERS_RENDER_JS: &str =
    include_str!("../../../../ui/widgets/admin.users/render.js");
const WIDGETS_AGENT_CHAT_COMMANDS_JS: &str =
    include_str!("../../../../ui/widgets/agent.chat/commands.js");
const WIDGETS_AGENT_CHAT_RENDER_JS: &str =
    include_str!("../../../../ui/widgets/agent.chat/render.js");
const WIDGETS_AI_GUARD_RENDER_JS: &str =
    include_str!("../../../../ui/widgets/aiguard.scan/render.js");
const WIDGETS_ANCHOR_STATUS_RENDER_JS: &str =
    include_str!("../../../../ui/widgets/anchor.status/render.js");
const WIDGETS_ARTEX_ASSETS_RENDER_JS: &str =
    include_str!("../../../../ui/widgets/artex.assets/render.js");
const WIDGETS_ARTEX_CAPABILITIES_RENDER_JS: &str =
    include_str!("../../../../ui/widgets/artex.capabilities/render.js");
const WIDGETS_ARTEX_FINDINGS_RENDER_JS: &str =
    include_str!("../../../../ui/widgets/artex.findings/render.js");
const WIDGETS_ARTEX_GOALS_RENDER_JS: &str =
    include_str!("../../../../ui/widgets/artex.goals/render.js");
const WIDGETS_ARTEX_INTERCEPT_RENDER_JS: &str =
    include_str!("../../../../ui/widgets/artex.intercept/render.js");
const WIDGETS_ARTEX_LESSONS_RENDER_JS: &str =
    include_str!("../../../../ui/widgets/artex.lessons/render.js");
const WIDGETS_ARTEX_TASKS_RENDER_JS: &str =
    include_str!("../../../../ui/widgets/artex.tasks/render.js");
const WIDGETS_ARTEX_TRAFFIC_RENDER_JS: &str =
    include_str!("../../../../ui/widgets/artex.traffic/render.js");
const WIDGETS_AUDIT_EXPORT_RENDER_JS: &str =
    include_str!("../../../../ui/widgets/audit.export/render.js");
const WIDGETS_CAPTURE_QUICK_RENDER_JS: &str =
    include_str!("../../../../ui/widgets/capture.quick/render.js");
const WIDGETS_EVIDENCE_ANNEX4_RENDER_JS: &str =
    include_str!("../../../../ui/widgets/evidence.annex4/render.js");
const WIDGETS_EVIDENCE_INVENTORY_RENDER_JS: &str =
    include_str!("../../../../ui/widgets/evidence.inventory/render.js");
const WIDGETS_EVIDENCE_OVERSIGHT_RENDER_JS: &str =
    include_str!("../../../../ui/widgets/evidence.oversight/render.js");
const WIDGETS_EVIDENCE_TIMELINE_RENDER_JS: &str =
    include_str!("../../../../ui/widgets/evidence.timeline/render.js");
const WIDGETS_EXPORT_BUTTON_RENDER_JS: &str =
    include_str!("../../../../ui/widgets/export.button/render.js");
const WIDGETS_HISTORY_TABLE_RENDER_JS: &str =
    include_str!("../../../../ui/widgets/history.table/render.js");
const WIDGETS_HISTORY_TABLE_VIEW_JS: &str =
    include_str!("../../../../ui/widgets/history.table/view.js");
const WIDGETS_HISTORY_TIMELINE_RENDER_JS: &str =
    include_str!("../../../../ui/widgets/history.timeline/render.js");
const WIDGETS_KPI_COUNTER_RENDER_JS: &str =
    include_str!("../../../../ui/widgets/kpi.counter/render.js");
const WIDGETS_NAV_QUICK_RENDER_JS: &str =
    include_str!("../../../../ui/widgets/nav.quick/render.js");
const WIDGETS_OFFLINE_QUEUE_RENDER_JS: &str =
    include_str!("../../../../ui/widgets/offline.queue/render.js");
const WIDGETS_PROFILE_SUMMARY_RENDER_JS: &str =
    include_str!("../../../../ui/widgets/profile.summary/render.js");
const WIDGETS_RENDERERS_JS: &str = include_str!("../../../../ui/widgets/renderers.js");
const WIDGETS_SEAL_FORM_RENDER_JS: &str =
    include_str!("../../../../ui/widgets/seal.form/render.js");
const WIDGETS_TENANT_KEYS_RENDER_JS: &str =
    include_str!("../../../../ui/widgets/tenant.keys/render.js");
const WIDGETS_VERIFY_UPLOAD_RENDER_JS: &str =
    include_str!("../../../../ui/widgets/verify.upload/render.js");
const HARNESS_CONVERSATION_JS: &str =
    include_str!("../../../../ui/harness/conversation.js");
const HARNESS_DOCK_JS: &str =
    include_str!("../../../../ui/harness/dock.js");
const HARNESS_PALETTE_JS: &str =
    include_str!("../../../../ui/harness/palette.js");
const WIDGETS_HARNESS_INSPECTOR_RENDER_JS: &str =
    include_str!("../../../../ui/widgets/harness.inspector/render.js");
const HARNESS_SLOTS_JS: &str =
    include_str!("../../../../ui/harness/slots.js");
const WIDGETS_SCOPE_SCANS_RENDER_JS: &str =
    include_str!("../../../../ui/widgets/scope.scans/render.js");
const WIDGETS_SYSTEM_TERMINAL_RENDER_JS: &str =
    include_str!("../../../../ui/widgets/system.terminal/render.js");
const WIZARD_HOME_PREVIEW_JS: &str = include_str!("../../../../ui/wizard/home-preview.js");
const WIZARD_PROFILE_MAPPING_JS: &str = include_str!("../../../../ui/wizard/profile-mapping.js");
const WIZARD_PROFILE_WIZARD_JS: &str = include_str!("../../../../ui/wizard/profile-wizard.js");

// Self-hosted fonts
const FONT_GEIST: &[u8] = include_bytes!("../../../../ui/fonts/geist-latin.woff2");
const FONT_JETBRAINS: &[u8] = include_bytes!("../../../../ui/fonts/jetbrains-mono-latin.woff2");
const FONT_ORBITRON: &[u8] = include_bytes!("../../../../ui/fonts/orbitron-latin.woff2");

// Material textures & Torx hardware sprites
const TEX_LED_GLOW: &[u8] = include_bytes!("../../../../ui/brand/textures/sprite-led-glow.webp");
const TEX_ALUTEX_135: &[u8] = include_bytes!("../../../../ui/brand/textures/tex-alutex-135.webp");
const TEX_CARBON_3K: &[u8] = include_bytes!("../../../../ui/brand/textures/tex-carbon-3k.webp");
const TEX_PLATINUM_135: &[u8] =
    include_bytes!("../../../../ui/brand/textures/tex-platinum-135.webp");
const TEX_SCANLINES: &[u8] = include_bytes!("../../../../ui/brand/textures/tex-scanlines.webp");
const BRAND_MARK_SVG: &str = include_str!("../../../../ui/brand/mark.svg");
const SPRITE_EDITED_63: &[u8] =
    include_bytes!("../../../../ui/assets/aistudio/edited-photo__63__097f7076.png");
const SPRITE_EDITED_71: &[u8] =
    include_bytes!("../../../../ui/assets/aistudio/edited-photo__71__66b94315.png");
const SPRITE_TORX_CARBON: &[u8] = include_bytes!(
    "../../../../ui/assets/aistudio/Pack_de_tornillos_Torx_met_licos_y_placas_de_carbono_e945a4d8.png"
);
const SPRITE_KEYCAP_CARBON: &[u8] = include_bytes!(
    "../../../../ui/assets/aistudio/Tecla_mec_nica_de_fibra_de_carbono_a7a0eea8.png"
);

/// What a browser may do with the Control Center, besides loading it. All inline
/// `onclick` handlers have been removed, so `script-src 'self'` is enforced.
const CONTENT_SECURITY_POLICY: &str =
    "script-src 'self'; frame-ancestors 'none'; base-uri 'none'; object-src 'none'";

/// A `200` for one of the files embedded in the binary. The body is the static itself, not a copy.
fn asset_response(content_type: &'static str, body: &'static [u8]) -> Response {
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, content_type),
            // Every file is served with its real type, so the browser has nothing to guess.
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
            (header::REFERRER_POLICY, "no-referrer"),
            (header::CONTENT_SECURITY_POLICY, CONTENT_SECURITY_POLICY),
        ],
        body,
    )
        .into_response()
}

/// `GET /` — redirect browser traffic to the embedded Control Center UI.
pub async fn root_redirect() -> Redirect {
    Redirect::temporary("/ui/")
}

/// `GET /ui` or `GET /ui/` — serve the Control Center HTML shell.
pub async fn index_handler() -> Response {
    asset_response("text/html; charset=utf-8", INDEX_HTML.as_bytes())
}

/// `GET /ui/{*path}` — serve embedded frontend assets.
pub async fn asset_handler(Path(path): Path<String>) -> Response {
    let normalized = path.trim_start_matches('/');
    match normalized {
        "" | "index.html" => index_handler().await,
        "design/icon.js" => asset_response(
            "application/javascript; charset=utf-8",
            include_bytes!("../../../../ui/design/icon.js"),
        ),
        "design/icons.svg" => asset_response(
            "image/svg+xml",
            include_bytes!("../../../../ui/design/icons.svg"),
        ),
        "design/locales/es.json" => asset_response(
            "application/json; charset=utf-8",
            include_bytes!("../../../../ui/design/locales/es.json"),
        ),
        "design/locales/ca.json" => asset_response(
            "application/json; charset=utf-8",
            include_bytes!("../../../../ui/design/locales/ca.json"),
        ),
        "design/locales/en.json" => asset_response(
            "application/json; charset=utf-8",
            include_bytes!("../../../../ui/design/locales/en.json"),
        ),
        "styles.css" => asset_response("text/css; charset=utf-8", STYLES_CSS.as_bytes()),
        "app.js" => asset_response("application/javascript; charset=utf-8", APP_JS.as_bytes()),
        "api.js" => asset_response("application/javascript; charset=utf-8", API_JS.as_bytes()),
        "wasm_bridge.js" => asset_response(
            "application/javascript; charset=utf-8",
            WASM_BRIDGE_JS.as_bytes(),
        ),
        "manifest.webmanifest" => asset_response(
            "application/manifest+json; charset=utf-8",
            MANIFEST_JSON.as_bytes(),
        ),
        "wasm/nexus_context_wasm.wasm" => asset_response("application/wasm", CONTEXT_WASM),
        "wasm/nexus_verify_wasm.wasm" => asset_response("application/wasm", VERIFY_WASM),
        "app/core/design-system/tokens/material-tokens.css" => {
            asset_response("text/css; charset=utf-8", DS_TOKENS_CSS.as_bytes())
        }
        "app/core/design-system/tokens/material-tokens.v5.css" => {
            asset_response("text/css; charset=utf-8", DS_TOKENS_V5_CSS.as_bytes())
        }
        "app/core/design-system/tokens/material-tokens.v6.css" => {
            asset_response("text/css; charset=utf-8", DS_TOKENS_V6_CSS.as_bytes())
        }
        "app/core/design-system/tokens/material-tokens.v7.css" => {
            asset_response("text/css; charset=utf-8", DS_TOKENS_V7_CSS.as_bytes())
        }
        "app/core/design-system/tokens/console-shell.css" => {
            asset_response("text/css; charset=utf-8", DS_CONSOLE_SHELL_CSS.as_bytes())
        }
        "app/core/design-system/styles/hardware-shells.css" => {
            asset_response("text/css; charset=utf-8", DS_HARDWARE_SHELLS_CSS.as_bytes())
        }
        "app/core/design-system/widgets/widget-chrome.css" => {
            asset_response("text/css; charset=utf-8", DS_WIDGET_CHROME_CSS.as_bytes())
        }
        "app/core/design-system/widgets/workbench-layout.css" => asset_response(
            "text/css; charset=utf-8",
            DS_WORKBENCH_LAYOUT_CSS.as_bytes(),
        ),
        "app/core/design-system/materials/materials-pack.css" => {
            asset_response("text/css; charset=utf-8", DS_MATERIALS_PACK_CSS.as_bytes())
        }
        "design/layers.css" => {
            asset_response("text/css; charset=utf-8", DESIGN_LAYERS_CSS.as_bytes())
        }
        "design/tokens.ref.css" => {
            asset_response("text/css; charset=utf-8", DESIGN_TOKENS_REF_CSS.as_bytes())
        }
        "design/tokens.sys.css" => {
            asset_response("text/css; charset=utf-8", DESIGN_TOKENS_SYS_CSS.as_bytes())
        }
        "design/base.css" => asset_response("text/css; charset=utf-8", DESIGN_BASE_CSS.as_bytes()),
        "design/layout.css" => {
            asset_response("text/css; charset=utf-8", DESIGN_LAYOUT_CSS.as_bytes())
        }
        "design/components.css" => {
            asset_response("text/css; charset=utf-8", DESIGN_COMPONENTS_CSS.as_bytes())
        }
        "design/seal.css" => asset_response("text/css; charset=utf-8", DESIGN_SEAL_CSS.as_bytes()),
        "design/print.css" => {
            asset_response("text/css; charset=utf-8", DESIGN_PRINT_CSS.as_bytes())
        }
        "design/components/button.css" => {
            asset_response("text/css; charset=utf-8", DESIGN_BUTTON_CSS.as_bytes())
        }
        "design/components/field.css" => {
            asset_response("text/css; charset=utf-8", DESIGN_FIELD_CSS.as_bytes())
        }
        "design/components/segmented.css" => {
            asset_response("text/css; charset=utf-8", DESIGN_SEGMENTED_CSS.as_bytes())
        }
        "design/components/badge.css" => {
            asset_response("text/css; charset=utf-8", DESIGN_BADGE_CSS.as_bytes())
        }
        "design/components/panel.css" => {
            asset_response("text/css; charset=utf-8", DESIGN_PANEL_CSS.as_bytes())
        }
        "design/components/table.css" => {
            asset_response("text/css; charset=utf-8", DESIGN_TABLE_CSS.as_bytes())
        }
        "design/components/nav.css" => {
            asset_response("text/css; charset=utf-8", DESIGN_NAV_CSS.as_bytes())
        }
        "design/components/palette.css" => {
            asset_response("text/css; charset=utf-8", DESIGN_PALETTE_CSS.as_bytes())
        }
        "design/components/dialog.css" => {
            asset_response("text/css; charset=utf-8", DESIGN_DIALOG_CSS.as_bytes())
        }
        "design/components/toast.css" => {
            asset_response("text/css; charset=utf-8", DESIGN_TOAST_CSS.as_bytes())
        }
        "design/components/feedback.css" => {
            asset_response("text/css; charset=utf-8", DESIGN_FEEDBACK_CSS.as_bytes())
        }
        "design/components/stat.css" => {
            asset_response("text/css; charset=utf-8", DESIGN_STAT_CSS.as_bytes())
        }
        "design/components/hash.css" => {
            asset_response("text/css; charset=utf-8", DESIGN_HASH_CSS.as_bytes())
        }
        "design/components/steps.css" => {
            asset_response("text/css; charset=utf-8", DESIGN_STEPS_CSS.as_bytes())
        }
        "design/components/gridcard.css" => {
            asset_response("text/css; charset=utf-8", DESIGN_GRIDCARD_CSS.as_bytes())
        }
        "design/components/today.css" => {
            asset_response("text/css; charset=utf-8", DESIGN_TODAY_CSS.as_bytes())
        }
        "design/components/registrar.css" => {
            asset_response("text/css; charset=utf-8", DESIGN_REGISTRAR_CSS.as_bytes())
        }
        "design/icons.js" => asset_response(
            "application/javascript; charset=utf-8",
            DESIGN_ICONS_JS.as_bytes(),
        ),
        "design/seal.js" => asset_response(
            "application/javascript; charset=utf-8",
            DESIGN_SEAL_JS.as_bytes(),
        ),
        "design/chain.js" => asset_response(
            "application/javascript; charset=utf-8",
            DESIGN_CHAIN_JS.as_bytes(),
        ),
        "design/format.js" => asset_response(
            "application/javascript; charset=utf-8",
            DESIGN_FORMAT_JS.as_bytes(),
        ),
        "grid/breakpoints.js" => asset_response(
            "application/javascript; charset=utf-8",
            GRID_BREAKPOINTS_JS.as_bytes(),
        ),
        "grid/drag-resize.js" => asset_response(
            "application/javascript; charset=utf-8",
            GRID_DRAG_RESIZE_JS.as_bytes(),
        ),
        "grid/geometry.js" => asset_response(
            "application/javascript; charset=utf-8",
            GRID_GEOMETRY_JS.as_bytes(),
        ),
        "grid/grid-engine.js" => asset_response(
            "application/javascript; charset=utf-8",
            GRID_GRID_ENGINE_JS.as_bytes(),
        ),
        "layout/home.js" => asset_response(
            "application/javascript; charset=utf-8",
            LAYOUT_HOME_JS.as_bytes(),
        ),
        "layout/persistence.js" => asset_response(
            "application/javascript; charset=utf-8",
            LAYOUT_PERSISTENCE_JS.as_bytes(),
        ),
        "layout/registry.js" => asset_response(
            "application/javascript; charset=utf-8",
            LAYOUT_REGISTRY_JS.as_bytes(),
        ),
        "layout/resolver.js" => asset_response(
            "application/javascript; charset=utf-8",
            LAYOUT_RESOLVER_JS.as_bytes(),
        ),
        "layout/today.js" => asset_response(
            "application/javascript; charset=utf-8",
            LAYOUT_TODAY_JS.as_bytes(),
        ),
        "layout/history.js" => asset_response(
            "application/javascript; charset=utf-8",
            LAYOUT_HISTORY_JS.as_bytes(),
        ),
        "layout/integrations.js" => asset_response(
            "application/javascript; charset=utf-8",
            LAYOUT_INTEGRATIONS_JS.as_bytes(),
        ),
        "layout/auditor.js" => asset_response(
            "application/javascript; charset=utf-8",
            LAYOUT_AUDITOR_JS.as_bytes(),
        ),
        "layout/registrar.js" => asset_response(
            "application/javascript; charset=utf-8",
            LAYOUT_REGISTRAR_JS.as_bytes(),
        ),
        "layout/validator.js" => asset_response(
            "application/javascript; charset=utf-8",
            LAYOUT_VALIDATOR_JS.as_bytes(),
        ),
        "layout/verify.js" => asset_response(
            "application/javascript; charset=utf-8",
            LAYOUT_VERIFY_JS.as_bytes(),
        ),
        "shell/app-shell.js" => asset_response(
            "application/javascript; charset=utf-8",
            SHELL_APP_SHELL_JS.as_bytes(),
        ),
        "shell/command-palette.js" => asset_response(
            "application/javascript; charset=utf-8",
            SHELL_COMMAND_PALETTE_JS.as_bytes(),
        ),
        "shell/error-boundary.js" => asset_response(
            "application/javascript; charset=utf-8",
            SHELL_ERROR_BOUNDARY_JS.as_bytes(),
        ),
        "shell/notifications.js" => asset_response(
            "application/javascript; charset=utf-8",
            SHELL_NOTIFICATIONS_JS.as_bytes(),
        ),
        "shell/vocabulary.js" => asset_response(
            "application/javascript; charset=utf-8",
            SHELL_VOCABULARY_JS.as_bytes(),
        ),
        "widgets/admin.users/render.js" => asset_response(
            "application/javascript; charset=utf-8",
            WIDGETS_ADMIN_USERS_RENDER_JS.as_bytes(),
        ),
        "widgets/anchor.status/render.js" => asset_response(
            "application/javascript; charset=utf-8",
            WIDGETS_ANCHOR_STATUS_RENDER_JS.as_bytes(),
        ),
        "widgets/artex.assets/render.js" => asset_response(
            "application/javascript; charset=utf-8",
            WIDGETS_ARTEX_ASSETS_RENDER_JS.as_bytes(),
        ),
        "widgets/artex.capabilities/render.js" => asset_response(
            "application/javascript; charset=utf-8",
            WIDGETS_ARTEX_CAPABILITIES_RENDER_JS.as_bytes(),
        ),
        "widgets/artex.findings/render.js" => asset_response(
            "application/javascript; charset=utf-8",
            WIDGETS_ARTEX_FINDINGS_RENDER_JS.as_bytes(),
        ),
        "widgets/artex.goals/render.js" => asset_response(
            "application/javascript; charset=utf-8",
            WIDGETS_ARTEX_GOALS_RENDER_JS.as_bytes(),
        ),
        "widgets/artex.intercept/render.js" => asset_response(
            "application/javascript; charset=utf-8",
            WIDGETS_ARTEX_INTERCEPT_RENDER_JS.as_bytes(),
        ),
        "widgets/artex.lessons/render.js" => asset_response(
            "application/javascript; charset=utf-8",
            WIDGETS_ARTEX_LESSONS_RENDER_JS.as_bytes(),
        ),
        "widgets/aiguard.scan/render.js" => asset_response(
            "application/javascript; charset=utf-8",
            WIDGETS_AI_GUARD_RENDER_JS.as_bytes(),
        ),
        "widgets/agent.chat/commands.js" => asset_response(
            "application/javascript; charset=utf-8",
            WIDGETS_AGENT_CHAT_COMMANDS_JS.as_bytes(),
        ),
        "widgets/agent.chat/render.js" => asset_response(
            "application/javascript; charset=utf-8",
            WIDGETS_AGENT_CHAT_RENDER_JS.as_bytes(),
        ),
        "widgets/scope.scans/render.js" => asset_response(
            "application/javascript; charset=utf-8",
            WIDGETS_SCOPE_SCANS_RENDER_JS.as_bytes(),
        ),
        "widgets/system.terminal/render.js" => asset_response(
            "application/javascript; charset=utf-8",
            WIDGETS_SYSTEM_TERMINAL_RENDER_JS.as_bytes(),
        ),
        "widgets/artex.tasks/render.js" => asset_response(
            "application/javascript; charset=utf-8",
            WIDGETS_ARTEX_TASKS_RENDER_JS.as_bytes(),
        ),
        "widgets/artex.traffic/render.js" => asset_response(
            "application/javascript; charset=utf-8",
            WIDGETS_ARTEX_TRAFFIC_RENDER_JS.as_bytes(),
        ),
        "widgets/audit.export/render.js" => asset_response(
            "application/javascript; charset=utf-8",
            WIDGETS_AUDIT_EXPORT_RENDER_JS.as_bytes(),
        ),
        "widgets/capture.quick/render.js" => asset_response(
            "application/javascript; charset=utf-8",
            WIDGETS_CAPTURE_QUICK_RENDER_JS.as_bytes(),
        ),
        "widgets/evidence.annex4/render.js" => asset_response(
            "application/javascript; charset=utf-8",
            WIDGETS_EVIDENCE_ANNEX4_RENDER_JS.as_bytes(),
        ),
        "widgets/evidence.inventory/render.js" => asset_response(
            "application/javascript; charset=utf-8",
            WIDGETS_EVIDENCE_INVENTORY_RENDER_JS.as_bytes(),
        ),
        "widgets/evidence.oversight/render.js" => asset_response(
            "application/javascript; charset=utf-8",
            WIDGETS_EVIDENCE_OVERSIGHT_RENDER_JS.as_bytes(),
        ),
        "widgets/evidence.timeline/render.js" => asset_response(
            "application/javascript; charset=utf-8",
            WIDGETS_EVIDENCE_TIMELINE_RENDER_JS.as_bytes(),
        ),
        "widgets/export.button/render.js" => asset_response(
            "application/javascript; charset=utf-8",
            WIDGETS_EXPORT_BUTTON_RENDER_JS.as_bytes(),
        ),
        "widgets/history.table/render.js" => asset_response(
            "application/javascript; charset=utf-8",
            WIDGETS_HISTORY_TABLE_RENDER_JS.as_bytes(),
        ),
        "widgets/history.table/view.js" => asset_response(
            "application/javascript; charset=utf-8",
            WIDGETS_HISTORY_TABLE_VIEW_JS.as_bytes(),
        ),
        "widgets/history.timeline/render.js" => asset_response(
            "application/javascript; charset=utf-8",
            WIDGETS_HISTORY_TIMELINE_RENDER_JS.as_bytes(),
        ),
        "widgets/kpi.counter/render.js" => asset_response(
            "application/javascript; charset=utf-8",
            WIDGETS_KPI_COUNTER_RENDER_JS.as_bytes(),
        ),
        "widgets/nav.quick/render.js" => asset_response(
            "application/javascript; charset=utf-8",
            WIDGETS_NAV_QUICK_RENDER_JS.as_bytes(),
        ),
        "widgets/offline.queue/render.js" => asset_response(
            "application/javascript; charset=utf-8",
            WIDGETS_OFFLINE_QUEUE_RENDER_JS.as_bytes(),
        ),
        "widgets/profile.summary/render.js" => asset_response(
            "application/javascript; charset=utf-8",
            WIDGETS_PROFILE_SUMMARY_RENDER_JS.as_bytes(),
        ),
        "widgets/renderers.js" => asset_response(
            "application/javascript; charset=utf-8",
            WIDGETS_RENDERERS_JS.as_bytes(),
        ),
        "widgets/seal.form/render.js" => asset_response(
            "application/javascript; charset=utf-8",
            WIDGETS_SEAL_FORM_RENDER_JS.as_bytes(),
        ),
        "widgets/tenant.keys/render.js" => asset_response(
            "application/javascript; charset=utf-8",
            WIDGETS_TENANT_KEYS_RENDER_JS.as_bytes(),
        ),
        "widgets/verify.upload/render.js" => asset_response(
            "application/javascript; charset=utf-8",
            WIDGETS_VERIFY_UPLOAD_RENDER_JS.as_bytes(),
        ),
        "harness/conversation.js" => asset_response(
            "application/javascript; charset=utf-8",
            HARNESS_CONVERSATION_JS.as_bytes(),
        ),
        "harness/dock.js" => asset_response(
            "application/javascript; charset=utf-8",
            HARNESS_DOCK_JS.as_bytes(),
        ),
        "harness/palette.js" => asset_response(
            "application/javascript; charset=utf-8",
            HARNESS_PALETTE_JS.as_bytes(),
        ),
        "widgets/harness.inspector/render.js" => asset_response(
            "application/javascript; charset=utf-8",
            WIDGETS_HARNESS_INSPECTOR_RENDER_JS.as_bytes(),
        ),
        "harness/slots.js" => asset_response(
            "application/javascript; charset=utf-8",
            HARNESS_SLOTS_JS.as_bytes(),
        ),
        "wizard/home-preview.js" => asset_response(
            "application/javascript; charset=utf-8",
            WIZARD_HOME_PREVIEW_JS.as_bytes(),
        ),
        "wizard/profile-mapping.js" => asset_response(
            "application/javascript; charset=utf-8",
            WIZARD_PROFILE_MAPPING_JS.as_bytes(),
        ),
        "wizard/profile-wizard.js" => asset_response(
            "application/javascript; charset=utf-8",
            WIZARD_PROFILE_WIZARD_JS.as_bytes(),
        ),
        _ => (StatusCode::NOT_FOUND, "not found").into_response(),
    }
}

/// `GET /fonts/{*path}` — serve self-hosted WOFF2 fonts.
pub async fn font_handler(Path(path): Path<String>) -> Response {
    match path.trim_start_matches('/') {
        "geist-latin.woff2" => asset_response("font/woff2", FONT_GEIST),
        "jetbrains-mono-latin.woff2" => asset_response("font/woff2", FONT_JETBRAINS),
        "orbitron-latin.woff2" => asset_response("font/woff2", FONT_ORBITRON),
        _ => (StatusCode::NOT_FOUND, "not found").into_response(),
    }
}

/// `GET /brand/{*path}` — serve KitKraft material textures.
pub async fn brand_handler(Path(path): Path<String>) -> Response {
    match path.trim_start_matches('/') {
        "textures/sprite-led-glow.webp" => asset_response("image/webp", TEX_LED_GLOW),
        "textures/tex-alutex-135.webp" => asset_response("image/webp", TEX_ALUTEX_135),
        "textures/tex-carbon-3k.webp" => asset_response("image/webp", TEX_CARBON_3K),
        "textures/tex-platinum-135.webp" => asset_response("image/webp", TEX_PLATINUM_135),
        "textures/tex-scanlines.webp" => asset_response("image/webp", TEX_SCANLINES),
        "mark.svg" => asset_response("image/svg+xml", BRAND_MARK_SVG.as_bytes()),
        _ => (StatusCode::NOT_FOUND, "not found").into_response(),
    }
}

/// `GET /assets/{*path}` — serve KitKraft Torx & carbon sprite assets.
pub async fn assets_handler(Path(path): Path<String>) -> Response {
    match path.trim_start_matches('/') {
        "aistudio/edited-photo__63__097f7076.png" => asset_response("image/png", SPRITE_EDITED_63),
        "aistudio/edited-photo__71__66b94315.png" => asset_response("image/png", SPRITE_EDITED_71),
        "aistudio/Pack_de_tornillos_Torx_met_licos_y_placas_de_carbono_e945a4d8.png" => {
            asset_response("image/png", SPRITE_TORX_CARBON)
        }
        "aistudio/Tecla_mec_nica_de_fibra_de_carbono_a7a0eea8.png" => {
            asset_response("image/png", SPRITE_KEYCAP_CARBON)
        }
        _ => (StatusCode::NOT_FOUND, "not found").into_response(),
    }
}
