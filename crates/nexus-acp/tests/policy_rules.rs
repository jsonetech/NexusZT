// SPDX-License-Identifier: Apache-2.0
//! Rules of the permission engine that the golden vectors do not pin: what a request that names
//! no file is, which paths are sensitive, how roots contain paths, and which form fields ask for
//! a credential.

use nexus_acp::{
    decide, decide_elicitation, Decision, Policy, PolicyProfile, TurnCounters, Verdict,
};
use serde_json::{json, Value};

fn options() -> Value {
    json!([
        { "optionId": "allow-once", "name": "Allow", "kind": "allow_once" },
        { "optionId": "reject-once", "name": "Reject", "kind": "reject_once" }
    ])
}

/// A permission request whose tool call has the given `locations` value (none when `None`).
fn request(kind: &str, locations: Option<Value>) -> Value {
    let mut tool_call = json!({ "toolCallId": "tc-1", "title": "t", "kind": kind });
    if let Some(locations) = locations {
        tool_call["locations"] = locations;
    }
    json!({ "sessionId": "s1", "toolCall": tool_call, "options": options() })
}

fn at(kind: &str, path: &str) -> Value {
    request(kind, Some(json!([{ "path": path }])))
}

fn policy() -> Policy {
    Policy::with_roots(vec!["/repo".to_owned()])
}

fn verdict(params: &Value) -> Verdict {
    decide(params, &TurnCounters::default(), false, &policy())
}

fn rule(params: &Value) -> (Decision, &'static str) {
    let v = verdict(params);
    (v.decision, v.rule_id)
}

// ---------------------------------------------------------------- requests without locations

#[test]
fn a_read_or_search_that_names_no_file_is_asked_about() {
    let unusable: Vec<(&str, Option<Value>)> = vec![
        ("no locations key", None),
        ("null", Some(Value::Null)),
        ("an empty list", Some(json!([]))),
        ("a string", Some(json!("/repo/src"))),
        (
            "an object instead of a list",
            Some(json!({ "path": "/repo/a" })),
        ),
        ("an entry without a path", Some(json!([{ "line": 3 }]))),
        ("a path that is not a string", Some(json!([{ "path": 7 }]))),
        (
            "a good path next to an entry without one",
            Some(json!([{ "path": "/repo/a.rs" }, { "line": 3 }])),
        ),
    ];
    for kind in ["read", "search"] {
        for (what, locations) in &unusable {
            let v = verdict(&request(kind, locations.clone()));
            assert_eq!(
                (v.decision, v.rule_id, v.option_id.as_deref()),
                (Decision::Ask, "P4.locations_missing", None),
                "{kind} with {what}"
            );
        }
    }
}

#[test]
fn the_observer_profile_asks_about_them_too() {
    let observer = Policy {
        profile: PolicyProfile::Observer,
        ..policy()
    };
    let v = decide(
        &request("read", None),
        &TurnCounters::default(),
        false,
        &observer,
    );
    assert_eq!(
        (v.decision, v.rule_id),
        (Decision::Ask, "P4.locations_missing")
    );
}

#[test]
fn thinking_touches_no_file_so_it_needs_no_location() {
    assert_eq!(
        rule(&request("think", None)),
        (Decision::Allow, "K3.allow_kind")
    );
    assert_eq!(
        rule(&request("think", Some(json!([])))),
        (Decision::Allow, "K3.allow_kind")
    );
    // ... but a location it does give is still held to the roots.
    assert_eq!(
        rule(&at("think", "/etc/hosts")),
        (Decision::Ask, "P3.read_outside_roots")
    );
}

#[test]
fn reads_that_name_their_files_are_decided_as_before() {
    for kind in ["read", "search"] {
        assert_eq!(
            rule(&at(kind, "/repo/src/lib.rs")),
            (Decision::Allow, "K3.allow_kind")
        );
        assert_eq!(
            rule(&at(kind, "/repo")),
            (Decision::Allow, "K3.allow_kind"),
            "the root itself"
        );
        assert_eq!(
            rule(&at(kind, "/etc/hosts")),
            (Decision::Ask, "P3.read_outside_roots")
        );
        assert_eq!(
            rule(&request(
                kind,
                Some(json!([{ "path": "/repo/a" }, { "path": "/etc/hosts" }]))
            )),
            (Decision::Ask, "P3.read_outside_roots"),
            "one location outside is enough"
        );
    }
}

