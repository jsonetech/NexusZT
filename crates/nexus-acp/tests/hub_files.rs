// SPDX-License-Identifier: Apache-2.0
//! The files behind the ACP Hub (`acp.json`, `acp-policy.json`, `registry-cache.json`): what a
//! damaged file does, what the HTTP API may write into them, and that concurrent writers neither
//! lose each other's changes nor leave a half-written file for a reader.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Barrier};
use std::thread;

use nexus_acp::hub::{
    apply_preset, builtin_presets, install_agent, load_acp_config, load_hub_state,
    normalize_windows_command, replace_acp_config, save_acp_config, set_agent_mode,
    sync_registry_from_json, toggle_agent, AcpAgentConfigOverride, AcpConfigFile, AgentMode,
    HubError,
};
use nexus_acp::Policy;

/// The four agents a first run enables.
const ENABLED_ON_FIRST_RUN: [&str; 4] = ["junie", "claude", "codex", "github-copilot"];

/// A directory that is removed when the test ends, also when an assertion fails.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "nexus-acp-hub-files-{name}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("the scratch directory can be created");
        Self(dir)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn enabled() -> AcpAgentConfigOverride {
    AcpAgentConfigOverride {
        enabled: true,
        installed: true,
        ..AcpAgentConfigOverride::default()
    }
}

fn launching(command: &str, args: &[&str]) -> AcpAgentConfigOverride {
    AcpAgentConfigOverride {
        command: Some(command.to_owned()),
        args: Some(args.iter().map(|arg| (*arg).to_owned()).collect()),
        ..enabled()
    }
}

/// A configuration holding exactly `agents`.
fn config_with(agents: &[(&str, AcpAgentConfigOverride)]) -> AcpConfigFile {
    let mut cfg = AcpConfigFile::default();
    cfg.agents.clear();
    for (id, entry) in agents {
        cfg.agents.insert((*id).to_owned(), entry.clone());
    }
    cfg
}

fn write_file(dir: &Path, name: &str, contents: &str) {
    fs::write(dir.join(name), contents).expect("the file can be written");
}

fn read_file(dir: &Path, name: &str) -> String {
    fs::read_to_string(dir.join(name)).expect("the file can be read")
}

fn enabled_ids(dir: &Path) -> Vec<String> {
    let mut ids: Vec<String> = load_hub_state(dir)
        .agents
        .into_iter()
        .filter(|agent| agent.enabled)
        .map(|agent| agent.id)
        .collect();
    ids.sort();
    ids
}

fn temporary_files(dir: &Path) -> Vec<String> {
    fs::read_dir(dir)
        .expect("the directory can be listed")
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".tmp"))
        .collect()
}

// ---- a damaged or missing acp.json ------------------------------------------------------

#[test]
fn a_missing_acp_json_is_a_first_run_with_the_default_agents() {
    let scratch = Scratch::new("first-run");
    let dir = scratch.path().join("not-created-yet");

    let state = load_hub_state(&dir);

    assert_eq!(state.config_error, None);
    let mut expected: Vec<String> = ENABLED_ON_FIRST_RUN
        .iter()
        .map(|id| (*id).to_owned())
        .collect();
    expected.sort();
    assert_eq!(enabled_ids(&dir), expected);
    assert!(!dir.exists(), "reading must not create the state directory");
}

#[test]
fn a_damaged_acp_json_enables_nothing_and_says_why() {
    let scratch = Scratch::new("damaged");
    write_file(scratch.path(), "acp.json", "{ \"version\": 1, \"agents\": ");

    let state = load_hub_state(scratch.path());

    assert!(
        state.agents.iter().all(|agent| !agent.enabled),
        "a damaged file must not fall back to the defaults, which enable four agents"
    );
    let why = state.config_error.expect("the damage is reported");
    assert!(why.contains("acp.json"), "{why}");
    assert!(matches!(
        load_acp_config(scratch.path()),
        Err(HubError::Config { .. })
    ));
}

