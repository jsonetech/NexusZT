#![forbid(unsafe_code)]

use crate::spi::Measurement;
use sha2::{Digest, Sha256};

pub fn measure_bytes(bytes: &[u8]) -> Measurement {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let out = hasher.finalize();
    let mut digest = [0u8; 32];
    digest.copy_from_slice(&out);
    Measurement { digest }
}

pub fn verify_measurement(actual: &Measurement, expected: &[u8; 32]) -> bool {
    &actual.digest == expected
}