#[test]
fn a_write_cannot_hide_a_location_among_valid_ones() {
    for kind in ["edit", "move"] {
        for locations in [
            None,
            Some(json!([])),
            Some(json!([{ "path": "/repo/a.rs" }, { "line": 1 }])),
            Some(json!([{ "path": "/repo/a.rs" }, { "path": null }])),
        ] {
            assert_eq!(
                rule(&request(kind, locations.clone())),
                (Decision::Ask, "P2.write_outside_roots"),
                "{kind} with {locations:?}"
            );
        }
        assert_eq!(
            rule(&at(kind, "/repo/a.rs")),
            (Decision::Allow, "K4.write_in_roots")
        );
    }
}

// ---------------------------------------------------------------- sensitive paths

#[test]
fn credentials_key_material_and_command_running_config_are_refused_even_inside_roots() {
    let sensitive = [
        // what was covered before
        "/repo/.git/hooks/pre-commit",
        "/repo/.ssh/id_rsa",
        "/repo/.claude/settings.local.json",
        "/repo/.vscode/settings.json",
        "/repo/mcp.json",
        "/repo/.cursor/mcp.json",
        "/repo/.env",
        "/repo/.env.production",
        // git
        "/repo/.git/config",
        "/repo/.git/hooks",
        "/repo/sub/.git/modules/dep/config",
        "/repo/.git/modules/dep/hooks/post-merge",
        "/repo/.git/config.worktree",
        "/repo/.gitconfig",
        "/repo/.git-credentials",
        // cloud and tool credentials
        "/repo/.aws/credentials",
        "/repo/.aws",
        "/repo/.gnupg/pubring.kbx",
        "/repo/.kube/config",
        "/repo/.azure/accessTokens.json",
        "/repo/.docker/config.json",
        "/repo/.config/gcloud/credentials.db",
        "/repo/.config/gh/hosts.yml",
        "/repo/.npmrc",
        "/repo/.yarnrc",
        "/repo/.yarnrc.yml",
        "/repo/.pypirc",
        "/repo/.netrc",
        "/repo/_netrc",
        "/repo/.pgpass",
        "/repo/.htpasswd",
        "/repo/.dockercfg",
        "/repo/credentials",
        "/repo/credentials.json",
        "/repo/config/secrets.yml",
        "/repo/config/secrets.yaml",
        "/repo/config/secrets.json",
        // command-running configuration
        "/repo/.mcp.json",
        "/repo/.husky/pre-commit",
        // key files
        "/repo/keys/id_ed25519",
        "/repo/keys/id_rsa",
        "/repo/keys/id_ecdsa",
        "/repo/keys/id_dsa",
        "/repo/certs/server.pem",
        "/repo/certs/SERVER.PEM",
        "/repo/tls/private.key",
        "/repo/store.p12",
        "/repo/ci.pfx",
        "/repo/app.jks",
        "/repo/app.keystore",
        "/repo/vault.kdbx",
        "/repo/putty.ppk",
        // outside the roots, and relative
        "/home/me/.ssh/id_rsa",
        ".ssh/id_rsa",
        ".env",
    ];
    for path in sensitive {
        for kind in ["read", "search", "edit", "move", "think"] {
            let v = verdict(&at(kind, path));
            assert_eq!(
                (v.decision, v.rule_id, v.option_id.as_deref()),
                (Decision::Deny, "P1.sensitive_path", Some("reject-once")),
                "{kind} {path}"
            );
        }
    }
}

#[test]
fn names_that_only_look_alike_are_not_sensitive() {
    let fine = [
        "/repo/README.md",
        "/repo/src/keys.rs",
        "/repo/src/keyboard.rs",
        "/repo/src/secrets.rs",
        "/repo/src/config.rs",
        "/repo/src/hooks/mod.rs",
        "/repo/config/app.toml",
        "/repo/docs/pem.md",
        "/repo/docs/credentials.md",
        "/repo/src/credentials/mod.rs",
        "/repo/src/secrets.json/readme.md",
        "/repo/id_rsa/notes.md",
        "/repo/id_rsa_notes.md",
        "/repo/src/environment.rs",
        "/repo/.gitignore",
        "/repo/.gitattributes",
        "/repo/.awsome/notes.md",
        "/repo/.aws-sdk-notes.md",
        "/repo/gh/readme.md",
        "/repo/.config/app.toml",
        "/repo/.docker/compose.yml",
        "/repo/settings.rs",
    ];
    for path in fine {
        for kind in ["read", "edit"] {
            let v = verdict(&at(kind, path));
            assert_eq!(v.decision, Decision::Allow, "{kind} {path}: {}", v.rule_id);
        }
    }
}

