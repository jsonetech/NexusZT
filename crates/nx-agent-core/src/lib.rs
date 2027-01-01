// SPDX-License-Identifier: Apache-2.0

//! NexusZT Norma-core agent layer.
//!
//! Concept-level Rust port of Norma's `agentcore` + `harness` packages:
//! a [`Session`] with [`Options`] and a [`Prompt`], an agent [`Loop`]
//! driven by [`Event`]/[`Kind`], and fail-closed tool dispatch.
//!
//! # Design constraints (mirroring `nexus-acp` discipline)
//!
//! - `forbid(unsafe_code)` — no FFI, no unsafe blocks.
//! - std-only crypto boundary: this crate performs no cryptography itself.
//! - Fail-closed by construction: an unknown tool, a missing provider, or a
//!   store failure yields an error, never silent degradation.
//! - `LlmProvider::complete` and `ToolExecutor::execute` are sync in this core
//!   crate; higher layers (nx-llm, nx-tool) wrap them in async runtimes.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use tracing::instrument;
use uuid::Uuid;

// ---------------------------------------------------------------------------
// Core domain types
// ---------------------------------------------------------------------------

/// Unique identifier for an agent session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd, Serialize, Deserialize)]
pub struct SessionId(pub Uuid);

impl SessionId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl Default for SessionId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for SessionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Unique identifier for a turn within a session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd, Serialize, Deserialize)]
pub struct TurnId(pub Uuid);

impl TurnId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl Default for TurnId {
    fn default() -> Self {
        Self::new()
    }
}

/// A single prompt message flowing into the agent loop.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Prompt {
    pub session_id: SessionId,
    pub turn_id: TurnId,
    pub content: String,
    /// Optional system/steer prefix injected by MainAgent (`steer_hint` /
    /// `steer_intent`). Never appended to the user's raw text by the loop.
    pub steer: Option<String>,
}

/// Agent-level error. Fail-closed: every variant is a hard error surfaced to
/// the caller, never swallowed or degraded to a warning.
#[derive(Debug, Error)]
pub enum AgentError {
    #[error("unknown tool: {0}")]
    UnknownTool(String),
    #[error("provider unavailable: {0}")]
    ProviderUnavailable(String),
    #[error("store failure: {0}")]
    StoreFailure(String),
    #[error("budget exhausted: {0}")]
    BudgetExhausted(String),
    #[error("intercept denied: {0}")]
    InterceptDenied(String),
    #[error("invalid prompt: {0}")]
    InvalidPrompt(String),
    #[error("session not found: {0}")]
    SessionNotFound(SessionId),
    #[error("internal: {0}")]
    Internal(String),
}

pub type AgentResult<T> = Result<T, AgentError>;

// ---------------------------------------------------------------------------
// Tool dispatch (fail-closed port — implemented by higher layers)
// ---------------------------------------------------------------------------

/// A tool call requested by the agent during a turn.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    pub arguments: serde_json::Value,
}

/// The result of executing a tool call.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolResult {
    pub call_id: String,
    pub ok: bool,
    pub output: Option<serde_json::Value>,
    pub error: Option<String>,
}

/// Fail-closed tool execution port. Higher layers (worker, sandbox, wire)
/// provide the concrete implementation. Returns `Err` on any failure —
/// never silent degradation.
#[async_trait]
pub trait ToolExecutor: Send + Sync {
    async fn execute(&self, call: &ToolCall) -> AgentResult<ToolResult>;
}

/// A no-op executor useful for tests and for sessions with no tools.
pub struct NoopExecutor;

#[async_trait]
impl ToolExecutor for NoopExecutor {
    async fn execute(&self, _call: &ToolCall) -> AgentResult<ToolResult> {
        Err(AgentError::UnknownTool("no tools registered".into()))
    }
}

// ---------------------------------------------------------------------------
// Provider port (fail-closed — implemented by nx-llm)
// ---------------------------------------------------------------------------

/// LLM provider port. `complete` takes a slice of prompts and returns a
/// single textual completion. Sync in this core crate; nx-llm wraps it in
/// an async runtime. Fail-closed: provider errors surface as errors.
#[async_trait]
pub trait LlmProvider: Send + Sync {
    async fn complete(&self, prompts: &[Prompt]) -> AgentResult<String>;
}

