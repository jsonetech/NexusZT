// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`docs/subsystems/sidebar-right.md`, MIT).
//!
//! `dsh-resource://file/...` address grammar, ranked tab-type registry with
//! `extension` > `builtin` > `fallback` priority bands, and safe shadowing of
//! a builtin kind by at most one extension registration.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Prefix for every sidebar resource address.
pub const RESOURCE_SCHEME_PREFIX: &str = "dsh-resource://file/";

/// Priority band for right-sidebar tab-type claims.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TabPriorityBand {
    Fallback = 0,
    Builtin = 1,
    Extension = 2,
}

/// Static tab-type registration metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SidebarTabTypeDef {
    pub id: String,
    pub kind: String,
    pub priority: TabPriorityBand,
    #[serde(default)]
    pub patterns: Vec<String>,
    #[serde(default)]
    pub keep_mounted: bool,
}

/// Parsed `dsh-resource://file/...` address.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "scope", rename_all = "lowercase")]
pub enum ParsedFileAddress {
    Session { session_id: String, path: String },
    Absolute { path: String },
}

/// Result of a ranked claim on a resource address.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TabClaim {
    pub id: String,
    pub kind: String,
    pub content_id: String,
}

/// Errors returned by [`SidebarTabRegistry`].
#[derive(Debug, Error, PartialEq, Eq)]
pub enum SidebarTabError {
    #[error("duplicate tab type id '{0}'")]
    DuplicateId(String),
    #[error("conflicting tab kind '{kind}' at priority {priority:?}")]
    KindConflict {
        kind: String,
        priority: TabPriorityBand,
    },
    #[error("no registered tab type claims address '{0}'")]
    Unclaimed(String),
}

fn encode_segment(seg: &str) -> String {
    let mut out = String::with_capacity(seg.len());
    for b in seg.bytes() {
        let keep = b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~' | b':');
        if keep {
            out.push(b as char);
        } else {
            use std::fmt::Write as _;
            let _ = write!(out, "%{b:02X}");
        }
    }
    out
}

fn decode_segment(seg: &str) -> String {
    let bytes = seg.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex_str) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(val) = u8::from_str_radix(hex_str, 16) {
                    out.push(val);
                    i += 3;
                    continue;
                }
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Builds a canonical `dsh-resource://file/session/<id>/...` address.
#[must_use]
pub fn file_address_for(session_id: &str, cwd: Option<&str>, path: &str) -> String {
    let encoded_id = encode_segment(session_id);
    let clean_path = path.replace('\\', "/");
    let joined = if clean_path.starts_with('/') || clean_path.contains(':') {
        clean_path
    } else if let Some(base) = cwd.filter(|c| !c.trim().is_empty()) {
        format!("{}/{}", base.replace('\\', "/").trim_end_matches('/'), clean_path)
    } else {
        clean_path
    };
    let leading_slash = if joined.starts_with('/') { "/" } else { "" };
    let encoded_path = joined
        .trim_start_matches('/')
        .split('/')
        .filter(|s| !s.is_empty())
        .map(encode_segment)
        .collect::<Vec<_>>()
        .join("/");
    format!("{RESOURCE_SCHEME_PREFIX}session/{encoded_id}/{leading_slash}{encoded_path}")
}

/// Parses a `dsh-resource://file/...` address back into scope + decoded path.
#[must_use]
pub fn parse_file_address(address: &str) -> Option<ParsedFileAddress> {
    let rest = address.strip_prefix(RESOURCE_SCHEME_PREFIX)?;
    if let Some(after) = rest.strip_prefix("session/") {
        let (raw_id, raw_path) = after.split_once('/')?;
        let session_id = decode_segment(raw_id);
        let leading = if raw_path.starts_with('/') { "/" } else { "" };
        let path = format!(
            "{leading}{}",
            raw_path
                .trim_start_matches('/')
                .split('/')
                .map(decode_segment)
                .collect::<Vec<_>>()
                .join("/")
        );
        return Some(ParsedFileAddress::Session { session_id, path });
    }
    if let Some(after) = rest.strip_prefix("absolute/") {
        let decoded = after
            .split('/')
            .map(decode_segment)
            .collect::<Vec<_>>()
            .join("/");
        let path = if decoded.contains(':') {
            decoded
        } else {
            format!("/{decoded}")
        };
        return Some(ParsedFileAddress::Absolute { path });
    }
    None
}

fn pattern_matches(pattern: &str, address: &str) -> bool {
    let p = pattern.to_lowercase();
    let a = address.to_lowercase();
    if let Some(suffix) = p.strip_prefix('*') {
        if let Some(no_glob) = suffix.strip_prefix('.') {
            return a.ends_with(&format!(".{no_glob}"));
        }
        return a.ends_with(suffix);
    }
    if let Some(prefix) = p.strip_suffix("/**") {
        return a.starts_with(prefix);
    }
    a == p
}

