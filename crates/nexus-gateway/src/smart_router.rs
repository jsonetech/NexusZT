//! Smart complexity routing and declarative fallback-chain resolution.

use nexus_context::heuristic_token_count;
use nexus_core::config::RoutingConfig;

/// Complexity tier assigned to a prompt when `model = "auto"` or `"smart"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PromptTier {
    /// Short, non-code prompt suitable for fast/cheap models.
    Light,
    /// Long, code-heavy, or reasoning prompt routed to frontier models.
    Heavy,
}

/// Classify prompt complexity using token length, code fences, and reasoning
/// cues.
#[must_use]
pub fn classify_prompt_complexity(prompt: &str, token_threshold: usize) -> PromptTier {
    let tokens = heuristic_token_count(prompt);
    if tokens >= token_threshold || prompt.contains("```") {
        return PromptTier::Heavy;
    }
    let lower = prompt.to_ascii_lowercase();
    let heavy_keywords = [
        "architect",
        "refactor",
        "debug",
        "stack trace",
        "implement",
        "proof",
        "security audit",
    ];
    if heavy_keywords.iter().any(|kw| lower.contains(kw)) {
        PromptTier::Heavy
    } else {
        PromptTier::Light
    }
}

/// Resolve the ordered list of candidate models/sessions to try for a request.
///
/// Combines Smart Routing (`auto` / `smart`) with `cfg.fallback_chains`.
#[must_use]
pub fn resolve_candidate_chain(
    requested_model: &str,
    prompt: &str,
    cfg: &RoutingConfig,
) -> Vec<String> {
    let trimmed = requested_model.trim();
    let primary = if trimmed.eq_ignore_ascii_case("auto") || trimmed.eq_ignore_ascii_case("smart") {
        match classify_prompt_complexity(prompt, cfg.smart_token_threshold) {
            PromptTier::Light => cfg.smart_light_model.clone(),
            PromptTier::Heavy => cfg.smart_heavy_model.clone(),
        }
    } else {
        trimmed.to_owned()
    };

    let mut chain = Vec::new();
    if !primary.is_empty() {
        chain.push(primary.clone());
    }

    if let Some(configured) = cfg.fallback_chains.get(&primary) {
        for item in configured {
            if !chain.contains(item) {
                chain.push(item.clone());
            }
        }
    } else if primary.is_empty()
        || trimmed.eq_ignore_ascii_case("auto")
        || trimmed.eq_ignore_ascii_case("smart")
    {
        if let Some(default_chain) = cfg.fallback_chains.get("default") {
            for item in default_chain {
                if !chain.contains(item) {
                    chain.push(item.clone());
                }
            }
        }
    }

    chain
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smart_router_classifies_light_vs_heavy_and_resolves_fallback_chain() {
        let mut cfg = RoutingConfig::default();
        cfg.fallback_chains.insert(
            "claude-web".to_owned(),
            vec!["chatgpt-web".to_owned(), "kimi-k3.1-pro".to_owned()],
        );

        assert_eq!(
            classify_prompt_complexity("Summarize this in 2 bullets", 600),
            PromptTier::Light
        );
        assert_eq!(
            classify_prompt_complexity("Please refactor:\n```rust\nfn main(){}\n```", 600),
            PromptTier::Heavy
        );

        let chain = resolve_candidate_chain("auto", "Refactor ```rust\nfn x(){}\n```", &cfg);
        assert_eq!(chain, vec!["claude-web", "chatgpt-web", "kimi-k3.1-pro"]);
    }
}