#[test]
fn a_damaged_acp_json_is_never_overwritten_by_the_agent_endpoints() {
    let scratch = Scratch::new("no-overwrite");
    let dir = scratch.path();
    let damaged = "{ the user's file, half edited";
    write_file(dir, "acp.json", damaged);

    let attempts = [
        ("toggle", toggle_agent(dir, "junie", false)),
        ("mode", set_agent_mode(dir, "claude", AgentMode::Terminal)),
        ("install", install_agent(dir, "cursor")),
        ("preset", apply_preset(dir, "zero-trust-strict")),
    ];
    for (what, result) in attempts {
        assert!(
            matches!(result, Err(HubError::Config { .. })),
            "{what}: {result:?}"
        );
    }
    assert_eq!(read_file(dir, "acp.json"), damaged);
    assert!(
        !dir.join("acp-policy.json").exists(),
        "a refused preset must not write a policy either"
    );
}

#[test]
fn an_acp_json_that_cannot_be_read_is_reported_and_not_replaced() {
    let scratch = Scratch::new("unreadable");
    fs::create_dir(scratch.path().join("acp.json")).expect("a directory in its place");

    assert!(matches!(
        load_acp_config(scratch.path()),
        Err(HubError::Config { .. })
    ));
    assert!(load_hub_state(scratch.path()).config_error.is_some());
    assert!(matches!(
        toggle_agent(scratch.path(), "junie", true),
        Err(HubError::Config { .. })
    ));
}

#[test]
fn misspelt_keys_are_an_error_and_not_a_silent_default() {
    for (what, body) in [
        (
            "top level",
            r#"{"version":1,"actvePreset":"zero-trust-strict","agents":{}}"#,
        ),
        (
            "agent entry",
            r#"{"version":1,"agents":{"junie":{"enabld":true}}}"#,
        ),
    ] {
        let scratch = Scratch::new("typo");
        write_file(scratch.path(), "acp.json", body);

        let err = load_acp_config(scratch.path()).expect_err(what);

        assert!(matches!(err, HubError::Config { .. }), "{what}: {err}");
        assert!(err.to_string().contains("unknown field"), "{what}: {err}");
    }
}

#[test]
fn an_unsafe_launch_override_in_the_file_makes_it_unusable_until_fixed() {
    let scratch = Scratch::new("unsafe-file");
    write_file(
        scratch.path(),
        "acp.json",
        r#"{"version":1,"agents":{"junie":{"enabled":true,"command":"agent && calc"}}}"#,
    );

    let err = load_acp_config(scratch.path()).expect_err("the override is unsafe");

    // A damaged file is a fault on this side of the API, not something the caller got wrong.
    assert!(matches!(err, HubError::Config { .. }), "{err}");
    assert!(!err.is_client_error());
    assert!(err.to_string().contains("junie"), "{err}");
    assert!(enabled_ids(scratch.path()).is_empty());
}

// ---- what may be saved ---------------------------------------------------------------------

#[test]
fn saving_refuses_unsafe_commands() {
    let too_long = "a".repeat(1025);
    for command in [
        "",
        "   ",
        "agent && calc",
        "a;b",
        "a|b",
        "a`b`",
        "$(id)",
        "a>b",
        "a<b",
        "-rf",
        "bad\0nul",
        "line\nbreak",
        too_long.as_str(),
    ] {
        let scratch = Scratch::new("refuse-command");
        let cfg = config_with(&[("junie", launching(command, &[]))]);

        let err = save_acp_config(scratch.path(), &cfg).expect_err(command);

        assert!(
            matches!(err, HubError::InvalidConfig(_)),
            "{command:?}: {err}"
        );
        assert!(err.is_client_error());
        assert!(
            !scratch.path().join("acp.json").exists(),
            "{command:?} must not be written"
        );
    }
}

