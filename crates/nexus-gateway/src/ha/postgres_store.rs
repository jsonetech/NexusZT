//! PostgreSQL adapter for Active-Passive HA (`--features postgres`).
//!
//! Uses `tokio-postgres` + `deadpool-postgres` + `tokio-postgres-rustls`
//! (zero OpenSSL, reusing workspace `rustls`). The leader lock uses a dedicated
//! pinned session connection because PostgreSQL advisory locks are session-bound.

use std::str::FromStr;

use deadpool_postgres::{Manager, ManagerConfig, Pool, RecyclingMethod};
use rustls::ClientConfig;
use rustls_native_certs::load_native_certs;
use tokio_postgres::{Client, Config as PgConfig, NoTls};
use tokio_postgres_rustls::MakeRustlsConnect;

use crate::ha::{
    HaError, FENCED_RECEIPT_INSERT_SQL, LEADER_LOCK_NAME, LOCK_KEY_NEXUS_WRITER, MIGRATIONS,
};

/// Builds a `rustls` TLS connector loaded from the platform root store.
fn make_rustls_connect() -> Result<MakeRustlsConnect, HaError> {
    let mut root_store = rustls::RootCertStore::empty();
    let certs = load_native_certs();
    for cert in certs.certs {
        let _ = root_store.add(cert);
    }
    let tls_cfg = ClientConfig::builder_with_provider(nexus_crypto::crypto_provider())
        .with_safe_default_protocol_versions()
        .map_err(|err| HaError::Backend(format!("invalid TLS protocol versions: {err}")))?
        .with_root_certificates(root_store)
        .with_no_client_auth();
    Ok(MakeRustlsConnect::new(tls_cfg))
}

/// Builds a connection pool from `postgres_url`.
///
/// Uses `rustls` TLS when `sslmode=require|verify-ca|verify-full` is present,
/// otherwise plain `NoTls` (for loopback / private VPC testing).
pub fn build_pool(postgres_url: &str, max_size: usize) -> Result<Pool, HaError> {
    let pg_cfg = PgConfig::from_str(postgres_url)
        .map_err(|err| HaError::Backend(format!("invalid postgres URL: {err}")))?;
    let mgr_cfg = ManagerConfig {
        recycling_method: RecyclingMethod::Fast,
    };
    let use_tls = postgres_url.contains("sslmode=require")
        || postgres_url.contains("sslmode=verify-ca")
        || postgres_url.contains("sslmode=verify-full");
    let mgr = if use_tls {
        let tls = make_rustls_connect()?;
        Manager::from_config(pg_cfg, tls, mgr_cfg)
    } else {
        Manager::from_config(pg_cfg, NoTls, mgr_cfg)
    };
    Pool::builder(mgr)
        .max_size(max_size)
        .build()
        .map_err(|err| HaError::Backend(format!("failed to build postgres pool: {err}")))
}

/// Runs embedded versioned SQL migrations idempotently, tracked in `schema_migrations`.
pub async fn run_migrations(pool: &Pool) -> Result<usize, HaError> {
    let mut client = pool
        .get()
        .await
        .map_err(|err| HaError::Backend(format!("pool get failed: {err}")))?;
    client
        .batch_execute(
            "CREATE TABLE IF NOT EXISTS schema_migrations (
                 version    TEXT PRIMARY KEY,
                 applied_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
             );",
        )
        .await
        .map_err(|err| HaError::Backend(format!("schema_migrations init failed: {err}")))?;

    let mut applied = 0usize;
    for &(version, sql) in MIGRATIONS {
        let exists = client
            .query_opt(
                "SELECT 1 FROM schema_migrations WHERE version = $1",
                &[&version],
            )
            .await
            .map_err(|err| HaError::Backend(err.to_string()))?
            .is_some();
        if exists {
            continue;
        }
        let tx = client
            .transaction()
            .await
            .map_err(|err| HaError::Backend(err.to_string()))?;
        tx.batch_execute(sql)
            .await
            .map_err(|err| HaError::Backend(format!("migration {version} failed: {err}")))?;
        tx.execute(
            "INSERT INTO schema_migrations (version) VALUES ($1)",
            &[&version],
        )
        .await
        .map_err(|err| HaError::Backend(err.to_string()))?;
        tx.commit()
            .await
            .map_err(|err| HaError::Backend(err.to_string()))?;
        applied += 1;
    }
    Ok(applied)
}

