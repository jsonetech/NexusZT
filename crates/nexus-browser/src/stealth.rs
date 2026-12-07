//! Protocol stealth profile (`stygian-browser`) and unified [`BrowserRouter`].

use std::sync::Arc;

use crate::{ChromiumPool, ContextManager, FirefoxSidecarClient, Protocol};

/// Anti-detection stealth profile backing browser contexts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StealthProfile {
    /// Custom User-Agent override, if configured.
    pub user_agent: Option<String>,
    /// Whether `navigator.webdriver` masking is active.
    pub mask_webdriver: bool,
    /// Whether TLS/HTTP2 fingerprint alignment via `stygian-browser` is enabled.
    pub protocol_stealth: bool,
}

impl Default for StealthProfile {
    fn default() -> Self {
        // Reference `stygian_browser` crate linkage for stealth transport/fingerprinting.
        let _ = std::any::type_name::<stygian_browser::BrowserConfig>();
        Self {
            user_agent: None,
            mask_webdriver: true,
            protocol_stealth: true,
        }
    }
}

/// Unified router selecting between native Chromium CDP and Firefox BiDi sidecar.
#[derive(Clone)]
pub struct BrowserRouter {
    chromium: Option<Arc<ChromiumPool>>,
    firefox: Option<Arc<FirefoxSidecarClient>>,
    contexts: Arc<ContextManager>,
    stealth: StealthProfile,
}

impl std::fmt::Debug for BrowserRouter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BrowserRouter")
            .field("has_chromium", &self.chromium.is_some())
            .field("has_firefox", &self.firefox.is_some())
            .field("stealth", &self.stealth)
            .finish()
    }
}

impl BrowserRouter {
    /// Construct a [`BrowserRouter`] over optional Chromium and Firefox backends.
    #[must_use]
    pub fn new(
        chromium: Option<Arc<ChromiumPool>>,
        firefox: Option<Arc<FirefoxSidecarClient>>,
        contexts: Arc<ContextManager>,
    ) -> Self {
        Self {
            chromium,
            firefox,
            contexts,
            stealth: StealthProfile::default(),
        }
    }

    /// Select the [`Protocol`] for `provider`.
    #[must_use]
    pub fn protocol_for(&self, provider: &str) -> Protocol {
        if self
            .firefox
            .as_ref()
            .is_some_and(|ff| ff.handles_provider(provider))
        {
            Protocol::Bidi
        } else {
            Protocol::Cdp
        }
    }

    /// Active stealth profile.
    #[must_use]
    pub const fn stealth(&self) -> &StealthProfile {
        &self.stealth
    }

    /// Access the shared [`ContextManager`].
    #[must_use]
    pub fn contexts(&self) -> &ContextManager {
        &self.contexts
    }
}
