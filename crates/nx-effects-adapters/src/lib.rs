//! nx-effects-adapters — capa anti-corrupción entre A0 (nx-effects) y el producto.
//! Regla: los adaptadores NO reimplementan cripto ni Merkle; delegan y hacen
//! cumplir invariantes POR ENCIMA del upstream (defensa en profundidad).
#![forbid(unsafe_code)]
#![deny(missing_debug_implementations)]

pub mod acp;
pub mod assurance;
pub mod bridge;
pub mod signer;

#[cfg(feature = "real-wiring")]
pub mod wiring;