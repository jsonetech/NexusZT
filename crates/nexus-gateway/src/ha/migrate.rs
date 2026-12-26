//! Idempotent one-shot migrator from local SQLite state directories into
//! PostgreSQL (`--features postgres`).
//!
//! Invoked via:
//! ```sh
//! nexus-gateway --migrate-sqlite-to-postgres "postgres://user:pass@host:5432/nexus?sslmode=require"
//! ```
//!
//! Every INSERT uses `ON CONFLICT ... DO NOTHING` (or idempotent upsert for
//! singleton ops rows) so re-running the migration is always safe.

use std::path::Path;

use serde::Serialize;

use crate::evidence::sqlite_store::{evidence_store_path, SqliteEvidenceStore};
use crate::evidence::{EvidenceStore, PostgresEvidenceStore, SystemFilter};
use crate::ha::pg_ops_store::PostgresOpsStore;
use crate::ha::postgres_store::{build_pool, run_migrations};
use crate::ops_store::{ops_store_path, OpsStore};
use crate::tenant_scope::{TenantScope, TENANTS_DIR};

/// Counts of rows imported by [`migrate_state_dir`].
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MigrationReport {
    pub migrations_applied: usize,
    pub ops_anchor_status: bool,
    pub ops_landmarks: usize,
    pub ops_landmark_status: bool,
    pub auth_tenants: usize,
    pub auth_users: usize,
    pub auth_sessions: usize,
    pub auth_api_keys: usize,
    pub auth_invitations: usize,
    pub auth_user_layouts: usize,
    pub auth_role_layouts: usize,
    pub evidence_tenants: usize,
    pub evidence_systems: usize,
    pub evidence_envelopes: usize,
    pub evidence_reports: usize,
    pub evidence_retention: usize,
}

fn discover_tenant_ids(state_dir: &Path) -> Vec<String> {
    let mut ids = Vec::new();
    let tenants_dir = state_dir.join(TENANTS_DIR);
    if let Ok(entries) = std::fs::read_dir(tenants_dir) {
        for entry in entries.flatten() {
            if entry.file_type().is_ok_and(|t| t.is_dir()) {
                if let Some(name) = entry.file_name().to_str() {
                    if TenantScope::for_tenant(state_dir, name).is_ok() {
                        ids.push(name.to_owned());
                    }
                }
            }
        }
    }
    ids.sort();
    ids
}

