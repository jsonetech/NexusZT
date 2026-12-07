//! Per-provider token-savings estimation.
//!
//! [`TokenSavingsEstimator`] compares the token cost of a "before" string (the
//! original JSON) against an "after" string (the compressed TOON) and reports
//! the estimated savings. The default build uses a cheap char/4 heuristic that
//! never fails. Real tokenizers are opt-in:
//!
//! - `tiktoken` feature: OpenAI `o200k_base` via `tiktoken-rs`.
//! - `tokenizers` feature: an open-weight tokenizer loaded from a local
//!   `tokenizer.json` via HuggingFace `tokenizers`.
//!
//! A tokenizer that cannot be loaded is reported as a typed
//! [`ContextError::TokenizerUnavailable`] by [`TokenSavingsEstimator::try_new`];
//! [`TokenSavingsEstimator::or_heuristic`] degrades to the heuristic instead.
//! Nothing here panics.

use serde_json::Value;

use crate::error::ContextError;

/// The provider whose tokenizer should be used for estimation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Provider {
    /// OpenAI models tokenized with `o200k_base` (requires the `tiktoken` feature).
    OpenAi,
    /// Open-weight models tokenized from a local `tokenizer.json` path or id
    /// (requires the `tokenizers` feature).
    OpenWeight {
        /// Path or identifier of the HuggingFace tokenizer to load.
        tokenizer: String,
    },
}

impl Provider {
    /// Stable label for logging and error messages.
    #[must_use]
    pub fn label(&self) -> &str {
        match self {
            Self::OpenAi => "openai",
            Self::OpenWeight { .. } => "open-weight",
        }
    }
}

/// Estimated token counts before and after compression.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TokenEstimate {
    /// Estimated tokens in the "before" text.
    pub before: usize,
    /// Estimated tokens in the "after" text.
    pub after: usize,
    /// Estimated tokens saved (`before - after`, saturating at zero).
    pub saved: usize,
}

/// The active token-counting backend.
enum Backend {
    Heuristic,
    #[cfg(feature = "tiktoken")]
    Tiktoken(Box<tiktoken_rs::CoreBPE>),
    #[cfg(feature = "tokenizers")]
    Hf(Box<tokenizers::Tokenizer>),
}

impl std::fmt::Debug for Backend {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Backend::Heuristic => f.write_str("Backend::Heuristic"),
            #[cfg(feature = "tiktoken")]
            Backend::Tiktoken(_) => f.write_str("Backend::Tiktoken(..)"),
            #[cfg(feature = "tokenizers")]
            Backend::Hf(_) => f.write_str("Backend::Hf(..)"),
        }
    }
}

/// Estimates token savings for a provider using the best available tokenizer.
pub struct TokenSavingsEstimator {
    provider: Provider,
    backend: Backend,
}

impl std::fmt::Debug for TokenSavingsEstimator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TokenSavingsEstimator")
            .field("provider", &self.provider)
            .field("backend", &self.backend)
            .finish()
    }
}

impl TokenSavingsEstimator {
    /// Build an estimator that always uses the char/4 heuristic.
    #[must_use]
    pub fn heuristic(provider: Provider) -> Self {
        Self {
            provider,
            backend: Backend::Heuristic,
        }
    }

    /// Build an estimator backed by a real tokenizer for `provider`.
    ///
    /// # Errors
    ///
    /// Returns [`ContextError::TokenizerUnavailable`] when the required feature
    /// is disabled or the tokenizer cannot be loaded.
    pub fn try_new(provider: &Provider) -> Result<Self, ContextError> {
        let backend = match provider {
            Provider::OpenAi => load_openai()?,
            Provider::OpenWeight { .. } => load_open_weight(provider)?,
        };
        Ok(Self {
            provider: provider.clone(),
            backend,
        })
    }

    /// Build an estimator for `provider`, falling back to the heuristic when a
    /// real tokenizer cannot be loaded. Never fails.
    #[must_use]
    pub fn or_heuristic(provider: &Provider) -> Self {
        match Self::try_new(provider) {
            Ok(estimator) => estimator,
            Err(_) => Self::heuristic(provider.clone()),
        }
    }

    /// The provider this estimator was built for.
    #[must_use]
    pub fn provider(&self) -> &Provider {
        &self.provider
    }

    /// Estimate token counts for `before` and `after` and their difference.
    #[must_use]
    pub fn estimate(&self, before: &str, after: &str) -> TokenEstimate {
        let before_tokens = self.count(before);
        let after_tokens = self.count(after);
        TokenEstimate {
            before: before_tokens,
            after: after_tokens,
            saved: before_tokens.saturating_sub(after_tokens),
        }
    }

    /// Estimate token savings between two JSON values.
    ///
    /// # Errors
    ///
    /// Returns [`ContextError::Json`] when either value cannot be serialized to
    /// compact JSON.
    pub fn estimate_json(
        &self,
        before: &Value,
        after: &Value,
    ) -> Result<TokenEstimate, ContextError> {
        let before = serde_json::to_string(before)?;
        let after = serde_json::to_string(after)?;
        Ok(self.estimate(&before, &after))
    }

