//! Live PostgreSQL HA integration tests (env-gated via `NEXUS_TEST_POSTGRES_URL`).
//!
//! Run against a real PostgreSQL instance (e.g. `postgres:16-alpine`):
//! ```sh
//! NEXUS_TEST_POSTGRES_URL="postgres://postgres:postgres@127.0.0.1:5432/nexus" \
//!   cargo test -p nexus-gateway --features postgres --test postgres_ha_live -- --ignored
//! ```
#![cfg(feature = "postgres")]

use std::collections::BTreeMap;

use nexus_gateway::evidence::{
    AiSystemRecord, ChangeEnvelopePayload, ChangeEnvelopeRecord, EvidenceRetentionPolicy,
    EvidenceStore, IndexedProtocolEvent, OperatorRole, OversightItem, OversightState,
    PostgresEvidenceStore, RetentionClass, RiskTier, SystemFilter, TestReportPayload,
    TestReportRecord,
};
use nexus_gateway::ha::postgres_store::{
    append_fenced_receipt, build_pool, run_migrations, PostgresLeaderSession,
};
use nexus_gateway::ha::HaError;

fn pg_url() -> String {
    std::env::var("NEXUS_TEST_POSTGRES_URL")
        .expect("NEXUS_TEST_POSTGRES_URL must be set for ignored live PostgreSQL tests")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "requires live PostgreSQL via NEXUS_TEST_POSTGRES_URL"]
