//! Live PostgreSQL integration tests for `PostgresOpsStore`,
//! `PostgresPayloadStore`, and `PostgresAuthStore` (env-gated via
//! `NEXUS_TEST_POSTGRES_URL`).
//!
//! Run against a real PostgreSQL instance (e.g. `postgres:16-alpine`):
//! ```sh
//! NEXUS_TEST_POSTGRES_URL="postgres://postgres:postgres@127.0.0.1:5432/nexus" \
//!   cargo test -p nexus-gateway --features postgres --test postgres_stores_live --locked -- --ignored
//! ```
#![cfg(feature = "postgres")]

use nexus_acp::mtc_leaf::Landmark;
use nexus_acp::salted_commitment::SaltedCommitment;
use nexus_acp::verify_policy::{AlgorithmId, SignatureSlot};
use nexus_auth::SessionCipher;
use nexus_gateway::ha::pg_auth_store::{PgUserWriteError, PostgresAuthStore};
use nexus_gateway::ha::pg_ops_store::PostgresOpsStore;
use nexus_gateway::ha::pg_payload_store::PostgresPayloadStore;
use nexus_gateway::ha::postgres_store::{build_pool, run_migrations};
use nexus_gateway::landmark::LandmarkStatus;
use nexus_gateway::state::AnchorStatusSnapshot;

fn pg_url() -> String {
    std::env::var("NEXUS_TEST_POSTGRES_URL")
        .expect("NEXUS_TEST_POSTGRES_URL must be set for ignored live PostgreSQL tests")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "requires live PostgreSQL via NEXUS_TEST_POSTGRES_URL"]
