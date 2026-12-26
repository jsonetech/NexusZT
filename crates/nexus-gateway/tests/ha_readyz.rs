//! Tests for Active-Passive HA configuration, SQL migrations, fencing invariants,
//! and the public load-balancer `/readyz` probe.

use axum::body::{to_bytes, Body};
use axum::http::{Request, StatusCode};
use nexus_core::config::{Config, HaConfig, HaMode};
use nexus_gateway::ha::leader::update_status;
use nexus_gateway::ha::{HaRole, MIGRATIONS};
use nexus_gateway::{build_router, AppState};
use serde_json::Value;
use tower::ServiceExt;

async fn get_readyz(router: &axum::Router) -> (StatusCode, Value) {
    let resp = router
        .clone()
        .oneshot(
            Request::builder()
                .uri("/readyz")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .expect("readyz response");
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
    let json = serde_json::from_slice(&bytes).unwrap();
    (status, json)
}

#[test]
fn ha_config_validation_enforces_postgres_and_lease_bounds() {
    assert!(HaConfig::default().validate().is_ok());

    let bad_url = HaConfig {
        mode: HaMode::ActivePassivePostgres,
        postgres_url: Some("sqlite://local.db".to_owned()),
        ..HaConfig::default()
    };
    assert!(bad_url.validate().is_err());

    let bad_timeout = HaConfig {
        mode: HaMode::ActivePassivePostgres,
        postgres_url: Some("postgresql://u:p@db:5432/nexus?sslmode=require".to_owned()),
        heartbeat_secs: 5,
        lease_timeout_secs: 5,
        ..HaConfig::default()
    };
    assert!(bad_timeout.validate().is_err());

    let good = HaConfig {
        mode: HaMode::ActivePassivePostgres,
        postgres_url: Some("postgresql://u:p@db:5432/nexus?sslmode=require".to_owned()),
        holder_id: "gw-1".to_owned(),
        heartbeat_secs: 2,
        lease_timeout_secs: 10,
        max_pool_size: 16,
    };
    assert!(good.validate().is_ok());
}

#[test]
fn migrations_are_zero_float_rls_protected_and_fork_proof() {
    assert_eq!(MIGRATIONS.len(), 4);
    let combined: String = MIGRATIONS
        .iter()
        .map(|(_, sql)| *sql)
        .collect::<Vec<_>>()
        .join("\n");
    let lower = combined.to_ascii_lowercase();
    assert!(!lower.contains("double precision"));
    assert!(!lower.contains(" real "));
    assert!(lower.contains("unique (tenant_id, prev_hash)"));
    assert!(lower.contains("enable row level security"));
    assert!(lower.contains("leader_lease"));
    assert!(lower.contains("fencing_epoch"));
}

#[tokio::test]
async fn readyz_tracks_single_node_standby_and_promoted_active_roles() {
    // 1. Default single-node mode is immediately active (200) without auth.
    let single_router = build_router(AppState::new(Config::default()));
    let (status, body) = get_readyz(&single_router).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["ready"], true);
    assert_eq!(body["mode"], "single_node");
    assert_eq!(body["role"], "active");
    assert_eq!(body["fencingEpoch"], 0);

    // 2. Active-Passive Postgres mode starts Standby (503) until lock acquired.
    let cfg = Config {
        ha: Some(HaConfig {
            mode: HaMode::ActivePassivePostgres,
            postgres_url: Some("postgresql://u:p@db:5432/nexus?sslmode=require".to_owned()),
            holder_id: "gw-standby".to_owned(),
            heartbeat_secs: 2,
            lease_timeout_secs: 10,
            max_pool_size: 16,
        }),
        ..Config::default()
    };
    let state = AppState::new(cfg);
    let ha_status = state.ha_status.clone();
    let ha_router = build_router(state);

    let (status, body) = get_readyz(&ha_router).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["ready"], false);
    assert_eq!(body["role"], "standby");
    assert_eq!(body["holderId"], "gw-standby");

    // 3. Promote to active writer at epoch 3 -> 200.
    update_status(&ha_status, HaRole::Active, 3, None);
    let (status, body) = get_readyz(&ha_router).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["ready"], true);
    assert_eq!(body["role"], "active");
    assert_eq!(body["fencingEpoch"], 3);

    // 4. Demote back to standby -> 503 (epoch stays monotonic).
    update_status(&ha_status, HaRole::Standby, 0, Some("lease lost".into()));
    let (status, body) = get_readyz(&ha_router).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["ready"], false);
    assert_eq!(body["role"], "standby");
    assert_eq!(body["fencingEpoch"], 3);
    assert_eq!(body["lastError"], "lease lost");
}