/// No-op provider for tests and for sessions without an LLM configured.
pub struct NoopProvider;

#[async_trait]
impl LlmProvider for NoopProvider {
    async fn complete(&self, _prompts: &[Prompt]) -> AgentResult<String> {
        Err(AgentError::ProviderUnavailable(
            "no provider configured".into(),
        ))
    }
}

// ---------------------------------------------------------------------------
// Session lifecycle
// ---------------------------------------------------------------------------

/// Configuration for an agent session.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Options {
    pub session_id: SessionId,
    pub model: String,
    pub max_turns: usize,
    pub tool_executor: Option<String>, // resolved by higher layer
    pub steer_hint: Option<String>,
}

/// An agent session: persistent turn lifecycle, owned by `nexus-runtime`.
///
/// A session is created once per task/human interaction. It never polls or
/// schedules itself: it advances only when `Loop::run_once` is driven by an
/// external event (human steer, graph change, or tool result delivery).
#[derive(Debug)]
pub struct Session {
    pub id: SessionId,
    pub options: Options,
    pub turns: BTreeMap<TurnId, Turn>,
    pub current_turn: Option<TurnId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Turn {
    pub id: TurnId,
    pub prompt: Prompt,
    pub completion: Option<String>,
    pub tool_calls: Vec<ToolCall>,
    pub tool_results: Vec<ToolResult>,
}

impl Session {
    pub fn new(options: Options) -> Self {
        Self {
            id: options.session_id,
            turns: BTreeMap::new(),
            current_turn: None,
            options,
        }
    }

    pub fn start_turn(&mut self, content: String, steer: Option<String>) -> TurnId {
        let turn_id = TurnId::new();
        let prompt = Prompt {
            session_id: self.id,
            turn_id,
            content,
            steer,
        };
        let turn = Turn {
            id: turn_id,
            prompt,
            completion: None,
            tool_calls: Vec::new(),
            tool_results: Vec::new(),
        };
        self.current_turn = Some(turn_id);
        self.turns.insert(turn_id, turn);
        turn_id
    }

    pub fn current_turn_mut(&mut self) -> AgentResult<&mut Turn> {
        let id = self
            .current_turn
            .ok_or_else(|| AgentError::InvalidPrompt("no active turn".into()))?;
        self.turns
            .get_mut(&id)
            .ok_or(AgentError::SessionNotFound(self.id))
    }

    pub fn turn_count(&self) -> usize {
        self.turns.len()
    }

    pub fn within_budget(&self) -> bool {
        self.turn_count() < self.options.max_turns
    }
}

// ---------------------------------------------------------------------------
// Agent event loop (harness)
// ---------------------------------------------------------------------------

/// An event emitted by the agent loop. Higher layers consume these to drive
/// UI, receipts, and budget accounting.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Event {
    /// A new turn was started (human steer or graph change).
    TurnStarted {
        session_id: SessionId,
        turn_id: TurnId,
    },
    /// The model produced a completion.
    CompletionProduced { turn_id: TurnId, text: String },
    /// A tool call was requested by the model.
    ToolCalled { turn_id: TurnId, call: ToolCall },
    /// A tool result was recorded.
    ToolResultRecorded { turn_id: TurnId, result: ToolResult },
    /// The turn completed successfully.
    TurnCompleted { turn_id: TurnId },
    /// The session hit a hard error (fail-closed).
    ErrorOccurred { turn_id: TurnId, error: String },
    /// Budget exhausted — no further turns may be dispatched.
    BudgetExhausted { session_id: SessionId },
}

/// The kind of event, used for routing and filtering.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Turn,
    Completion,
    Tool,
    Result,
    Error,
    Budget,
}

/// The agent loop: the single autonomous driver of a session.
///
/// Norm: `Loop` never polls or schedules itself. It advances only when
/// `run_once` is called by an external driver (human session event, graph
/// change, or tool result delivery). This mirrors Norma's harness: an
/// event-driven loop, not a timer or background goroutine.
pub struct Loop<E: LlmProvider, T: ToolExecutor> {
    provider: Arc<E>,
    executor: Arc<T>,
    sessions: BTreeMap<SessionId, Session>,
    event_sink: Box<dyn Fn(Event) + Send + Sync>,
}

