// SPDX-License-Identifier: Apache-2.0
//! `guard_links`: a path that gets into a root through a symbolic link is asked about, not
//! allowed. Creating links needs privileges on Windows, so those tests are Unix-only; the
//! others run everywhere.

use std::fs;
use std::path::{Path, PathBuf};

use nexus_acp::{guard_links, Decision, Policy, Verdict, RULE_SYMLINK_IN_PATH};
use serde_json::{json, Value};

/// A scratch directory that removes itself.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("nexus-acp-links-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("scratch dir");
        Self(dir)
    }

    fn dir(&self, rel: &str) -> PathBuf {
        let path = self.0.join(rel);
        fs::create_dir_all(&path).expect("create dir");
        path
    }

    fn file(&self, rel: &str) -> PathBuf {
        let path = self.0.join(rel);
        fs::create_dir_all(path.parent().expect("parent")).expect("create parent");
        fs::write(&path, b"x").expect("write file");
        path
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        // Directories made unreadable by a test must be openable again to be removed.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if let Ok(entries) = fs::read_dir(&self.0) {
                for entry in entries.flatten() {
                    let _ = fs::set_permissions(entry.path(), fs::Permissions::from_mode(0o755));
                }
            }
        }
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn s(path: &Path) -> String {
    path.to_str().expect("utf-8 path").to_owned()
}

fn allow() -> Verdict {
    Verdict {
        decision: Decision::Allow,
        option_id: Some("allow-once".to_owned()),
        rule_id: "K3.allow_kind",
    }
}

fn params(paths: &[&str]) -> Value {
    let locations: Vec<Value> = paths.iter().map(|p| json!({ "path": p })).collect();
    json!({ "sessionId": "s", "toolCall": { "kind": "read", "locations": locations } })
}

fn asked(v: &Verdict) -> bool {
    v.decision == Decision::Ask && v.option_id.is_none() && v.rule_id == RULE_SYMLINK_IN_PATH
}

// ---------------------------------------------------------------- everywhere

#[test]
fn the_rule_id_is_the_documented_one() {
    assert_eq!(RULE_SYMLINK_IN_PATH, "P5.symlink_in_path");
}

#[test]
fn real_files_and_directories_are_left_alone() {
    let scratch = Scratch::new("real");
    let root = scratch.dir("root");
    let file = scratch.file("root/src/lib.rs");
    let policy = Policy::with_roots(vec![s(&root)]);
    for path in [s(&file), s(&root.join("src")), s(&root)] {
        assert_eq!(guard_links(allow(), &params(&[&path]), &policy), allow());
    }
}

#[test]
fn paths_that_do_not_exist_yet_cannot_be_links() {
    let scratch = Scratch::new("missing");
    let root = scratch.dir("root");
    let policy = Policy::with_roots(vec![s(&root), "/no/such/root".to_owned()]);
    for path in [
        s(&root.join("new/dir/file.rs")),
        "/no/such/root/a/b.rs".to_owned(),
    ] {
        assert_eq!(guard_links(allow(), &params(&[&path]), &policy), allow());
    }
}

#[test]
fn a_path_below_a_regular_file_cannot_be_a_link() {
    let scratch = Scratch::new("below-file");
    let root = scratch.dir("root");
    let file = scratch.file("root/plain.txt");
    let policy = Policy::with_roots(vec![s(&root)]);
    let path = format!("{}/deeper/still", s(&file));
    assert_eq!(guard_links(allow(), &params(&[&path]), &policy), allow());
}

#[test]
fn dot_dot_inside_a_root_is_not_vouched_for() {
    // After a link, `..` leaves the link's target, so the lexical reading the engine used is
    // not what the file system will do. Whether or not any link exists, it is asked about.
    let policy = Policy::with_roots(vec!["/repo".to_owned()]);
    for path in [
        "/repo/a/../b.rs",
        "/repo/a/..",
        r"/repo\a\..\b.rs",
        "/repo/../repo/x",
    ] {
        let v = guard_links(allow(), &params(&[path]), &policy);
        assert!(asked(&v), "{path}: {v:?}");
    }
}

#[test]
fn only_an_allow_is_ever_changed_and_only_inside_the_roots() {
    let policy = Policy::with_roots(vec!["/repo".to_owned()]);
    let dotted = params(&["/repo/a/../b.rs"]);
    for decision in [Decision::Deny, Decision::Ask, Decision::Cancelled] {
        let v = Verdict {
            decision,
            option_id: Some("reject-once".to_owned()),
            rule_id: "K1.deny_kind",
        };
        assert_eq!(guard_links(v.clone(), &dotted, &policy), v);
    }
    // A path outside every root is the engine's business (it has not allowed it).
    let outside = params(&["/etc/../etc/hosts"]);
    assert_eq!(guard_links(allow(), &outside, &policy), allow());
    // No locations: nothing to look at.
    let none = json!({ "toolCall": { "kind": "think" } });
    assert_eq!(guard_links(allow(), &none, &policy), allow());
}

