//! Pure UPA-2027 domain model.
//!
//! Boundary: this crate owns the UPA vocabulary and rules only. It defines the
//! phase model (`P00`..`P15`), artifacts (`ART-01`..`ART-28`), quality gates
//! (`QG-00`..`QG-15`), roles (`RA`, `RS`, `RC`, `RG`), operating modes,
//! `PROJECT_STATE`, and the gate-evaluation types. It performs no I/O, reads no
//! clock or environment, depends on no platform crate, and must stay usable
//! from every host (server, WASM, desktop shell, tests).

#![forbid(unsafe_code)]
