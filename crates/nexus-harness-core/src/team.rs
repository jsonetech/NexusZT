// SPDX-License-Identifier: Apache-2.0
//! Clean-room pure-Rust multi-agent team board inspired by
//! `deepseek-ai/deepseek-harness` (`packages/team`, MIT).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Role assigned to a member of a collaborative agent team.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TeamRole {
    Coordinator,
    Worker,
    Verifier,
}

/// One registered member in a [`TeamBoard`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamMember {
    pub name: String,
    pub role: TeamRole,
    pub last_read_seq: u64,
}

/// One immutable board post addressed to one member or broadcast (`None`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamMessage {
    pub seq: u64,
    pub from: String,
    pub to: Option<String>,
    pub body: String,
}

/// Errors returned by [`TeamBoard`] operations.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum TeamError {
    #[error("member name must not be empty")]
    EmptyName,
    #[error("unknown team member '{0}'")]
    UnknownMember(String),
    #[error("member '{0}' already exists")]
    DuplicateMember(String),
}

/// Deterministic in-memory message board coordinating multiple agents.
#[derive(Debug, Clone, Default)]
pub struct TeamBoard {
    members: BTreeMap<String, TeamMember>,
    messages: Vec<TeamMessage>,
}

impl TeamBoard {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn join(&mut self, name: impl Into<String>, role: TeamRole) -> Result<&TeamMember, TeamError> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(TeamError::EmptyName);
        }
        if self.members.contains_key(&name) {
            return Err(TeamError::DuplicateMember(name));
        }
        self.members.insert(
            name.clone(),
            TeamMember {
                name: name.clone(),
                role,
                last_read_seq: 0,
            },
        );
        Ok(&self.members[&name])
    }

    pub fn post(
        &mut self,
        from: &str,
        to: Option<&str>,
        body: impl Into<String>,
    ) -> Result<&TeamMessage, TeamError> {
        if !self.members.contains_key(from) {
            return Err(TeamError::UnknownMember(from.to_owned()));
        }
        if let Some(target) = to {
            if !self.members.contains_key(target) {
                return Err(TeamError::UnknownMember(target.to_owned()));
            }
        }
        let seq = (self.messages.len() as u64) + 1;
        self.messages.push(TeamMessage {
            seq,
            from: from.to_owned(),
            to: to.map(str::to_owned),
            body: body.into(),
        });
        Ok(self.messages.last().expect("just pushed"))
    }

    /// Returns unread messages addressed to `member` (or broadcast) and advances
    /// their read cursor.
    pub fn drain_unread(&mut self, member: &str) -> Result<Vec<TeamMessage>, TeamError> {
        let cursor = self
            .members
            .get(member)
            .ok_or_else(|| TeamError::UnknownMember(member.to_owned()))?
            .last_read_seq;
        let out: Vec<TeamMessage> = self
            .messages
            .iter()
            .filter(|m| m.seq > cursor && (m.to.is_none() || m.to.as_deref() == Some(member)))
            .cloned()
            .collect();
        if let Some(last) = self.messages.last() {
            if let Some(entry) = self.members.get_mut(member) {
                entry.last_read_seq = last.seq;
            }
        }
        Ok(out)
    }

    pub fn members(&self) -> Vec<&TeamMember> {
        self.members.values().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn team_board_routes_direct_and_broadcast_messages_with_cursors() {
        let mut board = TeamBoard::new();
        board.join("coord", TeamRole::Coordinator).unwrap();
        board.join("worker", TeamRole::Worker).unwrap();
        board.join("verifier", TeamRole::Verifier).unwrap();

        board.post("coord", None, "sync").unwrap();
        board.post("coord", Some("worker"), "patch module").unwrap();

        let w = board.drain_unread("worker").unwrap();
        assert_eq!(w.len(), 2);
        assert!(board.drain_unread("worker").unwrap().is_empty());

        let v = board.drain_unread("verifier").unwrap();
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].body, "sync");
    }
}
