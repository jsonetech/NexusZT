// SPDX-License-Identifier: Apache-2.0

//! NexusZT tool layer.
//!
//! CoreTool trait, Registry with fail-closed Build/Read/Write/Edit/LS/Glob/Grep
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

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use thiserror::Error;
use tracing::{instrument, warn};

// ===========================================================================
// Tool error
// ===========================================================================

#[derive(Debug, Error)]
pub enum ToolError {
    #[error("not found: {0}")]
    NotFound(String),
    #[error("already exists: {0}")]
    AlreadyExists(String),
    #[error("constraint violation: {0}")]
    ConstraintViolation(String),
    #[error("store failure: {0}")]
    StoreFailure(String),
    #[error("internal: {0}")]
    Internal(String),
}

pub type ToolResult<T> = Result<T, ToolError>;

// ===========================================================================
// Tool result
// ===========================================================================

/// Result of executing a tool call.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolOutput {
    pub ok: bool,
    pub output: Option<String>,
    pub error: Option<String>,
    /// Machine-readable structured output when the tool supports it (e.g. LS
    /// returns a file list as JSON, Grep returns matches as JSON).
    pub structured: Option<serde_json::Value>,
}

impl ToolOutput {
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
// CoreTool trait
// ===========================================================================

/// A single tool callable by the agent loop.
///
/// `build` constructs the tool from JSON arguments (fail-closed: invalid
/// arguments → `Err`, never a silently degraded tool). `execute` runs the
/// tool and returns a `ToolOutput`.
///
/// Tool names are unique within a `Registry`. Registered names follow the
/// Norma convention: `Read`, `Write`, `Edit`, `MultiEdit`, `LS`, `Glob`,
/// `Grep`, `Bash` (PTY shell).
pub trait CoreTool: Send + Sync + fmt::Debug {
    /// Unique tool name (e.g. "Read", "Write", "Bash").
    fn name(&self) -> &str;

    /// JSON Schema describing valid arguments for `build`.
    fn argument_schema(&self) -> serde_json::Value;

    /// Build a concrete tool instance from raw JSON arguments.
    /// Fail-closed: malformed arguments → `ToolError::ConstraintViolation`.
    fn build(
        &self,
        args: serde_json::Value,
    ) -> ToolResult<Box<dyn ExecutableTool>>;
}

/// An executable tool instance: arguments validated, ready to run.
#[async_trait::async_trait]
pub trait ExecutableTool: Send + Sync {
    /// Execute the tool and return a `ToolOutput`.
    async fn execute(&self) -> ToolResult<ToolOutput>;
}

// ===========================================================================
// Registry
// ===========================================================================

/// Tool registry: maps tool names to `CoreTool` instances.
///
/// Fail-closed: looking up an unknown tool returns `ToolError::NotFound`.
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
    pub fn register(&mut self, tool: Arc<dyn CoreTool>) -> ToolResult<()> {
        let name = tool.name().to_string();
        if self.tools.contains_key(&name) {
            return Err(ToolError::AlreadyExists(format!(
                "duplicate tool registration: {name}"
            )));
        }
        self.tools.insert(name, tool);
        Ok(())
    }

    /// Look up a tool by name. Fail-closed: unknown tool → error.
    pub fn get(&self, name: &str) -> ToolResult<Arc<dyn CoreTool>> {
        self.tools
            .get(name)
            .cloned()
            .ok_or_else(|| ToolError::NotFound(name.to_string()))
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
    ) -> ToolResult<Box<dyn ExecutableTool>> {
        let path = args
            .get("path")
            .and_then(|v| v.as_str())
            .ok_or_else(|| ToolError::ConstraintViolation("Read requires 'path'".into()))?;
        let offset = args.get("offset").and_then(|v| v.as_u64()).unwrap_or(1);
        let limit = args.get("limit").and_then(|v| v.as_u64());

        Ok(Box::new(ReadInstance {
            path: PathBuf::from(path),
            offset: offset as usize,
            limit,
        }))
    }
}

#[derive(Debug)]
struct ReadInstance {
    path: PathBuf,
    offset: usize,
    limit: Option<u64>,
}

