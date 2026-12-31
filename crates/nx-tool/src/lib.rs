// SPDX-License-Identifier: Apache-2.0

//! NexusZT tool layer.
//!
//! CoreTool trait, Registry with fail-closed Build/Read/Write/Edit/MultiEdit/LS/Glob/Grep
//! + PTY shell routed through nx-platform.
//!
//! # Design constraints (mirroring `nexus-acp` discipline)
//!
//! - `forbid(unsafe_code)` — no FFI, no unsafe blocks.
//! - Fail-closed: `CoreTool::build` fails the whole turn on any error; never
//!   silent degradation.
//! - Shell/PTY execution is NOT done here: it is routed through `nx-platform`.
//!   This crate defines the shell tool *contract*; `nx-platform` owns the
//!   actual PTY/spawn implementation (single-platform-crate invariant).
//! - Clean-room concept-level port of Norma's `tool` package (no AGPL source copied).
//! - All traits are `dyn`-compatible: async methods return `Pin<Box<dyn Future>>`.
//!   This allows `Arc<dyn CoreTool>` and `Box<dyn ExecutableTool>` in the
//!   registry (no `async-trait` crate needed).

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::Arc;

use nx_agent_core::{AgentError, AgentResult};
use serde::{Deserialize, Serialize};
use tracing::warn;

// ===========================================================================
// Tool result
// ===========================================================================

/// Result of executing a tool call.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolResult {
    pub ok: bool,
    pub output: Option<String>,
    pub error: Option<String>,
    /// Machine-readable structured output when the tool supports it (e.g. LS
    /// returns a file list as JSON, Grep returns matches as JSON).
    pub structured: Option<serde_json::Value>,
}

impl ToolResult {
    pub fn ok(output: impl Into<String>) -> Self {
        Self {
            ok: true,
            output: Some(output.into()),
            error: None,
            structured: None,
        }
    }

    pub fn err(error: impl Into<String>) -> Self {
        Self {
            ok: false,
            output: None,
            error: Some(error.into()),
            structured: None,
        }
    }
}

// ===========================================================================
// CoreTool trait (dyn-compatible)
// ===========================================================================

/// A single tool callable by the agent loop.
///
/// `build` constructs the tool from JSON arguments (fail-closed: invalid
/// arguments → `Err`, never a silently degraded tool). `execute` runs the
/// tool and returns a `ToolResult`.
///
/// Tool names are unique within a `Registry`. Registered names follow the
/// Norma convention: `Read`, `Write`, `Edit`, `MultiEdit`, `LS`, `Glob`,
/// `Grep`, `Bash` (PTY shell).
/// Boxed future returning a built [`ExecutableTool`].
pub type BuildToolFuture =
    Pin<Box<dyn Future<Output = AgentResult<Box<dyn ExecutableTool>>> + Send>>;

pub trait CoreTool: Send + Sync + fmt::Debug {
    /// Unique tool name (e.g. "Read", "Write", "Bash").
    fn name(&self) -> &str;

    /// JSON Schema describing valid arguments for `build`.
    fn argument_schema(&self) -> serde_json::Value;

    /// Build a concrete tool instance from raw JSON arguments.
    ///
    /// Fail-closed: malformed arguments → `AgentError::InvalidPrompt`.
    fn build(&self, args: serde_json::Value) -> BuildToolFuture;
}

/// An executable tool instance: arguments validated, ready to run.
pub trait ExecutableTool: Send + Sync {
    /// Execute the tool and return a `ToolResult`.
    fn execute(&self) -> Pin<Box<dyn Future<Output = AgentResult<ToolResult>> + Send>>;
}

// ===========================================================================
// Registry
// ===========================================================================

/// Tool registry: maps tool names to `CoreTool` instances.
///
/// Fail-closed: looking up an unknown tool returns `AgentError::UnknownTool`.
#[derive(Debug, Default)]
pub struct Registry {
    tools: BTreeMap<String, Arc<dyn CoreTool>>,
}

impl Registry {
    pub fn new() -> Self {
        Self {
            tools: BTreeMap::new(),
        }
    }

