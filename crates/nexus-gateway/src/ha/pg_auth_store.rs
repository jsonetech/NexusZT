//! PostgreSQL implementation of [`crate::authn::store::AuthStore`] core
//! multi-tenant operations (`--features postgres`).
//!
//! Uses real PostgreSQL transactions and canonical RFC 3339 timestamps cast via
//! `$N::text::timestamptz` so `tokio-postgres` binds strings unambiguously.

use deadpool_postgres::Pool;

use crate::authn::api_keys::{ApiKeyRow, TOKEN_PREFIX as API_KEY_PREFIX};
use crate::authn::invitations::{InvitationRow, TOKEN_PREFIX as INVITE_PREFIX};
use crate::authn::sessions;
use crate::authn::store::{SessionRow, UserRecord};
use crate::ha::pg_sync::run_sync;

/// User row joined with its tenant display name (used by `session_auth`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PgUserWithTenant {
    pub tenant_id: String,
    pub tenant_name: String,
    pub email: String,
    pub role: String,
    pub disabled: bool,
}

/// Error returned by [`PostgresAuthStore`] user writes.
#[derive(Debug, thiserror::Error)]
pub enum PgUserWriteError {
    /// `(tenant_id, email)` already exists, role invalid, or tenant missing.
    #[error("a user with this email already exists in the tenant")]
    Conflict,
    /// The user does not exist in this tenant.
    #[error("user not found in the tenant")]
    NotFound,
    /// The change would leave the tenant without an enabled owner.
    #[error("the tenant would lose its last enabled owner")]
    LastOwner,
    /// PostgreSQL driver or pool error.
    #[error("postgres auth store: {0}")]
    Backend(String),
}

fn user_from_row(row: &tokio_postgres::Row) -> UserRecord {
    UserRecord {
        id: row.get(0),
        tenant_id: row.get(1),
        email: row.get(2),
        role: row.get(3),
        disabled: row.get(4),
        created_at: row.get(5),
    }
}

/// Pool-backed PostgreSQL multi-tenant authentication store.
#[derive(Clone)]
pub struct PostgresAuthStore {
    pool: Pool,
}

impl PostgresAuthStore {
    /// Creates a store handle over `pool`.
    #[must_use]
    pub fn new(pool: Pool) -> Self {
        Self { pool }
    }

    /// Creates a tenant row idempotently.
    pub fn create_tenant(
        &self,
        tenant_id: &str,
        name: &str,
        created_at: &str,
    ) -> Result<(), String> {
        let tid = tenant_id.to_owned();
        let name = name.to_owned();
        let ts = created_at.to_owned();
        run_sync(&self.pool, move |pool| async move {
            let client = pool.get().await.map_err(|e| e.to_string())?;
            client
                .execute(
                    "INSERT INTO tenants (id, name, created_at)
                     VALUES ($1, $2, $3::text::timestamptz)
                     ON CONFLICT (id) DO NOTHING",
                    &[&tid, &name, &ts],
                )
                .await
                .map_err(|e| e.to_string())?;
            Ok(())
        })
    }

    /// Creates a session for `user_id` and returns its generated id.
    pub fn create_session(
        &self,
        user_id: &str,
        token_hash: &str,
        created_at: &str,
        expires_at: &str,
    ) -> Result<String, String> {
        let id = sessions::generate_id();
        let id_c = id.clone();
        let uid = user_id.to_owned();
        let th = token_hash.to_owned();
        let cat = created_at.to_owned();
        let eat = expires_at.to_owned();
        run_sync(&self.pool, move |pool| async move {
            let client = pool.get().await.map_err(|e| e.to_string())?;
            client
                .execute(
                    "INSERT INTO sessions (id, user_id, token_hash, created_at, last_seen_at, expires_at)
                     VALUES ($1, $2, $3, $4::text::timestamptz, $4::text::timestamptz, $5::text::timestamptz)",
                    &[&id_c, &uid, &th, &cat, &eat],
                )
                .await
                .map_err(|e| e.to_string())?;
            Ok(id)
        })
    }

