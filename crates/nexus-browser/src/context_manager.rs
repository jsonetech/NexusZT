//! Per-user browser context bookkeeping with LRU eviction.
//!
//! A "context" is an isolated browser session (its own cookies, cache and
//! storage). The manager records metadata for each live context keyed by a
//! random UUID v4 and enforces two limits from [`BrowserConfig`](nexus_core::config::BrowserConfig):
//!
//! - `max_contexts_per_user` — when a user already holds this many contexts,
//!   the oldest one (by `created_at`) is evicted before a new one is created.
//! - `ephemeral` — when `true`, [`ContextManager::clear`] can drop every context
//!   (used between requests); the flag is stored so callers can honour it.
//!
//! The manager is async-safe (`tokio::sync::Mutex`) and never panics.

use std::collections::HashMap;

use tokio::sync::Mutex;
use uuid::Uuid;

/// The automation protocol a context is driven over.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Protocol {
    /// Chrome DevTools Protocol (native Chromium).
    Cdp,
    /// WebDriver BiDi (Firefox sidecar).
    Bidi,
}

impl Protocol {
    /// Stable lowercase label for serialization.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Cdp => "cdp",
            Self::Bidi => "bidi",
        }
    }
}

/// Metadata tracked for one live context.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContextMeta {
    /// Identifier of the owning user.
    pub user_id: String,
    /// Protocol the context is driven over.
    pub protocol: Protocol,
    /// Creation instant, used for LRU ordering.
    pub created_at: std::time::Instant,
}

/// Tracks live per-user contexts and evicts the oldest to honour limits.
pub struct ContextManager {
    contexts: Mutex<HashMap<String, ContextMeta>>,
    max_per_user: usize,
    ephemeral: bool,
}

impl ContextManager {
    /// Build a manager with the given per-user limit and ephemeral flag.
    #[must_use]
    pub fn new(max_per_user: usize, ephemeral: bool) -> Self {
        Self {
            contexts: Mutex::new(HashMap::new()),
            max_per_user,
            ephemeral,
        }
    }

    /// The configured maximum number of concurrent contexts per user.
    #[must_use]
    pub fn max_per_user(&self) -> usize {
        self.max_per_user
    }

    /// Whether contexts are discarded between requests.
    #[must_use]
    pub fn ephemeral(&self) -> bool {
        self.ephemeral
    }

    /// Create a context for `user_id`, evicting the oldest if at the limit.
    ///
    /// Returns the new context's UUID (v4) string. When `max_per_user` is zero
    /// the user is capped at one live context: the oldest is evicted first, so
    /// the invariant "at most `max(1, max_per_user)` per user" holds.
    pub async fn create_context(&self, user_id: &str, protocol: Protocol) -> String {
        let mut contexts = self.contexts.lock().await;
        let limit = self.max_per_user.max(1);
        let user_count = contexts
            .values()
            .filter(|meta| meta.user_id == user_id)
            .count();
        if user_count >= limit {
            if let Some(oldest_id) = contexts
                .iter()
                .filter(|(_, meta)| meta.user_id == user_id)
                .min_by_key(|(_, meta)| meta.created_at)
                .map(|(id, _)| id.clone())
            {
                contexts.remove(&oldest_id);
            }
        }
        let id = Uuid::new_v4().to_string();
        contexts.insert(
            id.clone(),
            ContextMeta {
                user_id: user_id.to_owned(),
                protocol,
                created_at: std::time::Instant::now(),
            },
        );
        id
    }

    /// Look up a context's metadata by id.
    pub async fn get(&self, id: &str) -> Option<ContextMeta> {
        self.contexts.lock().await.get(id).cloned()
    }

    /// Remove a single context by id, returning its metadata if present.
    pub async fn remove(&self, id: &str) -> Option<ContextMeta> {
        self.contexts.lock().await.remove(id)
    }

    /// Total number of live contexts across all users.
    pub async fn len(&self) -> usize {
        self.contexts.lock().await.len()
    }

    /// Whether no contexts are live.
    pub async fn is_empty(&self) -> bool {
        self.contexts.lock().await.is_empty()
    }

    /// Drop every context (used when `ephemeral` is set, between requests).
    pub async fn clear(&self) {
        self.contexts.lock().await.clear();
    }

    /// A JSON snapshot of active contexts grouped by user.
    pub async fn get_active_contexts(&self) -> serde_json::Value {
        let contexts = self.contexts.lock().await;
        let mut details: HashMap<String, usize> = HashMap::new();
        for meta in contexts.values() {
            *details.entry(meta.user_id.clone()).or_insert(0) += 1;
        }
        serde_json::json!({
            "total_users": details.len(),
            "total_contexts": contexts.len(),
            "details": details,
        })
    }
}
