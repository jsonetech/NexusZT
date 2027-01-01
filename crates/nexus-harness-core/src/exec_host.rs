// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`docs/subsystems/exec-host.md`, MIT).
//!
//! Execution-host metadata registry, protocol 2.0 handshake verification,
//! capability caching, and UTF-16-safe progress line clipping.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Current execution-host protocol version.
pub const EXEC_HOST_PROTOCOL_MAJOR: u32 = 2;
pub const EXEC_HOST_PROTOCOL_MINOR: u32 = 0;
/// Maximum progress diagnostic line length in UTF-16 code units.
pub const MAX_PROGRESS_LINE_UTF16: usize = 2000;

/// Connection-open stages reported to waiting callers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecHostOpenStage {
    Connect,
    Platform,
    Node,
    Daemon,
    Ripgrep,
    Start,
}

/// Public metadata for one registered execution host.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecHostInfo {
    pub handle: String,
    pub display_name: String,
}

/// Protocol version pair exchanged during the `auth` handshake.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecHostProtocolVersion {
    pub major: u32,
    pub minor: u32,
}

/// Sandbox runner capability reported by an execution host daemon.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecHostSandboxCapability {
    pub runners: Vec<String>,
    /// `"full"` iff at least one usable runner is available; `"none"` otherwise.
    pub enforcement: String,
}

/// Capabilities negotiated in the handshake and cached per connection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecHostCapabilities {
    pub platform: String,
    pub cwd: String,
    pub home: String,
    pub sandbox: ExecHostSandboxCapability,
}

/// Host `auth` handshake request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecHostHandshakeRequest {
    pub protocol: ExecHostProtocolVersion,
    pub required_capabilities: Vec<String>,
    pub host_version: String,
    pub max_message_bytes: usize,
}

/// Daemon `auth` handshake reply.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecHostHandshakeReply {
    pub protocol: ExecHostProtocolVersion,
    pub daemon_version: String,
    pub daemon_path: String,
    pub capabilities: Vec<String>,
    pub host_capabilities: ExecHostCapabilities,
}

/// Errors carrying the upstream `EXEC_HOST_*` semantics.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ExecHostError {
    #[error("EXEC_HOST_INVALID_HANDLE: handle must be non-empty")]
    InvalidHandle,
    #[error("EXEC_HOST_DUPLICATE_HANDLE: execution host '{0}' is already registered")]
    DuplicateHandle(String),
    #[error("EXEC_HOST_UNREACHABLE: execution host '{0}' is not registered")]
    Unreachable(String),
    #[error("EXEC_HOST_PROTOCOL_UNSUPPORTED: {0}")]
    ProtocolUnsupported(String),
}

/// Clips a diagnostic progress line to at most `2000` UTF-16 code units.
#[must_use]
pub fn clip_progress_line(line: &str) -> String {
    let mut used = 0usize;
    let mut end = 0usize;
    for (idx, ch) in line.char_indices() {
        let units = ch.len_utf16();
        if used + units > MAX_PROGRESS_LINE_UTF16 {
            break;
        }
        used += units;
        end = idx + ch.len_utf8();
    }
    line[..end].to_owned()
}

/// Verifies protocol major equality and required capabilities for a connection handshake.
pub fn verify_handshake(
    req: &ExecHostHandshakeRequest,
    reply: &ExecHostHandshakeReply,
) -> Result<(), ExecHostError> {
    if req.protocol.major != reply.protocol.major {
        return Err(ExecHostError::ProtocolUnsupported(format!(
            "host protocol {}.{} (v{}) != daemon protocol {}.{} (v{}) at {}",
            req.protocol.major,
            req.protocol.minor,
            req.host_version,
            reply.protocol.major,
            reply.protocol.minor,
            reply.daemon_version,
            reply.daemon_path
        )));
    }
    let missing: Vec<&str> = req
        .required_capabilities
        .iter()
        .filter(|cap| !reply.capabilities.contains(cap))
        .map(String::as_str)
        .collect();
    if !missing.is_empty() {
        return Err(ExecHostError::ProtocolUnsupported(format!(
            "daemon {} (v{}) missing required capabilities: {}",
            reply.daemon_path,
            reply.daemon_version,
            missing.join(", ")
        )));
    }
    Ok(())
}

#[derive(Debug, Clone)]
struct ExecHostEntry {
    info: ExecHostInfo,
    capabilities: Option<ExecHostCapabilities>,
}

/// Registry of execution hosts with unique opaque handles and change counter.
#[derive(Debug, Default)]
pub struct ExecHostRegistry {
    hosts: BTreeMap<String, ExecHostEntry>,
    change_seq: u64,
}

