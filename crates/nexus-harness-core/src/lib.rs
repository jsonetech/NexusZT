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

pub mod account;
pub mod approval;
pub mod attachment;
pub mod auth_selector;
pub mod boot;
pub mod browser_use;
pub mod claude_code_mods;
pub mod client_modules;
pub mod client_resources;
pub mod commands;
pub mod compaction;
pub mod computer_use;
pub mod context;
pub mod conversation;
pub mod credentials;
pub mod deliverables;
pub mod dock;
pub mod exec_host;
pub mod extensions;
pub mod feedback;
pub mod filesystem;
pub mod forge;
pub mod goal;
pub mod guard;
pub mod identity;
pub mod im;
pub mod interaction;
pub mod jobs;
pub mod liveshare;
pub mod llm_streaming;
pub mod lsp;
pub mod mcp_manager;
pub mod office_kit;
pub mod otel;
pub mod permission_presets;
pub mod plan;
pub mod plugin;
pub mod preset;
pub mod ptc_runtime;
pub mod read_aloud;
pub mod sandbox_policy;
pub mod schedule;
pub mod scope;
pub mod search;
pub mod session;
pub mod session_projection;
pub mod session_query;
pub mod session_reference;
pub mod session_search;
pub mod session_telemetry;
pub mod session_title;
pub mod settings;
pub mod shared_texture;
pub mod shell_spec;
pub mod sidebar_right;
pub mod skill;
pub mod slots;
pub mod spill;
#[cfg(feature = "sqlite")]
pub mod sqlite_store;
pub mod ssh;
pub mod storage;
pub mod subagent;
pub mod subprocess_policy;
pub mod system_prompt;
pub mod team;
pub mod telemetry;
pub mod terminal;
pub mod todo;
pub mod token_meter;
pub mod tools;
pub mod translation;
pub mod typert;
pub mod user_questions;
pub mod voice_input;
pub mod web;
pub mod web_client;
pub mod web_server;
pub mod webhook;
pub mod working_directory;
pub mod workspace;
pub mod worktrees;

