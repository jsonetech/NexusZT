// SPDX-License-Identifier: Apache-2.0
//! Clean-room pure-Rust harness architecture inspired by
//! `deepseek-ai/deepseek-harness` (`MIT`, `@c66d0951`).
//!
//! Unifies five composable, framework-free pillars:
//! - [`plugin`]: Cordis-style effect-scoped [`PluginRegistry`] with LIFO teardown.
//! - [`session`]: Append-only hash-chained [`SessionLog`] with fork and projections.
//! - [`conversation`]: Target-neutral `(kind, id)` [`ConversationAssembler`]
//!   producing independent `chat` and `trajectory` snapshots.
//! - [`slots`]: Typed [`SlotCore`] enforcing declaration = render authorization.
//! - [`dock`]: Pure recursive split-tree [`DockEngine`] with invertible
//!   [`LayoutOp`] and linear [`Sequencer`] undo/redo history.

#![forbid(unsafe_code)]

pub mod commands;
pub mod compaction;
pub mod conversation;
pub mod deliverables;
pub mod dock;
pub mod goal;
pub mod guard;
pub mod plan;
pub mod plugin;
pub mod preset;
pub mod schedule;
pub mod search;
pub mod session;
pub mod slots;
pub mod spill;
pub mod subagent;

pub use commands::{CommandRegistry, CommandSpec};
pub use compaction::{compact_session, CompactionConfig, CompactionResult};
pub use conversation::{
    ChatNode, ConversationAssembler, ConversationTarget, GroupSnapshot, TrajectoryEntry,
};
pub use deliverables::{
    project_deliverables, DeliverablesSnapshot, FileChangeSummary, PresentedFile,
};
pub use dock::{
    apply_op, plan_open_content, replay, DockError, DockState, LayoutOp, PaneId, PaneNode,
    Sequencer, SplitDirection, SplitId, SplitNode, TabId, TabRecord,
};
pub use goal::{apply_goal_command, project_goal, GoalCommand, GoalError, GoalRecord, GoalState};
pub use guard::{
    RepeatOutcome, RepeatToolConfig, RepeatToolGuard, TimeoutDecision, TimeoutPolicy,
};
pub use plan::{project_plan, PlanItem, PlanItemStatus, PlanSnapshot};
pub use plugin::{EffectScope, PluginError, PluginId, PluginManifest, PluginRegistry};
pub use preset::{AgentPreset, PersonaSpec, PresetError, PresetRegistry, PresetRevision};
pub use schedule::{
    ScheduleError, ScheduleRecord, ScheduleRegistry, ScheduleRule, ScheduleState, ScheduleTarget,
};
pub use search::{paginate_events, search_events, EventPage, SearchHit, SearchQuery};
pub use session::{
    SessionError, SessionEvent, SessionEventKind, SessionLog, SessionProjection,
};
pub use slots::{SlotCore, SlotError, SlotKind, SlotSpec};
pub use spill::{SpillPolicy, SpillRef, SpillStore};
pub use subagent::{SubagentError, SubagentMode, SubagentRecord, SubagentRegistry, SubagentState};