    /// Returns the live session for `token_hash` if unrevoked and unexpired.
    pub fn valid_session(&self, token_hash: &str, now: &str) -> Result<Option<SessionRow>, String> {
        let th = token_hash.to_owned();
        let now = now.to_owned();
        run_sync(&self.pool, move |pool| async move {
            let client = pool.get().await.map_err(|e| e.to_string())?;
            let row = client
                .query_opt(
                    "SELECT id, user_id, to_char(expires_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')
                     FROM sessions
                     WHERE token_hash = $1 AND revoked_at IS NULL AND expires_at > $2::text::timestamptz",
                    &[&th, &now],
                )
                .await
                .map_err(|e| e.to_string())?;
            Ok(row.map(|r| SessionRow {
                id: r.get(0),
                user_id: r.get(1),
                expires_at: r.get(2),
            }))
        })
    }

    /// Records activity on a session and pushes its expiry forward.
    pub fn touch_session(
        &self,
        id: &str,
        last_seen_at: &str,
        expires_at: &str,
    ) -> Result<(), String> {
        let id = id.to_owned();
        let lsa = last_seen_at.to_owned();
        let eat = expires_at.to_owned();
        run_sync(&self.pool, move |pool| async move {
            let client = pool.get().await.map_err(|e| e.to_string())?;
            client
                .execute(
                    "UPDATE sessions
                     SET last_seen_at = $2::text::timestamptz,
                         expires_at   = $3::text::timestamptz
                     WHERE id = $1",
                    &[&id, &lsa, &eat],
                )
                .await
                .map_err(|e| e.to_string())?;
            Ok(())
        })
    }

    /// Revokes a session.
    pub fn revoke_session(&self, id: &str, revoked_at: &str) -> Result<(), String> {
        let id = id.to_owned();
        let rat = revoked_at.to_owned();
        run_sync(&self.pool, move |pool| async move {
            let client = pool.get().await.map_err(|e| e.to_string())?;
            client
                .execute(
                    "UPDATE sessions SET revoked_at = $2::text::timestamptz WHERE id = $1",
                    &[&id, &rat],
                )
                .await
                .map_err(|e| e.to_string())?;
            Ok(())
        })
    }

