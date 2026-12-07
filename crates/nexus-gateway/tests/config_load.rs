//! End-to-end test: load the shipped `config/nexus-zt-v5.toml` with the
//! required environment variables set.
//!
//! The shipped config references secrets only as `${ENV_VAR}` placeholders; this
//! test sets throwaway values (never real secrets), loads the file through the
//! real [`Config::load`], and asserts the v5 sections parse and expand.

use std::path::PathBuf;

use nexus_core::config::{Config, ContextStrategy, DurableBackendConfig};

/// Environment variables referenced by `config/nexus-zt-v5.toml`.
const ENV_KEYS: &[&str] = &[
    "NEXUS_ZT_TOKEN",
    "WG_PRIVATE_KEY",
    "WG_PEER_PUBLIC_KEY",
    "WG_ENDPOINT",
    "SS_SERVER",
    "SS_PASSWORD",
    "SS_METHOD",
    "NVIDIA_API_KEY",
];

fn workspace_config_path() -> PathBuf {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest
        .parent()
        .and_then(|crates| crates.parent())
        .expect("workspace root should exist")
        .join("config")
        .join("nexus-zt-v5.toml")
}

#[test]
fn shipped_v5_config_loads_with_env_placeholders() {
    for key in ENV_KEYS {
        std::env::set_var(key, format!("test-value-{key}"));
    }

    let path = workspace_config_path();
    let config = Config::load(&path).expect("shipped v5 config should load");

    // Gateway token is expanded from the environment.
    assert_eq!(config.gateway.token, "test-value-NEXUS_ZT_TOKEN");
    assert_eq!(config.gateway.host, "127.0.0.1");
    assert_eq!(config.gateway.port, 3002);

    // v5 sections are present and parsed.
    let secrets = config.secrets.expect("secrets section");
    assert_eq!(
        secrets.credential_names.session_cookies,
        "nexus/session-cookies"
    );

    let crypto = config.crypto.expect("crypto section");
    assert!(crypto.fips_enabled);
    assert!(crypto.pqc_enabled);

    let agent = config.agent.expect("agent section");
    assert_eq!(agent.max_iterations, 20);
    assert_eq!(agent.context_manager, ContextStrategy::Summarize);

    let durable = config.durable.expect("durable section");
    assert!(matches!(
        durable.backend,
        DurableBackendConfig::SelfHosted { .. }
    ));

    for key in ENV_KEYS {
        std::env::remove_var(key);
    }
}
