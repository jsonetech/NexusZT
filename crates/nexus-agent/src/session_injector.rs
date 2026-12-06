//! Session context injection with TOON formatting, server-side validation, and
//! per-provider disable.
//!
//! [`SessionInjector`] turns a [`serde_json::Value`] context payload into an
//! optional [`Injection`] for a provider's agent session. It supports three
//! modes ([`InjectionMode`]) and enforces server-side limits (maximum nesting
//! depth, maximum characters, and a 64 KiB byte cap) before any text is
//! produced, so an oversized or pathological payload is rejected with a typed
//! [`InjectionError`] rather than injected. Injection can be disabled outright
//! for specific providers.
//!
//! The injector only *builds* the text to inject; it does not mutate any agent
//! session. Wiring the returned [`Injection`] into a concrete session is the
//! caller's responsibility, which keeps this component independent of the
//! Strands agent loop.

use std::collections::HashSet;

use serde_json::Value;
use toon_format::{encode, EncodeOptions};

use crate::toon::{Representation, ToonContextFormatter, ToonFormatError};

/// How a [`SessionInjector`] treats context payloads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InjectionMode {
    /// Never inject context.
    Off,
    /// Always emit TOON, without a round-trip check.
    ToonAlways,
    /// Emit TOON only when it round-trips exactly; otherwise fall back to
    /// compact JSON.
    ToonSafeRoundTrip,
}

impl InjectionMode {
    /// Stable lowercase label for serialization and logging.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::ToonAlways => "toon-always",
            Self::ToonSafeRoundTrip => "toon-safe-round-trip",
        }
    }
}

/// Server-side limits applied before an injection is produced.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InjectionLimits {
    /// Maximum nesting depth of the context value.
    pub max_depth: usize,
    /// Maximum number of characters in the formatted text.
    pub max_chars: usize,
    /// Maximum number of UTF-8 bytes in the formatted text (the 64 KiB cap).
    pub max_bytes: usize,
}

impl Default for InjectionLimits {
    fn default() -> Self {
        Self {
            max_depth: 64,
            max_chars: 64 * 1024,
            max_bytes: 64 * 1024,
        }
    }
}

/// A formatted context ready to inject into a provider session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Injection {
    /// Provider the injection targets.
    pub provider: String,
    /// Representation that was produced.
    pub representation: Representation,
    /// Text to inject.
    pub text: String,
}

/// Errors produced while building an injection.
#[derive(Debug, thiserror::Error)]
pub enum InjectionError {
    /// Context nesting depth exceeds the configured limit.
    #[error("context depth {actual} exceeds limit {limit}")]
    DepthExceeded {
        /// Observed nesting depth.
        actual: usize,
        /// Configured maximum depth.
        limit: usize,
    },

    /// Formatted text length exceeds the configured character limit.
    #[error("context length {actual} exceeds limit {limit}")]
    LengthExceeded {
        /// Observed character count.
        actual: usize,
        /// Configured maximum character count.
        limit: usize,
    },

    /// Formatted text size exceeds the configured byte cap.
    #[error("context size {actual} bytes exceeds limit {limit} bytes")]
    SizeExceeded {
        /// Observed byte length.
        actual: usize,
        /// Configured maximum byte length.
        limit: usize,
    },

    /// TOON formatting failed.
    #[error("formatting failed: {0}")]
    Format(#[from] ToonFormatError),
}

/// Injects formatted context into provider sessions under a fixed mode.
pub struct SessionInjector {
    mode: InjectionMode,
    formatter: ToonContextFormatter,
    limits: InjectionLimits,
    disabled_providers: HashSet<String>,
}

impl SessionInjector {
    /// Build an injector with the given `mode` and default limits.
    #[must_use]
    pub fn new(mode: InjectionMode) -> Self {
        Self {
            mode,
            formatter: ToonContextFormatter::new(),
            limits: InjectionLimits::default(),
            disabled_providers: HashSet::new(),
        }
    }

    /// Override the server-side limits.
    #[must_use]
    pub fn with_limits(mut self, limits: InjectionLimits) -> Self {
        self.limits = limits;
        self
    }

    /// Disable injection for `provider`.
    #[must_use]
    pub fn disable_provider(mut self, provider: impl Into<String>) -> Self {
        self.disabled_providers.insert(provider.into());
        self
    }

    /// The active injection mode.
    #[must_use]
    pub fn mode(&self) -> InjectionMode {
        self.mode
    }

