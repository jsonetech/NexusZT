// SPDX-License-Identifier: Apache-2.0
//! Clean-room pure-Rust command palette registry inspired by
//! `deepseek-ai/deepseek-harness` (`interaction` command registry, MIT).

use serde::{Deserialize, Serialize};

/// One typed command entry searchable in the `Ctrl+K` palette.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandSpec {
    pub id: String,
    pub label: String,
    pub category: String,
    pub shortcut: Option<String>,
    pub target: String,
}

/// Deterministic fuzzy-searchable registry of console commands.
#[derive(Debug, Clone, Default)]
pub struct CommandRegistry {
    commands: Vec<CommandSpec>,
}

fn fuzzy_score(label: &str, category: &str, query: &str) -> u32 {
    if query.is_empty() {
        return 1;
    }
    let l = label.to_lowercase();
    let c = category.to_lowercase();
    if l == query {
        return 200;
    }
    if l.starts_with(query) {
        return 140;
    }
    if l.contains(query) {
        return 100;
    }
    if c.contains(query) {
        return 60;
    }
    // Ordered subsequence check on label.
    let mut qi = query.chars().peekable();
    let mut score = 0u32;
    for ch in l.chars() {
        if qi.peek() == Some(&ch) {
            qi.next();
            score += 5;
        }
    }
    if qi.peek().is_none() {
        score
    } else {
        0
    }
}

impl CommandRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, spec: CommandSpec) {
        if let Some(existing) = self.commands.iter_mut().find(|c| c.id == spec.id) {
            *existing = spec;
        } else {
            self.commands.push(spec);
        }
    }

    pub fn len(&self) -> usize {
        self.commands.len()
    }

    pub fn is_empty(&self) -> bool {
        self.commands.is_empty()
    }

    pub fn search(&self, query: &str, limit: usize) -> Vec<&CommandSpec> {
        let q = query.trim().to_lowercase();
        let cap = if limit == 0 { 25 } else { limit };
        let mut ranked: Vec<(u32, &CommandSpec)> = self
            .commands
            .iter()
            .filter_map(|cmd| {
                let s = fuzzy_score(&cmd.label, &cmd.category, &q);
                (s > 0).then_some((s, cmd))
            })
            .collect();
        ranked.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.id.cmp(&b.1.id)));
        ranked.into_iter().take(cap).map(|(_, c)| c).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_registry_ranks_prefix_above_subsequence() {
        let mut reg = CommandRegistry::new();
        reg.register(CommandSpec {
            id: "nav.terminal".into(),
            label: "Open Terminal".into(),
            category: "Command".into(),
            shortcut: None,
            target: "system.terminal".into(),
        });
        reg.register(CommandSpec {
            id: "nav.toon".into(),
            label: "TOON Arbiter".into(),
            category: "View".into(),
            shortcut: None,
            target: "toon".into(),
        });
        reg.register(CommandSpec {
            id: "mat.carbon".into(),
            label: "Carbon 3K".into(),
            category: "Material".into(),
            shortcut: None,
            target: "carbon-3k".into(),
        });

        let res = reg.search("toon", 5);
        assert_eq!(res.first().map(|c| c.id.as_str()), Some("nav.toon"));

        let fuzzy = reg.search("optrm", 5);
        assert_eq!(fuzzy.first().map(|c| c.id.as_str()), Some("nav.terminal"));
    }
}
