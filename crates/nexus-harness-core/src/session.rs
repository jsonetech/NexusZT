// SPDX-License-Identifier: Apache-2.0
//! Append-only, hash-chained session event log with turn-boundary forking and
//! pure fold projections (`Model-visible ⟺ logged`).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use thiserror::Error;
use uuid::Uuid;

/// Canonical durable event kinds matching the Harness turn lifecycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionEventKind {
    TurnStart,
    StepStart,
    SystemMessage,
    UserMessage,
    AssistantMessage,
    AssistantAttempt,
    ToolCall,
    ToolResult,
    StepEnd,
    TurnEnd,
}

/// One immutable durable event appended to a [`SessionLog`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionEvent {
    pub seq: u64,
    pub turn: u64,
    pub step: u64,
    pub correlation_id: String,
    pub kind: SessionEventKind,
    pub timestamp_ms: u64,
    pub payload: Value,
    pub prev_hash: String,
    pub self_hash: String,
}

/// Errors produced when validating or forking a session log.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum SessionError {
    #[error("session chain integrity broken at seq {seq}")]
    ChainBroken { seq: u64 },
    #[error("cannot fork at unknown turn {turn}")]
    UnknownTurn { turn: u64 },
}

/// Pure fold projection derived deterministically from committed events.
pub trait SessionProjection {
    type Output;
    fn project(&self, events: &[SessionEvent]) -> Self::Output;
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write as _;
        let _ = write!(out, "{b:02x}");
    }
    out
}

fn compute_event_hash(ev: &SessionEvent) -> String {
    let kind_str = serde_json::to_string(&ev.kind).unwrap_or_default();
    let payload_str = serde_json::to_string(&ev.payload).unwrap_or_default();
    let raw = format!(
        "{}|{}|{}|{}|{kind_str}|{}|{payload_str}|{}",
        ev.seq, ev.turn, ev.step, ev.correlation_id, ev.timestamp_ms, ev.prev_hash
    );
    sha256_hex(raw.as_bytes())
}

/// Tamper-evident append-only session event log.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionLog {
    pub session_id: Uuid,
    events: Vec<SessionEvent>,
}

impl SessionLog {
    #[must_use]
    pub fn new(session_id: Uuid) -> Self {
        Self {
            session_id,
            events: Vec::new(),
        }
    }

    /// Append a new durable event linked to the previous event's SHA-256 digest.
    pub fn append(
        &mut self,
        turn: u64,
        step: u64,
        correlation_id: impl Into<String>,
        kind: SessionEventKind,
        timestamp_ms: u64,
        payload: Value,
    ) -> &SessionEvent {
        let seq = self.events.len() as u64;
        let prev_hash = self
            .events
            .last()
            .map(|e| e.self_hash.clone())
            .unwrap_or_default();
        let mut event = SessionEvent {
            seq,
            turn,
            step,
            correlation_id: correlation_id.into(),
            kind,
            timestamp_ms,
            payload,
            prev_hash,
            self_hash: String::new(),
        };
        event.self_hash = compute_event_hash(&event);
        self.events.push(event);
        self.events.last().expect("just pushed")
    }

    #[must_use]
    pub fn events(&self) -> &[SessionEvent] {
        &self.events
    }

    /// Reconstructs a [`SessionLog`] from persisted events, verifying the
    /// complete SHA-256 hash chain fail-closed.
    pub fn from_events(session_id: Uuid, events: Vec<SessionEvent>) -> Result<Self, SessionError> {
        let log = Self { session_id, events };
        log.verify_chain()?;
        Ok(log)
    }

    /// Verify every link and self-digest in ascending sequence order.
    pub fn verify_chain(&self) -> Result<(), SessionError> {
        let mut expected_prev = String::new();
        for ev in &self.events {
            if ev.prev_hash != expected_prev {
                return Err(SessionError::ChainBroken { seq: ev.seq });
            }
            let recomputed = compute_event_hash(ev);
            if ev.self_hash != recomputed {
                return Err(SessionError::ChainBroken { seq: ev.seq });
            }
            expected_prev = ev.self_hash.clone();
        }
        Ok(())
    }

    /// Fork a new independent session containing all events up to and including `turn`.
    pub fn fork_at_turn(&self, child_id: Uuid, turn: u64) -> Result<Self, SessionError> {
        if !self.events.iter().any(|e| e.turn == turn) {
            return Err(SessionError::UnknownTurn { turn });
        }
        let cloned: Vec<SessionEvent> = self
            .events
            .iter()
            .take_while(|e| e.turn <= turn)
            .cloned()
            .collect();
        Ok(Self {
            session_id: child_id,
            events: cloned,
        })
    }

    /// Run a pure projection over committed events.
    pub fn project<P: SessionProjection>(&self, projection: &P) -> P::Output {
        projection.project(&self.events)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn chain_verifies_detects_tamper_and_forks_at_turn() {
        let mut log = SessionLog::new(Uuid::new_v4());
        log.append(0, 0, "t0", SessionEventKind::TurnStart, 1, json!({}));
        log.append(
            0,
            0,
            "m0",
            SessionEventKind::UserMessage,
            2,
            json!({"text":"hi"}),
        );
        log.append(0, 0, "t0", SessionEventKind::TurnEnd, 3, json!({}));
        log.append(1, 0, "t1", SessionEventKind::TurnStart, 4, json!({}));
        log.verify_chain().unwrap();

        let child = log.fork_at_turn(Uuid::new_v4(), 0).unwrap();
        assert_eq!(child.events().len(), 3);
        child.verify_chain().unwrap();

        assert!(matches!(
            log.fork_at_turn(Uuid::new_v4(), 99),
            Err(SessionError::UnknownTurn { turn: 99 })
        ));

        log.events[1].payload = json!({"text":"tampered"});
        assert_eq!(
            log.verify_chain(),
            Err(SessionError::ChainBroken { seq: 1 })
        );
    }
}