impl<E: LlmProvider, T: ToolExecutor> Loop<E, T> {
    pub fn new(
        provider: Arc<E>,
        executor: Arc<T>,
        event_sink: impl Fn(Event) + Send + Sync + 'static,
    ) -> Self {
        Self {
            provider,
            executor,
            sessions: BTreeMap::new(),
            event_sink: Box::new(event_sink),
        }
    }

    /// Create or resume a session. Idempotent: returning the existing session
    /// if one already exists for the id.
    pub fn ensure_session(&mut self, options: Options) -> SessionId {
        let id = options.session_id;
        if self.sessions.contains_key(&id) {
            return id;
        }
        let session = Session::new(options.clone());
        self.sessions.insert(id, session);
        id
    }

    /// Get a mutable reference to a session.
    pub fn session_mut(&mut self, id: SessionId) -> AgentResult<&mut Session> {
        self.sessions
            .get_mut(&id)
            .ok_or(AgentError::SessionNotFound(id))
    }

    /// Dispatch a single tool call through the configured fail-closed executor.
    pub async fn execute_tool(&self, call: &ToolCall) -> AgentResult<ToolResult> {
        self.executor.execute(call).await
    }

    /// Advance a single turn: if the session has an active turn with no
    /// completion, request one from the provider; if it has tool results
    /// pending, feed them back. Returns the events produced.
    ///
    /// Borrow discipline: the mutable borrow of `self` (session) is released
    /// before the immutable borrow (provider), avoiding E0502 conflicts.
    #[instrument(skip(self), fields(session_id = ?session_id))]
    pub async fn run_once(&mut self, session_id: SessionId) -> AgentResult<Vec<Event>> {
        // Phase 1: inspect session under a short mutable borrow.
        let (turn_id, prompt_opt) = {
            let session = self.session_mut(session_id)?;
            if !session.within_budget() {
                let ev = Event::BudgetExhausted { session_id };
                (self.event_sink)(ev.clone());
                return Ok(vec![ev]);
            }
            match session.current_turn {
                Some(tid) => {
                    let turn = session
                        .turns
                        .get(&tid)
                        .ok_or(AgentError::SessionNotFound(session_id))?;
                    if turn.completion.is_none() && turn.tool_results.is_empty() {
                        (Some(tid), Some(turn.prompt.clone()))
                    } else {
                        (Some(tid), None)
                    }
                }
                None => (None, None),
            }
        }; // mutable borrow released here

        let mut events = Vec::new();

        // Phase 2: call provider under immutable borrow of self (no session borrow alive).
        if let Some(prompt) = prompt_opt {
            let prompts = vec![prompt];
            match self.provider.complete(&prompts).await {
                Ok(text) => {
                    // Phase 3: re-acquire mutable borrow to update session,
                    // collecting emitted events as owned data so we can drop
                    // the mutable borrow before calling self.event_sink.
                    let (completion_ev, tool_call_evs) = {
                        let session = self.session_mut(session_id)?;
                        let turn = session
                            .turns
                            .get_mut(&turn_id.unwrap())
                            .ok_or(AgentError::SessionNotFound(session_id))?;
                        turn.completion = Some(text.clone());
                        let completion_ev = Event::CompletionProduced {
                            turn_id: turn_id.unwrap(),
                            text: text.clone(),
                        };
                        // Parse tool calls from completion (fail-closed:
                        // malformed tool-call JSON is an error, not a silent skip).
                        let calls = parse_tool_calls(&text)?;
                        let tool_call_evs: Vec<Event> = calls
                            .into_iter()
                            .map(|call| {
                                turn.tool_calls.push(call.clone());
                                Event::ToolCalled {
                                    turn_id: turn_id.unwrap(),
                                    call,
                                }
                            })
                            .collect();
                        (completion_ev, tool_call_evs)
                    }; // mutable borrow released here

                    // Emit collected events under immutable borrow of self.
                    (self.event_sink)(completion_ev.clone());
                    events.push(completion_ev);
                    for ev in tool_call_evs {
                        (self.event_sink)(ev.clone());
                        events.push(ev);
                    }
                }
                Err(e) => {
                    let ev = Event::ErrorOccurred {
                        turn_id: turn_id.unwrap(),
                        error: e.to_string(),
                    };
                    (self.event_sink)(ev.clone());
                    events.push(ev);
                    return Ok(events);
                }
            }
        }

        Ok(events)
    }

