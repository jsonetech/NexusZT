//! Per-tenant ACP receipt logs, signing keys and payload stores.
//!
//! Isolation is by log **and** key (BLUEPRINT v3.0 §2: "un log y una clave por
//! workspace; el origen del log identifica al tenant"): a receipt carries no
//! tenant field, so the file it lives in is what says whose chain it belongs
//! to. Every tenant's chain is independent - the same session id in two logs
//! names two different chains.
//!
//! # On-disk layout
//!
//! ```text
//! <state_dir>/
//!   acp-receipts.jsonl              legacy/default tenant log (the pre-tenant one)
//!   acp-receipts.jsonl.seals.sqlite3  its serialized-writer ledger (R1a)
//!   acp-signing-key.hex            legacy/default tenant Ed25519 receipt key
//!   acp-data-key.hex               legacy/default tenant payload data key
//!   acp-payloads.sqlite3           legacy/default tenant encrypted payload sidecar
//!   tenants/
//!     <tenant-id>/
//!       acp-receipts.jsonl         that tenant's receipt log
//!       acp-receipts.jsonl.seals.sqlite3
//!       acp-signing-key.hex      that tenant's receipt key
//!       acp-data-key.hex         that tenant's payload data key
//!       acp-payloads.sqlite3     that tenant's encrypted payload sidecar
//! ```
//!
//! **Legacy data is not moved.** The installation-level files written before
//! tenants existed cannot be attributed to a tenant (their receipts carry no
//! tenant), so they are kept exactly where they are and treated as the data of
//! the legacy/default scope - the scope of a caller without a tenant identity
//! (the static operator token) and of the admin read routes. The ACP proxy
//! also keeps writing that log: it is an installation-level process, not a
//! tenant one. A tenant registered before this change starts a new chain with
//! a new key on first use; its earlier receipts, if any, stay in the legacy
//! log with no way to prove which tenant sealed them.
//!
//! `NEXUS_ACP_RECEIPT_LOG`, when set, still overrides only the legacy log path:
//! a tenant log is always `<tenant dir>/acp-receipts.jsonl`, so one global
//! override can never make two tenants share a file.

use std::fmt;
use std::path::{Path, PathBuf};

use nexus_acp::hub;
use nexus_acp_nexus::signing_key;

/// Directory that holds one subdirectory per tenant.
pub const TENANTS_DIR: &str = "tenants";

/// Label of the legacy scope in key-derivation contexts (never a tenant id:
/// tenant ids are generated hex).
pub const LEGACY_SCOPE: &str = "default";

/// File name of a tenant's ACP receipt log.
pub const RECEIPT_LOG_FILE: &str = "acp-receipts.jsonl";

/// File name of a tenant's ChaCha20-Poly1305 payload data key.
pub const PAYLOAD_DATA_KEY_FILE: &str = "acp-data-key.hex";

/// File name of a tenant's encrypted payload sidecar.
pub const PAYLOAD_STORE_FILE: &str = "acp-payloads.sqlite3";

/// Longest accepted tenant id.
const MAX_TENANT_ID_LEN: usize = 128;

/// Why a tenant scope could not be resolved.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TenantScopeError {
    /// The tenant id cannot be used as a path component: it is empty, too
    /// long, or holds something other than ASCII letters, digits, `-` and
    /// `_` (which rules out separators and `..`).
    #[error("unsafe tenant id: {0:?}")]
    UnsafeTenantId(String),
}

/// Where one tenant's receipt log, keys and payload sidecar live.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TenantScope {
    label: String,
    dir: PathBuf,
    log_path: PathBuf,
    legacy: bool,
}

impl TenantScope {
    /// The legacy/default scope of `state_dir`: the pre-tenant installation
    /// files, in place (see the module docs).
    #[must_use]
    pub fn legacy(state_dir: &Path) -> Self {
        Self {
            label: LEGACY_SCOPE.to_owned(),
            dir: state_dir.to_path_buf(),
            log_path: hub::receipt_log_path(state_dir),
            legacy: true,
        }
    }

    /// The scope of `tenant_id` below `state_dir`.
    ///
    /// # Errors
    ///
    /// Returns [`TenantScopeError::UnsafeTenantId`] if the id cannot be a
    /// single path component.
    pub fn for_tenant(state_dir: &Path, tenant_id: &str) -> Result<Self, TenantScopeError> {
        if !is_safe_component(tenant_id) {
            return Err(TenantScopeError::UnsafeTenantId(tenant_id.to_owned()));
        }
        let dir = state_dir.join(TENANTS_DIR).join(tenant_id);
        Ok(Self {
            label: tenant_id.to_owned(),
            log_path: dir.join(RECEIPT_LOG_FILE),
            dir,
            legacy: false,
        })
    }

    /// [`Self::legacy`] when the caller has no tenant identity, else
    /// [`Self::for_tenant`].
    ///
    /// # Errors
    ///
    /// Same as [`Self::for_tenant`].
    pub fn from_optional(
        state_dir: &Path,
        tenant_id: Option<&str>,
    ) -> Result<Self, TenantScopeError> {
        match tenant_id {
            None => Ok(Self::legacy(state_dir)),
            Some(id) => Self::for_tenant(state_dir, id),
        }
    }

