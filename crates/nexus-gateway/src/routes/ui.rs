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

// Self-hosted fonts
const FONT_GEIST: &[u8] = include_bytes!("../../../../ui/fonts/geist-latin.woff2");
const FONT_JETBRAINS: &[u8] = include_bytes!("../../../../ui/fonts/jetbrains-mono-latin.woff2");
const FONT_ORBITRON: &[u8] = include_bytes!("../../../../ui/fonts/orbitron-latin.woff2");
const FONT_MATERIAL_ICONS: &[u8] =
    include_bytes!("../../../../ui/fonts/material-icons-latin-400-normal.woff2");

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

fn asset_response(content_type: &'static str, body: Vec<u8>) -> Response {
    (StatusCode::OK, [(header::CONTENT_TYPE, content_type)], body).into_response()
}

/// `GET /` — redirect browser traffic to the embedded Control Center UI.
pub async fn root_redirect() -> Redirect {
    Redirect::temporary("/ui/")
}

/// `GET /ui` or `GET /ui/` — serve the Control Center HTML shell.
pub async fn index_handler() -> Response {
    asset_response("text/html; charset=utf-8", INDEX_HTML.as_bytes().to_vec())
}

/// `GET /ui/{*path}` — serve embedded frontend assets.
pub async fn asset_handler(Path(path): Path<String>) -> Response {
    let normalized = path.trim_start_matches('/');
    match normalized {
        "" | "index.html" => index_handler().await,
        "styles.css" => asset_response("text/css; charset=utf-8", STYLES_CSS.as_bytes().to_vec()),
        "app.js" => asset_response(
            "application/javascript; charset=utf-8",
            APP_JS.as_bytes().to_vec(),
        ),
        "api.js" => asset_response(
            "application/javascript; charset=utf-8",
            API_JS.as_bytes().to_vec(),
        ),
        "wasm_bridge.js" => asset_response(
            "application/javascript; charset=utf-8",
            WASM_BRIDGE_JS.as_bytes().to_vec(),
        ),
        "manifest.webmanifest" => asset_response(
            "application/manifest+json; charset=utf-8",
            MANIFEST_JSON.as_bytes().to_vec(),
        ),
        "wasm/nexus_context_wasm.wasm" => asset_response("application/wasm", CONTEXT_WASM.to_vec()),
        "app/core/design-system/tokens/material-tokens.css" => {
            asset_response("text/css; charset=utf-8", DS_TOKENS_CSS.as_bytes().to_vec())
        }
        "app/core/design-system/tokens/material-tokens.v5.css" => asset_response(
            "text/css; charset=utf-8",
            DS_TOKENS_V5_CSS.as_bytes().to_vec(),
        ),
        "app/core/design-system/tokens/material-tokens.v6.css" => asset_response(
            "text/css; charset=utf-8",
            DS_TOKENS_V6_CSS.as_bytes().to_vec(),
        ),
        "app/core/design-system/tokens/material-tokens.v7.css" => asset_response(
            "text/css; charset=utf-8",
            DS_TOKENS_V7_CSS.as_bytes().to_vec(),
        ),
        "app/core/design-system/tokens/console-shell.css" => asset_response(
            "text/css; charset=utf-8",
            DS_CONSOLE_SHELL_CSS.as_bytes().to_vec(),
        ),
        "app/core/design-system/styles/hardware-shells.css" => asset_response(
            "text/css; charset=utf-8",
            DS_HARDWARE_SHELLS_CSS.as_bytes().to_vec(),
        ),
        "app/core/design-system/widgets/widget-chrome.css" => asset_response(
            "text/css; charset=utf-8",
            DS_WIDGET_CHROME_CSS.as_bytes().to_vec(),
        ),
        "app/core/design-system/widgets/workbench-layout.css" => asset_response(
            "text/css; charset=utf-8",
            DS_WORKBENCH_LAYOUT_CSS.as_bytes().to_vec(),
        ),
        "app/core/design-system/materials/materials-pack.css" => asset_response(
            "text/css; charset=utf-8",
            DS_MATERIALS_PACK_CSS.as_bytes().to_vec(),
        ),
        _ => (StatusCode::NOT_FOUND, "not found").into_response(),
    }
}

/// `GET /fonts/{*path}` — serve self-hosted WOFF2 fonts.
pub async fn font_handler(Path(path): Path<String>) -> Response {
    match path.trim_start_matches('/') {
        "geist-latin.woff2" => asset_response("font/woff2", FONT_GEIST.to_vec()),
        "jetbrains-mono-latin.woff2" => asset_response("font/woff2", FONT_JETBRAINS.to_vec()),
        "orbitron-latin.woff2" => asset_response("font/woff2", FONT_ORBITRON.to_vec()),
        "material-icons-latin-400-normal.woff2" => {
            asset_response("font/woff2", FONT_MATERIAL_ICONS.to_vec())
        }
        _ => (StatusCode::NOT_FOUND, "not found").into_response(),
    }
}

/// `GET /brand/{*path}` — serve KitKraft material textures.
pub async fn brand_handler(Path(path): Path<String>) -> Response {
    match path.trim_start_matches('/') {
        "textures/sprite-led-glow.webp" => asset_response("image/webp", TEX_LED_GLOW.to_vec()),
        "textures/tex-alutex-135.webp" => asset_response("image/webp", TEX_ALUTEX_135.to_vec()),
        "textures/tex-carbon-3k.webp" => asset_response("image/webp", TEX_CARBON_3K.to_vec()),
        "textures/tex-platinum-135.webp" => asset_response("image/webp", TEX_PLATINUM_135.to_vec()),
        "textures/tex-scanlines.webp" => asset_response("image/webp", TEX_SCANLINES.to_vec()),
        _ => (StatusCode::NOT_FOUND, "not found").into_response(),
    }
}

/// `GET /assets/{*path}` — serve KitKraft Torx & carbon sprite assets.
pub async fn assets_handler(Path(path): Path<String>) -> Response {
    match path.trim_start_matches('/') {
        "aistudio/edited-photo__63__097f7076.png" => {
            asset_response("image/png", SPRITE_EDITED_63.to_vec())
        }
        "aistudio/edited-photo__71__66b94315.png" => {
            asset_response("image/png", SPRITE_EDITED_71.to_vec())
        }
        "aistudio/Pack_de_tornillos_Torx_met_licos_y_placas_de_carbono_e945a4d8.png" => {
            asset_response("image/png", SPRITE_TORX_CARBON.to_vec())
        }
        "aistudio/Tecla_mec_nica_de_fibra_de_carbono_a7a0eea8.png" => {
            asset_response("image/png", SPRITE_KEYCAP_CARBON.to_vec())
        }
        _ => (StatusCode::NOT_FOUND, "not found").into_response(),
    }
}
