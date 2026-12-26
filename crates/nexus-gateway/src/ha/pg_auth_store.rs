//! PostgreSQL implementation of [`crate::authn::store::AuthStore`] core
//! multi-tenant operations (`--features postgres`).
//!
//! Uses real PostgreSQL transactions and canonical RFC 3339 timestamps cast via
//! `$N::text::timestamptz` so `tokio-postgres` binds strings unambiguously.

use deadpool_postgres::Pool;

use crate::authn::api_keys::{ApiKeyRow, TOKEN_PREFIX as API_KEY_PREFIX};
use crate::authn::invitations::{InvitationRow, TOKEN_PREFIX as INVITE_PREFIX};
use crate::authn::sessions;
use crate::authn::slug;
use crate::authn::store::{SessionRow, UserRecord};
use crate::ha::pg_sync::run_sync;
use crate::layout::store::StoredLayout;
use nexus_acp_wire::format_rfc3339_utc;

const ACCOUNT_SCOPE: &str = "*";
const LOGIN_MAX_ATTEMPTS: i64 = 5;
const LOGIN_WINDOW_SECS: u64 = 15 * 60;
const MAX_SLUG_SUFFIX: u32 = 1000;

/// User credential material returned during login.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PgCredential {
    pub user_id: String,
    pub tenant_id: String,
    pub password_hash: String,
    pub role: String,
    pub disabled: bool,
}

