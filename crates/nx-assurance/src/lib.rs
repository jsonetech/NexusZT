#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

// The test harness itself requires std; library code never uses it.
#[cfg(test)]
extern crate std;

pub mod anomaly;
pub mod kill;
pub mod measurement;
pub mod posture;
pub mod quorum;
pub mod review;
pub mod spi;