/// Migrates all SQLite operational, auth, and per-tenant evidence data under
/// `state_dir` into `postgres_url` idempotently.
pub async fn migrate_state_dir(
    state_dir: &Path,
    postgres_url: &str,
) -> Result<MigrationReport, String> {
    let pool = build_pool(postgres_url, 8).map_err(|e| e.to_string())?;
    let mut report = MigrationReport {
        migrations_applied: run_migrations(&pool).await.map_err(|e| e.to_string())?,
        ..MigrationReport::default()
    };

    // 1. Operational state (gateway-ops.sqlite3)
    let ops_path = ops_store_path(state_dir);
    if ops_path.exists() {
        let sqlite_ops = OpsStore::open(&ops_path)?;
        let pg_ops = PostgresOpsStore::new(pool.clone());
        if let Some(snap) = sqlite_ops.load_anchor_status()? {
            pg_ops.save_anchor_status(&snap)?;
            report.ops_anchor_status = true;
        }
        let pending = sqlite_ops.load_anchor_pending()?;
        if pending > 0 {
            let client = pool.get().await.map_err(|e| e.to_string())?;
            client
                .execute(
                    "INSERT INTO ops_counters (name, value) VALUES ('anchor_pending_total', $1)
                     ON CONFLICT (name) DO UPDATE SET value = GREATEST(ops_counters.value, EXCLUDED.value)",
                    &[&(pending as i64)],
                )
                .await
                .map_err(|e| e.to_string())?;
        }
        for lm in sqlite_ops.load_landmarks()? {
            pg_ops.save_landmark(&lm)?;
            report.ops_landmarks += 1;
        }
        if let Some(status) = sqlite_ops.load_landmark_status()? {
            pg_ops.save_landmark_status(&status)?;
            report.ops_landmark_status = true;
        }
    }

    // 2. Authentication database (tenants.sqlite3)
    let auth_path = state_dir.join("tenants.sqlite3");
    if auth_path.exists() {
        let conn = rusqlite::Connection::open(&auth_path).map_err(|e| e.to_string())?;
        let client = pool.get().await.map_err(|e| e.to_string())?;

        // tenants
        if let Ok(mut stmt) =
            conn.prepare("SELECT id, name, slug, profile_id, created_at FROM tenants")
        {
            let rows = stmt
                .query_map([], |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, Option<String>>(2)?,
                        r.get::<_, Option<String>>(3)?,
                        r.get::<_, String>(4)?,
                    ))
                })
                .map_err(|e| e.to_string())?;
            for row in rows {
                let (id, name, slug, profile_id, created_at) = row.map_err(|e| e.to_string())?;
                client
                    .execute(
                        "INSERT INTO tenants (id, name, slug, profile_id, created_at)
                         VALUES ($1, $2, $3, $4, $5::text::timestamptz)
                         ON CONFLICT (id) DO NOTHING",
                        &[&id, &name, &slug, &profile_id, &created_at],
                    )
                    .await
                    .map_err(|e| e.to_string())?;
                report.auth_tenants += 1;
            }
        }

        // users
        if let Ok(mut stmt) = conn.prepare(
            "SELECT id, tenant_id, email, password_hash, role, disabled, created_at FROM users",
        ) {
            let rows = stmt
                .query_map([], |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                        r.get::<_, String>(3)?,
                        r.get::<_, String>(4)?,
                        r.get::<_, i64>(5)? != 0,
                        r.get::<_, String>(6)?,
                    ))
                })
                .map_err(|e| e.to_string())?;
            for row in rows {
                let (id, tid, email, ph, role, disabled, cat) = row.map_err(|e| e.to_string())?;
                client
                    .execute(
                        "INSERT INTO users (id, tenant_id, email, password_hash, role, disabled, created_at)
                         VALUES ($1, $2, $3, $4, $5, $6, $7::text::timestamptz)
                         ON CONFLICT (id) DO NOTHING",
                        &[&id, &tid, &email, &ph, &role, &disabled, &cat],
                    )
                    .await
                    .map_err(|e| e.to_string())?;
                report.auth_users += 1;
            }
        }

        // sessions
        if let Ok(mut stmt) = conn.prepare(
            "SELECT id, user_id, token_hash, created_at, last_seen_at, expires_at, revoked_at FROM sessions",
        ) {
            let rows = stmt
                .query_map([], |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                        r.get::<_, String>(3)?,
                        r.get::<_, Option<String>>(4)?,
                        r.get::<_, String>(5)?,
                        r.get::<_, Option<String>>(6)?,
                    ))
                })
                .map_err(|e| e.to_string())?;
            for row in rows {
                let (id, uid, th, cat, lsa, eat, rat) = row.map_err(|e| e.to_string())?;
                client
                    .execute(
                        "INSERT INTO sessions (id, user_id, token_hash, created_at, last_seen_at, expires_at, revoked_at)
                         VALUES ($1, $2, $3, $4::text::timestamptz, $5::text::timestamptz, $6::text::timestamptz, $7::text::timestamptz)
                         ON CONFLICT (id) DO NOTHING",
                        &[&id, &uid, &th, &cat, &lsa, &eat, &rat],
                    )
                    .await
                    .map_err(|e| e.to_string())?;
                report.auth_sessions += 1;
            }
        }

        // api_keys
        if let Ok(mut stmt) = conn
            .prepare("SELECT id, tenant_id, name, token_hash, created_at, revoked_at FROM api_keys")
        {
            let rows = stmt
                .query_map([], |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                        r.get::<_, String>(3)?,
                        r.get::<_, String>(4)?,
                        r.get::<_, Option<String>>(5)?,
                    ))
                })
                .map_err(|e| e.to_string())?;
            for row in rows {
                let (id, tid, name, th, cat, rat) = row.map_err(|e| e.to_string())?;
                client
                    .execute(
                        "INSERT INTO api_keys (id, tenant_id, name, label, token_hash, created_at, revoked_at)
                         VALUES ($1, $2, $3, $3, $4, $5::text::timestamptz, $6::text::timestamptz)
                         ON CONFLICT (id) DO NOTHING",
                        &[&id, &tid, &name, &th, &cat, &rat],
                    )
                    .await
                    .map_err(|e| e.to_string())?;
                report.auth_api_keys += 1;
            }
        };

        // invitations
        if let Ok(mut stmt) = conn.prepare(
            "SELECT id, tenant_id, email, role, token_hash, created_at, expires_at, consumed_at FROM invitations",
        ) {
            let rows = stmt
                .query_map([], |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                        r.get::<_, String>(3)?,
                        r.get::<_, String>(4)?,
                        r.get::<_, String>(5)?,
                        r.get::<_, String>(6)?,
                        r.get::<_, Option<String>>(7)?,
                    ))
                })
                .map_err(|e| e.to_string())?;
            for row in rows {
                let (id, tid, email, role, th, cat, eat, con) = row.map_err(|e| e.to_string())?;
                client
                    .execute(
                        "INSERT INTO invitations (id, tenant_id, email, role, token_hash, created_at, expires_at, consumed_at, used_at)
                         VALUES ($1, $2, $3, $4, $5, $6::text::timestamptz, $7::text::timestamptz, $8::text::timestamptz, $8::text::timestamptz)
                         ON CONFLICT (id) DO NOTHING",
                        &[&id, &tid, &email, &role, &th, &cat, &eat, &con],
                    )
                    .await
                    .map_err(|e| e.to_string())?;
                report.auth_invitations += 1;
            }
        };

        // user_layouts
        if let Ok(mut stmt) = conn.prepare(
            "SELECT user_id, profile_id, breakpoint, layout_json, updated_at FROM user_layouts",
        ) {
            let rows = stmt
                .query_map([], |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                        r.get::<_, String>(3)?,
                        r.get::<_, String>(4)?,
                    ))
                })
                .map_err(|e| e.to_string())?;
            for row in rows {
                let (uid, pid, bp, json, uat) = row.map_err(|e| e.to_string())?;
                client
                    .execute(
                        "INSERT INTO user_layouts (user_id, profile_id, breakpoint, layout_json, updated_at)
                         VALUES ($1, $2, $3, $4, $5::text::timestamptz)
                         ON CONFLICT (user_id, profile_id, breakpoint) DO NOTHING",
                        &[&uid, &pid, &bp, &json, &uat],
                    )
                    .await
                    .map_err(|e| e.to_string())?;
                report.auth_user_layouts += 1;
            }
        };

        // role_layouts
        if let Ok(mut stmt) = conn.prepare("SELECT tenant_id, role, layout_json FROM role_layouts")
        {
            let rows = stmt
                .query_map([], |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                    ))
                })
                .map_err(|e| e.to_string())?;
            for row in rows {
                let (tid, role, json) = row.map_err(|e| e.to_string())?;
                client
                    .execute(
                        "INSERT INTO role_layouts (tenant_id, role, layout_json)
                         VALUES ($1, $2, $3)
                         ON CONFLICT (tenant_id, role) DO NOTHING",
                        &[&tid, &role, &json],
                    )
                    .await
                    .map_err(|e| e.to_string())?;
                report.auth_role_layouts += 1;
            }
        };
    }

    // 3. Per-tenant Evidence Plane (acp-evidence.sqlite3)
    let client = pool.get().await.map_err(|e| e.to_string())?;
    for tenant_id in discover_tenant_ids(state_dir) {
        let Ok(scope) = TenantScope::for_tenant(state_dir, &tenant_id) else {
            continue;
        };
        let ev_path = evidence_store_path(scope.directory());
        if !ev_path.exists() {
            continue;
        }
        client
            .execute(
                "INSERT INTO tenants (id, name, created_at) VALUES ($1, $1, NOW())
                 ON CONFLICT (id) DO NOTHING",
                &[&tenant_id],
            )
            .await
            .map_err(|e| e.to_string())?;
        let sqlite_ev = SqliteEvidenceStore::open(ev_path).map_err(|e| e.to_string())?;
        let pg_ev = PostgresEvidenceStore::new(pool.clone(), &tenant_id);
        report.evidence_tenants += 1;

        for sys in sqlite_ev
            .list_systems(&SystemFilter::default())
            .map_err(|e| e.to_string())?
        {
            pg_ev.upsert_system(&sys).map_err(|e| e.to_string())?;
            report.evidence_systems += 1;
        }
        for env in sqlite_ev
            .list_change_envelopes(None)
            .map_err(|e| e.to_string())?
        {
            pg_ev
                .record_change_envelope(&env)
                .map_err(|e| e.to_string())?;
            report.evidence_envelopes += 1;
        }
        for rep in sqlite_ev
            .list_test_reports(None)
            .map_err(|e| e.to_string())?
        {
            pg_ev.record_test_report(&rep).map_err(|e| e.to_string())?;
            report.evidence_reports += 1;
        }
        for pol in sqlite_ev
            .list_retention_policies()
            .map_err(|e| e.to_string())?
        {
            if let Ok(()) = pg_ev.record_retention_policy(&pol) {
                report.evidence_retention += 1;
            }
        }
    }

    Ok(report)
}