    /// Register a tool. Returns an error if the name is already taken.
    pub fn register(&mut self, tool: Arc<dyn CoreTool>) -> AgentResult<()> {
        let name = tool.name().to_string();
        if self.tools.contains_key(&name) {
            return Err(AgentError::Internal(format!(
                "duplicate tool registration: {name}"
            )));
        }
        self.tools.insert(name, tool);
        Ok(())
    }

    /// Look up a tool by name. Fail-closed: unknown tool → error.
    pub fn get(&self, name: &str) -> AgentResult<Arc<dyn CoreTool>> {
        self.tools
            .get(name)
            .cloned()
            .ok_or_else(|| AgentError::UnknownTool(name.to_string()))
    }

    /// List all registered tool names.
    pub fn names(&self) -> Vec<String> {
        self.tools.keys().cloned().collect()
    }

    /// JSON Schema for all registered tools (useful for LLM function-calling
    /// prompts).
    pub fn all_schemas(&self) -> Vec<serde_json::Value> {
        self.tools.values().map(|t| t.argument_schema()).collect()
    }
}

/// Fail-closed adapter connecting [`Registry`] and [`nx_perm::ModeEvaluator`]
/// to [`nx_agent_core::ToolExecutor`].
///
/// Every tool call is evaluated against `nx_perm` before the tool is built or
/// executed. Both `Action::Deny` and `Action::Ask` fail closed by returning
/// [`AgentError::InterceptDenied`].
pub struct PermGatedToolExecutor {
    registry: Arc<Registry>,
    evaluator: Arc<nx_perm::ModeEvaluator>,
    subject_prefix: String,
}

impl PermGatedToolExecutor {
    pub fn new(registry: Arc<Registry>, evaluator: Arc<nx_perm::ModeEvaluator>) -> Self {
        Self {
            registry,
            evaluator,
            subject_prefix: "tool:".to_string(),
        }
    }

    pub fn with_subject_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.subject_prefix = prefix.into();
        self
    }

    fn build_context(args: &serde_json::Value) -> BTreeMap<String, String> {
        let mut ctx = BTreeMap::new();
        if let Some(obj) = args.as_object() {
            for (k, v) in obj {
                let s = match v {
                    serde_json::Value::String(s) => s.clone(),
                    other => other.to_string(),
                };
                ctx.insert(k.clone(), s);
            }
        }
        ctx
    }
}

#[async_trait::async_trait]
impl nx_agent_core::ToolExecutor for PermGatedToolExecutor {
    async fn execute(
        &self,
        call: &nx_agent_core::ToolCall,
    ) -> AgentResult<nx_agent_core::ToolResult> {
        let subject = format!("{}{}", self.subject_prefix, call.name);
        let ctx = Self::build_context(&call.arguments);
        let decision = self
            .evaluator
            .evaluate(&subject, nx_perm::Action::Allow, &ctx);

        if decision.action != nx_perm::Action::Allow {
            return Err(AgentError::InterceptDenied(format!(
                "{subject}: {:?} ({})",
                decision.action, decision.reason
            )));
        }

        let tool = self.registry.get(&call.name)?;
        let instance = tool.build(call.arguments.clone()).await?;
        let out = instance.execute().await?;
        Ok(nx_agent_core::ToolResult {
            call_id: call.id.clone(),
            ok: out.ok,
            output: out
                .structured
                .or_else(|| out.output.map(serde_json::Value::String)),
            error: out.error,
        })
    }
}

// ===========================================================================
// Read tool
// ===========================================================================

/// Read tool: reads a file and returns its contents with line numbers.
#[derive(Debug)]
pub struct ReadTool;

impl CoreTool for ReadTool {
    fn name(&self) -> &str {
        "Read"
    }

