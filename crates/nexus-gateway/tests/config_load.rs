//! Smoke-boot tests for the configs and the environment template that ship in
//! the repository.
//!
//! A shipped config must load on a *default* build with nothing but the
//! required `NEXUS_ZT_TOKEN` set, and the router built from it must answer
//! `/health`. These tests guard against the shipped files drifting away from
//! what the binary can actually start with (mandatory optional-feature
//! variables, `fips_enabled = true` on a non-FIPS build, an env template that
//! cannot be loaded as written).
//!
//! The tests mutate process-wide environment variables, so they serialise on
//! [`ENV_LOCK`].

use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

use axum::{
    body::Body,
    http::{header::AUTHORIZATION, Request, StatusCode},
};
use nexus_core::config::{
    BudgetConfig, Config, ConfigError, ContextStrategy, DurableBackendConfig,
};
use nexus_gateway::{build_app, AppState};
use tower::ServiceExt;

/// Every environment variable that any shipped config or the env template
/// mentions. They are cleared before each scenario so a developer's own
/// environment cannot make a test pass (or fail) by accident.
const ENV_KEYS: &[&str] = &[
    "NEXUS_ZT_TOKEN",
    "NVIDIA_API_KEY",
    "NEXUS_ZT_MODEL_ID",
    "WG_PRIVATE_KEY",
    "WG_PEER_PUBLIC_KEY",
    "WG_ENDPOINT",
    "SS_SERVER",
    "SS_PASSWORD",
    "SS_METHOD",
];

static ENV_LOCK: Mutex<()> = Mutex::new(());

/// Take the environment lock and reset every variable in [`ENV_KEYS`].
fn clean_env() -> MutexGuard<'static, ()> {
    let guard = ENV_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    for key in ENV_KEYS {
        std::env::remove_var(key);
    }
    guard
}

fn workspace_root() -> PathBuf {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest
        .parent()
        .and_then(|crates| crates.parent())
        .expect("workspace root should exist")
        .to_path_buf()
}

fn shipped_config(name: &str) -> PathBuf {
    workspace_root().join("config").join(name)
}

fn env_template() -> String {
    std::fs::read_to_string(
        workspace_root()
            .join("scripts")
            .join("deploy")
            .join("nexus-zt.env.template"),
    )
    .expect("env template should be readable")
}

/// Active (uncommented, non-blank) `NAME=value` lines of an environment file.
fn active_env_lines(text: &str) -> Vec<(String, String)> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|line| line.split_once('='))
        .map(|(name, value)| (name.trim().to_owned(), value.trim().to_owned()))
        .collect()
}

async fn get_status(app: &nexus_gateway::ResilientService, uri: &str, token: Option<&str>) -> u16 {
    let mut builder = Request::builder().method("GET").uri(uri);
    if let Some(token) = token {
        builder = builder.header(AUTHORIZATION, format!("Bearer {token}"));
    }
    let request = builder.body(Body::empty()).expect("request should build");
    app.clone()
        .oneshot(request)
        .await
        .expect("service should respond")
        .status()
        .as_u16()
}

#[tokio::test]
async fn shipped_configs_boot_with_only_the_required_token() {
    for name in ["nexus-zt.toml", "nexus-zt-v5.toml"] {
        let config = {
            let _env = clean_env();
            std::env::set_var("NEXUS_ZT_TOKEN", "smoke-token");
            let config = Config::load(shipped_config(name))
                .unwrap_or_else(|err| panic!("{name} should load with only a token: {err}"));
            std::env::remove_var("NEXUS_ZT_TOKEN");
            config
        };

        assert_eq!(config.gateway.token, "smoke-token", "{name}");
        config
            .gateway
            .require_token()
            .unwrap_or_else(|err| panic!("{name}: {err}"));

        // Optional features are off unless the operator enables them.
        assert!(config.network.wireguard.is_none(), "{name}");
        assert!(config.network.shadowsocks.is_none(), "{name}");
        // A default build cannot honour `fips_enabled = true`.
        if let Some(crypto) = &config.crypto {
            assert!(
                !crypto.fips_enabled,
                "{name}: the shipped config must not demand a FIPS build"
            );
        }
        // No NVIDIA key: the gateway starts without an upstream provider.
        assert!(
            config
                .providers
                .kimi_api_key
                .as_deref()
                .is_none_or(str::is_empty),
            "{name}"
        );

        // The router built from the config serves /health publicly and still
        // protects everything else.
        let app = build_app(AppState::new(config)).expect("app should build");
        assert_eq!(get_status(&app, "/health", None).await, 200, "{name}");
        assert_eq!(
            get_status(&app, "/admin/arbiter", None).await,
            StatusCode::UNAUTHORIZED.as_u16(),
            "{name}"
        );
        assert_eq!(
            get_status(&app, "/admin/arbiter", Some("wrong")).await,
            StatusCode::UNAUTHORIZED.as_u16(),
            "{name}"
        );
        assert_eq!(
            get_status(&app, "/admin/arbiter", Some("smoke-token")).await,
            200,
            "{name}"
        );
    }
}