    fn count(&self, text: &str) -> usize {
        match &self.backend {
            Backend::Heuristic => heuristic_token_count(text),
            #[cfg(feature = "tiktoken")]
            Backend::Tiktoken(bpe) => bpe.encode_with_special_tokens(text).len(),
            #[cfg(feature = "tokenizers")]
            Backend::Hf(tokenizer) => tokenizer
                .encode(text, true)
                .map(|encoding| encoding.len())
                .unwrap_or_else(|_| heuristic_token_count(text)),
        }
    }
}

/// Cheap heuristic token count: roughly one token per four characters.
#[must_use]
pub fn heuristic_token_count(text: &str) -> usize {
    text.chars().count().div_ceil(4)
}

#[cfg(feature = "tiktoken")]
fn load_openai() -> Result<Backend, ContextError> {
    tiktoken_rs::o200k_base()
        .map(|bpe| Backend::Tiktoken(Box::new(bpe)))
        .map_err(|e| ContextError::TokenizerUnavailable {
            provider: "openai".to_owned(),
            detail: e.to_string(),
        })
}

#[cfg(not(feature = "tiktoken"))]
fn load_openai() -> Result<Backend, ContextError> {
    Err(ContextError::TokenizerUnavailable {
        provider: "openai".to_owned(),
        detail: "the 'tiktoken' cargo feature is not enabled".to_owned(),
    })
}

#[cfg(feature = "tokenizers")]
fn load_open_weight(provider: &Provider) -> Result<Backend, ContextError> {
    let Provider::OpenWeight { tokenizer } = provider else {
        return Err(ContextError::TokenizerUnavailable {
            provider: provider.label().to_owned(),
            detail: "open-weight backend requires a tokenizer path".to_owned(),
        });
    };
    tokenizers::Tokenizer::from_file(tokenizer)
        .map(|t| Backend::Hf(Box::new(t)))
        .map_err(|e| ContextError::TokenizerUnavailable {
            provider: "open-weight".to_owned(),
            detail: e.to_string(),
        })
}

#[cfg(not(feature = "tokenizers"))]
fn load_open_weight(provider: &Provider) -> Result<Backend, ContextError> {
    Err(ContextError::TokenizerUnavailable {
        provider: provider.label().to_owned(),
        detail: "the 'tokenizers' cargo feature is not enabled".to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn heuristic_path_reports_savings() {
        let estimator = TokenSavingsEstimator::heuristic(Provider::OpenAi);
        // 400 chars before vs. 40 chars after => 100 vs. 10 heuristic tokens.
        let before = "x".repeat(400);
        let after = "y".repeat(40);
        let estimate = estimator.estimate(&before, &after);
        assert_eq!(estimate.before, 100);
        assert_eq!(estimate.after, 10);
        assert_eq!(estimate.saved, 90);
    }

    #[test]
    fn heuristic_token_count_is_ceil_of_chars_over_four() {
        assert_eq!(heuristic_token_count(""), 0);
        assert_eq!(heuristic_token_count("abcd"), 1);
        assert_eq!(heuristic_token_count("abcde"), 2);
    }

    #[test]
    fn unavailable_tokenizer_is_a_typed_error() {
        // Without the real-tokenizer features the constructor reports a typed
        // error instead of panicking.
        let error = TokenSavingsEstimator::try_new(&Provider::OpenAi)
            .expect_err("tokenizer should be unavailable in the default build");
        assert!(matches!(error, ContextError::TokenizerUnavailable { .. }));
    }

    #[test]
    fn or_heuristic_degrades_gracefully() {
        let estimator = TokenSavingsEstimator::or_heuristic(&Provider::OpenWeight {
            tokenizer: "does-not-exist.json".to_owned(),
        });
        // The estimator still produces a usable (heuristic) estimate.
        let estimate = estimator.estimate("abcdefgh", "abcd");
        assert_eq!(estimate.before, 2);
        assert_eq!(estimate.after, 1);
        assert_eq!(estimate.saved, 1);
    }

    #[test]
    fn estimate_json_serializes_both_values() {
        let estimator = TokenSavingsEstimator::heuristic(Provider::OpenAi);
        let before = json!({ "k": "v".repeat(200) });
        let after = json!({ "k": "v" });
        let estimate = estimator
            .estimate_json(&before, &after)
            .expect("serialization should succeed");
        assert!(estimate.before > estimate.after);
        assert!(estimate.saved > 0);
    }

    #[test]
    fn provider_labels_are_stable() {
        assert_eq!(Provider::OpenAi.label(), "openai");
        assert_eq!(
            Provider::OpenWeight {
                tokenizer: "x".to_owned()
            }
            .label(),
            "open-weight"
        );
    }
}