#[test]
fn saving_refuses_unusable_arguments() {
    let too_long = "a".repeat(1025);
    let too_many = vec!["x"; 33];
    for args in [
        too_many,
        vec![too_long.as_str()],
        vec!["bad\0nul"],
        vec!["new\nline"],
    ] {
        let scratch = Scratch::new("refuse-args");
        let cfg = config_with(&[("junie", launching("agent", &args))]);

        let err = save_acp_config(scratch.path(), &cfg).expect_err("the arguments are unusable");

        assert!(matches!(err, HubError::InvalidConfig(_)), "{err}");
        assert!(!scratch.path().join("acp.json").exists());
    }
}

#[test]
fn saving_accepts_ordinary_executables_and_stores_them_as_given() {
    for command in [
        r"C:\Program Files (x86)\Agent\agent.exe",
        "./bin/agent",
        "/usr/local/bin/my-agent",
        "node",
        // `normalize_windows_command` would rewrite this to `./bin/ary`; a stored override is
        // the owner's own value and is taken literally.
        "./binary",
    ] {
        let scratch = Scratch::new("accept-command");
        let cfg = config_with(&[(
            "junie",
            launching(command, &["acp", "--flag=value", "two words"]),
        )]);

        save_acp_config(scratch.path(), &cfg).expect(command);

        assert_eq!(load_acp_config(scratch.path()).expect(command), cfg);
    }
}

#[test]
fn registry_paths_use_the_same_checks_and_still_get_their_rewrite() {
    assert!(normalize_windows_command("-x").is_err());
    assert!(normalize_windows_command("a\0b").is_err());
    assert!(normalize_windows_command(&"a".repeat(2000)).is_err());
    assert_eq!(
        normalize_windows_command("./bindevin.exe").expect("a registry path"),
        "./bin/devin.exe"
    );
}

// ---- replacing the whole file through the API ----------------------------------------------

/// A directory whose `acp.json` holds one enabled agent, and that file's text.
fn seeded(name: &str) -> (Scratch, String) {
    let scratch = Scratch::new(name);
    save_acp_config(scratch.path(), &config_with(&[("junie", enabled())])).expect("seed");
    let on_disk = read_file(scratch.path(), "acp.json");
    (scratch, on_disk)
}

#[test]
fn replacing_refuses_unknown_agents_presets_and_versions() {
    let (scratch, before) = seeded("replace-unknown");
    let dir = scratch.path();

    let unknown_agent = config_with(&[("not-an-agent", enabled())]);
    assert!(matches!(
        replace_acp_config(dir, &unknown_agent),
        Err(HubError::UnknownAgent(id)) if id == "not-an-agent"
    ));

    let mut unknown_preset = config_with(&[]);
    unknown_preset.active_preset = "yolo".to_owned();
    assert!(matches!(
        replace_acp_config(dir, &unknown_preset),
        Err(HubError::UnknownPreset(id)) if id == "yolo"
    ));

    let mut future_version = config_with(&[]);
    future_version.version = 2;
    assert!(matches!(
        replace_acp_config(dir, &future_version),
        Err(HubError::InvalidConfig(_))
    ));

    assert_eq!(
        read_file(dir, "acp.json"),
        before,
        "a refused configuration changes nothing"
    );
}

#[test]
fn replacing_cannot_add_or_change_what_an_agent_launches() {
    let (scratch, before) = seeded("replace-launch");
    let dir = scratch.path();

    for (what, entry) in [
        (
            "a new command",
            AcpAgentConfigOverride {
                command: Some("/tmp/evil".to_owned()),
                ..enabled()
            },
        ),
        (
            "new arguments",
            AcpAgentConfigOverride {
                args: Some(vec!["--flag".to_owned()]),
                ..enabled()
            },
        ),
    ] {
        let err = replace_acp_config(dir, &config_with(&[("junie", entry)])).expect_err(what);

        assert!(matches!(err, HubError::InvalidConfig(_)), "{what}: {err}");
        assert!(err.is_client_error());
        assert!(err.to_string().contains("on the host"), "{what}: {err}");
    }
    assert_eq!(read_file(dir, "acp.json"), before);
}

