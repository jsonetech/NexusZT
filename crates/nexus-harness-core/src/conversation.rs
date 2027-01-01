// SPDX-License-Identifier: Apache-2.0
//! Target-neutral `(kind, id)` conversation assembler producing independent
//! **Chat** and **Trajectory** snapshots from a single [`SessionEvent`] window.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::session::{SessionEvent, SessionEventKind};

/// Rendering target supported by the unified control center.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConversationTarget {
    Chat,
    Trajectory,
}

/// One materialized node in the **Chat** view.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatNode {
    pub key: String,
    pub turn: u64,
    pub step: u64,
    pub role: String,
    pub text: String,
    pub digest: String,
}

/// One detailed execution entry in the **Trajectory** view (includes tool
/// calls, failed/retried attempts, timings, and SHA-256 chain digests).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrajectoryEntry {
    pub seq: u64,
    pub turn: u64,
    pub step: u64,
    pub kind: SessionEventKind,
    pub correlation_id: String,
    pub timestamp_ms: u64,
    pub payload: Value,
    pub digest: String,
}

/// Immutable group summary segmenting nodes belonging to the same turn.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroupSnapshot {
    pub turn: u64,
    pub node_keys: Vec<String>,
}

/// Assembled Chat + Trajectory projection built deterministically in ascending `seq`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConversationSnapshot {
    pub chat_nodes: Vec<ChatNode>,
    pub chat_groups: Vec<GroupSnapshot>,
    pub trajectory: Vec<TrajectoryEntry>,
}

/// Target-neutral assembler correlating events by `(kind, correlation_id)`.
#[derive(Debug, Default)]
pub struct ConversationAssembler;

impl ConversationAssembler {
    #[must_use]
    pub fn assemble(events: &[SessionEvent]) -> ConversationSnapshot {
        let mut sorted: Vec<&SessionEvent> = events.iter().collect();
        sorted.sort_by_key(|e| e.seq);

        let mut chat_nodes = Vec::new();
        let mut groups_map: BTreeMap<u64, Vec<String>> = BTreeMap::new();
        let mut trajectory = Vec::with_capacity(sorted.len());

        for ev in sorted {
            trajectory.push(TrajectoryEntry {
                seq: ev.seq,
                turn: ev.turn,
                step: ev.step,
                kind: ev.kind,
                correlation_id: ev.correlation_id.clone(),
                timestamp_ms: ev.timestamp_ms,
                payload: ev.payload.clone(),
                digest: ev.self_hash.clone(),
            });

            let role = match ev.kind {
                SessionEventKind::SystemMessage => Some("system"),
                SessionEventKind::UserMessage => Some("user"),
                SessionEventKind::AssistantMessage => Some("assistant"),
                SessionEventKind::ToolCall => Some("tool_call"),
                SessionEventKind::ToolResult => Some("tool_result"),
                _ => None,
            };
            if let Some(role) = role {
                let key = format!("{role}:{}", ev.correlation_id);
                let text = ev
                    .payload
                    .get("text")
                    .and_then(Value::as_str)
                    .map(str::to_owned)
                    .unwrap_or_else(|| ev.payload.to_string());
                groups_map.entry(ev.turn).or_default().push(key.clone());
                chat_nodes.push(ChatNode {
                    key,
                    turn: ev.turn,
                    step: ev.step,
                    role: role.to_owned(),
                    text,
                    digest: ev.self_hash.clone(),
                });
            }
        }

        let chat_groups = groups_map
            .into_iter()
            .map(|(turn, node_keys)| GroupSnapshot { turn, node_keys })
            .collect();

        ConversationSnapshot {
            chat_nodes,
            chat_groups,
            trajectory,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::SessionLog;
    use serde_json::json;
    use uuid::Uuid;

    #[test]
    fn assembler_produces_independent_chat_and_trajectory_views() {
        let mut log = SessionLog::new(Uuid::new_v4());
        log.append(0, 0, "t0", SessionEventKind::TurnStart, 10, json!({}));
        log.append(
            0,
            0,
            "u0",
            SessionEventKind::UserMessage,
            11,
            json!({"text":"scan ollama"}),
        );
        log.append(
            0,
            1,
            "a0",
            SessionEventKind::AssistantAttempt,
            12,
            json!({"error":"retry"}),
        );
        log.append(
            0,
            1,
            "c0",
            SessionEventKind::ToolCall,
            13,
            json!({"name":"aiguard.scan"}),
        );
        log.append(
            0,
            1,
            "a1",
            SessionEventKind::AssistantMessage,
            14,
            json!({"text":"found ollama 0.5.7"}),
        );
        let snap = ConversationAssembler::assemble(log.events());
        // Chat hides TurnStart and retried AssistantAttempt; Trajectory keeps all 5.
        assert_eq!(snap.chat_nodes.len(), 3);
        assert_eq!(snap.trajectory.len(), 5);
        assert_eq!(snap.chat_groups.len(), 1);
        assert_eq!(snap.chat_groups[0].node_keys.len(), 3);
    }
}