/// Holds a dedicated pinned PostgreSQL session for session-scoped advisory locks.
pub struct PostgresLeaderSession {
    client: Client,
    holder_id: String,
    active_epoch: Option<i64>,
}

impl PostgresLeaderSession {
    /// Connects a dedicated session (not returned to the pool) for leader election.
    pub async fn connect(
        postgres_url: &str,
        holder_id: impl Into<String>,
    ) -> Result<Self, HaError> {
        let use_tls = postgres_url.contains("sslmode=require")
            || postgres_url.contains("sslmode=verify-ca")
            || postgres_url.contains("sslmode=verify-full");
        let client = if use_tls {
            let tls = make_rustls_connect()?;
            let (c, conn) = tokio_postgres::connect(postgres_url, tls)
                .await
                .map_err(|err| HaError::Backend(err.to_string()))?;
            tokio::spawn(async move {
                if let Err(err) = conn.await {
                    tracing::error!(error = %err, "HA leader postgres TLS connection dropped");
                }
            });
            c
        } else {
            let (c, conn) = tokio_postgres::connect(postgres_url, NoTls)
                .await
                .map_err(|err| HaError::Backend(err.to_string()))?;
            tokio::spawn(async move {
                if let Err(err) = conn.await {
                    tracing::error!(error = %err, "HA leader postgres connection dropped");
                }
            });
            c
        };
        Ok(Self {
            client,
            holder_id: holder_id.into(),
            active_epoch: None,
        })
    }

    /// Attempts to acquire `LOCK_KEY_NEXUS_WRITER` and bump `fencing_epoch`.
    /// Returns `Ok(Some(epoch))` if leader, `Ok(None)` if another node holds it.
    pub async fn try_acquire(&mut self) -> Result<Option<i64>, HaError> {
        if let Some(epoch) = self.active_epoch {
            self.heartbeat(epoch).await?;
            return Ok(Some(epoch));
        }
        let row = self
            .client
            .query_one("SELECT pg_try_advisory_lock($1)", &[&LOCK_KEY_NEXUS_WRITER])
            .await
            .map_err(|err| HaError::Backend(err.to_string()))?;
        let acquired: bool = row.get(0);
        if !acquired {
            return Ok(None);
        }
        let epoch_row = self
            .client
            .query_one(
                "INSERT INTO leader_lease (lock_name, holder_id, fencing_epoch, acquired_at, heartbeat_at)
                 VALUES ($1, $2, 1, NOW(), NOW())
                 ON CONFLICT (lock_name) DO UPDATE SET
                     holder_id     = EXCLUDED.holder_id,
                     fencing_epoch = leader_lease.fencing_epoch + 1,
                     acquired_at   = NOW(),
                     heartbeat_at  = NOW()
                 RETURNING fencing_epoch",
                &[&LEADER_LOCK_NAME, &self.holder_id],
            )
            .await
            .map_err(|err| HaError::Backend(err.to_string()))?;
        let epoch: i64 = epoch_row.get(0);
        self.active_epoch = Some(epoch);
        Ok(Some(epoch))
    }

    /// Refreshes the lease heartbeat only while this session owns `epoch`.
    pub async fn heartbeat(&mut self, epoch: i64) -> Result<(), HaError> {
        let updated = self
            .client
            .execute(
                "UPDATE leader_lease SET heartbeat_at = NOW()
                 WHERE lock_name = $1 AND holder_id = $2 AND fencing_epoch = $3",
                &[&LEADER_LOCK_NAME, &self.holder_id, &epoch],
            )
            .await
            .map_err(|err| HaError::Backend(err.to_string()))?;
        if updated != 1 {
            self.active_epoch = None;
            return Err(HaError::Fenced { attempted: epoch });
        }
        Ok(())
    }