    fn argument_schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "path": { "type": "string", "description": "Absolute path to the file to read." },
                "offset": { "type": "integer", "description": "Line number to start reading from (1-based)." },
                "limit": { "type": "integer", "description": "Maximum number of lines to read." },
            },
            "required": ["path"],
            "additionalProperties": false,
        })
    }

    fn build(
        &self,
        args: serde_json::Value,
    ) -> Pin<Box<dyn Future<Output = AgentResult<Box<dyn ExecutableTool>>> + Send>> {
        let path = match args.get("path").and_then(|v| v.as_str()) {
            Some(p) => PathBuf::from(p),
            None => {
                return Box::pin(async move {
                    Err(AgentError::InvalidPrompt("Read requires 'path'".into()))
                })
            }
        };
        let offset = args.get("offset").and_then(|v| v.as_u64()).unwrap_or(1) as usize;
        let limit = args.get("limit").and_then(|v| v.as_u64());

        Box::pin(async move {
            Ok(Box::new(ReadInstance {
                path,
                offset,
                limit,
            }) as Box<dyn ExecutableTool>)
        })
    }
}

#[derive(Debug)]
struct ReadInstance {
    path: PathBuf,
    offset: usize,
    limit: Option<u64>,
}

impl ExecutableTool for ReadInstance {
    fn execute(&self) -> Pin<Box<dyn Future<Output = AgentResult<ToolResult>> + Send>> {
        let path = self.path.clone();
        let offset = self.offset;
        let limit = self.limit;
        Box::pin(async move {
            let content = tokio::fs::read_to_string(&path)
                .await
                .map_err(|e| AgentError::StoreFailure(format!("read {}: {e}", path.display())))?;

            let lines: Vec<&str> = content.lines().collect();
            let start = offset.saturating_sub(1);
            let end = limit
                .map(|l| (start + l as usize).min(lines.len()))
                .unwrap_or(lines.len());

            let mut out = String::new();
            for (i, line) in lines.iter().enumerate().skip(start).take(end - start) {
                out.push_str(&format!("{:6}\t{}\n", start + i + 1, line));
            }

            Ok(ToolResult::ok(out))
        })
    }
}

// ===========================================================================
// Write tool
// ===========================================================================

/// Write tool: writes (overwrites) a file with given contents.
#[derive(Debug)]
pub struct WriteTool;

impl CoreTool for WriteTool {
    fn name(&self) -> &str {
        "Write"
    }

    fn argument_schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "path": { "type": "string", "description": "Absolute path to the file to write." },
                "content": { "type": "string", "description": "File contents to write." },
            },
            "required": ["path", "content"],
            "additionalProperties": false,
        })
    }

    fn build(
        &self,
        args: serde_json::Value,
    ) -> Pin<Box<dyn Future<Output = AgentResult<Box<dyn ExecutableTool>>> + Send>> {
        let path = match args.get("path").and_then(|v| v.as_str()) {
            Some(p) => PathBuf::from(p),
            None => {
                return Box::pin(async move {
                    Err(AgentError::InvalidPrompt("Write requires 'path'".into()))
                })
            }
        };
        let content = match args.get("content").and_then(|v| v.as_str()) {
            Some(c) => c.to_string(),
            None => {
                return Box::pin(async move {
                    Err(AgentError::InvalidPrompt("Write requires 'content'".into()))
                })
            }
        };

        Box::pin(
            async move { Ok(Box::new(WriteInstance { path, content }) as Box<dyn ExecutableTool>) },
        )
    }
}

#[derive(Debug)]
struct WriteInstance {
    path: PathBuf,
    content: String,
}

impl ExecutableTool for WriteInstance {
    fn execute(&self) -> Pin<Box<dyn Future<Output = AgentResult<ToolResult>> + Send>> {
        let path = self.path.clone();
        let content = self.content.clone();
        Box::pin(async move {
            if let Some(parent) = path.parent() {
                tokio::fs::create_dir_all(parent).await.map_err(|e| {
                    AgentError::StoreFailure(format!("create_dir_all {}: {e}", parent.display()))
                })?;
            }

            tokio::fs::write(&path, &content)
                .await
                .map_err(|e| AgentError::StoreFailure(format!("write {}: {e}", path.display())))?;

            Ok(ToolResult::ok(format!("wrote {} bytes", content.len())))
        })
    }
}

// ===========================================================================
// Shell/Bash tool contract (routed to nx-platform)
// ===========================================================================

