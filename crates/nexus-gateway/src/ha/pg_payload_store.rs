//! PostgreSQL + RLS implementation of [`crate::payload_store::PayloadStore`]
//! (`--features postgres`).
//!
//! Preserves exact ChaCha20-Poly1305 encryption semantics (per-tenant DEK,
//! AAD bound to tenant label + `receipt_id` / `commitment_hex`, plaintext buffer
//! zeroization) while binding every transaction with
//! `set_config('nexus.tenant_id', $1, true)` so PostgreSQL RLS policies enforce
//! strict cross-tenant isolation.

use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use deadpool_postgres::Pool;
use nexus_acp::salted_commitment::SaltedCommitment;
use nexus_auth::{AuthError, SessionCipher};

use crate::ha::pg_sync::{begin_tenant_tx, run_sync};
use crate::payload_store::{
    load_or_create_data_key, PayloadError, RetainedPayload, SaltedCommitmentRecord,
};
use crate::tenant_scope::TenantScope;

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64
}

fn backend_err(msg: String) -> PayloadError {
    PayloadError::Io(std::io::Error::other(msg))
}

/// Tenant-scoped PostgreSQL payload and salted-commitment sidecar.
pub struct PostgresPayloadStore {
    pool: Pool,
    tenant_id: String,
    cipher: SessionCipher,
    dek_id: String,
}

impl PostgresPayloadStore {
    /// Opens a PostgreSQL-backed sidecar bound to `scope`, loading (or
    /// creating on first use) the tenant's ChaCha20-Poly1305 data key.
    pub fn open(pool: Pool, scope: &TenantScope) -> Result<Self, PayloadError> {
        fs::create_dir_all(scope.directory())?;
        let (cipher, dek_id) = load_or_create_data_key(scope.directory())?;
        Ok(Self {
            pool,
            tenant_id: scope.label().to_owned(),
            cipher,
            dek_id,
        })
    }

    /// Creates a store handle using an explicit `tenant_id`, `cipher`, and `dek_id`.
    #[must_use]
    pub fn with_cipher(
        pool: Pool,
        tenant_id: impl Into<String>,
        cipher: SessionCipher,
        dek_id: impl Into<String>,
    ) -> Self {
        Self {
            pool,
            tenant_id: tenant_id.into(),
            cipher,
            dek_id: dek_id.into(),
        }
    }

    /// Identifier of the data key sealing rows written by this store.
    #[must_use]
    pub fn dek_id(&self) -> &str {
        &self.dek_id
    }

    /// Seals `canonical` (with `salt`) under the tenant DEK and inserts it
    /// into `payloads` (leaving any existing row intact).
    pub fn store(
        &self,
        receipt_id: &str,
        salt: &str,
        canonical: &[u8],
    ) -> Result<(), PayloadError> {
        let mut plaintext = Vec::with_capacity(salt.len() + 1 + canonical.len());
        plaintext.extend_from_slice(salt.as_bytes());
        plaintext.push(b'\n');
        plaintext.extend_from_slice(canonical);
        let ciphertext = self
            .cipher
            .encrypt(&plaintext, &[&self.tenant_id, receipt_id]);
        plaintext.fill(0);
        let ciphertext = ciphertext?;

        let tenant = self.tenant_id.clone();
        let rid = receipt_id.to_owned();
        let dek_id = self.dek_id.clone();
        let ts = now_ms();
        run_sync(&self.pool, move |pool| async move {
            let mut client = pool.get().await.map_err(|e| e.to_string())?;
            let tx = begin_tenant_tx(&mut client, &tenant).await?;
            tx.execute(
                "INSERT INTO payloads (tenant_id, receipt_id, ciphertext_text, dek_id, created_at_ms)
                 VALUES ($1, $2, $3, $4, $5)
                 ON CONFLICT (tenant_id, receipt_id) DO NOTHING",
                &[&tenant, &rid, &ciphertext, &dek_id, &ts],
            )
            .await
            .map_err(|e| e.to_string())?;
            tx.commit().await.map_err(|e| e.to_string())?;
            Ok(())
        })
        .map_err(backend_err)
    }

    /// Opens the retained payload of `receipt_id`, or `None` if absent/erased.
    pub fn read(&self, receipt_id: &str) -> Result<Option<RetainedPayload>, PayloadError> {
        let tenant = self.tenant_id.clone();
        let rid = receipt_id.to_owned();
        let ciphertext: Option<String> = run_sync(&self.pool, move |pool| async move {
            let mut client = pool.get().await.map_err(|e| e.to_string())?;
            let tx = begin_tenant_tx(&mut client, &tenant).await?;
            let row = tx
                .query_opt(
                    "SELECT ciphertext_text FROM payloads WHERE receipt_id = $1",
                    &[&rid],
                )
                .await
                .map_err(|e| e.to_string())?;
            Ok(row.and_then(|r| r.get::<_, Option<String>>(0)))
        })
        .map_err(backend_err)?;

        let Some(ciphertext) = ciphertext else {
            return Ok(None);
        };
        let mut plaintext = self
            .cipher
            .decrypt(&ciphertext, &[&self.tenant_id, receipt_id])?;
        let Some(split) = plaintext.iter().position(|b| *b == b'\n') else {
            plaintext.fill(0);
            return Err(PayloadError::Crypto(AuthError::Decryption(
                "the retained payload has no salt separator".to_owned(),
            )));
        };
        let canonical = plaintext[split + 1..].to_vec();
        let salt = String::from_utf8_lossy(&plaintext[..split]).into_owned();
        plaintext.fill(0);
        Ok(Some(RetainedPayload { salt, canonical }))
    }