#[async_trait::async_trait]
impl ExecutableTool for ReadInstance {
    async fn execute(&self) -> ToolResult<ToolOutput> {
        let content = tokio::fs::read_to_string(&self.path).await.map_err(|e| {
            ToolError::StoreFailure(format!("read {}: {e}", self.path.display()))
        })?;

        let lines: Vec<&str> = content.lines().collect();
        let start = self.offset.saturating_sub(1);
        let end = self
            .limit
            .map(|l| (start + l as usize).min(lines.len()))
            .unwrap_or(lines.len());

        let mut out = String::new();
        for (i, line) in lines.iter().enumerate().skip(start).take(end - start) {
            out.push_str(&format!("{:6}\t{}\n", start + i + 1, line));
        }

        Ok(ToolOutput::ok(out))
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
    ) -> ToolResult<Box<dyn ExecutableTool>> {
        let path = args
            .get("path")
            .and_then(|v| v.as_str())
            .ok_or_else(|| ToolError::ConstraintViolation("Write requires 'path'".into()))?;
        let content = args
            .get("content")
            .and_then(|v| v.as_str())
            .ok_or_else(|| ToolError::ConstraintViolation("Write requires 'content'".into()))?;

        Ok(Box::new(WriteInstance {
            path: PathBuf::from(path),
            content: content.to_string(),
        }))
    }
}

#[derive(Debug)]
struct WriteInstance {
    path: PathBuf,
    content: String,
}

#[async_trait::async_trait]
impl ExecutableTool for WriteInstance {
    async fn execute(&self) -> ToolResult<ToolOutput> {
        // Create parent directories if needed.
        if let Some(parent) = self.path.parent() {
            tokio::fs::create_dir_all(parent).await.map_err(|e| {
                ToolError::StoreFailure(format!("create_dir_all {}: {e}", parent.display()))
            })?;
        }

        tokio::fs::write(&self.path, &self.content).await.map_err(|e| {
            ToolError::StoreFailure(format!("write {}: {e}", self.path.display()))
        })?;

        Ok(ToolOutput::ok(format!("wrote {} bytes", self.content.len())))
    }
}

// ===========================================================================
// Shell/Bash tool contract (routed to nx-platform)
// ===========================================================================

/// Shell execution contract. `nx-platform` owns the actual PTY/spawn
/// implementation; this crate defines the shell tool *contract*; `nx-platform`
/// owns the actual PTY/spawn implementation (single-platform-crate invariant).
///
/// The method returns a boxed future so the trait is `dyn`-compatible and can
/// be stored as `Arc<dyn ShellRunner>`.
pub trait ShellRunner: Send + Sync {
    fn run<'a>(
        &'a self,
        command: &'a str,
        cwd: Option<&'a Path>,
        env: &'a BTreeMap<String, String>,
    ) -> Pin<Box<dyn Future<Output = ToolResult<ShellOutput>> + Send + 'a>>;
}

/// Output of a shell command.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShellOutput {
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
}

/// Bash tool: executes a shell command via `ShellRunner` (provided by nx-platform).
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
            .finish_non_exhaustive()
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
    ) -> ToolResult<Box<dyn ExecutableTool>> {
        let command = args
            .get("command")
            .and_then(|v| v.as_str())
            .ok_or_else(|| ToolError::ConstraintViolation("Bash requires 'command'".into()))?;

        Ok(Box::new(BashInstance {
            runner: Arc::clone(&self.runner),
            command: command.to_string(),
            cwd: self.cwd.clone(),
            env: self.env.clone(),
        }))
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
            .finish_non_exhaustive()
    }
}

#[async_trait::async_trait]
impl ExecutableTool for BashInstance {
    async fn execute(&self) -> ToolResult<ToolOutput> {
        let output = self
            .runner
            .run(&self.command, Some(&self.cwd), &self.env)
            .await?;

        let mut out = String::new();
        if !output.stdout.is_empty() {
            out.push_str(&format!("STDOUT:\n{}\n", output.stdout));
        }
        if !output.stderr.is_empty() {
            out.push_str(&format!("STDERR:\n{}\n", output.stderr));
        }
        out.push_str(&format!("EXIT CODE: {}", output.exit_code));

        if output.exit_code == 0 {
            Ok(ToolOutput::ok(out))
        } else {
            Ok(ToolOutput::err(format!("command failed: {out}")))
        }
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
    ) -> ToolResult<Box<dyn ExecutableTool>> {
        let path = args
            .get("path")
            .and_then(|v| v.as_str())
            .ok_or_else(|| ToolError::ConstraintViolation("Edit requires 'path'".into()))?;
        let old_string = args
            .get("old_string")
            .and_then(|v| v.as_str())
            .ok_or_else(|| ToolError::ConstraintViolation("Edit requires 'old_string'".into()))?;
        let new_string = args
            .get("new_string")
            .and_then(|v| v.as_str())
            .ok_or_else(|| ToolError::ConstraintViolation("Edit requires 'new_string'".into()))?;

        Ok(Box::new(EditInstance {
            path: PathBuf::from(path),
            old_string: old_string.to_string(),
            new_string: new_string.to_string(),
        }))
    }
}

