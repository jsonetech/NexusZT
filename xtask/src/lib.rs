//! NEXUS-ZT workspace tasks (xtask).
//!
//! Provides architecture purity assertions (`arch`), the real Rust TCK
//! runner (`tck`), and Clx-powered progress reporting (`progress`).

pub mod arch;
pub mod progress;
pub mod tck;