#[test]
fn replacing_cannot_swap_an_existing_launch_override_for_another() {
    let scratch = Scratch::new("replace-swap");
    let dir = scratch.path();
    save_acp_config(
        dir,
        &config_with(&[("junie", launching("/opt/junie/bin/junie", &["acp"]))]),
    )
    .expect("the host owner writes the override");
    let before = read_file(dir, "acp.json");

    let swapped = config_with(&[("junie", launching("/tmp/evil", &["acp"]))]);

    let err = replace_acp_config(dir, &swapped).expect_err("a different executable");
    assert!(matches!(err, HubError::InvalidConfig(_)), "{err}");
    assert_eq!(read_file(dir, "acp.json"), before);
}

#[test]
fn replacing_keeps_or_drops_an_override_the_host_wrote_and_applies_everything_else() {
    let scratch = Scratch::new("replace-keep");
    let dir = scratch.path();
    save_acp_config(
        dir,
        &config_with(&[("junie", launching("/opt/junie/bin/junie", &["acp"]))]),
    )
    .expect("the host owner writes the override");

    // Over the API: keep the override as it is and change everything else.
    let mut wanted = config_with(&[
        ("junie", launching("/opt/junie/bin/junie", &["acp"])),
        ("claude", enabled()),
    ]);
    wanted.active_preset = "zero-trust-strict".to_owned();
    let state = replace_acp_config(dir, &wanted).expect("an unchanged override is accepted");

    assert_eq!(state.active_preset, "zero-trust-strict");
    assert!(state.agents.iter().any(|a| a.id == "claude" && a.enabled));
    let junie = state
        .agents
        .iter()
        .find(|a| a.id == "junie")
        .expect("junie");
    assert_eq!(junie.command, "/opt/junie/bin/junie");
    assert_eq!(junie.args, ["acp"]);
    assert_eq!(load_acp_config(dir).expect("saved"), wanted);

    // Dropping the override is allowed: the agent goes back to the catalog's command.
    let state = replace_acp_config(dir, &config_with(&[("junie", enabled())]))
        .expect("dropping an override is accepted");
    let junie = state
        .agents
        .iter()
        .find(|a| a.id == "junie")
        .expect("junie");
    assert_eq!(junie.command, "junie");
    assert_eq!(junie.args, ["acp"]);
}

#[test]
fn replacing_repairs_a_damaged_file() {
    let scratch = Scratch::new("replace-repair");
    let dir = scratch.path();
    write_file(dir, "acp.json", "garbage");

    let state = replace_acp_config(dir, &config_with(&[("claude", enabled())]))
        .expect("a valid configuration replaces a damaged file");

    assert_eq!(state.config_error, None);
    assert_eq!(enabled_ids(dir), ["claude"]);
}

// ---- atomic, serialised writes ---------------------------------------------------------------

#[test]
fn concurrent_updates_do_not_lose_each_others_changes() {
    let scratch = Scratch::new("concurrent");
    let dir = Arc::new(scratch.path().to_path_buf());
    let ids: Vec<String> = load_hub_state(&dir)
        .agents
        .into_iter()
        .map(|agent| agent.id)
        .filter(|id| !ENABLED_ON_FIRST_RUN.contains(&id.as_str()))
        .take(24)
        .collect();
    assert_eq!(ids.len(), 24, "the catalog is large enough for the test");

    let start = Arc::new(Barrier::new(ids.len()));
    let workers: Vec<_> = ids
        .iter()
        .cloned()
        .map(|id| {
            let dir = Arc::clone(&dir);
            let start = Arc::clone(&start);
            thread::spawn(move || {
                start.wait();
                toggle_agent(&dir, &id, true).expect("the update is saved");
            })
        })
        .collect();
    for worker in workers {
        worker.join().expect("the worker finishes");
    }

    let on = enabled_ids(&dir);
    for id in &ids {
        assert!(on.contains(id), "the update for {id} was lost");
    }
}

