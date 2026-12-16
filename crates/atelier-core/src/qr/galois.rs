//! GF(256) arithmetic and Reed-Solomon error correction for QR codes.
//!
//! Ports `rsComputeEc` from `growth-service.ts`. The field uses the QR
//! primitive polynomial 0x11D, so the tables match the oracle byte-for-byte.

use std::sync::OnceLock;

/// Primitive polynomial of GF(256) used by QR codes: x^8 + x^4 + x^3 + x^2 + 1.
pub const PRIMITIVE_POLYNOMIAL: u16 = 0x11D;

/// Exponent and logarithm tables of GF(256).
///
/// `exp` holds 512 entries so a product can index `log(a) + log(b)` (at most
/// 508) without a modulo, exactly like the oracle table. `log[0]` stays `0`;
/// multiplication guards zero separately.
#[derive(Debug, Clone)]
pub struct Gf256 {
    exp: [u8; 512],
    log: [u8; 256],
}

impl Default for Gf256 {
    fn default() -> Self {
        Self::new()
    }
}

impl Gf256 {
    /// Builds the exponent and logarithm tables from the primitive polynomial.
    pub fn new() -> Self {
        let mut exp = [0u8; 512];
        let mut log = [0u8; 256];
        let mut x: u16 = 1;
        for (i, slot) in exp.iter_mut().enumerate().take(255) {
            *slot = x as u8;
            log[x as usize] = i as u8;
            x <<= 1;
            if x & 0x100 != 0 {
                x ^= PRIMITIVE_POLYNOMIAL;
            }
        }
        for i in 255..512 {
            exp[i] = exp[i - 255];
        }
        Self { exp, log }
    }

    /// Returns α^`power`.
    ///
    /// The table repeats every 255 entries, so the modulo returns the same
    /// value the oracle reads for every index it can produce.
    pub fn exp(&self, power: usize) -> u8 {
        self.exp[power % 255]
    }

    /// Returns the discrete logarithm of `value`, or `0` for zero.
    pub fn log(&self, value: u8) -> u8 {
        self.log[value as usize]
    }

    /// Multiplies two field elements; zero is absorbing.
    pub fn mul(&self, a: u8, b: u8) -> u8 {
        if a == 0 || b == 0 {
            return 0;
        }
        self.exp(self.log(a) as usize + self.log(b) as usize)
    }

    /// Builds the generator polynomial with roots α^0 .. α^(ec_len-1).
    ///
    /// The result has `ec_len + 1` coefficients, highest degree first, with a
    /// leading coefficient of 1.
    pub fn generator(&self, ec_len: usize) -> Vec<u8> {
        let mut generator = vec![1u8];
        for i in 0..ec_len {
            let mut next = vec![0u8; generator.len() + 1];
            let factor = self.exp(i);
            for (j, &coefficient) in generator.iter().enumerate() {
                next[j] ^= coefficient;
                next[j + 1] ^= self.mul(coefficient, factor);
            }
            generator = next;
        }
        generator
    }
}

/// Shared field tables, built once per process.
fn field() -> &'static Gf256 {
    static FIELD: OnceLock<Gf256> = OnceLock::new();
    FIELD.get_or_init(Gf256::new)
}

/// Returns the generator polynomial for `ec_len` error-correction codewords.
pub fn rs_generator(ec_len: usize) -> Vec<u8> {
    field().generator(ec_len)
}

/// Multiplies two GF(256) elements using the shared tables.
pub fn gf_mul(a: u8, b: u8) -> u8 {
    field().mul(a, b)
}

/// Computes `ec_len` Reed-Solomon error-correction codewords for `data`.
///
/// This is the remainder of `data(x) * x^ec_len` divided by the generator
/// polynomial, exactly as the oracle computes it.
pub fn rs_compute_ec(data: &[u8], ec_len: usize) -> Vec<u8> {
    let gf = field();
    let generator = gf.generator(ec_len);

    let mut remainder = vec![0u8; data.len() + ec_len];
    remainder[..data.len()].copy_from_slice(data);
    for i in 0..data.len() {
        let coefficient = remainder[i];
        if coefficient != 0 {
            for (j, &term) in generator.iter().enumerate() {
                remainder[i + j] ^= gf.mul(term, coefficient);
            }
        }
    }
    remainder[data.len()..].to_vec()
}
