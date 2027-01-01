// SPDX-License-Identifier: Apache-2.0
//! Clean-room ScopeSentry-inspired orchestration layer (`#![forbid(unsafe_code)]`).
//!
//! Keeps external scanners (`nuclei`, `subfinder`, `httpx`, `fingerprintx`) as
//! **optional, explicitly allowlisted CLI adapters** — zero vendored Go forks
//! and zero shell interpolation.

#![forbid(unsafe_code)]

pub mod adapter;
pub mod scheduler;
pub mod target;

use thiserror::Error;

pub use adapter::{AdapterCommand, CliAdapterPolicy, ExternalScanner};
pub use scheduler::{ScanScheduler, ScanStatus, ScanTask};
pub use target::{AssetRecord, ScanStage, TargetScope};

/// Errors produced by scope validation, scheduling, or adapter preparation.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ScopeScanError {
    #[error("target out of scope or invalid: {0}")]
    InvalidTarget(String),
    #[error("queue capacity reached ({0})")]
    QueueFull(usize),
    #[error("external scanner adapter disabled by policy: {0}")]
    AdapterDisabled(String),
    #[error("unsafe CLI argument rejected: {0}")]
    UnsafeArgument(String),
}