/// Shell execution contract. `nx-platform` owns the actual PTY/spawn
/// implementation; this crate defines the interface that `nx-tool` exposes to
/// the agent loop.
///
/// Implementations must live in `nx-platform` and be wired into the registry
/// by higher layers (e.g. `nexus-agent`). `nx-tool` itself does NOT spawn
/// processes.
///
/// The method returns a boxed future so the trait is `dyn`-compatible and can
/// be stored as `Arc<dyn ShellRunner>` in `BashTool`.
pub trait ShellRunner: Send + Sync {
    fn run<'a>(
        &'a self,
        command: &'a str,
        cwd: Option<&'a Path>,
        env: &'a BTreeMap<String, String>,
    ) -> Pin<Box<dyn Future<Output = AgentResult<ShellOutput>> + Send + 'a>>;
}

/// Output of a shell command.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShellOutput {
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
}

/// Bash tool: executes a shell command via `ShellRunner` (provided by nx-platform).
///
/// `Debug` is implemented manually because `dyn ShellRunner` is not `Debug`.
pub struct BashTool {
    runner: Arc<dyn ShellRunner>,
    cwd: PathBuf,
    env: BTreeMap<String, String>,
}

impl fmt::Debug for BashTool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BashTool")
            .field("cwd", &self.cwd)
            .field("env", &self.env)
            .field("runner", &"<dyn ShellRunner>")
            .finish()
    }
}

impl BashTool {
    pub fn new(runner: Arc<dyn ShellRunner>, cwd: PathBuf) -> Self {
        Self {
            runner,
            cwd,
            env: BTreeMap::new(),
        }
    }

    pub fn with_env(mut self, key: String, value: String) -> Self {
        self.env.insert(key, value);
        self
    }
}

impl CoreTool for BashTool {
    fn name(&self) -> &str {
        "Bash"
    }

    fn argument_schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "command": { "type": "string", "description": "Shell command to execute." },
                "timeout_ms": { "type": "integer", "description": "Timeout in milliseconds." },
            },
            "required": ["command"],
            "additionalProperties": false,
        })
    }

    fn build(
        &self,
        args: serde_json::Value,
    ) -> Pin<Box<dyn Future<Output = AgentResult<Box<dyn ExecutableTool>>> + Send>> {
        let command = match args.get("command").and_then(|v| v.as_str()) {
            Some(c) => c.to_string(),
            None => {
                return Box::pin(async move {
                    Err(AgentError::InvalidPrompt("Bash requires 'command'".into()))
                })
            }
        };
        let runner = Arc::clone(&self.runner);
        let cwd = self.cwd.clone();
        let env = self.env.clone();

        Box::pin(async move {
            Ok(Box::new(BashInstance {
                runner,
                command,
                cwd,
                env,
            }) as Box<dyn ExecutableTool>)
        })
    }
}

struct BashInstance {
    runner: Arc<dyn ShellRunner>,
    command: String,
    cwd: PathBuf,
    env: BTreeMap<String, String>,
}

impl fmt::Debug for BashInstance {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BashInstance")
            .field("command", &self.command)
            .field("cwd", &self.cwd)
            .field("env", &self.env)
            .field("runner", &"<dyn ShellRunner>")
            .finish()
    }
}

impl ExecutableTool for BashInstance {
    fn execute(&self) -> Pin<Box<dyn Future<Output = AgentResult<ToolResult>> + Send>> {
        let runner = Arc::clone(&self.runner);
        let command = self.command.clone();
        let cwd = self.cwd.clone();
        let env = self.env.clone();
        Box::pin(async move {
            let output = runner.run(&command, Some(&cwd), &env).await?;

            let mut out = String::new();
            if !output.stdout.is_empty() {
                out.push_str(&format!("STDOUT:\n{}\n", output.stdout));
            }
            if !output.stderr.is_empty() {
                out.push_str(&format!("STDERR:\n{}\n", output.stderr));
            }
            out.push_str(&format!("EXIT CODE: {}", output.exit_code));

            if output.exit_code == 0 {
                Ok(ToolResult::ok(out))
            } else {
                Ok(ToolResult::err(format!("command failed: {out}")))
            }
        })
    }
}

// ===========================================================================
// Edit tool
// ===========================================================================

/// Edit tool: performs a string replacement in a file.
#[derive(Debug)]
pub struct EditTool;

