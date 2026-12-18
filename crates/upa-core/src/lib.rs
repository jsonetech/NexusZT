//! Pure UPA-2027 domain model.
//!
//! Boundary: this crate owns the UPA vocabulary and rules only. It defines the
//! phase model (`P00`..`P15`), artifacts (`ART-01`..`ART-28`), quality gates
//! (`QG-00`..`QG-15`), roles (`RA`, `RS`, `RC`, `RG`), operating modes,
//! `PROJECT_STATE`, and the gate-evaluation types. It performs no I/O, reads no
//! clock or environment, depends on no platform crate, and must stay usable
//! from every host (server, WASM, desktop shell, tests).
//!
//! Unit U3-1 implements the `P00` constitution core: the machine-readable
//! formats (`activation`, `baseline-registry`, `evidence`, `project-state`),
//! authority precedence, the temporal anchor, mode validation, feature
//! fallback rules, runtime/target validation and the `QG-00` gate.

#![forbid(unsafe_code)]

pub mod activation;
pub mod authority;
pub mod baseline;
pub mod constitution;
pub mod date;
pub mod evidence;
pub mod gate;
pub mod phase;
pub mod project_state;
pub mod violation;

pub use activation::*;
pub use authority::*;
pub use baseline::*;
pub use constitution::*;
pub use date::*;
pub use evidence::*;
pub use gate::*;
pub use phase::*;
pub use project_state::*;
pub use violation::*;