pub use account::{
    authorize_biz_path, parse_api_response, AccountApiResponse, AccountBizApiDomain,
    AccountClientMetadata, AccountError, AccountView, RunningTaskTracker, MAX_API_RESPONSE_BYTES,
};
pub use approval::{
    project_approval_state, set_approval_policy, ApprovalDecision, ApprovalError,
    ApprovalOutcome, ApprovalPolicy, ApprovalRequest, ApprovalRequestId, ApprovalService,
    ApprovalState,
};
pub use attachment::{AttachmentError, AttachmentMeta, AttachmentPolicy, AttachmentRegistry};
pub use auth_selector::{AuthSelectError, AuthSelector, AuthSource, AuthSourceKind};
pub use boot::{
    validate_exemption_key, validate_market_query, BootError, BundleAvailability,
    BundleUpdateMethod, ChangeApplication, ChangeResult, MarketQuery, PendingModule,
    PendingModuleReason, ProfileReconciliation, ProfileRestartReason, VersionExemptionStore,
    MAX_MARKET_QUERY_LIMIT,
};
pub use browser_use::{BrowserUseError, BrowserUseRegistry};
pub use claude_code_mods::{ModEntry, ModError, ModRegistry, MAX_MOD_STORE_BYTES, SUPPORTED_MOD_EVENTS};
pub use client_modules::{
    compose_boot_graph, escape_boot_json_for_script, ClientIsolation, WebBootBatch,
    WebBootBatchPhase, WebBootEntry, WebBootGraph, WebBootRelease, MAX_COMBO_URL_BYTES,
};
pub use client_resources::{
    protocol_of, ClientResourceRegistry, ResourceError, ResourceSnapshot, ResourceStatus,
    RESOURCE_URL_PREFIX,
};
pub use commands::{CommandRegistry, CommandSpec};
pub use compaction::{compact_session, CompactionConfig, CompactionResult};
pub use computer_use::{
    compute_session_app_status, ComputerUseError, ComputerUseRegistry, CuaSessionAppStatus,
    CuaSystemPermission, CUA_ACTIVE_WINDOW_MS,
};
pub use context::{
    assemble_context, AssembledContext, ContextBudget, ContextPriority, ContextSection,
};
pub use conversation::{
    ChatNode, ConversationAssembler, ConversationTarget, GroupSnapshot, TrajectoryEntry,
};
pub use credentials::{CredentialError, CredentialRef, CredentialRegistry, CredentialScope};
pub use deliverables::{
    project_deliverables, DeliverablesSnapshot, FileChangeSummary, PresentedFile,
};
pub use dock::{
    apply_op, plan_open_content, replay, DockError, DockState, LayoutOp, PaneId, PaneNode,
    Sequencer, SplitDirection, SplitId, SplitNode, TabId, TabRecord,
};
pub use exec_host::{
    clip_progress_line, verify_handshake, ExecHostCapabilities, ExecHostError,
    ExecHostHandshakeReply, ExecHostHandshakeRequest, ExecHostInfo, ExecHostOpenStage,
    ExecHostProtocolVersion, ExecHostRegistry, ExecHostSandboxCapability,
    EXEC_HOST_PROTOCOL_MAJOR, EXEC_HOST_PROTOCOL_MINOR, MAX_PROGRESS_LINE_UTF16,
};
pub use extensions::{
    DynamicPackage, DynamicPluginRecord, DynamicPluginRegistry, DynamicPluginState, ExtensionError,
};
pub use feedback::{FeedbackEntry, FeedbackKind, FeedbackLedger};
pub use filesystem::{
    apply_literal_edit, validate_create_mode, FsEditRequest, FsEntryType, FsError, FsErrorCode,
    FsObservation, FsTarget, FsWriteIntent, ObservationPolicy,
};
pub use forge::{
    change_request_key, ChangeRequestNoun, ChangeRequestRef, ChangeRequestState,
    ChangeRequestStateChange, ForgeError, ForgeProviderDesc, ForgeReadinessState, ForgeRegistry,
    ForgeRepository,
};
pub use goal::{apply_goal_command, project_goal, GoalCommand, GoalError, GoalRecord, GoalState};
pub use guard::{
    RepeatOutcome, RepeatToolConfig, RepeatToolGuard, TimeoutDecision, TimeoutPolicy,
};
pub use identity::{AnonymousUserId, IdentityContext};
pub use im::{
    im_chat_key, im_message_key, validate_received_media_url, ImDeliveryMode, ImError, ImReceipt,
    ImReceiptStore, ImSendOutcome,
};
pub use interaction::{
    InteractionError, InteractionPrompt, InteractionQueue, PromptMode, PromptOption, PromptState,
};
pub use jobs::{JobCompletionNotice, JobError, JobRecord, JobRegistry, JobState};
pub use liveshare::{
    classify_relay_status, is_tool_allowed_for_viewer, parse_viewer_mode, ForkOperationLedger,
    LiveshareError, RelayAuthorityAction, ViewerSessionMode, READ_ONLY_FORK_CEILING,
    WRITE_EXTRA_TOOLS,
};
pub use llm_streaming::{
    AssembledBlock, BlockAssembler, FinishReason, StreamBlockKind, StreamChunk, TokenUsage,
};
pub use lsp::{
    LspError, LspErrorCode, LspHover, LspLocation, LspOperation, LspPosition, LspProviderInfo,
    LspRange, LspRegistry,
};
pub use mcp_manager::{
    qualify_tool_name, McpErrorCode, McpManagedServerView, McpManagerError, McpServerManager,
    McpServerState, McpToolEntry, McpTransport,
};
pub use office_kit::{
    office_cache_key, validate_render_backend, OfficeExtension, OfficeKitError, OfficeKitPriority,
    OfficeRenderer,
};
pub use otel::{
    classify_shell_impl, ByteBoundedQueue, ExecutionEnvironmentSnapshot, ShellImplementation,
    DEFAULT_SESSION_LOG_MAX_BYTES,
};
pub use permission_presets::{
    PermissionPresetError, PermissionPresetOption, PermissionPresetService, PermissionPresetSpec,
    AUTO_PRESET, CUSTOM_PRESET,
};
pub use plan::{project_plan, PlanItem, PlanItemStatus, PlanSnapshot};
pub use plugin::{EffectScope, PluginError, PluginId, PluginManifest, PluginRegistry};
pub use preset::{AgentPreset, PersonaSpec, PresetError, PresetRegistry, PresetRevision};
pub use ptc_runtime::{
    resolve_ptc_spec, validate_binding_global, PtcProgramFormat, PtcRunFailure, PtcRunFailureKind,
    PtcRunRequest, PtcRunSpec, PtcRuntimeError, RESERVED_BINDING_GLOBALS, RESERVED_ERROR_MEMBERS,
};
pub use read_aloud::{
    plan_reading_segments, resolve_voice, validate_segment_request, ReadAloudError, ReadingPlan,
    ReadingSegment, SynthesisLocation,
};
pub use sandbox_policy::{
    classify_sandbox_stderr, RunnerFailureRule, SandboxEnforcement, SandboxExecutionPolicy,
    SandboxMode, SandboxOutcomeClass,
};
pub use schedule::{
    ScheduleError, ScheduleRecord, ScheduleRegistry, ScheduleRule, ScheduleState, ScheduleTarget,
};
pub use scope::{
    merge_named, AnonymousEntries, NamedEntries, ScopeError, ScopeKey, ScopeLayer, ScopedLayers,
};
pub use search::{paginate_events, search_events, EventPage, SearchHit, SearchQuery};
pub use session::{
    SessionError, SessionEvent, SessionEventKind, SessionLog, SessionProjection,
};
pub use session_projection::{
    CachedSnapshotOptions, ProjectionApplyFn, ProjectionError, ProjectionInitFn,
    ProjectionSnapshot, ProjectionStateMeta, ProjectionUnit, ProjectionViewFn,
    SessionProjectionRegistry,
};
pub use session_query::{
    filter_events, filter_sessions, read_event_window, trace_session_lineage, SessionAvailability,
    SessionEventRecord, SessionEventResultFilter, SessionEventSurface, SessionEventWindow,
    SessionLineageNode, SessionLineageTrace, SessionQueryError, SessionQueryErrorCode,
    SessionRecord, SessionResultFilter,
};
pub use session_reference::{
    build_reference_snapshot, format_session_mention, list_reference_candidates,
    FileReferenceCandidate, FileReferenceKind, SessionReferenceCandidate, SessionReferenceEntry,
    SessionReferenceError, SessionReferenceErrorCode, SessionReferenceInput,
    SessionReferenceMentionCandidate, SessionReferenceSource, SessionSummaryInput,
    DEFAULT_MAX_REFERENCES, DEFAULT_REFERENCE_BUDGET_BYTES,
};
pub use session_search::{
    find_utf16_highlights, search_within_session, SessionSearchCapabilities,
    SessionSearchError, SessionSearchErrorCode, SessionSearchField, SessionSearchHighlightSpan,
    SessionSearchMatch, SessionSearchScope, SessionSearchWithinResult,
};
pub use session_title::{
    accept_automatic_title, fold_session_title, normalize_title, set_user_title,
    SessionTitleError, SessionTitleEventData, SessionTitleModelIdentity, SessionTitleSnapshot,
    SessionTitleSource, DEFAULT_TITLE_MAX_BYTES,
};
pub use session_telemetry::{
    apply_redact_waterfall, capture_ledger_record, capture_ops_record, RedactRuleFn,
    SessionTelemetryCapture, SessionTelemetryChannel, SessionTelemetryRecord,
    SessionTelemetrySeverity, SessionTelemetrySharingStatus,
};
pub use settings::{
    SettingDescriptor, SettingFieldType, SettingsError, SettingsProjection, SettingsRegistry,
};
pub use shared_texture::{SharedTextureClaim, SharedTextureClaimManager, SharedTextureError};
pub use shell_spec::{
    parse_exit_status, resolve_shell_spec, ParsedExitStatus, ShellDialect, ShellExecRequest,
    ShellExecSpec, ShellExpiryPolicy, ShellProgram, ShellResolverConfig, ShellRunResult,
    ShellSandboxInfo, ShellSpecError,
};
pub use sidebar_right::{
    file_address_for, parse_file_address, ParsedFileAddress, SidebarTabError, SidebarTabRegistry,
    SidebarTabTypeDef, TabClaim, TabPriorityBand, RESOURCE_SCHEME_PREFIX,
};
pub use skill::{SkillCatalog, SkillError, SkillSpec};
pub use slots::{SlotCore, SlotError, SlotKind, SlotSpec};
pub use spill::{SpillPolicy, SpillRef, SpillStore};
#[cfg(feature = "sqlite")]
pub use sqlite_store::{HarnessSqliteStore, StoreError};
pub use ssh::{
    validate_ssh_config, HelperLaunch, SshConfig, SshConfigError, SshConnectionState,
    MAX_SSH_REQUEST_TIMEOUT_MS,
};
pub use storage::{DomainChangeEvent, DomainEntry, DomainKvStore, StorageError};
pub use subagent::{SubagentError, SubagentMode, SubagentRecord, SubagentRegistry, SubagentState};
pub use subprocess_policy::{ScrubbedSpawnSpec, SubprocessPolicy, SubprocessPolicyError};
pub use system_prompt::{
    interpolate_vars, AssembledContext as AssembledPromptContext, AssembledSection,
    PromptAssembly, PromptContext, PromptSection, SystemPromptError, SystemPromptRegistry,
};
pub use team::{TeamBoard, TeamError, TeamMember, TeamMessage, TeamRole};
pub use telemetry::{LatencySummary, TelemetryRegistry, TelemetrySnapshot};
pub use terminal::{
    TerminalError, TerminalRegistry, TerminalSessionSnapshot, TerminalSessionStatus,
    TerminalWaitReason,
};
pub use todo::{
    fold_todos, todo_reminder_snapshot, write_todos, TodoError, TodoItem, TodoReminder, TodoStatus,
};
pub use token_meter::{
    estimate_event_tokens, estimate_text_tokens, measure_tokens, project_context_pressure,
    ContextPressureProjection, TokenMeasurement, TokenMeasurementBaseline, TokenSurfaceNode,
};
pub use tools::{ToolDefinition, ToolHostMode, ToolRegistry, ToolRegistryError, ToolSchema};
pub use translation::{
    resolve_translation, TranslationError, TranslationErrorCode, TranslationProvider,
    TranslationRequest, TranslationSpec,
};
pub use typert::{
    InvocationDescriptor, RemoteAccessResource, TypertError, TypertGatewayErrorCode,
    TypertLookupDefinition, TypertRegistry,
};
pub use user_questions::{
    fold_user_questions, validate_answer_batch, validate_question_request, ApprovalRememberLabels,
    AskUserQuestionAnswer, AskUserQuestionAnswerItem, AskUserQuestionIntent, AskUserQuestionItem,
    AskUserQuestionOption, PendingUserQuestion, SettledUserQuestion, UserQuestionError,
    UserQuestionProjectionView, UserQuestionState, MAX_QUESTION_TIMEOUT_MS,
};
pub use voice_input::{
    normalize_language_hint, select_speech_provider, SpeechError, SpeechLocation,
    SpeechProviderInfo, SpeechReadiness,
};
pub use web::{
    enforce_max_results, select_web_provider, WebError, WebFetchBody, WebFetchResult,
    WebProviderInfo, WebSearchResult, WebSearchSource,
};
pub use web_client::{apply_read_action, SessionReadAction, SessionReadState};
pub use web_server::{
    is_loopback_host, is_wildcard_host, validate_bind_host, WebAuthRule, WebRouteEntry,
    WebRouteKind, WebRouteTable, WebServerError,
};
pub use webhook::{
    VerifiedWebhookDelivery, WebhookDispatchOutcome, WebhookError, WebhookModelSelection,
    WebhookRuleFn, WebhookRuntime, WebhookSessionRequest, MAX_SAFE_INTEGER,
};
pub use working_directory::{
    fold_working_directory, recover_original_project, set_execution_host, set_working_directory,
    WorkingDirectoryError, WorkingDirectoryHost, WorkingDirectoryState, WorkingDirectoryUpdate,
    WorkspaceRootChange,
};
pub use workspace::{WorkspaceError, WorkspaceRoot};
pub use worktrees::{
    fold_session_worktree, resolve_pool_path, validate_request_mutation, SessionWorktree,
    SessionWorktreeState, WorktreeError, WorktreeRecord, WorktreeRequest, DEFAULT_WORKTREE_POOL,
};