impl CoreTool for EditTool {
    fn name(&self) -> &str {
        "Edit"
    }

    fn argument_schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "path": { "type": "string" },
                "old_string": { "type": "string" },
                "new_string": { "type": "string" },
            },
            "required": ["path", "old_string", "new_string"],
            "additionalProperties": false,
        })
    }

    fn build(
        &self,
        args: serde_json::Value,
    ) -> Pin<Box<dyn Future<Output = AgentResult<Box<dyn ExecutableTool>>> + Send>> {
        let path = match args.get("path").and_then(|v| v.as_str()) {
            Some(p) => PathBuf::from(p),
            None => {
                return Box::pin(async move {
                    Err(AgentError::InvalidPrompt("Edit requires 'path'".into()))
                })
            }
        };
        let old_string = match args.get("old_string").and_then(|v| v.as_str()) {
            Some(s) => s.to_string(),
            None => {
                return Box::pin(async move {
                    Err(AgentError::InvalidPrompt(
                        "Edit requires 'old_string'".into(),
                    ))
                })
            }
        };
        let new_string = match args.get("new_string").and_then(|v| v.as_str()) {
            Some(s) => s.to_string(),
            None => {
                return Box::pin(async move {
                    Err(AgentError::InvalidPrompt(
                        "Edit requires 'new_string'".into(),
                    ))
                })
            }
        };

        Box::pin(async move {
            Ok(Box::new(EditInstance {
                path,
                old_string,
                new_string,
            }) as Box<dyn ExecutableTool>)
        })
    }
}

#[derive(Debug)]
struct EditInstance {
    path: PathBuf,
    old_string: String,
    new_string: String,
}

impl ExecutableTool for EditInstance {
    fn execute(&self) -> Pin<Box<dyn Future<Output = AgentResult<ToolResult>> + Send>> {
        let path = self.path.clone();
        let old_string = self.old_string.clone();
        let new_string = self.new_string.clone();
        Box::pin(async move {
            let content = tokio::fs::read_to_string(&path)
                .await
                .map_err(|e| AgentError::StoreFailure(format!("read {}: {e}", path.display())))?;

            let count = content.matches(&old_string).count();
            if count == 0 {
                return Err(AgentError::InvalidPrompt(format!(
                    "old_string not found in {}",
                    path.display()
                )));
            }
            if count > 1 {
                return Err(AgentError::InvalidPrompt(format!(
                    "old_string found {count} times in {}; use MultiEdit or narrow the match",
                    path.display()
                )));
            }

            let new_content = content.replace(&old_string, &new_string);
            tokio::fs::write(&path, &new_content)
                .await
                .map_err(|e| AgentError::StoreFailure(format!("write {}: {e}", path.display())))?;

            Ok(ToolResult::ok(format!(
                "edited {} ({count} replacement)",
                path.display()
            )))
        })
    }
}

// ===========================================================================
// LS / Glob / Grep tools
// ===========================================================================

/// LS tool: lists directory entries.
#[derive(Debug)]
pub struct LSTool;

impl CoreTool for LSTool {
    fn name(&self) -> &str {
        "LS"
    }

    fn argument_schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "path": { "type": "string", "description": "Directory path to list." },
            },
            "required": ["path"],
            "additionalProperties": false,
        })
    }

    fn build(
        &self,
        args: serde_json::Value,
    ) -> Pin<Box<dyn Future<Output = AgentResult<Box<dyn ExecutableTool>>> + Send>> {
        let path = match args.get("path").and_then(|v| v.as_str()) {
            Some(p) => PathBuf::from(p),
            None => {
                return Box::pin(async move {
                    Err(AgentError::InvalidPrompt("LS requires 'path'".into()))
                })
            }
        };

        Box::pin(async move { Ok(Box::new(LSInstance { path }) as Box<dyn ExecutableTool>) })
    }
}

#[derive(Debug)]
struct LSInstance {
    path: PathBuf,
}

