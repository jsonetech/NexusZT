//! Trunk entry point of the browser (`hydrate`) build.
//!
//! Cargo builds this binary only with the `hydrate` feature (see the
//! `required-features` entry in `Cargo.toml`), so the native `ssr` library
//! build and its tests never compile it. `index.html` supplies the `#root`
//! element this binary mounts into.
//!
//! The catalog loads over `fetch`: the first read starts the request and
//! reports "still loading", and the store reloads once the response is cached.

use std::sync::Arc;

use atelier_ui::api::{provide_config, Config};
use atelier_ui::catalog::fetch::FetchTransport;
use atelier_ui::catalog::{
    provide_catalog_source, HttpCatalogSource, SharedCatalogSource, CATALOG_PATH,
};
use atelier_ui::{AppShell, StudioStore};
use leptos::prelude::*;
use wasm_bindgen::JsCast;

fn main() {
    let transport = FetchTransport::new();
    let source: SharedCatalogSource = Arc::new(HttpCatalogSource::new(transport.clone()));

    let store = StudioStore::empty();
    store.load_catalog(source.as_ref());

    let store_for_fetch = store.clone();
    let source_for_fetch = source.clone();
    wasm_bindgen_futures::spawn_local(async move {
        transport.load(CATALOG_PATH.to_string()).await;
        store_for_fetch.load_catalog(source_for_fetch.as_ref());
    });

    let root = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.get_element_by_id("root"))
        .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok());

    let mount = move || {
        provide_catalog_source(source.clone());
        // The API base and bearer token come from the hosting page; nothing is
        // compiled in. A missing token leaves the Authorization header off.
        provide_config(Config::from_window());
        view! { <AppShell store=store.clone() /> }
    };

    // `mount_to` is the documented entry for a Trunk page with a static root
    // element; hydration from server markup is not possible when Trunk serves
    // the HTML alone.
    match root {
        Some(root) => {
            leptos::mount::mount_to(root, mount).forget();
        }
        None => leptos::mount::mount_to_body(mount),
    }
}
