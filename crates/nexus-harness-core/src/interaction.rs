// SPDX-License-Identifier: Apache-2.0
//! Clean-room pure-Rust user-interaction / blocking prompt queue inspired by
//! `deepseek-ai/deepseek-harness` (`packages/interaction`, MIT).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

/// Selection semantics for a blocking interaction prompt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PromptMode {
    Confirm,
    SingleSelect,
    MultiSelect,
    FreeText,
}

/// Lifecycle state of one interaction prompt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PromptState {
    Pending,
    Resolved,
    Cancelled,
}

/// One typed option inside a blocking prompt envelope.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PromptOption {
    pub id: String,
    pub label: String,
}

/// One durable pending or resolved user interaction prompt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InteractionPrompt {
    pub id: Uuid,
    pub session_id: Uuid,
    pub question: String,
    pub mode: PromptMode,
    pub options: Vec<PromptOption>,
    pub state: PromptState,
    pub answer: Option<Vec<String>>,
}

/// Errors produced by [`InteractionQueue`] operations.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum InteractionError {
    #[error("prompt question must not be empty")]
    EmptyQuestion,
    #[error("prompt {0} not found")]
    NotFound(Uuid),
    #[error("prompt {0} is already closed")]
    AlreadyClosed(Uuid),
    #[error("answer does not match allowed option domain")]
    InvalidOption,
}

/// Deterministic queue of blocking human-in-the-loop prompts (never silent defaults).
#[derive(Debug, Clone, Default)]
pub struct InteractionQueue {
    prompts: BTreeMap<Uuid, InteractionPrompt>,
}

impl InteractionQueue {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn enqueue(
        &mut self,
        id: Uuid,
        session_id: Uuid,
        question: impl Into<String>,
        mode: PromptMode,
        options: Vec<PromptOption>,
    ) -> Result<&InteractionPrompt, InteractionError> {
        let question = question.into();
        if question.trim().is_empty() {
            return Err(InteractionError::EmptyQuestion);
        }
        self.prompts.insert(
            id,
            InteractionPrompt {
                id,
                session_id,
                question,
                mode,
                options,
                state: PromptState::Pending,
                answer: None,
            },
        );
        Ok(&self.prompts[&id])
    }

    pub fn resolve(
        &mut self,
        id: Uuid,
        answer: Vec<String>,
    ) -> Result<&InteractionPrompt, InteractionError> {
        let p = self
            .prompts
            .get_mut(&id)
            .ok_or(InteractionError::NotFound(id))?;
        if p.state != PromptState::Pending {
            return Err(InteractionError::AlreadyClosed(id));
        }
        match p.mode {
            PromptMode::SingleSelect | PromptMode::Confirm => {
                if answer.len() != 1 || !p.options.iter().any(|o| o.id == answer[0]) {
                    return Err(InteractionError::InvalidOption);
                }
            }
            PromptMode::MultiSelect => {
                if answer.iter().any(|a| !p.options.iter().any(|o| &o.id == a)) {
                    return Err(InteractionError::InvalidOption);
                }
            }
            PromptMode::FreeText => {}
        }
        p.state = PromptState::Resolved;
        p.answer = Some(answer);
        Ok(p)
    }

    pub fn cancel(&mut self, id: Uuid) -> Result<&InteractionPrompt, InteractionError> {
        let p = self
            .prompts
            .get_mut(&id)
            .ok_or(InteractionError::NotFound(id))?;
        if p.state != PromptState::Pending {
            return Err(InteractionError::AlreadyClosed(id));
        }
        p.state = PromptState::Cancelled;
        Ok(p)
    }

    pub fn pending(&self) -> Vec<&InteractionPrompt> {
        self.prompts
            .values()
            .filter(|p| p.state == PromptState::Pending)
            .collect()
    }

    pub fn list(&self) -> Vec<&InteractionPrompt> {
        self.prompts.values().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interaction_validates_closed_option_domain_and_prevents_double_resolve() {
        let mut q = InteractionQueue::new();
        let pid = Uuid::from_u128(10);
        q.enqueue(
            pid,
            Uuid::nil(),
            "Approve deploy?",
            PromptMode::SingleSelect,
            vec![
                PromptOption { id: "yes".into(), label: "Yes".into() },
                PromptOption { id: "no".into(), label: "No".into() },
            ],
        )
        .unwrap();

        assert_eq!(
            q.resolve(pid, vec!["maybe".into()]),
            Err(InteractionError::InvalidOption)
        );
        let resolved = q.resolve(pid, vec!["yes".into()]).unwrap();
        assert_eq!(resolved.state, PromptState::Resolved);
        assert_eq!(
            q.resolve(pid, vec!["no".into()]),
            Err(InteractionError::AlreadyClosed(pid))
        );
    }
}