/// Outcome of an atomic registration transaction.
#[derive(Debug)]
pub enum PgRegisterError {
    /// Registration is closed (another concurrent bootstrap won).
    RegistrationClosed,
    /// Invitation missing, expired, consumed, or mismatched.
    InvalidInvitation,
    /// `(tenant_id, email)` already exists.
    Conflict,
    /// PostgreSQL driver or pool error.
    Backend(String),
}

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

    /// Counts all tenants in the installation (used by bootstrap registration).
    pub fn count_tenants(&self) -> Result<i64, String> {
        run_sync(&self.pool, move |pool| async move {
            let client = pool.get().await.map_err(|e| e.to_string())?;
            let row = client
                .query_one("SELECT COUNT(*) FROM tenants", &[])
                .await
                .map_err(|e| e.to_string())?;
            Ok(row.get(0))
        })
    }

    /// Atomically creates a user from a live invitation and consumes the token.
    pub fn register_invited(
        &self,
        invitation_id: &str,
        tenant_id: &str,
        email: &str,
        password_hash: &str,
        role: &str,
        now: &str,
    ) -> Result<String, PgRegisterError> {
        let iid = invitation_id.to_owned();
        let tid = tenant_id.to_owned();
        let email_c = email.to_owned();
        let ph = password_hash.to_owned();
        let role_c = role.to_owned();
        let now_c = now.to_owned();
        let user_id = sessions::generate_id();
        let uid_c = user_id.clone();

        let outcome: Result<Result<String, PgRegisterError>, String> =
            run_sync(&self.pool, move |pool| async move {
                let mut client = pool.get().await.map_err(|e| e.to_string())?;
                let tx = client.transaction().await.map_err(|e| e.to_string())?;
                let live = tx
                    .query_opt(
                        "SELECT 1 FROM invitations
                         WHERE id = $1
                           AND consumed_at IS NULL
                           AND used_at IS NULL
                           AND expires_at > $2::text::timestamptz
                         FOR UPDATE",
                        &[&iid, &now_c],
                    )
                    .await
                    .map_err(|e| e.to_string())?
                    .is_some();
                if !live {
                    return Ok(Err(PgRegisterError::InvalidInvitation));
                }
                if let Err(err) = tx
                    .execute(
                        "INSERT INTO users (id, tenant_id, email, password_hash, role, created_at)
                         VALUES ($1, $2, $3, $4, $5, $6::text::timestamptz)",
                        &[&uid_c, &tid, &email_c, &ph, &role_c, &now_c],
                    )
                    .await
                {
                    let is_constraint = err
                        .code()
                        .is_some_and(|c| matches!(c.code(), "23505" | "23503" | "23514"));
                    return Ok(Err(if is_constraint {
                        PgRegisterError::Conflict
                    } else {
                        PgRegisterError::Backend(err.to_string())
                    }));
                }
                let consumed = tx
                    .execute(
                        "UPDATE invitations
                         SET consumed_at = $2::text::timestamptz,
                             used_at     = $2::text::timestamptz
                         WHERE id = $1 AND consumed_at IS NULL AND used_at IS NULL",
                        &[&iid, &now_c],
                    )
                    .await
                    .map_err(|e| e.to_string())?;
                if consumed != 1 {
                    return Ok(Err(PgRegisterError::InvalidInvitation));
                }
                tx.commit().await.map_err(|e| e.to_string())?;
                Ok(Ok(uid_c))
            });
        outcome.map_err(PgRegisterError::Backend)?
    }

    /// Atomically creates a tenant (with unique slug) and its Owner user.
    /// When `bootstrap_only` is true, refuses if any tenant already exists.
    pub fn register_tenant_and_owner(
        &self,
        tenant_name: &str,
        email: &str,
        password_hash: &str,
        now: &str,
        bootstrap_only: bool,
    ) -> Result<(String, String), PgRegisterError> {
        let tname = tenant_name.to_owned();
        let email_c = email.to_owned();
        let ph = password_hash.to_owned();
        let now_c = now.to_owned();
        let tenant_id = sessions::generate_id();
        let user_id = sessions::generate_id();
        let tid_c = tenant_id.clone();
        let uid_c = user_id.clone();

        let outcome: Result<Result<(String, String), PgRegisterError>, String> =
            run_sync(&self.pool, move |pool| async move {
                let mut client = pool.get().await.map_err(|e| e.to_string())?;
                let tx = client.transaction().await.map_err(|e| e.to_string())?;
                // Serialize bootstrap checks so two first registrations cannot race.
                if bootstrap_only {
                    tx.execute("SELECT pg_advisory_xact_lock(789123456)", &[])
                        .await
                        .map_err(|e| e.to_string())?;
                    let existing: i64 = tx
                        .query_one("SELECT COUNT(*) FROM tenants", &[])
                        .await
                        .map_err(|e| e.to_string())?
                        .get(0);
                    if existing > 0 {
                        return Ok(Err(PgRegisterError::RegistrationClosed));
                    }
                }
                let base = slug::slugify(&tname);
                let mut candidate = base.clone();
                let mut suffix = 2u32;
                while tx
                    .query_opt("SELECT 1 FROM tenants WHERE slug = $1", &[&candidate])
                    .await
                    .map_err(|e| e.to_string())?
                    .is_some()
                {
                    if suffix > MAX_SLUG_SUFFIX {
                        break;
                    }
                    candidate = format!("{base}-{suffix}");
                    suffix += 1;
                }
                tx.execute(
                    "INSERT INTO tenants (id, name, slug, created_at)
                     VALUES ($1, $2, $3, $4::text::timestamptz)",
                    &[&tid_c, &tname, &candidate, &now_c],
                )
                .await
                .map_err(|e| e.to_string())?;
                if let Err(err) = tx
                    .execute(
                        "INSERT INTO users (id, tenant_id, email, password_hash, role, created_at)
                         VALUES ($1, $2, $3, $4, 'owner', $5::text::timestamptz)",
                        &[&uid_c, &tid_c, &email_c, &ph, &now_c],
                    )
                    .await
                {
                    let is_constraint = err
                        .code()
                        .is_some_and(|c| matches!(c.code(), "23505" | "23503" | "23514"));
                    return Ok(Err(if is_constraint {
                        PgRegisterError::Conflict
                    } else {
                        PgRegisterError::Backend(err.to_string())
                    }));
                }
                tx.commit().await.map_err(|e| e.to_string())?;
                Ok(Ok((tid_c, uid_c)))
            });
        outcome.map_err(PgRegisterError::Backend)?
    }

    /// Resolves tenant by exact id -> exact slug -> unique name, then fetches user credentials.
    pub fn lookup_credential(
        &self,
        tenant: &str,
        email: &str,
    ) -> Result<Option<PgCredential>, String> {
        let tenant_c = tenant.to_owned();
        let email_c = email.to_owned();
        run_sync(&self.pool, move |pool| async move {
            let client = pool.get().await.map_err(|e| e.to_string())?;
            let mut tenant_id: Option<String> = client
                .query_opt("SELECT id FROM tenants WHERE id = $1", &[&tenant_c])
                .await
                .map_err(|e| e.to_string())?
                .map(|r| r.get(0));
            if tenant_id.is_none() {
                tenant_id = client
                    .query_opt("SELECT id FROM tenants WHERE slug = $1", &[&tenant_c])
                    .await
                    .map_err(|e| e.to_string())?
                    .map(|r| r.get(0));
            }
            if tenant_id.is_none() {
                let by_name = client
                    .query("SELECT id FROM tenants WHERE name = $1", &[&tenant_c])
                    .await
                    .map_err(|e| e.to_string())?;
                if by_name.len() == 1 {
                    tenant_id = Some(by_name[0].get(0));
                }
            }
            let Some(tid) = tenant_id else {
                return Ok(None);
            };
            let row = client
                .query_opt(
                    "SELECT id, tenant_id, password_hash, role, disabled
                     FROM users WHERE tenant_id = $1 AND email = $2",
                    &[&tid, &email_c],
                )
                .await
                .map_err(|e| e.to_string())?;
            Ok(row.map(|r| PgCredential {
                user_id: r.get(0),
                tenant_id: r.get(1),
                password_hash: r.get(2),
                role: r.get(3),
                disabled: r.get(4),
            }))
        })
    }

    /// Checks `(ip, email)` and account-wide `("*", email)` rate-limit windows.
    pub fn check_rate_limit(
        &self,
        ip: &str,
        email: &str,
        now_secs: u64,
    ) -> Result<Option<u64>, String> {
        let ip_c = ip.to_owned();
        let email_c = email.to_owned();
        run_sync(&self.pool, move |pool| async move {
            let client = pool.get().await.map_err(|e| e.to_string())?;
            let mut max_wait: Option<u64> = None;
            for scope in [ip_c.as_str(), ACCOUNT_SCOPE] {
                let row = client
                    .query_opt(
                        "SELECT EXTRACT(EPOCH FROM window_start)::bigint, count
                         FROM login_attempts
                         WHERE ip = $1 AND email = $2",
                        &[&scope, &email_c],
                    )
                    .await
                    .map_err(|e| e.to_string())?;
                let Some(row) = row else {
                    continue;
                };
                let window_start_secs: i64 = row.get(0);
                let count: i64 = row.get(1);
                let elapsed = if window_start_secs < 0 {
                    u64::MAX
                } else {
                    now_secs.saturating_sub(window_start_secs as u64)
                };
                if elapsed >= LOGIN_WINDOW_SECS {
                    client
                        .execute(
                            "DELETE FROM login_attempts WHERE ip = $1 AND email = $2",
                            &[&scope, &email_c],
                        )
                        .await
                        .map_err(|e| e.to_string())?;
                    continue;
                }
                if count >= LOGIN_MAX_ATTEMPTS {
                    let wait = (LOGIN_WINDOW_SECS - elapsed).max(1);
                    max_wait = Some(max_wait.map_or(wait, |m| m.max(wait)));
                }
            }
            Ok(max_wait)
        })
    }

    /// Counts one failed login attempt for `(ip, email)` and `("*", email)`.
    pub fn record_login_failure(&self, ip: &str, email: &str, now_secs: u64) -> Result<(), String> {
        let ip_c = ip.to_owned();
        let email_c = email.to_owned();
        let now_str = format_rfc3339_utc(now_secs);
        run_sync(&self.pool, move |pool| async move {
            let client = pool.get().await.map_err(|e| e.to_string())?;
            for scope in [ip_c.as_str(), ACCOUNT_SCOPE] {
                client
                    .execute(
                        "INSERT INTO login_attempts (ip, email, window_start, count)
                         VALUES ($1, $2, $3::text::timestamptz, 1)
                         ON CONFLICT (ip, email) DO UPDATE SET count = login_attempts.count + 1",
                        &[&scope, &email_c, &now_str],
                    )
                    .await
                    .map_err(|e| e.to_string())?;
            }
            Ok(())
        })
    }

    /// Clears all failed login attempt rows for `email`.
    pub fn clear_login_rate_limit(&self, email: &str) -> Result<(), String> {
        let email_c = email.to_owned();
        run_sync(&self.pool, move |pool| async move {
            let client = pool.get().await.map_err(|e| e.to_string())?;
            client
                .execute("DELETE FROM login_attempts WHERE email = $1", &[&email_c])
                .await
                .map_err(|e| e.to_string())?;
            Ok(())
        })
    }

    /// Gets one saved user layout document.
    pub fn get_user_layout(
        &self,
        user_id: &str,
        profile_id: &str,
        breakpoint: &str,
    ) -> Result<Option<StoredLayout>, String> {
        let uid = user_id.to_owned();
        let pid = profile_id.to_owned();
        let bp = breakpoint.to_owned();
        run_sync(&self.pool, move |pool| async move {
            let client = pool.get().await.map_err(|e| e.to_string())?;
            let row = client
                .query_opt(
                    "SELECT layout_json,
                            to_char(updated_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')
                     FROM user_layouts
                     WHERE user_id = $1 AND profile_id = $2 AND breakpoint = $3",
                    &[&uid, &pid, &bp],
                )
                .await
                .map_err(|e| e.to_string())?;
            Ok(row.map(|r| StoredLayout {
                layout_json: r.get(0),
                updated_at: r.get(1),
            }))
        })
    }

    /// Upserts one user layout document.
    pub fn put_user_layout(
        &self,
        user_id: &str,
        profile_id: &str,
        breakpoint: &str,
        layout_json: &str,
        updated_at: &str,
    ) -> Result<(), String> {
        let uid = user_id.to_owned();
        let pid = profile_id.to_owned();
        let bp = breakpoint.to_owned();
        let json = layout_json.to_owned();
        let uat = updated_at.to_owned();
        run_sync(&self.pool, move |pool| async move {
            let client = pool.get().await.map_err(|e| e.to_string())?;
            client
                .execute(
                    "INSERT INTO user_layouts (user_id, profile_id, breakpoint, layout_json, updated_at)
                     VALUES ($1, $2, $3, $4, $5::text::timestamptz)
                     ON CONFLICT (user_id, profile_id, breakpoint) DO UPDATE SET
                         layout_json = EXCLUDED.layout_json,
                         updated_at  = EXCLUDED.updated_at",
                    &[&uid, &pid, &bp, &json, &uat],
                )
                .await
                .map_err(|e| e.to_string())?;
            Ok(())
        })
    }

    /// Deletes one or all breakpoints of a user's layout for `profile_id`.
    pub fn delete_user_layouts(
        &self,
        user_id: &str,
        profile_id: &str,
        breakpoint: Option<&str>,
    ) -> Result<usize, String> {
        let uid = user_id.to_owned();
        let pid = profile_id.to_owned();
        let bp = breakpoint.map(str::to_owned);
        run_sync(&self.pool, move |pool| async move {
            let client = pool.get().await.map_err(|e| e.to_string())?;
            let deleted = match bp {
                Some(b) => client
                    .execute(
                        "DELETE FROM user_layouts
                             WHERE user_id = $1 AND profile_id = $2 AND breakpoint = $3",
                        &[&uid, &pid, &b],
                    )
                    .await
                    .map_err(|e| e.to_string())?,
                None => client
                    .execute(
                        "DELETE FROM user_layouts WHERE user_id = $1 AND profile_id = $2",
                        &[&uid, &pid],
                    )
                    .await
                    .map_err(|e| e.to_string())?,
            };
            Ok(deleted as usize)
        })
    }

    /// Gets the governance role layout for `(tenant_id, role)`.
    pub fn get_role_layout(&self, tenant_id: &str, role: &str) -> Result<Option<String>, String> {
        let tid = tenant_id.to_owned();
        let role_c = role.to_owned();
        run_sync(&self.pool, move |pool| async move {
            let client = pool.get().await.map_err(|e| e.to_string())?;
            let row = client
                .query_opt(
                    "SELECT layout_json FROM role_layouts WHERE tenant_id = $1 AND role = $2",
                    &[&tid, &role_c],
                )
                .await
                .map_err(|e| e.to_string())?;
            Ok(row.map(|r| r.get(0)))
        })
    }

    /// Upserts the governance role layout for `(tenant_id, role)`.
    pub fn put_role_layout(
        &self,
        tenant_id: &str,
        role: &str,
        layout_json: &str,
    ) -> Result<(), String> {
        let tid = tenant_id.to_owned();
        let role_c = role.to_owned();
        let json = layout_json.to_owned();
        run_sync(&self.pool, move |pool| async move {
            let client = pool.get().await.map_err(|e| e.to_string())?;
            client
                .execute(
                    "INSERT INTO role_layouts (tenant_id, role, layout_json)
                     VALUES ($1, $2, $3)
                     ON CONFLICT (tenant_id, role) DO UPDATE SET
                         layout_json = EXCLUDED.layout_json",
                    &[&tid, &role_c, &json],
                )
                .await
                .map_err(|e| e.to_string())?;
            Ok(())
        })
    }
}