#[test]
fn sensitive_names_are_found_through_windows_spellings_and_dot_segments() {
    let p = policy();
    for path in [
        r"C:\repo\.SSH\known_hosts",
        r"\repo\.git\hooks\pre-push",
        "/repo/.npmrc.",
        "/repo/.netrc ",
        "/repo/.npmrc::$DATA",
        "/repo/.npmrc:stream",
        "/repo/.aws./config",
        "/repo/.AWS /config",
        "/repo/a/../.ssh/known_hosts",
        "/repo/./.git/./config",
        "/repo/.git//config",
        "/repo/certs/server.PEM.",
        "/repo/x/server.pem:Zone.Identifier",
    ] {
        assert!(p.is_sensitive_path(path), "{path}");
    }
    // `..` is resolved before matching, so it cannot be used to hide a name or to invent one.
    assert!(!p.is_sensitive_path("/repo/.ssh/../src/a.rs"));
    assert!(!p.is_sensitive_path("/repo/src/..."));
}

#[test]
fn a_sensitive_path_is_refused_under_every_profile() {
    for profile in [
        PolicyProfile::Observe,
        PolicyProfile::Observer,
        PolicyProfile::Developer,
        PolicyProfile::Operator,
    ] {
        let p = Policy {
            profile,
            ..policy()
        };
        let v = decide(
            &at("edit", "/repo/.git/config"),
            &TurnCounters::default(),
            false,
            &p,
        );
        assert_eq!(
            (v.decision, v.rule_id),
            (Decision::Deny, "P1.sensitive_path"),
            "{profile:?}"
        );
    }
}

// ---------------------------------------------------------------- containment

#[test]
fn roots_contain_whole_segments_and_dots_are_resolved_lexically() {
    let p = policy();
    assert!(p.in_roots("/repo"));
    assert!(p.in_roots("/repo/"));
    assert!(p.in_roots("/repo/src/lib.rs"));
    assert!(p.in_roots("/repo/src/../README.md"));
    assert!(p.in_roots("/repo/./src//lib.rs"));
    assert!(!p.in_roots("/repo2/src"));
    assert!(!p.in_roots("/repository"));
    assert!(!p.in_roots("/re"));
    assert!(!p.in_roots("/repo/../etc/passwd"));
    assert!(!p.in_roots("/repo/../../etc/passwd"));
    assert!(!p.in_roots("repo/src"), "a relative path is in no root");
    assert!(!p.in_roots(""));
}