#[test]
fn shipped_v5_config_exposes_the_v5_sections() {
    let _env = clean_env();
    std::env::set_var("NEXUS_ZT_TOKEN", "test-token");

    let config = Config::load(shipped_config("nexus-zt-v5.toml")).expect("v5 config should load");

    assert_eq!(config.gateway.host, "127.0.0.1");
    assert_eq!(config.gateway.port, 3002);

    let secrets = config.secrets.expect("secrets section");
    assert_eq!(
        secrets.credential_names.session_cookies,
        "nexus/session-cookies"
    );

    let crypto = config.crypto.expect("crypto section");
    assert!(!crypto.fips_enabled);
    assert!(crypto.pqc_enabled);

    let agent = config.agent.expect("agent section");
    assert_eq!(agent.max_iterations, 20);
    assert_eq!(agent.context_manager, ContextStrategy::Summarize);

    let durable = config.durable.expect("durable section");
    assert!(matches!(
        durable.backend,
        DurableBackendConfig::SelfHosted { .. }
    ));

    // The shipped `[budget]` section documents the defaults; it must not drift.
    assert_eq!(config.budget, BudgetConfig::default());

    std::env::remove_var("NEXUS_ZT_TOKEN");
}

#[test]
fn env_template_loads_as_written_once_the_token_is_filled_in() {
    let _env = clean_env();
    let template = env_template();

    let active = active_env_lines(&template);
    assert!(
        active.iter().any(|(name, _)| name == "NEXUS_ZT_TOKEN"),
        "the template must list the required token"
    );
    for (name, value) in &active {
        assert!(
            !value.contains("${"),
            "{name}={value}: env files are not expanded, so a `${{...}}` value is never a value"
        );
        // Apply the template exactly as systemd would (values verbatim).
        std::env::set_var(name, value);
    }

    // Untouched, the required token is empty: loading works, but starting does not.
    let config =
        Config::load(shipped_config("nexus-zt-v5.toml")).expect("template should be loadable");
    assert!(matches!(
        config.gateway.require_token(),
        Err(ConfigError::EmptyGatewayToken)
    ));

    // Filling in the one required value is all that is needed.
    std::env::set_var("NEXUS_ZT_TOKEN", "filled-in");
    let config = Config::load(shipped_config("nexus-zt-v5.toml"))
        .expect("template plus a token should be loadable");
    config.gateway.require_token().expect("token is set");

    for (name, _) in &active {
        std::env::remove_var(name);
    }
}

#[test]
fn env_template_documents_every_variable_the_shipped_configs_reference() {
    let template = env_template();
    for name in ["nexus-zt.toml", "nexus-zt-v5.toml"] {
        let text =
            std::fs::read_to_string(shipped_config(name)).expect("config should be readable");
        let mut rest = text.as_str();
        while let Some(start) = rest.find("${") {
            let tail = &rest[start + 2..];
            let end = tail
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .unwrap_or(tail.len());
            let var = &tail[..end];
            assert!(
                template.contains(&format!("{var}=")),
                "{name} references ${{{var}}} but scripts/deploy/nexus-zt.env.template does not \
                 mention it (as `{var}=` or a commented `# {var}=`)"
            );
            rest = &tail[end..];
        }
    }
}

#[test]
fn an_unfilled_template_line_fails_with_a_clear_error() {
    let _env = clean_env();
    // What `NEXUS_ZT_TOKEN=${NEXUS_ZT_TOKEN}` looks like after systemd loads it.
    std::env::set_var("NEXUS_ZT_TOKEN", "${NEXUS_ZT_TOKEN}");

    let err = Config::load(shipped_config("nexus-zt-v5.toml"))
        .expect_err("an unfilled placeholder must not load");
    assert!(
        matches!(&err, ConfigError::UnfilledPlaceholder(name) if name == "NEXUS_ZT_TOKEN"),
        "unexpected error: {err}"
    );

    std::env::remove_var("NEXUS_ZT_TOKEN");
}

#[test]
fn a_missing_token_is_reported_by_name() {
    let _env = clean_env();

    let err = Config::load(shipped_config("nexus-zt-v5.toml")).expect_err("the token is required");
    assert!(
        matches!(&err, ConfigError::MissingEnvVar(name) if name == "NEXUS_ZT_TOKEN"),
        "unexpected error: {err}"
    );
}