    /// Erases the retained payload row for `receipt_id`. Returns whether a row existed.
    pub fn erase(&self, receipt_id: &str) -> Result<bool, PayloadError> {
        let tenant = self.tenant_id.clone();
        let rid = receipt_id.to_owned();
        let count = run_sync(&self.pool, move |pool| async move {
            let mut client = pool.get().await.map_err(|e| e.to_string())?;
            let tx = begin_tenant_tx(&mut client, &tenant).await?;
            let deleted = tx
                .execute("DELETE FROM payloads WHERE receipt_id = $1", &[&rid])
                .await
                .map_err(|e| e.to_string())?;
            tx.commit().await.map_err(|e| e.to_string())?;
            Ok(deleted)
        })
        .map_err(backend_err)?;
        Ok(count > 0)
    }

    /// Persists a salted evidence commitment with its salt encrypted under the tenant DEK.
    pub fn store_salted_commitment(
        &self,
        commitment: &SaltedCommitment,
        receipt_id: Option<&str>,
    ) -> Result<(), PayloadError> {
        let commitment_hex = nexus_acp::encode_hex(&commitment.commitment);
        let salt_hex_plain = nexus_acp::encode_hex(&commitment.salt);
        let encrypted_salt = self.cipher.encrypt(
            salt_hex_plain.as_bytes(),
            &[&self.tenant_id, "salted_commitment", &commitment_hex],
        )?;
        let tenant = self.tenant_id.clone();
        let rid = receipt_id.map(str::to_owned);
        let ts = now_ms();
        run_sync(&self.pool, move |pool| async move {
            let mut client = pool.get().await.map_err(|e| e.to_string())?;
            let tx = begin_tenant_tx(&mut client, &tenant).await?;
            tx.execute(
                "INSERT INTO salted_commitments
                 (tenant_id, commitment_hex, salt_ciphertext, receipt_id, created_at_ms)
                 VALUES ($1, $2, $3, $4, $5)
                 ON CONFLICT (tenant_id, commitment_hex) DO NOTHING",
                &[&tenant, &commitment_hex, &encrypted_salt, &rid, &ts],
            )
            .await
            .map_err(|e| e.to_string())?;
            tx.commit().await.map_err(|e| e.to_string())?;
            Ok(())
        })
        .map_err(backend_err)
    }

    /// Lists persisted salted commitments newest-first, optionally filtered by `receipt_id`.
    pub fn list_salted_commitments(
        &self,
        receipt_id: Option<&str>,
        limit: usize,
    ) -> Result<Vec<SaltedCommitmentRecord>, PayloadError> {
        let tenant = self.tenant_id.clone();
        let rid = receipt_id.map(str::to_owned);
        let clamped = limit.clamp(1, 200) as i64;
        let mut records: Vec<SaltedCommitmentRecord> =
            run_sync(&self.pool, move |pool| async move {
                let mut client = pool.get().await.map_err(|e| e.to_string())?;
                let tx = begin_tenant_tx(&mut client, &tenant).await?;
                let rows = match rid {
                    Some(ref r) => tx
                        .query(
                            "SELECT id, salt_ciphertext, commitment_hex, receipt_id, created_at_ms
                         FROM salted_commitments
                         WHERE receipt_id = $1
                         ORDER BY id DESC LIMIT $2",
                            &[r, &clamped],
                        )
                        .await
                        .map_err(|e| e.to_string())?,
                    None => tx
                        .query(
                            "SELECT id, salt_ciphertext, commitment_hex, receipt_id, created_at_ms
                         FROM salted_commitments
                         ORDER BY id DESC LIMIT $1",
                            &[&clamped],
                        )
                        .await
                        .map_err(|e| e.to_string())?,
                };
                Ok(rows
                    .into_iter()
                    .map(|r| SaltedCommitmentRecord {
                        id: r.get::<_, Option<i64>>(0).unwrap_or(0),
                        salt_hex: r.get::<_, Option<String>>(1).unwrap_or_default(),
                        commitment_hex: r.get(2),
                        receipt_id: r.get(3),
                        created_at_ms: r.get::<_, Option<i64>>(4).unwrap_or(0),
                    })
                    .collect())
            })
            .map_err(backend_err)?;

        for record in &mut records {
            let bytes = self.cipher.decrypt(
                &record.salt_hex,
                &[&self.tenant_id, "salted_commitment", &record.commitment_hex],
            )?;
            record.salt_hex = String::from_utf8(bytes.to_vec()).map_err(|_| {
                PayloadError::Crypto(AuthError::Decryption(
                    "decrypted salted commitment salt is not UTF-8".to_owned(),
                ))
            })?;
        }
        Ok(records)
    }
}