#[derive(Debug, Clone)]
struct RegisteredTabType {
    def: SidebarTabTypeDef,
    order: u64,
}

/// Registry enforcing unique `id` and `extension` shadowing over `builtin` per `kind`.
#[derive(Debug, Default)]
pub struct SidebarTabRegistry {
    by_id: BTreeMap<String, RegisteredTabType>,
    next_order: u64,
}

impl SidebarTabRegistry {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, def: SidebarTabTypeDef) -> Result<(), SidebarTabError> {
        if self.by_id.contains_key(&def.id) {
            return Err(SidebarTabError::DuplicateId(def.id));
        }
        let conflict = self
            .by_id
            .values()
            .any(|e| e.def.kind == def.kind && e.def.priority == def.priority);
        if conflict {
            return Err(SidebarTabError::KindConflict {
                kind: def.kind,
                priority: def.priority,
            });
        }
        self.next_order += 1;
        let id = def.id.clone();
        self.by_id.insert(
            id,
            RegisteredTabType {
                def,
                order: self.next_order,
            },
        );
        Ok(())
    }

    pub fn unregister(&mut self, id: &str) -> bool {
        self.by_id.remove(id).is_some()
    }

    /// Returns the winning implementation for `address` ranked by band, pattern length, and order.
    pub fn claim(&self, address: &str) -> Result<TabClaim, SidebarTabError> {
        let mut best: Option<(&RegisteredTabType, usize)> = None;
        for entry in self.by_id.values() {
            let max_pat = entry
                .def
                .patterns
                .iter()
                .filter(|p| pattern_matches(p, address))
                .map(|p| p.len())
                .max();
            let Some(pat_len) = max_pat else {
                continue;
            };
            let better = match best {
                None => true,
                Some((cur, cur_len)) => {
                    (entry.def.priority, pat_len, std::cmp::Reverse(entry.order))
                        > (cur.def.priority, cur_len, std::cmp::Reverse(cur.order))
                }
            };
            if better {
                best = Some((entry, pat_len));
            }
        }
        match best {
            Some((entry, _)) => Ok(TabClaim {
                id: entry.def.id.clone(),
                kind: entry.def.kind.clone(),
                content_id: address.to_owned(),
            }),
            None => Err(SidebarTabError::Unclaimed(address.to_owned())),
        }
    }

    #[must_use]
    pub fn list(&self) -> Vec<SidebarTabTypeDef> {
        self.by_id.values().map(|e| e.def.clone()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_address_round_trips_session_and_windows_drive_paths() {
        let addr = file_address_for("s 1", Some("/repo/app"), "src/my notes.md");
        assert!(addr.starts_with("dsh-resource://file/session/s%201//repo/app/src/my%20notes.md"));
        assert_eq!(
            parse_file_address(&addr),
            Some(ParsedFileAddress::Session {
                session_id: "s 1".into(),
                path: "/repo/app/src/my notes.md".into(),
            })
        );
        assert_eq!(
            parse_file_address("dsh-resource://file/absolute/C:/x/y.txt"),
            Some(ParsedFileAddress::Absolute {
                path: "C:/x/y.txt".into(),
            })
        );
    }

    #[test]
    fn extension_shadows_builtin_and_restores_on_unregister() {
        let mut reg = SidebarTabRegistry::new();
        reg.register(SidebarTabTypeDef {
            id: "builtin.text".into(),
            kind: "text".into(),
            priority: TabPriorityBand::Builtin,
            patterns: vec!["dsh-resource://file/**".into()],
            keep_mounted: false,
        })
        .unwrap();
        reg.register(SidebarTabTypeDef {
            id: "ext.text".into(),
            kind: "text".into(),
            priority: TabPriorityBand::Extension,
            patterns: vec!["*.md".into()],
            keep_mounted: false,
        })
        .unwrap();
        assert_eq!(
            reg.register(SidebarTabTypeDef {
                id: "ext2.text".into(),
                kind: "text".into(),
                priority: TabPriorityBand::Extension,
                patterns: vec!["*.md".into()],
                keep_mounted: false,
            }),
            Err(SidebarTabError::KindConflict {
                kind: "text".into(),
                priority: TabPriorityBand::Extension,
            })
        );

        let md = "dsh-resource://file/session/a/README.md";
        assert_eq!(reg.claim(md).unwrap().id, "ext.text");
        assert!(reg.unregister("ext.text"));
        assert_eq!(reg.claim(md).unwrap().id, "builtin.text");
    }
}