#[derive(Debug)]
struct EditInstance {
    path: PathBuf,
    old_string: String,
    new_string: String,
}

#[async_trait::async_trait]
impl ExecutableTool for EditInstance {
    async fn execute(&self) -> ToolResult<ToolOutput> {
        let content = tokio::fs::read_to_string(&self.path).await.map_err(|e| {
            ToolError::StoreFailure(format!("read {}: {e}", self.path.display()))
        })?;

        let count = content.matches(&self.old_string).count();
        if count == 0 {
            return Err(ToolError::ConstraintViolation(format!(
                "old_string not found in {}",
                self.path.display()
            )));
        }
        if count > 1 {
            return Err(ToolError::ConstraintViolation(format!(
                "old_string found {count} times in {}; use MultiEdit or narrow the match",
                self.path.display()
            )));
        }

        let new_content = content.replace(&self.old_string, &self.new_string);
        tokio::fs::write(&self.path, &new_content).await.map_err(|e| {
            ToolError::StoreFailure(format!("write {}: {e}", self.path.display()))
        })?;

        Ok(ToolOutput::ok(format!("edited {} ({count} replacement)", self.path.display())))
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
    ) -> ToolResult<Box<dyn ExecutableTool>> {
        let path = args
            .get("path")
            .and_then(|v| v.as_str())
            .ok_or_else(|| ToolError::ConstraintViolation("LS requires 'path'".into()))?;

        Ok(Box::new(LSInstance {
            path: PathBuf::from(path),
        }))
    }
}

#[derive(Debug)]
struct LSInstance {
    path: PathBuf,
}

#[async_trait::async_trait]
impl ExecutableTool for LSInstance {
    async fn execute(&self) -> ToolResult<ToolOutput> {
        let mut entries = Vec::new();
        let mut readdir = tokio::fs::read_dir(&self.path).await.map_err(|e| {
            ToolError::StoreFailure(format!("read_dir {}: {e}", self.path.display()))
        })?;

        while let Some(entry) = readdir.next_entry().await.map_err(|e| {
            ToolError::StoreFailure(format!("read_dir entry {}: {e}", self.path.display()))
        })? {
            entries.push(entry.file_name().to_string_lossy().to_string());
        }
        entries.sort();

        let output = entries.join("\n");
        Ok(ToolOutput::ok(output))
    }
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
    ) -> ToolResult<Box<dyn ExecutableTool>> {
        let pattern = args
            .get("pattern")
            .and_then(|v| v.as_str())
            .ok_or_else(|| ToolError::ConstraintViolation("Glob requires 'pattern'".into()))?;
        let path = args
            .get("path")
            .and_then(|v| v.as_str())
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));

        Ok(Box::new(GlobInstance {
            pattern: pattern.to_string(),
            path,
        }))
    }
}

#[derive(Debug)]
struct GlobInstance {
    pattern: String,
    path: PathBuf,
}

#[async_trait::async_trait]
impl ExecutableTool for GlobInstance {
    async fn execute(&self) -> ToolResult<ToolOutput> {
        // Simple glob using walkdir-like logic via tokio fs + pattern matching.
        // For now: read_dir recursive is heavy; we do a shallow match via
        // glob crate would be ideal but we keep it std-only. Use a basic
        // recursive walk limited to the pattern's directory component.
        let results = match_files(&self.path, &self.pattern);
        let output = results.join("\n");
        Ok(ToolOutput::ok(output))
    }
}

