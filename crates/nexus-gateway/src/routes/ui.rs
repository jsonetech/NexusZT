//! Embedded Web UI static asset handler (`/ui` and `/`).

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
        _ => (StatusCode::NOT_FOUND, "not found").into_response(),
    }
}
