// SPDX-License-Identifier: Apache-2.0
//! Clean-room pure-Rust token-budgeted context assembler inspired by
//! `deepseek-ai/deepseek-harness` (`packages/context`, MIT).

use serde::{Deserialize, Serialize};

/// Packing priority for one context window section (lower drops first).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContextPriority {
    Optional = 1,
    History = 2,
    Plan = 3,
    Goal = 4,
    System = 5,
}

/// One candidate section competing for room inside the context budget.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContextSection {
    pub id: String,
    pub priority: ContextPriority,
    pub content: String,
    pub estimated_tokens: usize,
}

/// Budget constraints applied when assembling a model-visible prompt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContextBudget {
    pub max_tokens: usize,
}

/// Deterministic context packing outcome.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssembledContext {
    pub included: Vec<ContextSection>,
    pub dropped_ids: Vec<String>,
    pub used_tokens: usize,
    pub max_tokens: usize,
}

/// Packs `sections` into `budget.max_tokens` deterministically, keeping highest
/// priority sections first and recording every dropped section ID.
pub fn assemble_context(mut sections: Vec<ContextSection>, budget: ContextBudget) -> AssembledContext {
    sections.sort_by(|a, b| b.priority.cmp(&a.priority).then_with(|| a.id.cmp(&b.id)));
    let mut included = Vec::new();
    let mut dropped_ids = Vec::new();
    let mut used_tokens = 0usize;

    for sec in sections {
        if used_tokens.saturating_add(sec.estimated_tokens) <= budget.max_tokens {
            used_tokens = used_tokens.saturating_add(sec.estimated_tokens);
            included.push(sec);
        } else {
            dropped_ids.push(sec.id);
        }
    }

    AssembledContext {
        included,
        dropped_ids,
        used_tokens,
        max_tokens: budget.max_tokens,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assemble_context_prioritizes_system_and_goal_within_budget() {
        let sections = vec![
            ContextSection { id: "hist".into(), priority: ContextPriority::History, content: "old".into(), estimated_tokens: 60 },
            ContextSection { id: "sys".into(), priority: ContextPriority::System, content: "rules".into(), estimated_tokens: 30 },
            ContextSection { id: "goal".into(), priority: ContextPriority::Goal, content: "ship".into(), estimated_tokens: 20 },
            ContextSection { id: "opt".into(), priority: ContextPriority::Optional, content: "tip".into(), estimated_tokens: 10 },
        ];
        let res = assemble_context(sections, ContextBudget { max_tokens: 55 });
        assert_eq!(res.used_tokens, 50);
        assert_eq!(res.included.len(), 2);
        assert_eq!(res.included[0].id, "sys");
        assert_eq!(res.included[1].id, "goal");
        assert_eq!(res.dropped_ids, vec!["hist", "opt"]);
    }
}
