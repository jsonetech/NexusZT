//! Native Chromium CDP pool built on `chromiumoxide`.
//!
//! The pool owns one launched Chromium instance per configured
//! [`ChromiumInstance`]. Each instance runs its CDP event handler on a
//! background task; the [`Browser`] handle is kept in the pool so callers can
//! open isolated pages with [`ChromiumPool::create_page`].
//!
//! Startup is best-effort and non-blocking: when no Chrome binary is available
//! (the usual self-hosted workstation case) or a launch fails, the instance is
//! skipped with a typed [`BrowserError`] logged at `warn` level. The pool still
//! constructs successfully (possibly empty), so the gateway never fails to boot
//! because of a missing browser.

use std::collections::HashMap;
use std::path::PathBuf;

use chromiumoxide::browser::{Browser, BrowserConfig};
use chromiumoxide::Page;
use futures::StreamExt;
use nexus_core::config::ChromiumInstance;
use tokio::task::JoinHandle;

use crate::error::{BrowserError, BrowserResult};

/// A pool of native Chromium instances keyed by their DevTools port.
///
/// Construct one with [`ChromiumPool::start`]. The pool is cheap to keep behind
/// an `Arc` and shared across the gateway; each [`Browser`] is `Send`/`Sync`.
pub struct ChromiumPool {
    instances: HashMap<u16, ChromiumInstanceHandle>,
}

/// One launched Chromium instance and its background CDP handler task.
pub struct ChromiumInstanceHandle {
    /// The live browser handle used to open pages.
    browser: Browser,
    /// Provider identifiers routed to this instance.
    providers: Vec<String>,
    /// Task draining the CDP event stream for this instance.
    handler_task: JoinHandle<()>,
}

impl std::fmt::Debug for ChromiumInstanceHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChromiumInstanceHandle")
            .field("providers", &self.providers)
            .field("handler_finished", &self.handler_task.is_finished())
            .finish()
    }
}

impl ChromiumInstanceHandle {
    /// Provider identifiers routed to this instance.
    #[must_use]
    pub fn providers(&self) -> &[String] {
        &self.providers
    }

    /// Whether this instance routes the given provider.
    #[must_use]
    pub fn handles_provider(&self, provider: &str) -> bool {
        self.providers.iter().any(|p| p == provider)
    }
}

impl ChromiumPool {
    /// Start a pool from the configured instances.
    ///
    /// Each instance is launched independently. Failures (missing binary, launch
    /// error) are logged and skipped, never propagated as a fatal error, so an
    /// empty or partial pool is a valid result that does not block startup. The
    /// returned error is reserved for truly unrecoverable construction issues.
    pub async fn start(instances_cfg: &[ChromiumInstance]) -> BrowserResult<Self> {
        let mut instances = HashMap::new();
        for inst in instances_cfg {
            match Self::launch_one(inst).await {
                Ok(handle) => {
                    tracing::info!(port = inst.port, "chromium instance launched");
                    instances.insert(inst.port, handle);
                }
                Err(err) => {
                    tracing::warn!(port = inst.port, error = %err, "skipping chromium instance");
                }
            }
        }
        Ok(Self { instances })
    }

    /// Launch a single instance, surfacing a typed error on failure.
    ///
    /// This is the fallible primitive behind [`ChromiumPool::start`]; tests use
    /// it to assert typed degradation (missing binary, bad path) without Chrome.
    pub async fn launch_one(inst: &ChromiumInstance) -> BrowserResult<ChromiumInstanceHandle> {
        let mut builder = BrowserConfig::builder()
            .with_head()
            .port(inst.port)
            .arg("--no-first-run")
            .arg("--remote-allow-origins=*");

        if let Some(path) = &inst.executable_path {
            let path = PathBuf::from(path);
            if !path.exists() {
                return Err(BrowserError::ConfiguredExecutableMissing {
                    port: inst.port,
                    path,
                });
            }
            builder = builder.chrome_executable(&path);
        }

        let config = builder
            .build()
            .map_err(|detail| BrowserError::ExecutableNotFound {
                port: inst.port,
                detail,
            })?;

        let (browser, handler) =
            Browser::launch(config)
                .await
                .map_err(|err| BrowserError::Launch {
                    port: inst.port,
                    message: err.to_string(),
                })?;

        let handler_task = tokio::spawn(async move {
            let mut handler = handler;
            while let Some(result) = handler.next().await {
                if result.is_err() {
                    break;
                }
            }
        });

        Ok(ChromiumInstanceHandle {
            browser,
            providers: inst.providers.clone(),
            handler_task,
        })
    }