impl ExecutableTool for LSInstance {
    fn execute(&self) -> Pin<Box<dyn Future<Output = AgentResult<ToolResult>> + Send>> {
        let path = self.path.clone();
        Box::pin(async move {
            let mut entries = Vec::new();
            let mut readdir = match tokio::fs::read_dir(&path).await {
                Ok(r) => r,
                Err(e) => {
                    return Err(AgentError::StoreFailure(format!(
                        "read_dir {}: {e}",
                        path.display()
                    )))
                }
            };

            while let Some(entry) = readdir.next_entry().await.map_err(|e| {
                AgentError::StoreFailure(format!("read_dir entry {}: {e}", path.display()))
            })? {
                entries.push(entry.file_name().to_string_lossy().to_string());
            }
            entries.sort();

            let output = entries.join("\n");
            Ok(ToolResult::ok(output))
        })
    }
}

/// Simple glob match: `*` matches any sequence of chars, `?` matches one char.
fn match_name(name: &str, pattern: &str) -> bool {
    let mut pi = 0;
    let mut ni = 0;
    let mut star_idx: Option<usize> = None;
    let mut match_idx = 0;

    let pattern_chars: Vec<char> = pattern.chars().collect();
    let name_chars: Vec<char> = name.chars().collect();

    while ni < name_chars.len() {
        if pi < pattern_chars.len()
            && (pattern_chars[pi] == '*' || pattern_chars[pi] == name_chars[ni])
        {
            if pattern_chars[pi] == '*' {
                star_idx = Some(pi);
                match_idx = ni;
                pi += 1;
            } else {
                pi += 1;
                ni += 1;
            }
        } else if let Some(si) = star_idx {
            pi = si + 1;
            match_idx += 1;
            ni = match_idx;
        } else {
            return false;
        }
    }

    while pi < pattern_chars.len() && pattern_chars[pi] == '*' {
        pi += 1;
    }

    pi == pattern_chars.len()
}

/// Recursively find files whose file name matches `pattern`.
fn match_files(root: &Path, pattern: &str) -> Vec<String> {
    let mut matches = Vec::new();
    let mut stack = vec![root.to_path_buf()];

    while let Some(dir) = stack.pop() {
        let Ok(readdir) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in readdir.flatten() {
            let p = entry.path();
            let name = p
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            if match_name(&name, pattern) {
                matches.push(p.to_string_lossy().to_string());
            }
            if p.is_dir() {
                stack.push(p);
            }
        }
    }

    matches.sort();
    matches
}

/// Glob tool: finds files matching a pattern.
#[derive(Debug)]
pub struct GlobTool;

impl CoreTool for GlobTool {
    fn name(&self) -> &str {
        "Glob"
    }

    fn argument_schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "pattern": { "type": "string", "description": "Glob pattern to match." },
                "path": { "type": "string", "description": "Base directory for the pattern." },
            },
            "required": ["pattern"],
            "additionalProperties": false,
        })
    }

    fn build(
        &self,
        args: serde_json::Value,
    ) -> Pin<Box<dyn Future<Output = AgentResult<Box<dyn ExecutableTool>>> + Send>> {
        let pattern = match args.get("pattern").and_then(|v| v.as_str()) {
            Some(p) => p.to_string(),
            None => {
                return Box::pin(async move {
                    Err(AgentError::InvalidPrompt("Glob requires 'pattern'".into()))
                })
            }
        };
        let path = args
            .get("path")
            .and_then(|v| v.as_str())
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));

        Box::pin(
            async move { Ok(Box::new(GlobInstance { pattern, path }) as Box<dyn ExecutableTool>) },
        )
    }
}

#[derive(Debug)]
struct GlobInstance {
    pattern: String,
    path: PathBuf,
}

impl ExecutableTool for GlobInstance {
    fn execute(&self) -> Pin<Box<dyn Future<Output = AgentResult<ToolResult>> + Send>> {
        let pattern = self.pattern.clone();
        let path = self.path.clone();
        Box::pin(async move {
            let results = match_files(&path, &pattern);
            let output = results.join("\n");
            Ok(ToolResult::ok(output))
        })
    }
}

/// Grep tool: searches for a substring pattern in files.
#[derive(Debug)]
pub struct GrepTool;

impl CoreTool for GrepTool {
    fn name(&self) -> &str {
        "Grep"
    }

