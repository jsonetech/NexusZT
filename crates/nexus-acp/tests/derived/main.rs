//! Derived property tests: invariants of the Merkle log, canonical JSON and
//! the safe path resolver. Cargo discovers this directory as target `derived`.
mod canonical;
mod merkle;
#[cfg(unix)]
mod resolver;
mod torn;