    /// Open a new isolated page on the instance bound to `port`.
    ///
    /// Returns a typed [`BrowserError::UnknownPort`] when no instance is
    /// registered on that port, or [`BrowserError::PageCreation`] when the CDP
    /// call fails.
    pub async fn create_page(&self, port: u16) -> BrowserResult<Page> {
        let instance = self
            .instances
            .get(&port)
            .ok_or(BrowserError::UnknownPort { port })?;
        instance
            .browser
            .new_page("about:blank")
            .await
            .map_err(|err| BrowserError::PageCreation {
                port,
                message: err.to_string(),
            })
    }

    /// Open a new isolated page on `port`, inject captured cookies (JSON array
    /// of `{ name, value, domain, path, secure, http_only }`), and navigate to
    /// `url`.
    pub async fn create_page_with_cookies(
        &self,
        port: u16,
        url: &str,
        cookies_json: &[u8],
    ) -> BrowserResult<Page> {
        #[derive(serde::Deserialize)]
        struct RawCookie {
            name: String,
            value: String,
            domain: Option<String>,
            path: Option<String>,
            #[serde(default)]
            secure: bool,
            #[serde(default)]
            http_only: bool,
        }

        let page = self.create_page(port).await?;
        if let Ok(parsed) = serde_json::from_slice::<Vec<RawCookie>>(cookies_json) {
            let params: Vec<chromiumoxide::cdp::browser_protocol::network::CookieParam> = parsed
                .into_iter()
                .map(|c| {
                    let mut p = chromiumoxide::cdp::browser_protocol::network::CookieParam::new(
                        c.name, c.value,
                    );
                    p.domain = c.domain;
                    p.path = c.path;
                    p.secure = Some(c.secure);
                    p.http_only = Some(c.http_only);
                    p
                })
                .collect();
            if !params.is_empty() {
                let _ = page.set_cookies(params).await;
            }
        }
        page.goto(url)
            .await
            .map_err(|err| BrowserError::PageCreation {
                port,
                message: err.to_string(),
            })?;
        Ok(page)
    }

    /// Resolve the port whose instance routes `provider`, if any.
    #[must_use]
    pub fn port_for_provider(&self, provider: &str) -> Option<u16> {
        self.instances
            .iter()
            .find(|(_, handle)| handle.handles_provider(provider))
            .map(|(port, _)| *port)
    }

    /// Number of live instances in the pool.
    #[must_use]
    pub fn len(&self) -> usize {
        self.instances.len()
    }

    /// Whether the pool has no live instances.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.instances.is_empty()
    }

    /// Registered instance ports, sorted ascending, for status reporting.
    #[must_use]
    pub fn ports(&self) -> Vec<u16> {
        let mut ports: Vec<u16> = self.instances.keys().copied().collect();
        ports.sort_unstable();
        ports
    }

    /// A JSON status snapshot listing the live instance ports.
    #[must_use]
    pub fn get_status(&self) -> serde_json::Value {
        let ports: Vec<String> = self.ports().iter().map(ToString::to_string).collect();
        serde_json::json!({ "instances": ports, "count": self.instances.len() })
    }
}

impl Drop for ChromiumPool {
    fn drop(&mut self) {
        for handle in self.instances.values_mut() {
            handle.handler_task.abort();
        }
    }
}
