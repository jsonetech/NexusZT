//! Browser pool: native Chromium CDP and the Firefox/BiDi sidecar.
//!
//! This crate is the browser layer of the self-hosted v5 profile. It exposes:
//!
//! - [`ChromiumPool`] — a pool of native Chromium instances driven over the
//!   Chrome DevTools Protocol via `chromiumoxide`. The pool degrades gracefully
//!   (typed [`BrowserError`]) when no Chrome binary is present or a launch
//!   fails; it never panics and never blocks gateway startup.
//! - [`ContextManager`] — per-user isolated browser contexts keyed by a random
//!   UUID, with LRU eviction honouring `browser.max_contexts_per_user` and the
//!   `ephemeral` flag.
//! - [`FirefoxSidecarConfig`] — an optional, config-gated Playwright/BiDi
//!   sidecar endpoint. The sidecar is never required at build or test time.
//!
//! All fallible operations return a typed [`BrowserError`]; there is no
//! `unwrap`, `expect`, `panic!`, or `unsafe` in any production path.

mod chromium_pool;
mod context_manager;
mod error;
mod firefox_sidecar;
mod stealth;

pub use chromium_pool::{ChromiumInstanceHandle, ChromiumPool};
pub use context_manager::{ContextManager, ContextMeta, Protocol};
pub use error::{BrowserError, BrowserResult};
pub use firefox_sidecar::{BiDiCommand, FirefoxSidecarClient};
pub use stealth::{BrowserRouter, StealthProfile};

use nexus_core::config::FirefoxSidecar;

/// Optional Firefox/BiDi sidecar configuration.
///
/// The sidecar is a separate Playwright process that exposes a WebDriver BiDi
/// WebSocket endpoint. It is entirely optional: when no sidecar is configured
/// the gateway runs Chromium-only. This type only carries the endpoint and the
/// provider routing table; it never spawns a process or requires Python.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FirefoxSidecarConfig {
    /// WebSocket endpoint of the Playwright BiDi sidecar.
    pub endpoint: String,
    /// Provider identifiers routed to the sidecar.
    pub providers: Vec<String>,
}

impl FirefoxSidecarConfig {
    /// Build a sidecar configuration from the core config type.
    #[must_use]
    pub fn from_core(sidecar: &FirefoxSidecar) -> Self {
        Self {
            endpoint: sidecar.endpoint.clone(),
            providers: sidecar.providers.clone(),
        }
    }

    /// Whether this sidecar routes the given provider.
    #[must_use]
    pub fn handles_provider(&self, provider: &str) -> bool {
        self.providers.iter().any(|p| p == provider)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chromium_pool::ChromiumPool;
    use crate::context_manager::{ContextManager, Protocol};
    use nexus_core::config::ChromiumInstance;

    #[test]
    fn sidecar_routes_only_configured_providers() {
        let sidecar = FirefoxSidecarConfig::from_core(&FirefoxSidecar {
            endpoint: "ws://127.0.0.1:9224/bidi".to_owned(),
            providers: vec!["firefox-provider".to_owned()],
        });
        assert!(sidecar.handles_provider("firefox-provider"));
        assert!(!sidecar.handles_provider("chrome-provider"));
    }

    #[tokio::test]
    async fn context_manager_evicts_oldest_beyond_limit() {
        let manager = ContextManager::new(2, false);
        let first = manager.create_context("user-1", Protocol::Cdp).await;
        let _second = manager.create_context("user-1", Protocol::Cdp).await;
        let third = manager.create_context("user-1", Protocol::Cdp).await;

        // The oldest context was evicted; only two remain for the user.
        assert_eq!(manager.len().await, 2);
        assert!(manager.get(&first).await.is_none());
        assert!(manager.get(&third).await.is_some());
    }

    #[tokio::test]
    async fn context_manager_isolates_users() {
        let manager = ContextManager::new(1, false);
        let _a = manager.create_context("user-a", Protocol::Cdp).await;
        let _b = manager.create_context("user-b", Protocol::Bidi).await;
        assert_eq!(manager.len().await, 2);
    }

    #[tokio::test]
    async fn context_manager_clear_drops_everything() {
        let manager = ContextManager::new(5, true);
        let _ = manager.create_context("user-1", Protocol::Cdp).await;
        assert!(!manager.is_empty().await);
        manager.clear().await;
        assert!(manager.is_empty().await);
    }

    #[tokio::test]
    async fn pool_with_no_instances_is_empty_not_panicking() {
        let pool = ChromiumPool::start(&[])
            .await
            .expect("empty pool should build");
        assert!(pool.is_empty());
        assert_eq!(pool.len(), 0);
        assert!(pool.ports().is_empty());
    }

    #[tokio::test]
    async fn pool_skips_instance_with_missing_configured_executable() {
        // A configured path that does not exist must degrade to a typed error,
        // and `start` must skip it without panicking or blocking.
        let instances = vec![ChromiumInstance {
            port: 9222,
            providers: vec!["web".to_owned()],
            executable_path: Some(
                std::env::temp_dir()
                    .join("nexus-browser-nonexistent-chrome-exe")
                    .to_string_lossy()
                    .into_owned(),
            ),
        }];
        let pool = ChromiumPool::start(&instances)
            .await
            .expect("pool should still build");
        assert!(pool.is_empty());

        // The fallible primitive surfaces the typed cause.
        let err = ChromiumPool::launch_one(&instances[0])
            .await
            .expect_err("missing executable must error");
        assert!(matches!(
            err,
            crate::error::BrowserError::ConfiguredExecutableMissing { .. }
        ));
    }

    #[tokio::test]
    async fn create_page_on_empty_pool_is_unknown_port() {
        let pool = ChromiumPool::start(&[])
            .await
            .expect("empty pool should build");
        let err = pool
            .create_page(9222)
            .await
            .expect_err("unknown port must error");
        assert!(matches!(
            err,
            crate::error::BrowserError::UnknownPort { port: 9222 }
        ));
    }
}
