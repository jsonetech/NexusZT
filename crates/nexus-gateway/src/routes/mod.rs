//! HTTP route handlers.

#[cfg(feature = "a2a")]
pub mod a2a;
pub mod acp_hub;
pub mod admin;
pub mod admin_authn;
pub mod ai_guard;
pub mod anchor;
pub mod api_keys;
pub mod artex;
pub mod authn;
pub mod chat;
pub mod evidence;
pub mod health;
pub mod invitations;
pub mod landmarks;
pub mod mcp;
pub mod metrics;
pub mod models;
pub mod profile;
pub mod ready;
pub mod receipts;
pub mod records;
pub mod salted;
pub mod ui;
pub mod ui_layout;
pub mod verify;
