// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`packages/core/system-prompt`, MIT).
//!
//! Enforces every documented invariant:
//! - Deterministic ordering by `(order, name)`.
//! - Nearest-scope shadowing (higher numeric `scope_depth` wins; within the
//!   same scope, the latest registration wins).
//! - Exclusive `complete: true` enforcement (two effective complete sections
//!   fail assembly with [`SystemPromptError::MultipleCompleteSections`]).
//! - Opt-in literal text (`interpolate: false`) vs `{{var}}` interpolation.
//! - Cache-safe `PromptContext` contributions with `required: true` surviving
//!   runtime-context suppression.

use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// One contributed section of the system prompt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PromptSection {
    pub name: String,
    pub order: i32,
    pub text: String,
    #[serde(default = "default_true")]
    pub interpolate: bool,
    #[serde(default)]
    pub complete: bool,
    #[serde(default)]
    pub replacement: Option<String>,
    #[serde(default)]
    pub retirement: Option<String>,
    #[serde(default)]
    pub scope_depth: u32,
}

/// Dynamic model context materialized as a durable user-role snapshot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PromptContext {
    pub name: String,
    pub order: i32,
    pub text: String,
    #[serde(default = "default_true")]
    pub interpolate: bool,
    #[serde(default)]
    pub required: bool,
    #[serde(default)]
    pub scope_depth: u32,
}

fn default_true() -> bool {
    true
}

/// Resolved section output returned by [`SystemPromptRegistry::assemble`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssembledSection {
    pub name: String,
    pub order: i32,
    pub text: String,
    pub complete: bool,
}

/// Resolved dynamic context output returned by [`SystemPromptRegistry::assemble`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssembledContext {
    pub name: String,
    pub order: i32,
    pub text: String,
}

/// Complete deterministic prompt assembly snapshot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PromptAssembly {
    pub sections: Vec<AssembledSection>,
    pub contexts: Vec<AssembledContext>,
    pub rendered_system_prompt: String,
    pub rendered_context: String,
    pub used_complete_section: Option<String>,
}

/// Errors produced by [`SystemPromptRegistry`].
#[derive(Debug, Error, PartialEq, Eq)]
pub enum SystemPromptError {
    #[error("prompt section or context name must not be empty")]
    EmptyName,
    #[error("multiple effective complete system-prompt sections: {0:?}")]
    MultipleCompleteSections(Vec<String>),
}

/// Interpolates `{{key}}` placeholders when `enabled` is `true`, then trims
/// outer whitespace while preserving interior whitespace.
#[must_use]
pub fn interpolate_vars(text: &str, vars: &HashMap<String, String>, enabled: bool) -> String {
    if !enabled {
        return text.trim().to_owned();
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        let after_open = &rest[start + 2..];
        if let Some(end) = after_open.find("}}") {
            let key = after_open[..end].trim();
            if let Some(val) = vars.get(key) {
                out.push_str(val);
            } else {
                out.push_str(&rest[start..start + 2 + end + 2]);
            }
            rest = &after_open[end + 2..];
        } else {
            out.push_str(&rest[start..]);
            rest = "";
        }
    }
    out.push_str(rest);
    out.trim().to_owned()
}

/// Scope-aware registry for system-prompt sections and dynamic contexts.
#[derive(Debug, Clone, Default)]
pub struct SystemPromptRegistry {
    sections: Vec<(u64, PromptSection)>,
    contexts: Vec<(u64, PromptContext)>,
    next_seq: u64,
    suppress_optional_context: bool,
}

impl SystemPromptRegistry {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_section(&mut self, section: PromptSection) -> Result<u64, SystemPromptError> {
        if section.name.trim().is_empty() {
            return Err(SystemPromptError::EmptyName);
        }
        let seq = self.next_seq;
        self.next_seq = self.next_seq.saturating_add(1);
        self.sections.push((seq, section));
        Ok(seq)
    }

    pub fn add_context(&mut self, context: PromptContext) -> Result<u64, SystemPromptError> {
        if context.name.trim().is_empty() {
            return Err(SystemPromptError::EmptyName);
        }
        let seq = self.next_seq;
        self.next_seq = self.next_seq.saturating_add(1);
        self.contexts.push((seq, context));
        Ok(seq)
    }

    pub fn set_suppress_optional_context(&mut self, suppress: bool) {
        self.suppress_optional_context = suppress;
    }

