//! Shared sync-to-async bridge for PostgreSQL store adapters (`--features postgres`).
//!
//! Uses `tokio::task::block_in_place` on multi-thread runtimes (Axum gateway)
//! and fails fast with an explicit error on `current_thread` runtimes instead
//! of deadlocking.

use std::future::Future;

use deadpool_postgres::{Pool, Transaction};

/// Executes an async PostgreSQL operation from a synchronous store method.
pub fn run_sync<T, F, Fut>(pool: &Pool, op: F) -> Result<T, String>
where
    T: Send + 'static,
    F: FnOnce(Pool) -> Fut + Send + 'static,
    Fut: Future<Output = Result<T, String>> + Send + 'static,
{
    let pool = pool.clone();
    if let Ok(handle) = tokio::runtime::Handle::try_current() {
        match handle.runtime_flavor() {
            tokio::runtime::RuntimeFlavor::MultiThread => {
                tokio::task::block_in_place(|| handle.block_on(op(pool)))
            }
            _ => Err("PostgreSQL sync bridge requires a multi-thread Tokio runtime".to_owned()),
        }
    } else {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|e| format!("tokio runtime init failed: {e}"))?;
        rt.block_on(op(pool))
    }
}

/// Begins a transaction bound to `tenant_id` via `set_config('nexus.tenant_id', $1, true)`
/// so PostgreSQL Row-Level Security policies enforce strict tenant isolation.
pub async fn begin_tenant_tx<'a>(
    client: &'a mut deadpool_postgres::Client,
    tenant_id: &str,
) -> Result<Transaction<'a>, String> {
    let tx = client.transaction().await.map_err(|e| e.to_string())?;
    tx.execute(
        "SELECT set_config('nexus.tenant_id', $1, true)",
        &[&tenant_id],
    )
    .await
    .map_err(|e| e.to_string())?;
    Ok(tx)
}
