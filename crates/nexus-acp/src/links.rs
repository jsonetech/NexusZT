// SPDX-License-Identifier: Apache-2.0
//! The check the pure policy engine cannot make: does a path that lies inside a root get
//! there through a symbolic link?
//!
//! [`crate::decide_with_context`] judges paths lexically. In a checkout that contains
//! `docs -> /home/me/.ssh`, `/work/repo/docs/id_ed25519` is inside the root `/work/repo` and
//! matches no sensitive name, yet reading it reads a private key. [`guard_links`] looks at the
//! file system for exactly that and turns an automatic `Allow` into `Ask`. It never turns
//! anything into `Allow`, so it can only make the policy stricter.
//!
//! It runs where the decision is taken (the proxy's gate), not inside the engine, so the engine
//! stays deterministic: the same request always gets the same verdict from it.
//!
//! What this does not cover: a link created or changed between the check and the agent's use of
//! the path (the check cannot be atomic with the use), hard links, mount points on Unix, and on
//! Windows names that alias another path (8.3 short names, case).

use std::io::ErrorKind;
use std::path::PathBuf;

use serde_json::Value;

use crate::policy::{Decision, Policy, Verdict};

/// Rule id of the verdict [`guard_links`] substitutes.
pub const RULE_SYMLINK_IN_PATH: &str = "P5.symlink_in_path";

/// Downgrades an automatic `Allow` to `Ask` when a location of the request reaches its root
/// through a symbolic link, or cannot be shown not to. Any other verdict is returned unchanged.
///
/// A location counts when it is inside a root of `policy`, and every root that contains it
/// is reached through a link (a root that is itself a link is the operator's choice and is
/// not looked at, only what lies below it). Paths with `..` segments count too: after a link,
/// `..` leaves the link's target, not the directory the lexical reading assumes.
///
/// Blocking: one `symlink_metadata` call per path segment below the root.
#[must_use]
pub fn guard_links(verdict: Verdict, params: &Value, policy: &Policy) -> Verdict {
    if verdict.decision != Decision::Allow {
        return verdict;
    }
    let linked = params["toolCall"]["locations"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|loc| loc["path"].as_str())
        .any(|path| reaches_root_through_link(policy, path));
    if linked {
        Verdict {
            decision: Decision::Ask,
            option_id: None,
            rule_id: RULE_SYMLINK_IN_PATH,
        }
    } else {
        verdict
    }
}

fn reaches_root_through_link(policy: &Policy, path: &str) -> bool {
    let below = policy.below_roots(path);
    if below.is_empty() {
        // Outside the roots: the engine has already decided that without help.
        return false;
    }
    if path.replace('\\', "/").split('/').any(|seg| seg == "..") {
        return true;
    }
    !below
        .iter()
        .any(|(root, rest)| is_free_of_links(root, rest))
}

/// `true` when no existing segment of `rest`, walked down from `root`, is a link and every
/// one could be inspected. Segments that do not exist yet cannot be links.
fn is_free_of_links(root: &str, rest: &str) -> bool {
    let mut current = if root.ends_with(':') {
        // A drive root ("C:" once its slash is trimmed) must stay a root, not become "C:rest".
        PathBuf::from(format!("{root}/"))
    } else {
        PathBuf::from(root)
    };
    for segment in rest.split('/').filter(|seg| !seg.is_empty()) {
        current.push(segment);
        match std::fs::symlink_metadata(&current) {
            Ok(meta) if meta.file_type().is_symlink() => return false,
            Ok(_) => {}
            Err(err) if matches!(err.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
                return true;
            }
            // Cannot look (permissions, I/O error): do not vouch for it.
            Err(_) => return false,
        }
    }
    true
}