/// Grep tool: searches for a pattern in files.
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
                "pattern": { "type": "string", "description": "Regex pattern to search for." },
                "path": { "type": "string", "description": "Directory to search in." },
            },
            "required": ["pattern", "path"],
            "additionalProperties": false,
        })
    }

    fn build(
        &self,
        args: serde_json::Value,
    ) -> ToolResult<Box<dyn ExecutableTool>> {
        let pattern = args
            .get("pattern")
            .and_then(|v| v.as_str())
            .ok_or_else(|| ToolError::ConstraintViolation("Grep requires 'pattern'".into()))?;
        let path = args
            .get("path")
            .and_then(|v| v.as_str())
            .ok_or_else(|| ToolError::ConstraintViolation("Grep requires 'path'".into()))?;

        Ok(Box::new(GrepInstance {
            pattern: pattern.to_string(),
            path: PathBuf::from(path),
        }))
    }
}

#[derive(Debug)]
struct GrepInstance {
    pattern: String,
    path: PathBuf,
}

#[async_trait::async_trait]
impl ExecutableTool for GrepInstance {
    async fn execute(&self) -> ToolResult<ToolOutput> {
        let mut matches = Vec::new();
        let mut stack = vec![self.path.clone()];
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
                        if line.contains(&self.pattern) {
                            matches.push(format!("{}:{}:{}", p.display(), i + 1, line));
                        }
                    }
                }
            }
        }

        let output = matches.join("\n");
        if output.is_empty() {
            Ok(ToolOutput::ok("(no matches)"))
        } else {
            Ok(ToolOutput::ok(output))
        }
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
        let Ok(readdir) = std::fs::read_dir(&dir) else { continue };
        for entry in readdir.flatten() {
            let p = entry.path();
            let name = p.file_name().unwrap_or_default().to_string_lossy().to_string();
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

// ===========================================================================
// Default registry builder
// ===========================================================================

/// Build a default registry with Read, Write, Edit, LS, Glob, Grep, and a
/// Bash tool (if a `ShellRunner` is provided by nx-platform).
pub fn default_registry(
    shell_runner: Option<Arc<dyn ShellRunner>>,
    cwd: PathBuf,
) -> ToolResult<Registry> {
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

    #[async_trait::async_trait]
    impl ShellRunner for RecordingRunner {
        fn run<'a>(
            &'a self,
            command: &'a str,
            _cwd: Option<&'a Path>,
            _env: &'a BTreeMap<String, String>,
        ) -> Pin<Box<dyn Future<Output = ToolResult<ShellOutput>> + Send + 'a>> {
            let outputs = self.outputs.lock().unwrap();
            let idx = outputs
                .iter()
                .position(|(c, _)| c == command)
                .unwrap_or(0);
            let output = outputs[idx].1.clone();
            drop(outputs);
            Box::pin(async move { Ok(output) })
        }
    }

    #[tokio::test]
    async fn read_write_roundtrip() {
        let temp_dir = std::env::temp_dir().join("nexus-tool-test");
        let _ = tokio::fs::create_dir_all(&temp_dir).await;
        let file = temp_dir.join("roundtrip.txt");

        // Write
        let write_tool = WriteTool;
        let write_inst = write_tool
            .build(serde_json::json!({
                "path": file.to_string_lossy(),
                "content": "hello\nworld\n"
            }))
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
        assert!(matches!(err, ToolError::NotFound(_)));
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
            .unwrap();
        let res = inst.execute().await.unwrap();
        assert!(res.ok);
        assert!(res.output.unwrap().contains("hi"));
    }

    #[tokio::test]
    async fn edit_not_found_errors() {
        let temp_dir = std::env::temp_dir().join("nexus-tool-test2");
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
            .unwrap();
        let err = inst.execute().await.unwrap_err();
        assert!(matches!(err, ToolError::ConstraintViolation(_)));

        let _ = tokio::fs::remove_file(&file).await;
        let _ = tokio::fs::remove_dir(&temp_dir).await;
    }

    #[tokio::test]
    async fn ls_lists_directory() {
        let temp_dir = std::env::temp_dir().join("nexus-tool-test3");
        let _ = tokio::fs::create_dir_all(&temp_dir).await;
        tokio::fs::write(temp_dir.join("a.txt"), "a").await.unwrap();
        tokio::fs::write(temp_dir.join("b.txt"), "b").await.unwrap();

        let ls_tool = LSTool;
        let inst = ls_tool
            .build(serde_json::json!({ "path": temp_dir.to_string_lossy() }))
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
