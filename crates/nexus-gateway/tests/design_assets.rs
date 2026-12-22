//! Cada archivo de `ui/design/` debe estar embebido y responder 200 (DESIGN.md §28).
use axum::{body::Body, http::Request};
use nexus_core::config::Config;
use nexus_gateway::{build_router, AppState};
use tower::ServiceExt;

const FILES: [&str; 14] = [
    "layers.css",
    "tokens.ref.css",
    "tokens.sys.css",
    "base.css",
    "layout.css",
    "components.css",
    "seal.css",
    "print.css",
    "seal.js",
    "icon.js",
    "icons.svg",
    "locales/es.json",
    "locales/ca.json",
    "locales/en.json",
];

#[tokio::test]
async fn every_design_asset_is_served() {
    let router = build_router(AppState::new(Config::default()));
    for file in FILES {
        let request = Request::get(format!("/ui/design/{file}"))
            .body(Body::empty())
            .unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), 200, "{file}");
    }
}