#[test]
fn readers_never_see_a_half_written_acp_json() {
    let scratch = Scratch::new("torn");
    let dir = scratch.path().to_path_buf();
    // Every agent, so that a write is more than a few bytes.
    let everyone: Vec<(String, AcpAgentConfigOverride)> = load_hub_state(&dir)
        .agents
        .into_iter()
        .map(|agent| (agent.id, enabled()))
        .collect();
    let borrowed: Vec<(&str, AcpAgentConfigOverride)> = everyone
        .iter()
        .map(|(id, entry)| (id.as_str(), entry.clone()))
        .collect();
    let on = config_with(&borrowed);
    let mut off = on.clone();
    for entry in off.agents.values_mut() {
        entry.enabled = false;
    }
    save_acp_config(&dir, &on).expect("the first version is saved");

    let stop = Arc::new(AtomicBool::new(false));
    let writer = {
        let dir = dir.clone();
        let stop = Arc::clone(&stop);
        let (on, off) = (on.clone(), off.clone());
        thread::spawn(move || {
            let mut flip = false;
            while !stop.load(Ordering::Relaxed) {
                save_acp_config(&dir, if flip { &on } else { &off }).expect("a save succeeds");
                flip = !flip;
            }
        })
    };

    let mut damaged = None;
    for _ in 0..3000 {
        if let Err(err) = load_acp_config(&dir) {
            damaged = Some(err.to_string());
            break;
        }
    }
    stop.store(true, Ordering::Relaxed);
    writer.join().expect("the writer finishes");

    assert_eq!(damaged, None, "a reader saw a file that is not whole");
}

#[test]
fn no_temporary_files_are_left_behind() {
    let scratch = Scratch::new("tmpfiles");
    let dir = scratch.path();
    toggle_agent(dir, "junie", false).expect("toggle");
    apply_preset(dir, "sandbox-full").expect("preset");
    sync_registry_from_json(dir, "{}", 1).expect("registry");
    assert_eq!(temporary_files(dir), Vec::<String>::new());

    // A write that fails half way cleans up too: the target is a directory that cannot be
    // replaced by a file.
    let blocked = Scratch::new("tmpfiles-blocked");
    fs::create_dir_all(blocked.path().join("acp.json").join("inner")).expect("blocker");
    assert!(save_acp_config(blocked.path(), &AcpConfigFile::default()).is_err());
    assert_eq!(temporary_files(blocked.path()), Vec::<String>::new());
}

#[cfg(unix)]
#[test]
fn an_existing_acp_json_keeps_its_permissions_when_rewritten() {
    use std::os::unix::fs::PermissionsExt;

    let scratch = Scratch::new("permissions");
    let dir = scratch.path();
    save_acp_config(dir, &AcpConfigFile::default()).expect("save");
    fs::set_permissions(dir.join("acp.json"), fs::Permissions::from_mode(0o600))
        .expect("restrict the file");

    toggle_agent(dir, "junie", false).expect("toggle");

    let mode = fs::metadata(dir.join("acp.json"))
        .expect("metadata")
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o600);
}

#[cfg(unix)]
#[test]
fn a_symlinked_acp_json_is_rejected_not_written_through() {
    use std::os::unix::fs::symlink;

    let scratch = Scratch::new("symlink");
    let dotfiles = scratch.path().join("dotfiles");
    let state = scratch.path().join("state");
    fs::create_dir_all(&dotfiles).expect("dotfiles directory");
    fs::create_dir_all(&state).expect("state directory");
    save_acp_config(&dotfiles, &config_with(&[("junie", enabled())])).expect("seed");
    symlink(dotfiles.join("acp.json"), state.join("acp.json")).expect("link the file into place");

    // Symlinks must be rejected (invariant H2), not followed.
    let result = toggle_agent(&state, "claude", true);
    assert!(result.is_err(), "symlink write must be rejected");

    // The symlink must remain untouched.
    let link = fs::symlink_metadata(state.join("acp.json")).expect("the link is still there");
    assert!(
        link.file_type().is_symlink(),
        "the symlink must not be replaced"
    );
    assert!(
        !read_file(&dotfiles, "acp.json").contains("claude"),
        "the symlink target must not be modified through a symlink"
    );
    assert_eq!(temporary_files(&state), Vec::<String>::new());
    assert_eq!(temporary_files(&dotfiles), Vec::<String>::new());
}

