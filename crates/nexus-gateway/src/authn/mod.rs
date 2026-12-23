//! Multi-tenant authentication storage.
//!
//! Tenants, users, sessions and login-attempt counters live in a single
//! SQLite database (`tenants.sqlite3` by default, in the ACP state
//! directory). The schema is migrated forward with `PRAGMA user_version`.

pub mod api_keys;
pub mod context;
pub mod invitations;
pub mod migrations;
pub mod passwords;
pub mod roles;
pub mod sessions;
pub mod slug;
pub mod store;