async fn live_postgres_migrations_fencing_and_rls_roundtrip() {
    let url = pg_url();
    let pool = build_pool(&url, 8).expect("build pool");

    // 1. Idempotent migrations
    let first = run_migrations(&pool).await.expect("first migration run");
    let second = run_migrations(&pool).await.expect("second migration run");
    assert_eq!(second, 0, "migrations must be idempotent (first={first})");

    // Seed two tenants for RLS isolation tests
    let client = pool.get().await.expect("pool client");
    client
        .execute(
            "INSERT INTO tenants (id, name, created_at) VALUES ($1,$1,NOW()), ($2,$2,NOW()) \
             ON CONFLICT (id) DO NOTHING",
            &[&"ha-tenant-a", &"ha-tenant-b"],
        )
        .await
        .expect("seed tenants");

    // 2. Dual-node advisory lock election + stale-epoch fencing
    let mut node_a = PostgresLeaderSession::connect(&url, "node-a")
        .await
        .expect("connect node-a");
    let mut node_b = PostgresLeaderSession::connect(&url, "node-b")
        .await
        .expect("connect node-b");

    let epoch_a = node_a.try_acquire().await.unwrap().expect("node-a wins");
    assert!(node_b.try_acquire().await.unwrap().is_none());

    // Node A appends seq 0 at epoch_a
    append_fenced_receipt(
        &client,
        "ha-tenant-a",
        0,
        &"00".repeat(32),
        &"11".repeat(32),
        r#"{"seq":0}"#,
        epoch_a,
    )
    .await
    .expect("active writer append succeeds");

    // Failover: node-a releases, node-b promotes to epoch_b > epoch_a
    node_a.release().await.expect("release node-a");
    let epoch_b = node_b
        .try_acquire()
        .await
        .unwrap()
        .expect("node-b promotes");
    assert!(epoch_b > epoch_a);

    // Stale write from node-a at old epoch MUST be fenced
    let fenced = append_fenced_receipt(
        &client,
        "ha-tenant-a",
        1,
        &"11".repeat(32),
        &"22".repeat(32),
        r#"{"seq":1}"#,
        epoch_a,
    )
    .await;
    assert!(matches!(fenced, Err(HaError::Fenced { attempted }) if attempted == epoch_a));

    // Active node-b continues the linear chain cleanly
    append_fenced_receipt(
        &client,
        "ha-tenant-a",
        1,
        &"11".repeat(32),
        &"22".repeat(32),
        r#"{"seq":1}"#,
        epoch_b,
    )
    .await
    .expect("promoted writer append succeeds");
    node_b.release().await.expect("release node-b");

    // 3. Verify PostgresEvidenceStore round-trip + real RLS isolation under a
    //    non-superuser NOBYPASSRLS role (postgres superuser bypasses RLS).
    client
        .batch_execute(
            "DO $$ BEGIN
                 IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'nexus_rls_test') THEN
                     CREATE ROLE nexus_rls_test LOGIN PASSWORD 'nexus_rls_test' NOSUPERUSER NOBYPASSRLS;
                 END IF;
             END $$;
             GRANT USAGE ON SCHEMA public TO nexus_rls_test;
             GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA public TO nexus_rls_test;",
        )
        .await
        .expect("create non-superuser RLS test role");
    let rls_url = if let Some(at) = url.find('@') {
        format!("postgres://nexus_rls_test:nexus_rls_test{}", &url[at..])
    } else {
        panic!("expected credentials in NEXUS_TEST_POSTGRES_URL");
    };
    let rls_pool = build_pool(&rls_url, 4).expect("build RLS pool");

    // Without set_config('nexus.tenant_id', ...), RLS must hide every row.
    let rls_client = rls_pool.get().await.expect("rls client");
    let hidden: i64 = rls_client
        .query_one("SELECT count(*) FROM receipt_log", &[])
        .await
        .expect("rls count query")
        .get(0);
    assert_eq!(
        hidden, 0,
        "RLS must hide rows when nexus.tenant_id is unset"
    );
    drop(rls_client);

    let store_a = PostgresEvidenceStore::new(rls_pool.clone(), "ha-tenant-a");
    let store_b = PostgresEvidenceStore::new(rls_pool.clone(), "ha-tenant-b");

    let sys = AiSystemRecord {
        system_id: "pg-sys-1".to_owned(),
        version: "1.0.0".to_owned(),
        name: "HA Credit Stack".to_owned(),
        intended_purpose: "Credit scoring".to_owned(),
        role: OperatorRole::Provider,
        risk_tier: RiskTier::HighRiskAnnexIII,
        assessment_6_3: None,
        components: vec![],
        data_flows: vec![],
        affected_persons: vec![],
        retention_class: RetentionClass::TenYears,
        blocked_deploy: false,
        receipt_id: Some("aa".repeat(32)),
        updated_at_unix: 1_766_680_000,
    };
    store_a.upsert_system(&sys).expect("upsert_system");
    assert!(store_a.get_system("pg-sys-1").unwrap().is_some());
    assert!(store_b.get_system("pg-sys-1").unwrap().is_none());
    assert_eq!(
        store_a
            .list_systems(&SystemFilter::default())
            .unwrap()
            .len(),
        1
    );

    store_a
        .index_protocol_event(&IndexedProtocolEvent {
            receipt_id: "bb".repeat(32),
            system_id: "pg-sys-1".to_owned(),
            system_version: "1.0.0".to_owned(),
            correlation_id: "ha-corr-1".to_owned(),
            trace_id: None,
            parent_event_id: None,
            protocol: "a2a".to_owned(),
            event_type: "a2a.task_state_change".to_owned(),
            outcome: "ok".to_owned(),
            seq: 0,
            occurred_at_unix: 1_766_680_001,
        })
        .unwrap();
    assert_eq!(store_a.query_by_correlation("ha-corr-1").unwrap().len(), 1);
    assert!(store_b
        .query_by_correlation("ha-corr-1")
        .unwrap()
        .is_empty());

    store_a
        .enqueue_oversight(&OversightItem {
            interrupt_id: "ha-int-1".to_owned(),
            thread_id: "ha-thread".to_owned(),
            system_id: "pg-sys-1".to_owned(),
            correlation_id: "ha-corr-1".to_owned(),
            trigger_receipt_id: None,
            requires_dual_control: false,
            state: OversightState::Pending,
            tool_kind: "a2a_task".to_owned(),
            target_rel: "credit".to_owned(),
            params_hash_hex: "00".repeat(32),
            dissent: None,
            policy_verdict: "ask".to_owned(),
            rule_id: "R1".to_owned(),
            agent_rationale: None,
            reviewer_note: None,
            first_reviewer: None,
            second_reviewer: None,
            decision_kind: None,
            justification: None,
            expires_at_unix: 1_766_680_100,
            created_at_unix: 1_766_680_000,
            decided_at_unix: None,
            receipt_id: None,
        })
        .unwrap();
    let expired = store_a
        .list_oversight(Some(OversightState::Expired), 1_766_680_200)
        .unwrap();
    assert_eq!(expired.len(), 1);

    let env = ChangeEnvelopeRecord {
        receipt_id: "cc".repeat(32),
        payload: ChangeEnvelopePayload {
            system_id: "pg-sys-1".to_owned(),
            system_version: "1.0.0".to_owned(),
            envelope_id: "env-ha-1".to_owned(),
            change_type: "retrain".to_owned(),
            trigger_rule: "monthly".to_owned(),
            baseline_metric_bps: 9000,
            allowed_metric_delta_bps: 200,
            rollback_threshold_bps: 500,
            allowed_mutations: vec![],
            effective_from_unix: 1_766_680_000,
            approved_by: "lead".to_owned(),
            supersedes_receipt_id: None,
        },
        created_at_unix: 1_766_680_000,
    };
    store_a.record_change_envelope(&env).unwrap();
    store_a
        .record_test_report(&TestReportRecord {
            receipt_id: "dd".repeat(32),
            payload: TestReportPayload {
                system_id: "pg-sys-1".to_owned(),
                system_version: "1.0.0".to_owned(),
                envelope_id: Some("env-ha-1".to_owned()),
                suite_id: "s1".to_owned(),
                dataset_sha256: "ee".repeat(32),
                dataset_datasheet_sha256: None,
                metrics_bps: BTreeMap::from([("f1".to_owned(), 8500)]),
                bias_check_passed: true,
                robustness_check_passed: true,
                within_envelope: Some(false),
                responsible_person: "qa".to_owned(),
                executed_at_unix: 1_766_680_050,
                artifact_sha256: "ff".repeat(32),
            },
        })
        .unwrap();

    let pol = EvidenceRetentionPolicy {
        system_id: "pg-sys-1".to_owned(),
        retention_class: RetentionClass::TenYears,
        min_retain_until_unix: 2_000_000_000,
        worm_bucket_uri: None,
        updated_at_unix: 1_766_680_000,
    };
    store_a.record_retention_policy(&pol).unwrap();
    let shorter = EvidenceRetentionPolicy {
        retention_class: RetentionClass::SixMonths,
        ..pol
    };
    assert!(store_a.record_retention_policy(&shorter).is_err());

    let metrics = store_a.metrics_snapshot(1_766_680_300).unwrap();
    assert_eq!(metrics.systems_total, 1);
    assert_eq!(metrics.expired_interrupts, 1);
    assert_eq!(metrics.out_of_envelope_tests, 1);
}