    /// Build the injection for `provider` and `context`.
    ///
    /// Returns `Ok(None)` when the mode is [`InjectionMode::Off`] or injection
    /// is disabled for `provider`. Otherwise the context is validated against
    /// the configured limits and formatted according to the mode.
    ///
    /// # Errors
    ///
    /// Returns [`InjectionError::DepthExceeded`], [`InjectionError::LengthExceeded`],
    /// or [`InjectionError::SizeExceeded`] when a limit is violated, and
    /// [`InjectionError::Format`] when TOON formatting fails.
    pub fn inject(
        &self,
        provider: &str,
        context: &Value,
    ) -> Result<Option<Injection>, InjectionError> {
        if self.mode == InjectionMode::Off || self.disabled_providers.contains(provider) {
            return Ok(None);
        }

        let depth = value_depth(context);
        if depth > self.limits.max_depth {
            return Err(InjectionError::DepthExceeded {
                actual: depth,
                limit: self.limits.max_depth,
            });
        }

        let (representation, text) = match self.mode {
            InjectionMode::Off => return Ok(None),
            InjectionMode::ToonAlways => {
                let toon =
                    encode(context, &EncodeOptions::default()).map_err(ToonFormatError::Toon)?;
                (Representation::Toon, toon)
            }
            InjectionMode::ToonSafeRoundTrip => {
                let formatted = self.formatter.format(context)?;
                (formatted.representation, formatted.text)
            }
        };

        let chars = text.chars().count();
        if chars > self.limits.max_chars {
            return Err(InjectionError::LengthExceeded {
                actual: chars,
                limit: self.limits.max_chars,
            });
        }
        if text.len() > self.limits.max_bytes {
            return Err(InjectionError::SizeExceeded {
                actual: text.len(),
                limit: self.limits.max_bytes,
            });
        }

        Ok(Some(Injection {
            provider: provider.to_owned(),
            representation,
            text,
        }))
    }
}

/// Compute the maximum nesting depth of a JSON value.
///
/// Scalars have depth 0; arrays and objects add one level over their deepest
/// child, so an empty array or object has depth 1.
#[must_use]
pub fn value_depth(value: &Value) -> usize {
    match value {
        Value::Array(items) => 1 + items.iter().map(value_depth).max().unwrap_or(0),
        Value::Object(map) => 1 + map.values().map(value_depth).max().unwrap_or(0),
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn tabular() -> Value {
        json!({
            "users": [
                { "id": 1, "name": "Alice" },
                { "id": 2, "name": "Bob" }
            ]
        })
    }

    #[test]
    fn off_mode_never_injects() {
        let injector = SessionInjector::new(InjectionMode::Off);
        assert_eq!(
            injector
                .inject("kimi", &tabular())
                .expect("off should not fail"),
            None
        );
    }

    #[test]
    fn toon_always_emits_toon() {
        let injector = SessionInjector::new(InjectionMode::ToonAlways);
        let injection = injector
            .inject("kimi", &tabular())
            .expect("injection should succeed")
            .expect("an injection should be produced");

        assert_eq!(injection.representation, Representation::Toon);
        assert_eq!(injection.provider, "kimi");
        assert!(injection.text.contains("users"));
    }

    #[test]
    fn toon_safe_round_trip_emits_toon_for_clean_values() {
        let injector = SessionInjector::new(InjectionMode::ToonSafeRoundTrip);
        let injection = injector
            .inject("kimi", &tabular())
            .expect("injection should succeed")
            .expect("an injection should be produced");

        assert_eq!(injection.representation, Representation::Toon);
    }

    #[test]
    fn toon_safe_round_trip_falls_back_to_json_on_mismatch() {
        let injector = SessionInjector::new(InjectionMode::ToonSafeRoundTrip);
        let injection = injector
            .inject("kimi", &json!({ "score": 100000.0 }))
            .expect("injection should succeed")
            .expect("an injection should be produced");

        assert_eq!(injection.representation, Representation::Json);
    }

    #[test]
    fn rejects_context_deeper_than_the_limit() {
        let injector =
            SessionInjector::new(InjectionMode::ToonSafeRoundTrip).with_limits(InjectionLimits {
                max_depth: 2,
                ..InjectionLimits::default()
            });
        let deep = json!({ "a": { "b": { "c": 1 } } });

        let error = injector
            .inject("kimi", &deep)
            .expect_err("deep context must be rejected");

        assert!(matches!(
            error,
            InjectionError::DepthExceeded {
                actual: 3,
                limit: 2
            }
        ));
    }

    #[test]
    fn rejects_oversized_formatted_text() {
        let injector =
            SessionInjector::new(InjectionMode::ToonAlways).with_limits(InjectionLimits {
                max_chars: 5,
                ..InjectionLimits::default()
            });

        let error = injector
            .inject("kimi", &tabular())
            .expect_err("oversized context must be rejected");

        assert!(matches!(error, InjectionError::LengthExceeded { .. }));
    }

    #[test]
    fn rejects_oversized_byte_length() {
        let injector =
            SessionInjector::new(InjectionMode::ToonAlways).with_limits(InjectionLimits {
                max_bytes: 4,
                ..InjectionLimits::default()
            });

        let error = injector
            .inject("kimi", &tabular())
            .expect_err("oversized context must be rejected");

        assert!(matches!(error, InjectionError::SizeExceeded { .. }));
    }

    #[test]
    fn per_provider_disable_skips_injection() {
        let injector = SessionInjector::new(InjectionMode::ToonAlways).disable_provider("deepseek");

        assert_eq!(
            injector
                .inject("deepseek", &tabular())
                .expect("disabled provider should not fail"),
            None
        );
        assert!(injector
            .inject("kimi", &tabular())
            .expect("other providers still inject")
            .is_some());
    }

    #[test]
    fn mode_labels_are_stable() {
        assert_eq!(InjectionMode::Off.as_str(), "off");
        assert_eq!(InjectionMode::ToonAlways.as_str(), "toon-always");
        assert_eq!(
            InjectionMode::ToonSafeRoundTrip.as_str(),
            "toon-safe-round-trip"
        );
    }

    #[test]
    fn value_depth_counts_nesting_levels() {
        assert_eq!(value_depth(&json!(1)), 0);
        assert_eq!(value_depth(&json!([])), 1);
        assert_eq!(value_depth(&json!({ "a": { "b": 1 } })), 2);
    }
}