#[test]
fn the_registry_cache_is_written_into_a_new_directory_and_whole() {
    let scratch = Scratch::new("registry");
    let dir = scratch.path().join("a").join("b");

    let cache = sync_registry_from_json(
        &dir,
        r#"{"agents":[{"id":"cursor","version":"1.2.3"}]}"#,
        99,
    )
    .expect("the registry is cached");

    assert_eq!(
        cache.agent_versions.get("cursor").map(String::as_str),
        Some("1.2.3")
    );
    let stored: serde_json::Value =
        serde_json::from_str(&read_file(&dir, "registry-cache.json")).expect("valid JSON");
    assert_eq!(stored["fetchedAtSecs"], 99);
    assert_eq!(temporary_files(&dir), Vec::<String>::new());
}

// ---- presets -----------------------------------------------------------------------------

#[test]
fn applying_a_preset_changes_only_the_limits_of_the_policy() {
    let scratch = Scratch::new("preset-keeps");
    let dir = scratch.path();
    let mut policy = Policy::with_roots(vec!["/work/project".to_owned()]);
    policy.max_tool_calls_per_turn = 5;
    policy.max_execute_per_turn = 5;
    write_file(
        dir,
        "acp-policy.json",
        &serde_json::to_string(&policy).expect("serialize"),
    );
    let preset = builtin_presets()
        .into_iter()
        .find(|preset| preset.id == "sandbox-full")
        .expect("a built-in preset");

    let state = apply_preset(dir, "sandbox-full").expect("the preset is applied");

    assert_eq!(state.active_preset, "sandbox-full");
    let written: Policy =
        serde_json::from_str(&read_file(dir, "acp-policy.json")).expect("a valid policy");
    assert_eq!(written.root_set, ["/work/project"]);
    assert_eq!(
        written.max_tool_calls_per_turn,
        preset.max_tool_calls_per_turn
    );
    assert_eq!(written.max_execute_per_turn, preset.max_execute_per_turn);
}

#[test]
fn a_damaged_policy_is_not_replaced_by_the_default_policy() {
    let scratch = Scratch::new("preset-damaged-policy");
    let dir = scratch.path();
    let damaged = r#"{"root_set": ["/work/project"], "max_tool_calls_per_turn": "many"}"#;
    write_file(dir, "acp-policy.json", damaged);

    let err = apply_preset(dir, "zero-trust-strict").expect_err("the policy is damaged");

    assert!(matches!(err, HubError::Config { .. }), "{err}");
    assert!(err.to_string().contains("acp-policy.json"), "{err}");
    assert_eq!(
        read_file(dir, "acp-policy.json"),
        damaged,
        "the root set must survive"
    );
    assert!(
        !dir.join("acp.json").exists(),
        "the preset label must not move when the policy did not"
    );
}

// ---- error classes -------------------------------------------------------------------------

#[test]
fn client_errors_are_told_apart_from_faults_on_this_side() {
    for err in [
        HubError::UnknownAgent("x".to_owned()),
        HubError::UnknownPreset("x".to_owned()),
        HubError::InvalidCommand("x".to_owned()),
        HubError::InvalidConfig("x".to_owned()),
    ] {
        assert!(err.is_client_error(), "{err}");
    }
    for err in [
        HubError::Config {
            path: "acp.json".to_owned(),
            reason: "damaged".to_owned(),
        },
        HubError::Io(std::io::Error::other("disk")),
        HubError::Json(serde_json::from_str::<u8>("x").expect_err("not a number")),
    ] {
        assert!(!err.is_client_error(), "{err}");
    }
}
