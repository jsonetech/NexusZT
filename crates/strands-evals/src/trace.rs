// SPDX-License-Identifier: Apache-2.0

//! Session, Trace, and Span types mirroring the Strands Evals Python
//! data model (`strands_evals.types.trace`). These are wire-compatible:
//! serde struct field declaration order equals the JSON key order, and
//! spans are discriminated by the `span_type` tag.

use serde::{Deserialize, Serialize};

/// The role of a message participant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    /// A human or upstream caller.
    User,
    /// The agent under evaluation.
    Assistant,
}

/// The content type carried by a message part.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContentType {
    /// Plain text content.
    Text,
    /// A tool invocation request.
    ToolUse,
    /// The result of a tool invocation.
    ToolResult,
}

/// The kind of a span within a trace.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpanType {
    /// A model inference step.
    Inference,
    /// A tool execution step.
    ExecuteTool,
    /// An agent invocation step.
    InvokeAgent,
}

/// A single tool call.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCall {
    /// Tool name.
    pub name: String,
    /// Tool arguments as a free-form object.
    pub arguments: serde_json::Value,
    /// Optional correlation id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
}

/// The result of a tool call.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolResult {
    /// Result content.
    pub content: String,
    /// Optional error message when the tool failed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// Optional correlation id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
}

/// A tool exposed to an agent.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolConfig {
    /// Tool name.
    pub name: String,
    /// Optional human-readable description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Optional JSON-schema-like parameter description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parameters: Option<serde_json::Value>,
}

/// Plain text message content.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextContent {
    /// Always `"text"`.
    #[serde(rename = "content_type")]
    pub content_type: ContentType,
    /// The text body.
    pub text: String,
}

impl TextContent {
    fn new(text: impl Into<String>) -> Self {
        Self {
            content_type: ContentType::Text,
            text: text.into(),
        }
    }
}

/// A tool-use message part.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCallContent {
    /// Always `"tool_use"`.
    #[serde(rename = "content_type")]
    pub content_type: ContentType,
    /// Tool name.
    pub name: String,
    /// Tool arguments.
    pub arguments: serde_json::Value,
    /// Optional correlation id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
}

/// A tool-result message part.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolResultContent {
    /// Always `"tool_result"`.
    #[serde(rename = "content_type")]
    pub content_type: ContentType,
    /// Result content.
    pub content: String,
    /// Optional error message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// Optional correlation id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
}

/// A message exchanged during a trace. The `role` tag selects the
/// content variant, mirroring the Python `UserMessage` /
/// `AssistantMessage` union.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "role", rename_all = "lowercase")]
pub enum Message {
    /// A user-role message carrying text and/or tool results.
    User {
        /// Message parts.
        content: Vec<MessagePart>,
    },
    /// An assistant-role message carrying text and/or tool calls.
    Assistant {
        /// Message parts.
        content: Vec<MessagePart>,
    },
}

/// A message part, discriminated by `content_type`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "content_type", rename_all = "snake_case")]
pub enum MessagePart {
    /// Plain text.
    Text {
        /// The text body.
        text: String,
    },
    /// A tool call request.
    ToolUse {
        /// Tool name.
        name: String,
        /// Tool arguments.
        arguments: serde_json::Value,
        /// Optional correlation id.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tool_call_id: Option<String>,
    },
    /// A tool result.
    ToolResult {
        /// Result content.
        content: String,
        /// Optional error message.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        error: Option<String>,
        /// Optional correlation id.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tool_call_id: Option<String>,
    },
}

impl MessagePart {
    /// Build a text part.
    pub fn text(text: impl Into<String>) -> Self {
        Self::Text { text: text.into() }
    }
}

/// Identifying and timing metadata attached to every span. Timestamps
/// are UTC strings formatted `%Y-%m-%dT%H:%M:%S.%fZ` in the reference
/// implementation; they are carried here as opaque strings to remain
/// wire-compatible without forcing a timestamp parser on consumers.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpanInfo {
    /// Optional trace id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trace_id: Option<String>,
    /// Optional span id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub span_id: Option<String>,
    /// Session id.
    pub session_id: String,
    /// Optional parent span id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_span_id: Option<String>,
    /// Start timestamp (UTC string).
    pub start_time: String,
    /// End timestamp (UTC string).
    pub end_time: String,
}

/// An inference span: a model step carrying messages.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InferenceSpan {
    /// Always `"inference"`.
    #[serde(rename = "span_type")]
    pub span_type: SpanType,
    /// Messages exchanged in this step.
    pub messages: Vec<Message>,
    /// Identifying and timing metadata.
    pub span_info: SpanInfo,
    /// Optional free-form metadata.
    #[serde(default)]
    pub metadata: Option<serde_json::Value>,
}

/// A tool-execution span.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolExecutionSpan {
    /// Always `"execute_tool"`.
    #[serde(rename = "span_type")]
    pub span_type: SpanType,
    /// The tool that was called.
    pub tool_call: ToolCall,
    /// The result of the call.
    pub tool_result: ToolResult,
    /// Optional id of the agent span that requested the call.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent_span_id: Option<String>,
    /// Identifying and timing metadata.
    pub span_info: SpanInfo,
    /// Optional free-form metadata.
    #[serde(default)]
    pub metadata: Option<serde_json::Value>,
}

/// An agent-invocation span.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentInvocationSpan {
    /// Always `"invoke_agent"`.
    #[serde(rename = "span_type")]
    pub span_type: SpanType,
    /// The prompt given to the agent.
    pub user_prompt: String,
    /// The agent's response.
    pub agent_response: String,
    /// Tools available to the agent.
    pub available_tools: Vec<ToolConfig>,
    /// Optional system prompt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub system_prompt: Option<String>,
    /// Identifying and timing metadata.
    pub span_info: SpanInfo,
    /// Optional free-form metadata.
    #[serde(default)]
    pub metadata: Option<serde_json::Value>,
}

/// A span within a trace, discriminated by `span_type`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Span {
    /// An inference span.
    Inference(InferenceSpan),
    /// A tool-execution span.
    ExecuteTool(ToolExecutionSpan),
    /// An agent-invocation span.
    InvokeAgent(AgentInvocationSpan),
}

/// A trace: an ordered list of spans plus identifying ids.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trace {
    /// The spans in this trace.
    pub spans: Vec<Span>,
    /// Trace id.
    pub trace_id: String,
    /// Session id.
    pub session_id: String,
}

/// A session: one or more traces plus a session id.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    /// The traces in this session.
    pub traces: Vec<Trace>,
    /// Session id.
    pub session_id: String,
}

impl Session {
    /// Create a new empty session with the given id.
    pub fn new(session_id: impl Into<String>) -> Self {
        Self {
            traces: Vec::new(),
            session_id: session_id.into(),
        }
    }
}

// Keep the standalone content constructors available for callers that
// build message parts by hand (they are not part of the wire format).
#[allow(dead_code)]
fn _unused(text: &str) -> TextContent {
    TextContent::new(text)
}