    /// Releases the advisory lock cleanly on graceful shutdown.
    pub async fn release(&mut self) -> Result<(), HaError> {
        let _ = self
            .client
            .query_one("SELECT pg_advisory_unlock($1)", &[&LOCK_KEY_NEXUS_WRITER])
            .await
            .map_err(|err| HaError::Backend(err.to_string()))?;
        self.active_epoch = None;
        Ok(())
    }
}

/// Appends one signed receipt strictly fenced by `fencing_epoch`.
///
/// Fails closed with [`HaError::Fenced`] when the database's active
/// `leader_lease.fencing_epoch` no longer matches `fencing_epoch`, preventing
/// stale writers from forking the RFC 9162 hash chain.
pub async fn append_fenced_receipt(
    client: &Client,
    tenant_id: &str,
    seq: i64,
    prev_hash: &str,
    payload_sha256: &str,
    signed_json: &str,
    fencing_epoch: i64,
) -> Result<(), HaError> {
    let rows = client
        .execute(
            FENCED_RECEIPT_INSERT_SQL,
            &[
                &tenant_id,
                &seq,
                &prev_hash,
                &payload_sha256,
                &signed_json,
                &fencing_epoch,
            ],
        )
        .await
        .map_err(|err| HaError::Backend(err.to_string()))?;
    if rows == 0 {
        return Err(HaError::Fenced {
            attempted: fencing_epoch,
        });
    }
    Ok(())
}

/// Spawns the background HA leader-election and heartbeat loop.
///
/// Connects a dedicated [`PostgresLeaderSession`], polls `try_acquire()` every
/// `cfg.heartbeat_secs`, updates `status` (`Active` / `Standby`) so `/readyz`
/// flips immediately on failover or disconnect, and cleanly releases the
/// advisory lock on graceful shutdown.
pub fn spawn_leader_loop(
    cfg: nexus_core::config::HaConfig,
    status: crate::ha::leader::SharedHaStatus,
    mut shutdown: tokio::sync::watch::Receiver<bool>,
) -> tokio::task::JoinHandle<()> {
    let url = cfg.postgres_url.clone().unwrap_or_default();
    let holder_id = cfg.holder_id.clone();
    let interval = std::time::Duration::from_secs(cfg.heartbeat_secs.max(1));

    tokio::spawn(async move {
        let mut session: Option<PostgresLeaderSession> = None;
        let mut ticker = tokio::time::interval(interval);
        loop {
            tokio::select! {
                _ = ticker.tick() => {
                    if *shutdown.borrow() {
                        break;
                    }
                    if session.is_none() {
                        match PostgresLeaderSession::connect(&url, &holder_id).await {
                            Ok(s) => session = Some(s),
                            Err(err) => {
                                tracing::warn!(error = %err, holder_id = %holder_id, "HA leader DB connect failed; staying standby");
                                crate::ha::leader::update_status(&status, crate::ha::HaRole::Standby, 0, Some(err.to_string()));
                                continue;
                            }
                        }
                    }
                    if let Some(s) = session.as_mut() {
                        match s.try_acquire().await {
                            Ok(Some(epoch)) => {
                                crate::ha::leader::update_status(&status, crate::ha::HaRole::Active, epoch, None);
                            }
                            Ok(None) => {
                                crate::ha::leader::update_status(&status, crate::ha::HaRole::Standby, 0, None);
                            }
                            Err(err) => {
                                tracing::warn!(error = %err, holder_id = %holder_id, "HA leader tick failed; demoting to standby");
                                crate::ha::leader::update_status(&status, crate::ha::HaRole::Standby, 0, Some(err.to_string()));
                                session = None;
                            }
                        }
                    }
                }
                res = shutdown.changed() => {
                    if res.is_err() || *shutdown.borrow() {
                        break;
                    }
                }
            }
        }
        if let Some(mut s) = session {
            let _ = s.release().await;
        }
        crate::ha::leader::update_status(&status, crate::ha::HaRole::Standby, 0, None);
    })
}