async fn live_postgres_ops_payload_and_auth_stores_roundtrip() {
    let url = pg_url();
    let pool = build_pool(&url, 8).expect("build pool");

    // 1. Idempotent migrations 0001..0005
    let first = run_migrations(&pool).await.expect("first migration run");
    let second = run_migrations(&pool).await.expect("second migration run");
    assert_eq!(second, 0, "migrations must be idempotent (first={first})");

    // 2. Create non-superuser NOBYPASSRLS role to verify real RLS on payloads & salted_commitments
    let admin = pool.get().await.expect("admin client");
    admin
        .batch_execute(
            "DO $$ BEGIN
                 IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'nexus_store_rls') THEN
                     CREATE ROLE nexus_store_rls LOGIN PASSWORD 'nexus_store_rls' NOSUPERUSER NOBYPASSRLS;
                 END IF;
             END $$;
             GRANT USAGE ON SCHEMA public TO nexus_store_rls;
             GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA public TO nexus_store_rls;
             GRANT USAGE, SELECT ON ALL SEQUENCES IN SCHEMA public TO nexus_store_rls;",
        )
        .await
        .expect("create RLS role");
    drop(admin);

    let rls_url = if let Some(at) = url.find('@') {
        format!("postgres://nexus_store_rls:nexus_store_rls{}", &url[at..])
    } else {
        panic!("expected credentials in NEXUS_TEST_POSTGRES_URL");
    };
    let rls_pool = build_pool(&rls_url, 4).expect("build RLS pool");

    // 3. PostgresOpsStore round-trip + split-view fail-closed
    let ops = PostgresOpsStore::new(pool.clone());
    let snap = AnchorStatusSnapshot {
        ok: true,
        anchored_at: 1_766_700_000,
        tree_size: Some(7),
        root_hex: Some("aa".repeat(32)),
        tsa_token_hex: Some("3080".to_owned()),
        error: None,
    };
    ops.save_anchor_status(&snap).expect("save_anchor_status");
    assert_eq!(
        ops.load_anchor_status().unwrap().and_then(|s| s.tree_size),
        Some(7)
    );
    let c1 = ops.increment_anchor_pending().expect("inc 1");
    let c2 = ops.increment_anchor_pending().expect("inc 2");
    assert_eq!(c2, c1 + 1);
    assert_eq!(ops.load_anchor_pending().unwrap(), c2);

    let lm = Landmark {
        tree_size: 7,
        root: [0xAA; 32],
        fetched_at: 1_766_700_000,
        signatures: vec![SignatureSlot {
            alg: AlgorithmId::Ed25519.code(),
            key_id: [1u8; 32],
            signed_at: 1_766_700_000,
            bytes: vec![2u8; 64],
        }],
    };
    ops.save_landmark(&lm).expect("save_landmark");
    assert_eq!(ops.load_landmarks().unwrap(), vec![lm]);

    ops.save_landmark_status(&LandmarkStatus {
        last_published_at: Some(1_766_700_000),
        last_tree_size: Some(7),
        interval_secs: Some(60),
        targets: vec![],
    })
    .expect("save_landmark_status");
    assert_eq!(
        ops.load_landmark_status()
            .unwrap()
            .and_then(|s| s.last_tree_size),
        Some(7)
    );

    ops.record_seen_root("nexus-zt.log/pgtest", 7, &"aa".repeat(32))
        .expect("record root");
    ops.record_seen_root("nexus-zt.log/pgtest", 7, &"aa".repeat(32))
        .expect("same root idempotent");
    assert!(
        ops.record_seen_root("nexus-zt.log/pgtest", 7, &"bb".repeat(32))
            .is_err(),
        "split view must fail closed"
    );

    // 4. PostgresAuthStore full multi-tenant lifecycle
    let auth = PostgresAuthStore::new(pool.clone());
    let t1 = "pg-auth-t1";
    let t2 = "pg-auth-t2";
    auth.create_tenant(t1, "Tenant One", "2026-01-01T00:00:00Z")
        .expect("create t1");
    auth.create_tenant(t2, "Tenant Two", "2026-01-01T00:00:00Z")
        .expect("create t2");

    let owner = auth
        .create_user(
            t1,
            "owner@t1.example",
            "hash1",
            "owner",
            "2026-01-01T00:00:00Z",
        )
        .expect("create owner");
    assert!(matches!(
        auth.create_user(
            t1,
            "owner@t1.example",
            "hash2",
            "owner",
            "2026-01-01T00:00:00Z"
        ),
        Err(PgUserWriteError::Conflict)
    ));
    assert_eq!(auth.count_enabled_owners(t1).unwrap(), 1);
    assert_eq!(auth.list_users(t1).unwrap().len(), 1);

    // Cannot demote or disable last enabled owner
    assert!(matches!(
        auth.update_user(
            t1,
            &owner.id,
            Some("operator"),
            None,
            "2026-01-02T00:00:00Z"
        ),
        Err(PgUserWriteError::LastOwner)
    ));
    assert!(matches!(
        auth.update_user(t1, &owner.id, None, Some(true), "2026-01-02T00:00:00Z"),
        Err(PgUserWriteError::LastOwner)
    ));

    // Second owner allows disabling the first + atomic session revocation
    let owner2 = auth
        .create_user(
            t1,
            "owner2@t1.example",
            "hash3",
            "owner",
            "2026-01-01T01:00:00Z",
        )
        .expect("create owner2");
    let sid = auth
        .create_session(
            &owner.id,
            "tokhash-pg-1",
            "2026-01-01T02:00:00Z",
            "2026-01-02T02:00:00Z",
        )
        .expect("create session");
    assert!(auth
        .valid_session("tokhash-pg-1", "2026-01-01T03:00:00Z")
        .unwrap()
        .is_some());
    auth.touch_session(&sid, "2026-01-01T04:00:00Z", "2026-01-03T02:00:00Z")
        .expect("touch session");
    assert_eq!(
        auth.valid_session("tokhash-pg-1", "2026-01-02T12:00:00Z")
            .unwrap()
            .map(|s| s.expires_at),
        Some("2026-01-03T02:00:00Z".to_owned())
    );

    // Cross-tenant revoke MUST return NotFound
    assert!(matches!(
        auth.revoke_user_sessions(t2, &owner.id, "2026-01-01T05:00:00Z"),
        Err(PgUserWriteError::NotFound)
    ));

    // Disabling owner atomically revokes its live session
    let updated = auth
        .update_user(t1, &owner.id, None, Some(true), "2026-01-01T05:00:00Z")
        .expect("disable owner");
    assert!(updated.disabled);
    assert!(auth
        .valid_session("tokhash-pg-1", "2026-01-01T06:00:00Z")
        .unwrap()
        .is_none());
    assert_eq!(auth.count_enabled_owners(t1).unwrap(), 1);
    assert_eq!(owner2.role, "owner");

    auth.set_profile(t1, Some("financial"))
        .expect("set profile");
    assert_eq!(auth.get_profile(t1).unwrap().as_deref(), Some("financial"));
    auth.set_profile(t1, None).expect("clear profile");
    assert_eq!(auth.get_profile(t1).unwrap(), None);

    // 5. PostgresPayloadStore round-trip + real RLS isolation
    let key = SessionCipher::generate_key();
    let cipher_a = SessionCipher::from_key(&key).expect("cipher a");
    let cipher_b = SessionCipher::from_key(&key).expect("cipher b");
    let pay_a = PostgresPayloadStore::with_cipher(rls_pool.clone(), t1, cipher_a, "dek-test");
    let pay_b = PostgresPayloadStore::with_cipher(rls_pool.clone(), t2, cipher_b, "dek-test");

    pay_a
        .store("rcpt-pg-1", "salt-123", br#"{"secret":"ok"}"#)
        .expect("store payload");
    let loaded = pay_a.read("rcpt-pg-1").unwrap().expect("present in t1");
    assert_eq!(loaded.salt, "salt-123");
    assert_eq!(loaded.canonical, br#"{"secret":"ok"}"#);
    assert!(
        pay_b.read("rcpt-pg-1").unwrap().is_none(),
        "RLS must hide t1 payload from t2"
    );

    // Salted commitment round-trip + RLS
    let sc = SaltedCommitment::new([0x42; 32], b"evidence-bytes");
    pay_a
        .store_salted_commitment(&sc, Some("rcpt-pg-1"))
        .expect("store commitment");
    let list_a = pay_a
        .list_salted_commitments(Some("rcpt-pg-1"), 10)
        .unwrap();
    assert_eq!(list_a.len(), 1);
    assert_eq!(list_a[0].salt_hex, "42".repeat(32));
    assert!(
        pay_b.list_salted_commitments(None, 10).unwrap().is_empty(),
        "RLS must hide t1 salted commitments from t2"
    );

    assert!(pay_a.erase("rcpt-pg-1").expect("erase payload"));
    assert!(pay_a.read("rcpt-pg-1").unwrap().is_none());

    // 6. API keys, invitations, and user+tenant lookup parity
    let (api_key, raw_key) = auth
        .create_api_key(t1, "ci-ingest", "2026-01-01T00:00:00Z")
        .expect("create api key");
    let key_hash = nexus_gateway::authn::sessions::hash_token(&raw_key);
    assert!(auth.find_active_api_key(&key_hash).unwrap().is_some());
    assert_eq!(auth.list_api_keys(t1).unwrap().len(), 1);
    assert!(auth.list_api_keys(t2).unwrap().is_empty());
    // Cross-tenant revoke returns None
    assert!(auth
        .revoke_api_key(t2, &api_key.id, "2026-01-02T00:00:00Z")
        .unwrap()
        .is_none());
    let revoked = auth
        .revoke_api_key(t1, &api_key.id, "2026-01-02T00:00:00Z")
        .unwrap()
        .expect("revoked row");
    assert!(revoked.revoked_at.is_some());
    assert!(auth.find_active_api_key(&key_hash).unwrap().is_none());

    let (_inv_id, inv_tok) = auth
        .create_invitation(
            t1,
            "new@t1.example",
            "verifier",
            "2026-01-01T00:00:00Z",
            "2026-01-08T00:00:00Z",
        )
        .expect("create invitation");
    let inv_hash = nexus_gateway::authn::sessions::hash_token(&inv_tok);
    assert!(auth
        .find_valid_invitation(&inv_hash, "2026-01-02T00:00:00Z")
        .unwrap()
        .is_some());
    assert!(auth
        .find_valid_invitation(&inv_hash, "2026-01-09T00:00:00Z")
        .unwrap()
        .is_none());
    let joined = auth
        .lookup_user_with_tenant(&owner2.id)
        .unwrap()
        .expect("joined user");
    assert_eq!(joined.tenant_name, "Tenant One");

    // 7. End-to-end SQLite -> PostgreSQL migrator test (idempotent)
    let tmp = tempfile::tempdir().expect("tempdir");
    let ops_sqlite = nexus_gateway::ops_store::OpsStore::open(
        &nexus_gateway::ops_store::ops_store_path(tmp.path()),
    )
    .expect("sqlite ops");
    ops_sqlite.save_anchor_status(&snap).expect("sqlite anchor");
    let auth_sqlite =
        nexus_gateway::authn::store::AuthStore::open(&tmp.path().join("tenants.sqlite3"))
            .expect("sqlite auth");
    auth_sqlite
        .connection()
        .execute(
            "INSERT INTO tenants (id, name, created_at) VALUES ('mig-t1', 'Migrated Tenant', '2026-01-01T00:00:00Z')",
            [],
        )
        .expect("sqlite tenant");
    drop(auth_sqlite);
    drop(ops_sqlite);

    let mig_report = nexus_gateway::ha::migrate::migrate_state_dir(tmp.path(), &url)
        .await
        .expect("migrate_state_dir");
    assert!(mig_report.ops_anchor_status);
    assert_eq!(mig_report.auth_tenants, 1);
    assert_eq!(
        auth.get_tenant_name("mig-t1").unwrap().as_deref(),
        Some("Migrated Tenant")
    );
    // 8. Registration (open + invited), credential lookup, rate limiting, and UI layouts
    let (reg_tid, reg_uid) = auth
        .register_tenant_and_owner(
            "Acme Corp",
            "ceo@acme.example",
            "pw-hash-acme",
            "2026-01-01T00:00:00Z",
            false,
        )
        .expect("register_tenant_and_owner");
    // Slug uniqueness collision gets -2
    let (reg_tid2, _) = auth
        .register_tenant_and_owner(
            "Acme Corp",
            "ceo2@acme.example",
            "pw-hash-acme-2",
            "2026-01-01T00:00:00Z",
            false,
        )
        .expect("register duplicate name");
    assert_ne!(reg_tid, reg_tid2);
    // Lookup by slug resolves unambiguously even when display names collide
    assert!(auth
        .lookup_credential("acme-corp", "ceo@acme.example")
        .unwrap()
        .is_some());
    assert!(auth
        .lookup_credential("acme-corp-2", "ceo2@acme.example")
        .unwrap()
        .is_some());
    // Ambiguous display name returns None
    assert!(auth
        .lookup_credential("Acme Corp", "ceo@acme.example")
        .unwrap()
        .is_none());

    // Invited registration consumes invitation atomically
    let (inv_id2, _inv_tok2) = auth
        .create_invitation(
            &reg_tid,
            "analyst@acme.example",
            "auditor",
            "2026-01-01T00:00:00Z",
            "2026-01-10T00:00:00Z",
        )
        .expect("create invite for register");
    let invited_uid = auth
        .register_invited(
            &inv_id2,
            &reg_tid,
            "analyst@acme.example",
            "pw-hash-analyst",
            "auditor",
            "2026-01-02T00:00:00Z",
        )
        .expect("register_invited");
    assert!(!invited_uid.is_empty());
    assert!(matches!(
        auth.register_invited(
            &inv_id2,
            &reg_tid,
            "analyst@acme.example",
            "pw-hash-analyst",
            "auditor",
            "2026-01-02T00:00:00Z",
        ),
        Err(nexus_gateway::ha::pg_auth_store::PgRegisterError::InvalidInvitation)
    ));

    // Login rate limiting (5 failures lock out, clear resets)
    let now_s = 1_766_700_000u64;
    for _ in 0..5 {
        auth.record_login_failure("1.2.3.4", "ceo@acme.example", now_s)
            .expect("record failure");
    }
    assert!(
        auth.check_rate_limit("9.9.9.9", "ceo@acme.example", now_s + 10)
            .unwrap()
            .is_some(),
        "account-wide scope must throttle even from a new IP"
    );
    auth.clear_login_rate_limit("ceo@acme.example")
        .expect("clear rate limit");
    assert!(auth
        .check_rate_limit("1.2.3.4", "ceo@acme.example", now_s + 10)
        .unwrap()
        .is_none());

    // User and role UI layout round-trip
    auth.put_user_layout(
        &reg_uid,
        "ai-act",
        "desktop",
        r#"{"v":1}"#,
        "2026-01-02T00:00:00Z",
    )
    .expect("put_user_layout");
    assert_eq!(
        auth.get_user_layout(&reg_uid, "ai-act", "desktop")
            .unwrap()
            .map(|l| l.layout_json),
        Some(r#"{"v":1}"#.to_owned())
    );
    assert_eq!(
        auth.delete_user_layouts(&reg_uid, "ai-act", Some("desktop"))
            .unwrap(),
        1
    );
    auth.put_role_layout(&reg_tid, "auditor", r#"{"allowedWidgets":[]}"#)
        .expect("put_role_layout");
    assert_eq!(
        auth.get_role_layout(&reg_tid, "auditor").unwrap(),
        Some(r#"{"allowedWidgets":[]}"#.to_owned())
    );

    // Second run must be completely idempotent
    let mig_report_2 = nexus_gateway::ha::migrate::migrate_state_dir(tmp.path(), &url)
        .await
        .expect("second migrate_state_dir");
    assert_eq!(mig_report_2.migrations_applied, 0);
}
