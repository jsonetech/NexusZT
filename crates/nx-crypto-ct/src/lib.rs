#![no_std]
#![forbid(unsafe_code)]

use zeroize::Zeroize;

/// Constant-time byte slice equality.
///
/// Best-effort constant time: every byte is always compared and the
/// accumulator passes through [`core::hint::black_box`], so the optimizer
/// cannot replace the loop with a short-circuiting (early-exit) comparison or
/// prove it away. No barrier can prove the absence of every compiler
/// transformation; use a vetted primitive such as `subtle` when a formal
/// guarantee, rather than a best-effort one, is required.
pub fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut acc = 0u8;
    for i in 0..a.len() {
        acc |= a[i] ^ b[i];
    }
    core::hint::black_box(acc) == 0
}

/// Stack-allocated 32-byte secret key material, zeroized on drop.
pub struct SecretKeyBytes([u8; 32]);

impl SecretKeyBytes {
    pub fn from_array(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

impl Drop for SecretKeyBytes {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

#[cfg(any(test, feature = "kat"))]
pub mod kat {
    /// RFC 8032 §7.1 vector 1 seed. Public test vector, never used in production signing.
    pub const RFC8032_V1_SEED: [u8; 32] = [
        0x9d, 0x61, 0xb1, 0x9d, 0xef, 0xfd, 0x5a, 0x60, 0xba, 0x84, 0x4a, 0xf4, 0x92, 0xec, 0x2c,
        0xc4, 0x44, 0x49, 0xc5, 0x69, 0x7b, 0x32, 0x69, 0x19, 0x70, 0x3b, 0xac, 0x03, 0x1c, 0xae,
        0x7f, 0x60,
    ];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ct_eq_works() {
        assert!(ct_eq(b"hello", b"hello"));
        assert!(!ct_eq(b"hello", b"world"));
        assert!(!ct_eq(b"hello", b"hell"));
        // A mismatch at the first and at the last byte must both be detected.
        assert!(!ct_eq(&[1, 2, 3, 4], &[9, 2, 3, 4]));
        assert!(!ct_eq(&[1, 2, 3, 4], &[1, 2, 3, 9]));
        assert!(ct_eq(&[], &[]));
    }
}