    /// Record a tool result for an active turn. Fail-closed: the call_id must
    /// match an outstanding tool call.
    pub async fn record_tool_result(
        &mut self,
        session_id: SessionId,
        call_id: &str,
        result: ToolResult,
    ) -> AgentResult<Vec<Event>> {
        let session = self.session_mut(session_id)?;
        let turn_id = session
            .current_turn
            .ok_or_else(|| AgentError::InvalidPrompt("no active turn".into()))?;

        let turn = session
            .turns
            .get_mut(&turn_id)
            .ok_or(AgentError::SessionNotFound(session_id))?;

        if !turn.tool_calls.iter().any(|c| c.id == call_id) {
            return Err(AgentError::UnknownTool(format!(
                "no outstanding call {call_id} for turn {turn_id:?}"
            )));
        }

        turn.tool_results.push(result.clone());
        let ev = Event::ToolResultRecorded {
            turn_id,
            result: result.clone(),
        };
        (self.event_sink)(ev.clone());

        Ok(vec![ev])
    }

    /// Mark a turn as completed.
    pub async fn complete_turn(
        &mut self,
        session_id: SessionId,
        turn_id: TurnId,
    ) -> AgentResult<()> {
        let session = self.session_mut(session_id)?;
        let turn = session
            .turns
            .get_mut(&turn_id)
            .ok_or(AgentError::SessionNotFound(session_id))?;
        turn.completion = Some(turn.completion.take().unwrap_or_default());
        let ev = Event::TurnCompleted { turn_id };
        (self.event_sink)(ev);
        Ok(())
    }
}

/// Parse tool-call invocations from a model completion string.
///
/// Fail-closed: a malformed tool-call block is an `AgentError::InvalidPrompt`,
/// never silently ignored. The exact block syntax is defined by the higher
/// layer (structured `set_goals` contract, etc.).
fn parse_tool_calls(text: &str) -> AgentResult<Vec<ToolCall>> {
    let mut calls = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("TOOL_CALL:") {
            match serde_json::from_str::<ToolCall>(rest) {
                Ok(call) => calls.push(call),
                Err(e) => {
                    return Err(AgentError::InvalidPrompt(format!(
                        "malformed tool call: {e}"
                    )));
                }
            }
        }
    }
    Ok(calls)
}

/// Thread-safe cooperative cancellation handle for [`Loop::run_with_cancel`].
#[derive(Debug, Clone, Default)]
pub struct CancelFlag {
    cancelled: Arc<std::sync::atomic::AtomicBool>,
}

impl CancelFlag {
    /// Create an uncancelled flag.
    pub fn new() -> Self {
        Self::default()
    }

    /// Signal cancellation to any loop polling this flag.
    pub fn cancel(&self) {
        self.cancelled
            .store(true, std::sync::atomic::Ordering::Release);
    }

    /// Returns `true` once [`Self::cancel`] has been called.
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(std::sync::atomic::Ordering::Acquire)
    }
}

impl<E: LlmProvider, T: ToolExecutor> Loop<E, T> {
    /// Drive `session_id` turn-by-turn, streaming each emitted [`Event`] to
    /// `on_event` and stopping immediately when `cancel` is triggered,
    /// `max_steps` is reached, or no further progress is produced.
    pub async fn run_with_cancel(
        &mut self,
        session_id: SessionId,
        cancel: &CancelFlag,
        max_steps: usize,
        mut on_event: impl FnMut(&Event),
    ) -> AgentResult<Vec<Event>> {
        let mut collected = Vec::new();
        for _ in 0..max_steps {
            if cancel.is_cancelled() {
                break;
            }
            let events = self.run_once(session_id).await?;
            if events.is_empty() {
                break;
            }
            let exhausted = events
                .iter()
                .any(|e| matches!(e, Event::BudgetExhausted { .. }));
            for ev in &events {
                on_event(ev);
            }
            collected.extend(events);
            if exhausted || cancel.is_cancelled() {
                break;
            }
        }
        Ok(collected)
    }