#[test]
fn every_location_of_the_request_counts() {
    let policy = Policy::with_roots(vec!["/repo".to_owned()]);
    let v = guard_links(
        allow(),
        &params(&["/repo/fine.rs", "/repo/a/../b.rs"]),
        &policy,
    );
    assert!(asked(&v));
    let v = guard_links(
        allow(),
        &params(&["/repo/a/../b.rs", "/repo/fine.rs"]),
        &policy,
    );
    assert!(asked(&v));
    assert_eq!(
        guard_links(
            allow(),
            &params(&["/repo/fine.rs", "/repo/also.rs"]),
            &policy
        ),
        allow()
    );
}

// ---------------------------------------------------------------- Unix: real links

#[cfg(unix)]
mod unix {
    use super::*;
    use std::os::unix::fs::{symlink, PermissionsExt};

    #[test]
    fn a_link_out_of_the_root_is_asked_about() {
        let scratch = Scratch::new("out");
        let root = scratch.dir("root");
        let secret = scratch.file("elsewhere/id_ed25519");
        symlink(secret.parent().unwrap(), root.join("docs")).unwrap();
        let policy = Policy::with_roots(vec![s(&root)]);

        // Through the link, a name the engine has no reason to refuse...
        let through = s(&root.join("docs/notes.txt"));
        let v = guard_links(allow(), &params(&[&through]), &policy);
        assert!(asked(&v), "{v:?}");
        // ... and a file that does exist behind it.
        let through = s(&root.join("docs/id_ed25519"));
        assert!(asked(&guard_links(allow(), &params(&[&through]), &policy)));
    }

    #[test]
    fn a_link_that_is_the_file_itself_counts() {
        let scratch = Scratch::new("file-link");
        let root = scratch.dir("root");
        let target = scratch.file("root/real.txt");
        symlink(&target, root.join("latest")).unwrap();
        let policy = Policy::with_roots(vec![s(&root)]);
        let path = s(&root.join("latest"));
        assert!(asked(&guard_links(allow(), &params(&[&path]), &policy)));
    }

    #[test]
    fn a_link_that_points_nowhere_is_still_a_link() {
        let scratch = Scratch::new("dangling");
        let root = scratch.dir("root");
        symlink("/no/such/place", root.join("dangling")).unwrap();
        let policy = Policy::with_roots(vec![s(&root)]);
        let path = s(&root.join("dangling/x.txt"));
        assert!(asked(&guard_links(allow(), &params(&[&path]), &policy)));
    }

    #[test]
    fn a_link_that_stays_inside_the_root_is_asked_about_too() {
        // Deliberately conservative: where a link leads is not followed.
        let scratch = Scratch::new("inside");
        let root = scratch.dir("root");
        scratch.file("root/real/a.txt");
        symlink(root.join("real"), root.join("alias")).unwrap();
        let policy = Policy::with_roots(vec![s(&root)]);
        let path = s(&root.join("alias/a.txt"));
        assert!(asked(&guard_links(allow(), &params(&[&path]), &policy)));
    }

    #[test]
    fn a_dot_dot_after_a_link_is_asked_about() {
        let scratch = Scratch::new("dotdot-link");
        let root = scratch.dir("root");
        let deep = scratch.dir("elsewhere/deep");
        symlink(&deep, root.join("link")).unwrap();
        let policy = Policy::with_roots(vec![s(&root)]);
        // Lexically `<root>/x.txt`; for the file system, `elsewhere/x.txt`.
        let path = format!("{}/link/../x.txt", s(&root));
        assert!(asked(&guard_links(allow(), &params(&[&path]), &policy)));
    }

    #[test]
    fn a_root_that_is_itself_a_link_is_the_operators_choice() {
        let scratch = Scratch::new("root-link");
        let real = scratch.dir("real");
        scratch.file("real/x.txt");
        let root = scratch.0.join("rootlink");
        symlink(&real, &root).unwrap();
        let policy = Policy::with_roots(vec![s(&root)]);
        for path in [s(&root.join("x.txt")), s(&root.join("new/y.txt"))] {
            assert_eq!(guard_links(allow(), &params(&[&path]), &policy), allow());
        }
    }

    #[test]
    fn a_path_is_fine_if_any_root_reaches_it_without_a_link() {
        let scratch = Scratch::new("two-roots");
        let outer = scratch.dir("outer");
        let data = scratch.dir("data");
        scratch.file("data/x.txt");
        symlink(&data, outer.join("d")).unwrap();
        let path = s(&outer.join("d/x.txt"));

        let only_outer = Policy::with_roots(vec![s(&outer)]);
        assert!(asked(&guard_links(allow(), &params(&[&path]), &only_outer)));

        // The link is itself a root as well: the operator chose that, and below it there is
        // nothing but plain files.
        let both = Policy::with_roots(vec![s(&outer), s(&outer.join("d"))]);
        assert_eq!(guard_links(allow(), &params(&[&path]), &both), allow());
    }

    #[test]
    fn a_directory_that_cannot_be_looked_into_is_not_vouched_for() {
        let scratch = Scratch::new("locked");
        let root = scratch.dir("root");
        let locked = scratch.dir("root/locked");
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();
        if fs::read_dir(&locked).is_ok() {
            eprintln!("skipped: permissions are not enforced here (running as root?)");
            return;
        }
        let policy = Policy::with_roots(vec![s(&root)]);
        let path = s(&root.join("locked/x.txt"));
        assert!(asked(&guard_links(allow(), &params(&[&path]), &policy)));
    }
}