    /// Stable label of the scope: the tenant id, or [`LEGACY_SCOPE`]. Used as
    /// authenticated data, so a ciphertext of one tenant does not open as
    /// another's.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Directory holding this scope's keys and payload sidecar.
    #[must_use]
    pub fn directory(&self) -> &Path {
        &self.dir
    }

    /// The receipt log (JSONL).
    #[must_use]
    pub fn log_path(&self) -> &Path {
        &self.log_path
    }

    /// The Ed25519 receipt signing key file.
    #[must_use]
    pub fn signing_key_path(&self) -> PathBuf {
        signing_key::signing_key_path(&self.dir)
    }

    /// The payload data key file.
    #[must_use]
    pub fn payload_data_key_path(&self) -> PathBuf {
        self.dir.join(PAYLOAD_DATA_KEY_FILE)
    }

    /// The encrypted payload sidecar (SQLite).
    #[must_use]
    pub fn payload_store_path(&self) -> PathBuf {
        self.dir.join(PAYLOAD_STORE_FILE)
    }

    /// Whether this is the installation-level legacy scope.
    #[must_use]
    pub fn is_legacy(&self) -> bool {
        self.legacy
    }
}

impl fmt::Display for TenantScope {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "tenant {}", self.label)
    }
}

/// Whether `id` is safe as one path component: 1..=[`MAX_TENANT_ID_LEN`]
/// ASCII letters, digits, `-` or `_`. No separators, no `.`, so `.` and `..`
/// are impossible.
pub(crate) fn is_safe_component(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MAX_TENANT_ID_LEN
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> PathBuf {
        PathBuf::from("/srv/nexus-zt")
    }

    #[test]
    fn the_legacy_scope_is_the_installation_level_layout_in_place() {
        let scope = TenantScope::legacy(&state());
        assert!(scope.is_legacy());
        assert_eq!(scope.label(), LEGACY_SCOPE);
        assert_eq!(scope.directory(), state());
        assert_eq!(scope.log_path(), hub::receipt_log_path(&state()));
        assert_eq!(
            scope.signing_key_path(),
            state().join(signing_key::SIGNING_KEY_FILE),
            "the pre-tenant signing key stays where it was"
        );
        assert_eq!(scope.payload_store_path(), state().join(PAYLOAD_STORE_FILE));
    }

    #[test]
    fn a_tenant_scope_lives_under_its_own_directory() {
        let scope = TenantScope::for_tenant(&state(), "9f2c").expect("safe id");
        assert!(!scope.is_legacy());
        assert_eq!(scope.label(), "9f2c");
        assert_eq!(scope.directory(), state().join(TENANTS_DIR).join("9f2c"));
        assert_eq!(
            scope.log_path(),
            state()
                .join(TENANTS_DIR)
                .join("9f2c")
                .join(RECEIPT_LOG_FILE)
        );
        assert_eq!(
            scope.signing_key_path(),
            scope.directory().join(signing_key::SIGNING_KEY_FILE)
        );
    }

    #[test]
    fn two_tenants_never_share_a_log_or_a_key() {
        let a = TenantScope::for_tenant(&state(), "alpha").expect("safe");
        let b = TenantScope::for_tenant(&state(), "bravo").expect("safe");
        assert_ne!(a.log_path(), b.log_path());
        assert_ne!(a.signing_key_path(), b.signing_key_path());
        assert_ne!(a.payload_store_path(), b.payload_store_path());
        assert_ne!(a.log_path(), TenantScope::legacy(&state()).log_path());
    }

    #[test]
    fn an_unsafe_tenant_id_is_refused_before_it_becomes_a_path() {
        for id in [
            "",
            ".",
            "..",
            "../escape",
            "a/b",
            "a\\b",
            "C:",
            "with space",
            "nul\0byte",
            "üñí",
        ] {
            assert!(
                matches!(
                    TenantScope::for_tenant(&state(), id),
                    Err(TenantScopeError::UnsafeTenantId(_))
                ),
                "{id:?} must be refused"
            );
        }
        assert!(TenantScope::for_tenant(&state(), &"x".repeat(MAX_TENANT_ID_LEN + 1)).is_err());
    }

    #[test]
    fn no_tenant_identity_resolves_to_the_legacy_scope() {
        assert_eq!(
            TenantScope::from_optional(&state(), None).expect("legacy"),
            TenantScope::legacy(&state())
        );
        assert_eq!(
            TenantScope::from_optional(&state(), Some("acme")).expect("tenant"),
            TenantScope::for_tenant(&state(), "acme").expect("tenant")
        );
    }

    #[test]
    fn the_global_log_override_never_reaches_a_tenant_log() {
        // `hub::receipt_log_path` reads the environment; a tenant path is built
        // from the tenant directory alone, so even with the override set the
        // two tenants keep their own files. Only the legacy scope follows it.
        let tenant = TenantScope::for_tenant(&state(), "alpha").expect("safe");
        assert_eq!(
            tenant.log_path(),
            state()
                .join(TENANTS_DIR)
                .join("alpha")
                .join(RECEIPT_LOG_FILE)
        );
    }
}