    /// Lists users of `tenant_id`, oldest first (ties by email).
    pub fn list_users(&self, tenant_id: &str) -> Result<Vec<UserRecord>, String> {
        let tid = tenant_id.to_owned();
        run_sync(&self.pool, move |pool| async move {
            let client = pool.get().await.map_err(|e| e.to_string())?;
            let rows = client
                .query(
                    "SELECT id, tenant_id, email, role, disabled,
                            to_char(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')
                     FROM users
                     WHERE tenant_id = $1
                     ORDER BY created_at, email",
                    &[&tid],
                )
                .await
                .map_err(|e| e.to_string())?;
            Ok(rows.iter().map(user_from_row).collect())
        })
    }

    /// Counts enabled owners of `tenant_id`.
    pub fn count_enabled_owners(&self, tenant_id: &str) -> Result<i64, String> {
        let tid = tenant_id.to_owned();
        run_sync(&self.pool, move |pool| async move {
            let client = pool.get().await.map_err(|e| e.to_string())?;
            let row = client
                .query_one(
                    "SELECT COUNT(*) FROM users WHERE tenant_id = $1 AND role = 'owner' AND disabled = FALSE",
                    &[&tid],
                )
                .await
                .map_err(|e| e.to_string())?;
            Ok(row.get(0))
        })
    }

    /// Inserts one user into `tenant_id`. Maps unique/check/FK violations to `Conflict`.
    pub fn create_user(
        &self,
        tenant_id: &str,
        email: &str,
        password_hash: &str,
        role: &str,
        created_at: &str,
    ) -> Result<UserRecord, PgUserWriteError> {
        let id = sessions::generate_id();
        let id_c = id.clone();
        let tid = tenant_id.to_owned();
        let email_c = email.to_owned();
        let ph = password_hash.to_owned();
        let role_c = role.to_owned();
        let cat = created_at.to_owned();
        let res: Result<Result<UserRecord, PgUserWriteError>, String> =
            run_sync(&self.pool, move |pool| async move {
                let client = pool.get().await.map_err(|e| e.to_string())?;
                match client
                    .execute(
                        "INSERT INTO users (id, tenant_id, email, password_hash, role, created_at)
                         VALUES ($1, $2, $3, $4, $5, $6::text::timestamptz)",
                        &[&id_c, &tid, &email_c, &ph, &role_c, &cat],
                    )
                    .await
                {
                    Ok(_) => Ok(Ok(UserRecord {
                        id: id_c,
                        tenant_id: tid,
                        email: email_c,
                        role: role_c,
                        disabled: false,
                        created_at: cat,
                    })),
                    Err(err) => {
                        let is_constraint = err.code().is_some_and(|c| {
                            matches!(
                                c.code(),
                                "23505" | "23503" | "23514" // unique, fk, check
                            )
                        });
                        if is_constraint {
                            Ok(Err(PgUserWriteError::Conflict))
                        } else {
                            Ok(Err(PgUserWriteError::Backend(err.to_string())))
                        }
                    }
                }
            });
        res.map_err(PgUserWriteError::Backend)?
    }

    /// Updates role/disabled atomically, refusing to lose the last enabled owner
    /// and revoking all live sessions when disabling a user.
    pub fn update_user(
        &self,
        tenant_id: &str,
        user_id: &str,
        role: Option<&str>,
        disabled: Option<bool>,
        now: &str,
    ) -> Result<UserRecord, PgUserWriteError> {
        let tid = tenant_id.to_owned();
        let uid = user_id.to_owned();
        let role_opt = role.map(str::to_owned);
        let now_c = now.to_owned();
        let outcome = run_sync(&self.pool, move |pool| async move {
            let mut client = pool.get().await.map_err(|e| e.to_string())?;
            let tx = client.transaction().await.map_err(|e| e.to_string())?;
            let Some(cur_row) = tx
                .query_opt(
                    "SELECT id, tenant_id, email, role, disabled,
                            to_char(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')
                     FROM users WHERE id = $1 AND tenant_id = $2 FOR UPDATE",
                    &[&uid, &tid],
                )
                .await
                .map_err(|e| e.to_string())?
            else {
                return Ok(Err("not_found".to_owned()));
            };
            let current = user_from_row(&cur_row);
            let new_role = role_opt.as_deref().unwrap_or(&current.role).to_owned();
            let new_disabled = disabled.unwrap_or(current.disabled);
            let loses_owner = current.role == "owner"
                && !current.disabled
                && (new_role != "owner" || new_disabled);
            if loses_owner {
                let owners: i64 = tx
                    .query_one(
                        "SELECT COUNT(*) FROM users
                         WHERE tenant_id = $1 AND role = 'owner' AND disabled = FALSE",
                        &[&tid],
                    )
                    .await
                    .map_err(|e| e.to_string())?
                    .get(0);
                if owners <= 1 {
                    return Ok(Err("last_owner".to_owned()));
                }
            }
            tx.execute(
                "UPDATE users SET role = $3, disabled = $4 WHERE id = $1 AND tenant_id = $2",
                &[&uid, &tid, &new_role, &new_disabled],
            )
            .await
            .map_err(|e| e.to_string())?;
            if new_disabled {
                tx.execute(
                    "UPDATE sessions SET revoked_at = $2::text::timestamptz
                     WHERE user_id = $1 AND revoked_at IS NULL",
                    &[&uid, &now_c],
                )
                .await
                .map_err(|e| e.to_string())?;
            }
            let updated_row = tx
                .query_one(
                    "SELECT id, tenant_id, email, role, disabled,
                            to_char(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')
                     FROM users WHERE id = $1 AND tenant_id = $2",
                    &[&uid, &tid],
                )
                .await
                .map_err(|e| e.to_string())?;
            let updated = user_from_row(&updated_row);
            tx.commit().await.map_err(|e| e.to_string())?;
            Ok(Ok(updated))
        })
        .map_err(PgUserWriteError::Backend)?;

        match outcome {
            Ok(u) => Ok(u),
            Err(tag) if tag == "not_found" => Err(PgUserWriteError::NotFound),
            Err(tag) if tag == "last_owner" => Err(PgUserWriteError::LastOwner),
            Err(other) => Err(PgUserWriteError::Backend(other)),
        }
    }

    /// Revokes every live session of `user_id` within `tenant_id`.
    pub fn revoke_user_sessions(
        &self,
        tenant_id: &str,
        user_id: &str,
        revoked_at: &str,
    ) -> Result<usize, PgUserWriteError> {
        let tid = tenant_id.to_owned();
        let uid = user_id.to_owned();
        let rat = revoked_at.to_owned();
        let outcome = run_sync(&self.pool, move |pool| async move {
            let mut client = pool.get().await.map_err(|e| e.to_string())?;
            let tx = client.transaction().await.map_err(|e| e.to_string())?;
            let exists = tx
                .query_opt(
                    "SELECT 1 FROM users WHERE id = $1 AND tenant_id = $2",
                    &[&uid, &tid],
                )
                .await
                .map_err(|e| e.to_string())?
                .is_some();
            if !exists {
                return Ok(None);
            }
            let revoked = tx
                .execute(
                    "UPDATE sessions SET revoked_at = $2::text::timestamptz
                     WHERE user_id = $1 AND revoked_at IS NULL",
                    &[&uid, &rat],
                )
                .await
                .map_err(|e| e.to_string())?;
            tx.commit().await.map_err(|e| e.to_string())?;
            Ok(Some(revoked as usize))
        })
        .map_err(PgUserWriteError::Backend)?;

        outcome.ok_or(PgUserWriteError::NotFound)
    }

    /// Returns the active industry profile id of `tenant_id`.
    pub fn get_profile(&self, tenant_id: &str) -> Result<Option<String>, String> {
        let tid = tenant_id.to_owned();
        run_sync(&self.pool, move |pool| async move {
            let client = pool.get().await.map_err(|e| e.to_string())?;
            let row = client
                .query_opt("SELECT profile_id FROM tenants WHERE id = $1", &[&tid])
                .await
                .map_err(|e| e.to_string())?;
            Ok(row.and_then(|r| r.get::<_, Option<String>>(0)))
        })
    }

    /// Sets (or clears with `None`) the active industry profile of `tenant_id`.
    pub fn set_profile(&self, tenant_id: &str, profile_id: Option<&str>) -> Result<(), String> {
        let tid = tenant_id.to_owned();
        let pid = profile_id.map(str::to_owned);
        run_sync(&self.pool, move |pool| async move {
            let client = pool.get().await.map_err(|e| e.to_string())?;
            client
                .execute(
                    "UPDATE tenants SET profile_id = $2 WHERE id = $1",
                    &[&tid, &pid],
                )
                .await
                .map_err(|e| e.to_string())?;
            Ok(())
        })
    }

    /// Loads a user and its tenant display name by `user_id`.
    pub fn lookup_user_with_tenant(
        &self,
        user_id: &str,
    ) -> Result<Option<PgUserWithTenant>, String> {
        let uid = user_id.to_owned();
        run_sync(&self.pool, move |pool| async move {
            let client = pool.get().await.map_err(|e| e.to_string())?;
            let row = client
                .query_opt(
                    "SELECT u.tenant_id, t.name, u.email, u.role, u.disabled
                     FROM users u JOIN tenants t ON t.id = u.tenant_id
                     WHERE u.id = $1",
                    &[&uid],
                )
                .await
                .map_err(|e| e.to_string())?;
            Ok(row.map(|r| PgUserWithTenant {
                tenant_id: r.get(0),
                tenant_name: r.get(1),
                email: r.get(2),
                role: r.get(3),
                disabled: r.get(4),
            }))
        })
    }

    /// Returns a tenant's display name by id.
    pub fn get_tenant_name(&self, tenant_id: &str) -> Result<Option<String>, String> {
        let tid = tenant_id.to_owned();
        run_sync(&self.pool, move |pool| async move {
            let client = pool.get().await.map_err(|e| e.to_string())?;
            let row = client
                .query_opt("SELECT name FROM tenants WHERE id = $1", &[&tid])
                .await
                .map_err(|e| e.to_string())?;
            Ok(row.map(|r| r.get(0)))
        })
    }

    /// Creates one API key for `tenant_id`, returning `(row, plaintext_token)`.
    pub fn create_api_key(
        &self,
        tenant_id: &str,
        name: &str,
        created_at: &str,
    ) -> Result<(ApiKeyRow, String), String> {
        let id = sessions::generate_id();
        let token = sessions::generate_prefixed_token(API_KEY_PREFIX);
        let token_hash = sessions::hash_token(&token);
        let id_c = id.clone();
        let tid = tenant_id.to_owned();
        let name_c = name.to_owned();
        let cat = created_at.to_owned();
        run_sync(&self.pool, move |pool| async move {
            let client = pool.get().await.map_err(|e| e.to_string())?;
            client
                .execute(
                    "INSERT INTO api_keys (id, tenant_id, name, label, token_hash, created_at)
                     VALUES ($1, $2, $3, $3, $4, $5::text::timestamptz)",
                    &[&id_c, &tid, &name_c, &token_hash, &cat],
                )
                .await
                .map_err(|e| e.to_string())?;
            Ok((
                ApiKeyRow {
                    id: id_c,
                    tenant_id: tid,
                    name: name_c,
                    created_at: cat,
                    revoked_at: None,
                },
                token,
            ))
        })
    }

    /// Finds an unrevoked API key by `token_hash`.
    pub fn find_active_api_key(&self, token_hash: &str) -> Result<Option<ApiKeyRow>, String> {
        let th = token_hash.to_owned();
        run_sync(&self.pool, move |pool| async move {
            let client = pool.get().await.map_err(|e| e.to_string())?;
            let row = client
                .query_opt(
                    "SELECT id, tenant_id, COALESCE(name, label, ''),
                            to_char(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"'),
                            to_char(revoked_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')
                     FROM api_keys
                     WHERE token_hash = $1 AND revoked_at IS NULL",
                    &[&th],
                )
                .await
                .map_err(|e| e.to_string())?;
            Ok(row.map(|r| ApiKeyRow {
                id: r.get(0),
                tenant_id: r.get(1),
                name: r.get(2),
                created_at: r.get(3),
                revoked_at: r.get(4),
            }))
        })
    }

    /// Lists all API keys of `tenant_id` (revoked ones included), oldest first.
    pub fn list_api_keys(&self, tenant_id: &str) -> Result<Vec<ApiKeyRow>, String> {
        let tid = tenant_id.to_owned();
        run_sync(&self.pool, move |pool| async move {
            let client = pool.get().await.map_err(|e| e.to_string())?;
            let rows = client
                .query(
                    "SELECT id, tenant_id, COALESCE(name, label, ''),
                            to_char(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"'),
                            to_char(revoked_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')
                     FROM api_keys
                     WHERE tenant_id = $1
                     ORDER BY created_at, id",
                    &[&tid],
                )
                .await
                .map_err(|e| e.to_string())?;
            Ok(rows
                .into_iter()
                .map(|r| ApiKeyRow {
                    id: r.get(0),
                    tenant_id: r.get(1),
                    name: r.get(2),
                    created_at: r.get(3),
                    revoked_at: r.get(4),
                })
                .collect())
        })
    }

    /// Revokes an API key scoped to `tenant_id`. Idempotent when already revoked.
    pub fn revoke_api_key(
        &self,
        tenant_id: &str,
        key_id: &str,
        revoked_at: &str,
    ) -> Result<Option<ApiKeyRow>, String> {
        let tid = tenant_id.to_owned();
        let kid = key_id.to_owned();
        let rat = revoked_at.to_owned();
        run_sync(&self.pool, move |pool| async move {
            let mut client = pool.get().await.map_err(|e| e.to_string())?;
            let tx = client.transaction().await.map_err(|e| e.to_string())?;
            tx.execute(
                "UPDATE api_keys
                 SET revoked_at = COALESCE(revoked_at, $3::text::timestamptz)
                 WHERE id = $1 AND tenant_id = $2",
                &[&kid, &tid, &rat],
            )
            .await
            .map_err(|e| e.to_string())?;
            let row = tx
                .query_opt(
                    "SELECT id, tenant_id, COALESCE(name, label, ''),
                            to_char(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"'),
                            to_char(revoked_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')
                     FROM api_keys
                     WHERE id = $1 AND tenant_id = $2",
                    &[&kid, &tid],
                )
                .await
                .map_err(|e| e.to_string())?;
            tx.commit().await.map_err(|e| e.to_string())?;
            Ok(row.map(|r| ApiKeyRow {
                id: r.get(0),
                tenant_id: r.get(1),
                name: r.get(2),
                created_at: r.get(3),
                revoked_at: r.get(4),
            }))
        })
    }

    /// Creates one invitation for `tenant_id`, returning `(id, plaintext_token)`.
    pub fn create_invitation(
        &self,
        tenant_id: &str,
        email: &str,
        role: &str,
        created_at: &str,
        expires_at: &str,
    ) -> Result<(String, String), String> {
        let id = sessions::generate_id();
        let token = sessions::generate_prefixed_token(INVITE_PREFIX);
        let th = sessions::hash_token(&token);
        let id_c = id.clone();
        let tid = tenant_id.to_owned();
        let email_c = email.to_owned();
        let role_c = role.to_owned();
        let cat = created_at.to_owned();
        let eat = expires_at.to_owned();
        run_sync(&self.pool, move |pool| async move {
            let client = pool.get().await.map_err(|e| e.to_string())?;
            client
                .execute(
                    "INSERT INTO invitations (id, tenant_id, email, role, token_hash, created_at, expires_at)
                     VALUES ($1, $2, $3, $4, $5, $6::text::timestamptz, $7::text::timestamptz)",
                    &[&id_c, &tid, &email_c, &role_c, &th, &cat, &eat],
                )
                .await
                .map_err(|e| e.to_string())?;
            Ok((id_c, token))
        })
    }

    /// Finds an unconsumed, unexpired invitation by `token_hash`.
    pub fn find_valid_invitation(
        &self,
        token_hash: &str,
        now: &str,
    ) -> Result<Option<InvitationRow>, String> {
        let th = token_hash.to_owned();
        let now = now.to_owned();
        run_sync(&self.pool, move |pool| async move {
            let client = pool.get().await.map_err(|e| e.to_string())?;
            let row = client
                .query_opt(
                    "SELECT id, tenant_id, email, role,
                            to_char(expires_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')
                     FROM invitations
                     WHERE token_hash = $1
                       AND consumed_at IS NULL
                       AND used_at IS NULL
                       AND expires_at > $2::text::timestamptz",
                    &[&th, &now],
                )
                .await
                .map_err(|e| e.to_string())?;
            Ok(row.map(|r| InvitationRow {
                id: r.get(0),
                tenant_id: r.get(1),
                email: r.get(2),
                role: r.get(3),
                expires_at: r.get(4),
            }))
        })
    }
}
