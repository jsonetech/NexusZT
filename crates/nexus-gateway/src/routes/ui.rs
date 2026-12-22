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
const DESIGN_ICONS_JS: &str = include_str!("../../../../ui/design/icons.js");
const DESIGN_SEAL_JS: &str = include_str!("../../../../ui/design/seal.js");
const DESIGN_CHAIN_JS: &str = include_str!("../../../../ui/design/chain.js");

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

/// What a browser may do with the Control Center, besides loading it. It is never put in a frame,
/// has no `<base>` and uses no plugins, so these directives cannot change how it loads; they only
/// close those doors. (A `script-src` policy is not set: the page has inline `onclick` handlers.)
const CONTENT_SECURITY_POLICY: &str = "frame-ancestors 'none'; base-uri 'none'; object-src 'none'";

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