#[test]
fn separators_and_drive_letters_are_normalised() {
    let p = Policy::with_roots(vec![r"C:\work\repo\".to_owned(), "/srv/app/".to_owned()]);
    assert!(p.in_roots(r"C:\work\repo\src\main.rs"));
    assert!(p.in_roots("C:/work/repo"));
    assert!(!p.in_roots(r"C:\work\repo2\x"));
    assert!(!p.in_roots(r"D:\work\repo\x"));
    assert!(p.in_roots("/srv/app/x"));
    assert!(p.in_roots(r"\srv\app\x"));
}

#[test]
fn an_empty_or_top_level_root_matches_nothing() {
    for root in ["", "/", "//", "."] {
        let p = Policy::with_roots(vec![root.to_owned()]);
        assert!(!p.in_roots("/etc/passwd"), "root {root:?}");
        assert!(!p.in_roots("/"), "root {root:?}");
    }
}

// ---------------------------------------------------------------- elicitation

fn form(fields: Value) -> Value {
    json!({ "message": "m", "requestedSchema": { "type": "object", "properties": fields } })
}

fn elicit(params: &Value) -> (Decision, &'static str) {
    let v = decide_elicitation(params, false);
    (v.decision, v.rule_id)
}

#[test]
fn form_fields_that_ask_for_a_credential_are_refused() {
    for name in [
        "password",
        "Password",
        "db_password",
        "passwd",
        "passphrase",
        "passcode",
        "secret",
        "client_secret",
        "clientSecret",
        "api_key",
        "apiKey",
        "api-key",
        "API_KEY",
        "api key",
        "private_key",
        "privateKey",
        "access_key",
        "accessKeyId",
        "ssh_key",
        "signing_key",
        "token",
        "access_token",
        "accessToken",
        "githubtoken",
        "bearer",
        "Bearer",
        "bearer_token",
        "credentials",
        "authorization",
    ] {
        assert_eq!(
            elicit(&form(json!({ name: { "type": "string" } }))),
            (Decision::Deny, "E1.elicitation_deny"),
            "field {name}"
        );
    }
}

#[test]
fn ordinary_fields_are_asked_about_not_refused() {
    for name in [
        "username",
        "email",
        "display_name",
        "project",
        "max_tokens",
        "tokens",
        "tokenizer",
        "token_limit",
        "api_url",
        "keyboard",
        "monkey",
        "branch",
    ] {
        assert_eq!(
            elicit(&form(json!({ name: { "type": "string" } }))),
            (Decision::Ask, "E1.elicitation_ask"),
            "field {name}"
        );
    }
}

#[test]
fn the_schema_can_mark_a_field_secret_whatever_it_is_called() {
    let password = json!({ "value": { "type": "string", "format": "password" } });
    assert_eq!(elicit(&form(password)).0, Decision::Deny);
    let upper = json!({ "value": { "type": "string", "format": "PASSWORD" } });
    assert_eq!(elicit(&form(upper)).0, Decision::Deny);
    let write_only = json!({ "value": { "type": "string", "writeOnly": true } });
    assert_eq!(elicit(&form(write_only)).0, Decision::Deny);

    for harmless in [
        json!({ "value": { "type": "string", "format": "email" } }),
        json!({ "value": { "type": "string", "writeOnly": false } }),
        json!({ "value": { "type": "string" } }),
    ] {
        assert_eq!(elicit(&form(harmless)).0, Decision::Ask);
    }
}

#[test]
fn the_agents_own_words_are_not_what_decides() {
    // Like a tool call's title (C2), a field's title and the message are free text the agent
    // chose: a refusal that depended on them would only have to be avoided by rewording.
    let params = json!({
        "message": "Please enter your password",
        "requestedSchema": { "properties": {
            "value": { "type": "string", "title": "Your password", "description": "the secret" }
        } }
    });
    assert_eq!(elicit(&params), (Decision::Ask, "E1.elicitation_ask"));
}

#[test]
fn nested_fields_are_followed_and_absurd_nesting_is_refused() {
    let nested = form(json!({
        "auth": { "type": "object", "properties": { "login": { "properties": {
            "password": { "type": "string" }
        } } } }
    }));
    assert_eq!(elicit(&nested).0, Decision::Deny);

    let innocent = form(json!({
        "auth": { "type": "object", "properties": { "name": { "type": "string" } } }
    }));
    assert_eq!(elicit(&innocent).0, Decision::Ask);

    // A form is a flat list of fields. One that nests deeper than anyone fills in is not read
    // to the bottom, and is not given the benefit of the doubt either.
    let mut deep = json!({ "x": { "type": "string" } });
    for _ in 0..12 {
        deep = json!({ "level": { "type": "object", "properties": deep } });
    }
    assert_eq!(elicit(&form(deep)).0, Decision::Deny);
}

#[test]
fn elicitations_without_a_schema_are_asked_and_a_cancelled_turn_wins() {
    assert_eq!(
        elicit(&json!({ "message": "hi" })),
        (Decision::Ask, "E1.elicitation_ask")
    );
    assert_eq!(
        elicit(&json!({ "requestedSchema": { "properties": [] } })).0,
        Decision::Ask
    );
    let secret = form(json!({ "password": { "type": "string" } }));
    let v = decide_elicitation(&secret, true);
    assert_eq!(
        (v.decision, v.rule_id),
        (Decision::Cancelled, "C4.turn_cancelled")
    );
}