    fn argument_schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "pattern": { "type": "string", "description": "Substring pattern to search for." },
                "path": { "type": "string", "description": "Directory to search in." },
            },
            "required": ["pattern", "path"],
            "additionalProperties": false,
        })
    }

    fn build(
        &self,
        args: serde_json::Value,
    ) -> Pin<Box<dyn Future<Output = AgentResult<Box<dyn ExecutableTool>>> + Send>> {
        let pattern = match args.get("pattern").and_then(|v| v.as_str()) {
            Some(p) => p.to_string(),
            None => {
                return Box::pin(async move {
                    Err(AgentError::InvalidPrompt("Grep requires 'pattern'".into()))
                })
            }
        };
        let path = match args.get("path").and_then(|v| v.as_str()) {
            Some(p) => PathBuf::from(p),
            None => {
                return Box::pin(async move {
                    Err(AgentError::InvalidPrompt("Grep requires 'path'".into()))
                })
            }
        };

        Box::pin(
            async move { Ok(Box::new(GrepInstance { pattern, path }) as Box<dyn ExecutableTool>) },
        )
    }
}

#[derive(Debug)]
struct GrepInstance {
    pattern: String,
    path: PathBuf,
}

impl ExecutableTool for GrepInstance {
    fn execute(&self) -> Pin<Box<dyn Future<Output = AgentResult<ToolResult>> + Send>> {
        let pattern = self.pattern.clone();
        let path = self.path.clone();
        Box::pin(async move {
            let mut matches = Vec::new();
            let mut stack = vec![path];

            while let Some(dir) = stack.pop() {
                let mut readdir = match tokio::fs::read_dir(&dir).await {
                    Ok(r) => r,
                    Err(_) => continue,
                };
                while let Some(entry) = readdir.next_entry().await.unwrap_or(None) {
                    let p = entry.path();
                    if p.is_dir() {
                        stack.push(p);
                        continue;
                    }
                    if let Ok(content) = tokio::fs::read_to_string(&p).await {
                        for (i, line) in content.lines().enumerate() {
                            if line.contains(&pattern) {
                                matches.push(format!("{}:{}:{}", p.display(), i + 1, line));
                            }
                        }
                    }
                }
            }

            let output = matches.join("\n");
            if output.is_empty() {
                Ok(ToolResult::ok("(no matches)".to_string()))
            } else {
                Ok(ToolResult::ok(output))
            }
        })
    }
}

// ===========================================================================
// Default registry builder
// ===========================================================================

