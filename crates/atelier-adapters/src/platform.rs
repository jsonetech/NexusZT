//! Pure helpers shared by the platform adapters.
//!
//! This module names no browser or database type, so it compiles for every
//! target and is unit-tested natively.

use atelier_core::ports::StorageError;

/// Validates a key before it reaches a platform key-value store.
///
/// Every backing store (`localStorage`, Tauri's store, SQLite-backed shims)
/// accepts arbitrary strings, so the port contract rejects the two shapes that
/// are never intentional: an empty key, which silently collapses distinct
/// state into one slot, and control characters, which break log lines and
/// JSON round-trips.
pub fn validate_storage_key(key: &str) -> Result<(), StorageError> {
    if key.is_empty() {
        return Err(StorageError::OperationFailed(
            "storage key is empty".to_string(),
        ));
    }
    if key.chars().any(char::is_control) {
        return Err(StorageError::OperationFailed(
            "storage key contains control characters".to_string(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_the_browser_storage_keys() {
        // Keys used by the Atelier web client (studio-state.ts,
        // freelancer-service.ts) must keep working.
        for key in [
            "atelier_digital_projects_v1",
            "atelier_digital_fav_products_v1",
            "atelier_digital_fav_styles_v1",
            "atelier_digital_brand_dna_v1",
            "kitkraft_crm_clients_v1",
            "kitkraft_kanban_tasks_v1",
            "kitkraft_habits_v1",
            "kitkraft_calendar_v1",
        ] {
            assert!(validate_storage_key(key).is_ok(), "{key}");
        }
    }

    #[test]
    fn rejects_empty_and_control_character_keys() {
        assert!(matches!(
            validate_storage_key(""),
            Err(StorageError::OperationFailed(_))
        ));
        assert!(matches!(
            validate_storage_key("line\nbreak"),
            Err(StorageError::OperationFailed(_))
        ));
        assert!(matches!(
            validate_storage_key("nul\0byte"),
            Err(StorageError::OperationFailed(_))
        ));
    }
}
