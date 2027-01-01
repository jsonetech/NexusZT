// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`docs/subsystems/otel.md`, MIT).
//!
//! Shell implementation recognition (`ShellImplementation`), execution-environment
//! snapshots, and the 4,000,000-byte bounded session-log reporter queue.

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Default byte ceiling for the session-log OTel channel (4,000,000 bytes).
pub const DEFAULT_SESSION_LOG_MAX_BYTES: usize = 4_000_000;

/// Recognized shell implementation identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ShellImplementation {
    GnuBash,
    Zsh,
    Dash,
    BusyboxAsh,
    Fish,
    Mksh,
    Pwsh5,
    Pwsh6,
    Pwsh7,
    Other,
}

/// Shell and sandbox facts for one reporting snapshot; absent facts stay omitted.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecutionEnvironmentSnapshot {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shell_impl: Option<ShellImplementation>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shell_version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sandbox_mode: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sandbox_runner: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sandbox_enforcement: Option<String>,
}

/// Classifies a shell implementation from executable name and version output.
#[must_use]
pub fn classify_shell_impl(executable: &str, version_output: &str) -> ShellImplementation {
    let exe = executable.to_lowercase();
    let ver = version_output.to_lowercase();
    if exe.contains("pwsh") || exe.contains("powershell") || ver.contains("powershell") {
        if ver.contains("7.") {
            return ShellImplementation::Pwsh7;
        }
        if ver.contains("6.") {
            return ShellImplementation::Pwsh6;
        }
        if ver.contains("5.") {
            return ShellImplementation::Pwsh5;
        }
        return ShellImplementation::Other;
    }
    if exe.ends_with("zsh") || ver.contains("zsh") {
        return ShellImplementation::Zsh;
    }
    if exe.ends_with("fish") || ver.contains("fish") {
        return ShellImplementation::Fish;
    }
    if exe.ends_with("dash") {
        return ShellImplementation::Dash;
    }
    if exe.ends_with("mksh") {
        return ShellImplementation::Mksh;
    }
    if ver.contains("busybox") {
        return ShellImplementation::BusyboxAsh;
    }
    if exe.ends_with("bash") || ver.contains("gnu bash") {
        return ShellImplementation::GnuBash;
    }
    ShellImplementation::Other
}

/// Byte-bounded FIFO queue preserving complete serialized events within `max_bytes`.
#[derive(Debug)]
pub struct ByteBoundedQueue {
    max_bytes: usize,
    used_bytes: usize,
    items: VecDeque<(Value, usize)>,
    closed: bool,
}

impl ByteBoundedQueue {
    #[must_use]
    pub fn new(max_bytes: usize) -> Self {
        Self {
            max_bytes,
            used_bytes: 0,
            items: VecDeque::new(),
            closed: false,
        }
    }

    /// Enqueues a complete event if it fits within `max_bytes`; returns `false` if rejected or closed.
    pub fn enqueue(&mut self, event: Value) -> bool {
        if self.closed {
            return false;
        }
        let size = serde_json::to_vec(&event).map(|b| b.len()).unwrap_or(usize::MAX);
        if size > self.max_bytes {
            return false;
        }
        if self.used_bytes + size > self.max_bytes {
            return false;
        }
        self.used_bytes += size;
        self.items.push_back((event, size));
        true
    }

    /// Drains all buffered events and closes the channel permanently (no reuse after shutdown).
    pub fn shutdown(&mut self) -> Vec<Value> {
        self.closed = true;
        self.used_bytes = 0;
        self.items.drain(..).map(|(v, _)| v).collect()
    }

    #[must_use]
    pub fn used_bytes(&self) -> usize {
        self.used_bytes
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.items.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn classifies_shells_and_bounds_queue_bytes_without_reuse_after_shutdown() {
        assert_eq!(
            classify_shell_impl("/usr/bin/pwsh", "PowerShell 7.4.1"),
            ShellImplementation::Pwsh7
        );
        assert_eq!(
            classify_shell_impl("/bin/bash", "GNU bash, version 5.2"),
            ShellImplementation::GnuBash
        );
        assert_eq!(
            classify_shell_impl("/bin/sh", "BusyBox v1.36"),
            ShellImplementation::BusyboxAsh
        );

        let mut q = ByteBoundedQueue::new(32);
        assert!(q.enqueue(json!({"a": 1})));
        assert!(!q.enqueue(json!({"huge": "x".repeat(40)})));
        let drained = q.shutdown();
        assert_eq!(drained.len(), 1);
        assert!(!q.enqueue(json!({"b": 2})));
    }
}