impl ExecHostRegistry {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a host metadata entry. Display names may repeat; handles must be unique.
    pub fn register(&mut self, info: ExecHostInfo) -> Result<u64, ExecHostError> {
        let handle = info.handle.trim();
        if handle.is_empty() {
            return Err(ExecHostError::InvalidHandle);
        }
        if self.hosts.contains_key(handle) {
            return Err(ExecHostError::DuplicateHandle(handle.to_owned()));
        }
        let key = handle.to_owned();
        self.hosts.insert(
            key.clone(),
            ExecHostEntry {
                info: ExecHostInfo {
                    handle: key,
                    display_name: info.display_name,
                },
                capabilities: None,
            },
        );
        self.change_seq += 1;
        Ok(self.change_seq)
    }

    /// Removes a host registration; returns `true` when an entry was removed.
    pub fn unregister(&mut self, handle: &str) -> bool {
        if self.hosts.remove(handle.trim()).is_some() {
            self.change_seq += 1;
            true
        } else {
            false
        }
    }

    /// Caches negotiated capabilities for a registered host.
    pub fn record_capabilities(
        &mut self,
        handle: &str,
        capabilities: ExecHostCapabilities,
    ) -> Result<(), ExecHostError> {
        let entry = self
            .hosts
            .get_mut(handle.trim())
            .ok_or_else(|| ExecHostError::Unreachable(handle.to_owned()))?;
        entry.capabilities = Some(capabilities);
        Ok(())
    }

    #[must_use]
    pub fn list(&self) -> Vec<ExecHostInfo> {
        self.hosts.values().map(|e| e.info.clone()).collect()
    }

    pub fn get(&self, handle: &str) -> Result<ExecHostInfo, ExecHostError> {
        self.hosts
            .get(handle.trim())
            .map(|e| e.info.clone())
            .ok_or_else(|| ExecHostError::Unreachable(handle.to_owned()))
    }

    #[must_use]
    pub fn capabilities(&self, handle: &str) -> Option<&ExecHostCapabilities> {
        self.hosts.get(handle.trim()).and_then(|e| e.capabilities.as_ref())
    }

    #[must_use]
    pub fn change_seq(&self) -> u64 {
        self.change_seq
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handshake_rejects_major_mismatch_and_missing_capabilities() {
        let req = ExecHostHandshakeRequest {
            protocol: ExecHostProtocolVersion { major: 2, minor: 0 },
            required_capabilities: vec!["copy".into()],
            host_version: "1.0.0".into(),
            max_message_bytes: 1_048_576,
        };
        let caps = ExecHostCapabilities {
            platform: "linux".into(),
            cwd: "/work".into(),
            home: "/root".into(),
            sandbox: ExecHostSandboxCapability {
                runners: vec!["bwrap".into()],
                enforcement: "full".into(),
            },
        };
        let bad_major = ExecHostHandshakeReply {
            protocol: ExecHostProtocolVersion { major: 1, minor: 9 },
            daemon_version: "0.9.0".into(),
            daemon_path: "/usr/local/bin/daemon.js".into(),
            capabilities: vec!["copy".into()],
            host_capabilities: caps.clone(),
        };
        assert!(matches!(
            verify_handshake(&req, &bad_major),
            Err(ExecHostError::ProtocolUnsupported(_))
        ));

        let missing_cap = ExecHostHandshakeReply {
            protocol: ExecHostProtocolVersion { major: 2, minor: 1 },
            capabilities: vec![],
            ..bad_major.clone()
        };
        assert!(matches!(
            verify_handshake(&req, &missing_cap),
            Err(ExecHostError::ProtocolUnsupported(_))
        ));

        let ok = ExecHostHandshakeReply {
            protocol: ExecHostProtocolVersion { major: 2, minor: 1 },
            capabilities: vec!["copy".into()],
            ..bad_major
        };
        assert!(verify_handshake(&req, &ok).is_ok());
    }

    #[test]
    fn registry_and_utf16_clipping_behave_per_spec() {
        let mut reg = ExecHostRegistry::new();
        assert_eq!(
            reg.register(ExecHostInfo {
                handle: "   ".into(),
                display_name: "Empty".into(),
            }),
            Err(ExecHostError::InvalidHandle)
        );
        let seq1 = reg
            .register(ExecHostInfo {
                handle: "ssh:prod".into(),
                display_name: "Prod".into(),
            })
            .unwrap();
        assert_eq!(seq1, 1);
        assert_eq!(
            reg.register(ExecHostInfo {
                handle: "ssh:prod".into(),
                display_name: "Dup".into(),
            }),
            Err(ExecHostError::DuplicateHandle("ssh:prod".into()))
        );
        assert!(reg.unregister("ssh:prod"));
        assert_eq!(reg.change_seq(), 2);

        let long = "a".repeat(2100);
        let clipped = clip_progress_line(&long);
        assert_eq!(clipped.encode_utf16().count(), MAX_PROGRESS_LINE_UTF16);
    }
}