    /// Assembles effective sections and contexts in deterministic order.
    pub fn assemble(
        &self,
        vars: &HashMap<String, String>,
    ) -> Result<PromptAssembly, SystemPromptError> {
        // Resolve nearest scope (highest scope_depth), breaking ties by latest registration seq.
        let mut winning_sections: BTreeMap<&str, (u32, u64, &PromptSection)> = BTreeMap::new();
        for (seq, sec) in &self.sections {
            match winning_sections.get(sec.name.as_str()) {
                Some(&(d, s, _)) if (d, s) > (sec.scope_depth, *seq) => {}
                _ => {
                    winning_sections.insert(sec.name.as_str(), (sec.scope_depth, *seq, sec));
                }
            }
        }

        let mut complete_names: Vec<String> = winning_sections
            .values()
            .filter(|(_, _, s)| s.complete)
            .map(|(_, _, s)| s.name.clone())
            .collect();
        complete_names.sort();
        if complete_names.len() > 1 {
            return Err(SystemPromptError::MultipleCompleteSections(complete_names));
        }

        let mut resolved_sections: Vec<AssembledSection> = if let Some(complete_name) =
            complete_names.first()
        {
            let (_, _, s) = winning_sections[complete_name.as_str()];
            vec![AssembledSection {
                name: s.name.clone(),
                order: s.order,
                text: interpolate_vars(&s.text, vars, s.interpolate),
                complete: true,
            }]
        } else {
            let mut list: Vec<AssembledSection> = winning_sections
                .values()
                .map(|(_, _, s)| AssembledSection {
                    name: s.name.clone(),
                    order: s.order,
                    text: interpolate_vars(&s.text, vars, s.interpolate),
                    complete: false,
                })
                .filter(|s| !s.text.is_empty())
                .collect();
            list.sort_by(|a, b| a.order.cmp(&b.order).then_with(|| a.name.cmp(&b.name)));
            list
        };
        if let Some(only) = resolved_sections.first() {
            if only.complete && only.text.is_empty() {
                resolved_sections.clear();
            }
        }

        let mut winning_ctx: BTreeMap<&str, (u32, u64, &PromptContext)> = BTreeMap::new();
        for (seq, ctx) in &self.contexts {
            if self.suppress_optional_context && !ctx.required {
                continue;
            }
            match winning_ctx.get(ctx.name.as_str()) {
                Some(&(d, s, _)) if (d, s) > (ctx.scope_depth, *seq) => {}
                _ => {
                    winning_ctx.insert(ctx.name.as_str(), (ctx.scope_depth, *seq, ctx));
                }
            }
        }
        let mut resolved_contexts: Vec<AssembledContext> = winning_ctx
            .values()
            .map(|(_, _, c)| AssembledContext {
                name: c.name.clone(),
                order: c.order,
                text: interpolate_vars(&c.text, vars, c.interpolate),
            })
            .filter(|c| !c.text.is_empty())
            .collect();
        resolved_contexts.sort_by(|a, b| a.order.cmp(&b.order).then_with(|| a.name.cmp(&b.name)));

        let rendered_system_prompt = resolved_sections
            .iter()
            .map(|s| s.text.as_str())
            .collect::<Vec<_>>()
            .join("\n\n");
        let rendered_context = resolved_contexts
            .iter()
            .map(|c| c.text.as_str())
            .collect::<Vec<_>>()
            .join("\n\n");

        Ok(PromptAssembly {
            sections: resolved_sections,
            contexts: resolved_contexts,
            rendered_system_prompt,
            rendered_context,
            used_complete_section: complete_names.into_iter().next(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_prompt_orders_shadows_interpolates_and_guards_complete() {
        let mut reg = SystemPromptRegistry::new();
        reg.add_section(PromptSection {
            name: "persona".into(),
            order: 100,
            text: "Hello {{role}}".into(),
            interpolate: true,
            complete: false,
            replacement: None,
            retirement: None,
            scope_depth: 0,
        })
        .unwrap();
        reg.add_section(PromptSection {
            name: "literal".into(),
            order: 200,
            text: "Dir: {{keep_literal}}".into(),
            interpolate: false,
            complete: false,
            replacement: None,
            retirement: None,
            scope_depth: 0,
        })
        .unwrap();
        // Scoped shadow overrides depth 0.
        reg.add_section(PromptSection {
            name: "persona".into(),
            order: 50,
            text: "Scoped {{role}}".into(),
            interpolate: true,
            complete: false,
            replacement: None,
            retirement: None,
            scope_depth: 1,
        })
        .unwrap();
        reg.add_context(PromptContext {
            name: "optional".into(),
            order: 1,
            text: "optional info".into(),
            interpolate: true,
            required: false,
            scope_depth: 0,
        })
        .unwrap();
        reg.add_context(PromptContext {
            name: "approval".into(),
            order: 2,
            text: "policy=ask".into(),
            interpolate: true,
            required: true,
            scope_depth: 0,
        })
        .unwrap();
        reg.set_suppress_optional_context(true);

        let mut vars = HashMap::new();
        vars.insert("role".into(), "Operator".into());
        let asm = reg.assemble(&vars).unwrap();
        assert_eq!(asm.sections[0].text, "Scoped Operator");
        assert_eq!(asm.sections[1].text, "Dir: {{keep_literal}}");
        assert_eq!(asm.contexts.len(), 1);
        assert_eq!(asm.contexts[0].name, "approval");

        // Two complete sections must fail closed.
        reg.add_section(PromptSection {
            name: "c1".into(),
            order: 1,
            text: "A".into(),
            interpolate: false,
            complete: true,
            replacement: None,
            retirement: None,
            scope_depth: 0,
        })
        .unwrap();
        reg.add_section(PromptSection {
            name: "c2".into(),
            order: 2,
            text: "B".into(),
            interpolate: false,
            complete: true,
            replacement: None,
            retirement: None,
            scope_depth: 0,
        })
        .unwrap();
        assert!(matches!(
            reg.assemble(&vars),
            Err(SystemPromptError::MultipleCompleteSections(_))
        ));
    }
}