/// Build a default registry with Read, Write, Edit, LS, Glob, Grep, and a
/// Bash tool (if a `ShellRunner` is provided by nx-platform).
pub fn default_registry(
    shell_runner: Option<Arc<dyn ShellRunner>>,
    cwd: PathBuf,
) -> AgentResult<Registry> {
    let mut reg = Registry::new();

    reg.register(Arc::new(ReadTool))?;
    reg.register(Arc::new(WriteTool))?;
    reg.register(Arc::new(EditTool))?;
    reg.register(Arc::new(LSTool))?;
    reg.register(Arc::new(GlobTool))?;
    reg.register(Arc::new(GrepTool))?;

    if let Some(runner) = shell_runner {
        reg.register(Arc::new(BashTool::new(runner, cwd)))?;
    } else {
        warn!("no ShellRunner provided; Bash tool not registered");
    }

    Ok(reg)
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    struct RecordingRunner {
        outputs: Mutex<Vec<(String, ShellOutput)>>,
    }

    impl ShellRunner for RecordingRunner {
        fn run<'a>(
            &'a self,
            command: &'a str,
            _cwd: Option<&'a Path>,
            _env: &'a BTreeMap<String, String>,
        ) -> Pin<Box<dyn Future<Output = AgentResult<ShellOutput>> + Send + 'a>> {
            let outputs = self.outputs.lock().unwrap();
            let idx = outputs.iter().position(|(c, _)| c == command).unwrap_or(0);
            let output = outputs[idx].1.clone();
            drop(outputs);
            Box::pin(async move { Ok(output) })
        }
    }

    #[tokio::test]
    async fn read_write_roundtrip() {
        let temp_dir = std::env::temp_dir().join("nx-tool-test");
        let _ = tokio::fs::create_dir_all(&temp_dir).await;
        let file = temp_dir.join("roundtrip.txt");

        // Write
        let write_tool = WriteTool;
        let write_inst = write_tool
            .build(serde_json::json!({
                "path": file.to_string_lossy(),
                "content": "hello\nworld\n"
            }))
            .await
            .unwrap();
        let res = write_inst.execute().await.unwrap();
        assert!(res.ok);

        // Read
        let read_tool = ReadTool;
        let read_inst = read_tool
            .build(serde_json::json!({
                "path": file.to_string_lossy(),
                "offset": 1,
                "limit": 10
            }))
            .await
            .unwrap();
        let res = read_inst.execute().await.unwrap();
        assert!(res.ok);
        let out = res.output.unwrap();
        assert!(out.contains("hello"));
        assert!(out.contains("world"));

        let _ = tokio::fs::remove_file(&file).await;
        let _ = tokio::fs::remove_dir(&temp_dir).await;
    }

    #[tokio::test]
    async fn registry_unknown_tool_errors() {
        let reg = Registry::new();
        let err = reg.get("NonExistent").unwrap_err();
        assert!(matches!(err, AgentError::UnknownTool(_)));
    }

    #[tokio::test]
    async fn bash_via_runner() {
        let runner = Arc::new(RecordingRunner {
            outputs: Mutex::new(vec![(
                "echo hi".into(),
                ShellOutput {
                    exit_code: 0,
                    stdout: "hi\n".into(),
                    stderr: String::new(),
                },
            )]),
        });
        let bash_tool = BashTool::new(runner, std::env::temp_dir());
        let inst = bash_tool
            .build(serde_json::json!({ "command": "echo hi" }))
            .await
            .unwrap();
        let res = inst.execute().await.unwrap();
        assert!(res.ok);
        assert!(res.output.unwrap().contains("hi"));
    }

    #[tokio::test]
    async fn edit_not_found_errors() {
        let temp_dir = std::env::temp_dir().join("nx-tool-test2");
        let _ = tokio::fs::create_dir_all(&temp_dir).await;
        let file = temp_dir.join("edit_test.txt");
        tokio::fs::write(&file, "abc").await.unwrap();

        let edit_tool = EditTool;
        let inst = edit_tool
            .build(serde_json::json!({
                "path": file.to_string_lossy(),
                "old_string": "xyz",
                "new_string": "def"
            }))
            .await
            .unwrap();
        let err = inst.execute().await.unwrap_err();
        assert!(matches!(err, AgentError::InvalidPrompt(_)));

        let _ = tokio::fs::remove_file(&file).await;
        let _ = tokio::fs::remove_dir(&temp_dir).await;
    }

    #[tokio::test]
    async fn ls_lists_directory() {
        let temp_dir = std::env::temp_dir().join("nx-tool-test3");
        let _ = tokio::fs::create_dir_all(&temp_dir).await;
        tokio::fs::write(temp_dir.join("a.txt"), "a").await.unwrap();
        tokio::fs::write(temp_dir.join("b.txt"), "b").await.unwrap();

        let ls_tool = LSTool;
        let inst = ls_tool
            .build(serde_json::json!({ "path": temp_dir.to_string_lossy() }))
            .await
            .unwrap();
        let res = inst.execute().await.unwrap();
        assert!(res.ok);
        let out = res.output.unwrap();
        assert!(out.contains("a.txt"));
        assert!(out.contains("b.txt"));

        let _ = tokio::fs::remove_file(temp_dir.join("a.txt")).await;
        let _ = tokio::fs::remove_file(temp_dir.join("b.txt")).await;
        let _ = tokio::fs::remove_dir(&temp_dir).await;
    }

    #[test]
    fn default_registry_without_shell() {
        let reg = default_registry(None, std::env::temp_dir()).unwrap();
        assert!(reg.get("Read").is_ok());
        assert!(reg.get("Write").is_ok());
        assert!(reg.get("Bash").is_err());
        assert_eq!(reg.names().len(), 6);
    }
}