    /// Cooperative streaming execution over pre-emitted token deltas.
    ///
    /// Delivers each chunk to `on_chunk` and halts immediately when `cancel`
    /// is tripped, returning `(accumulated_text, cancelled)`.
    pub fn stream_chunks_with_cancel<I>(
        chunks: I,
        cancel: &CancelFlag,
        mut on_chunk: impl FnMut(&str),
    ) -> (String, bool)
    where
        I: IntoIterator<Item = String>,
    {
        let mut acc = String::new();
        for chunk in chunks {
            if cancel.is_cancelled() {
                return (acc, true);
            }
            on_chunk(&chunk);
            acc.push_str(&chunk);
        }
        (acc, cancel.is_cancelled())
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    struct RecordingProvider {
        responses: Mutex<Vec<String>>,
    }

    #[async_trait]
    impl LlmProvider for RecordingProvider {
        async fn complete(&self, _prompts: &[Prompt]) -> AgentResult<String> {
            let mut r = self.responses.lock().unwrap();
            Ok(r.remove(0))
        }
    }

    #[tokio::test]
    async fn session_turn_budget() {
        let opts = Options {
            session_id: SessionId::new(),
            model: "test".into(),
            max_turns: 2,
            tool_executor: None,
            steer_hint: None,
        };
        let mut session = Session::new(opts.clone());
        assert!(session.within_budget());
        session.start_turn("hello".into(), None);
        assert!(session.within_budget()); // 1 of 2 used
        session.start_turn("world".into(), None);
        assert!(!session.within_budget()); // 2 of 2 used, exhausted
    }

    #[tokio::test]
    async fn loop_emits_completion_event() {
        let provider: Arc<RecordingProvider> = Arc::new(RecordingProvider {
            responses: Mutex::new(vec!["completion text".into()]),
        });
        let executor: Arc<NoopExecutor> = Arc::new(NoopExecutor);
        let events = Mutex::new(Vec::new());
        let sink = move |e: Event| {
            events.lock().unwrap().push(e);
        };

        let mut loop_ = Loop::new(provider, executor, sink);
        let sid = loop_.ensure_session(Options {
            session_id: SessionId::new(),
            model: "test".into(),
            max_turns: 10,
            tool_executor: None,
            steer_hint: None,
        });
        loop_
            .session_mut(sid)
            .unwrap()
            .start_turn("hi".into(), None);

        let evs = loop_.run_once(sid).await.unwrap();
        assert_eq!(evs.len(), 1);
        assert!(matches!(evs[0], Event::CompletionProduced { .. }));
    }

    #[tokio::test]
    async fn budget_exhaustion_emits_event() {
        let provider: Arc<RecordingProvider> = Arc::new(RecordingProvider {
            responses: Mutex::new(vec![]),
        });
        let executor: Arc<NoopExecutor> = Arc::new(NoopExecutor);
        let events = Mutex::new(Vec::new());
        let sink = move |e: Event| {
            events.lock().unwrap().push(e);
        };

        let mut loop_ = Loop::new(provider, executor, sink);
        let sid = loop_.ensure_session(Options {
            session_id: SessionId::new(),
            model: "test".into(),
            max_turns: 0,
            tool_executor: None,
            steer_hint: None,
        });
        loop_
            .session_mut(sid)
            .unwrap()
            .start_turn("hi".into(), None);

        let evs = loop_.run_once(sid).await.unwrap();
        assert!(evs
            .iter()
            .any(|e| matches!(e, Event::BudgetExhausted { .. })));
    }

    #[test]
    fn parse_tool_calls_rejects_malformed() {
        assert!(parse_tool_calls("TOOL_CALL: {not json}").is_err());
        assert!(
            parse_tool_calls("TOOL_CALL: {\"id\":\"1\",\"name\":\"x\",\"arguments\":{}}").is_ok()
        );
    }

    #[test]
    fn session_id_display() {
        let id = SessionId::new();
        assert!(!id.to_string().is_empty());
    }
}
