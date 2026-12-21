//! Stable error codes of the C ABI.
//!
//! This table is the contract a Swift or Kotlin consumer compiles against:
//! a code is never renumbered or reused once shipped. Unknown codes are
//! rejections on the consumer side, exactly like [`nexus_acp::verify_policy::AlgorithmId`].

/// The operation succeeded.
pub const OK: i32 = 0;
/// The receipt or checkpoint failed cryptographic or structural verification.
pub const ERR_VERIFICATION: i32 = -1;
/// The receipt chain is broken (sequence gap, wrong predecessor or fork).
pub const ERR_CHAIN: i32 = -2;
/// A Merkle inclusion or consistency proof did not verify.
pub const ERR_PROOF: i32 = -3;
/// The checkpoint names a signature algorithm this build does not know.
pub const ERR_UNKNOWN_ALG: i32 = -4;
/// The verify policy rejected the checkpoint (untrusted or too few signatures).
pub const ERR_POLICY: i32 = -5;
/// The input was malformed (invalid JSON, DER, hex, length or a null pointer
/// where one was required).
pub const ERR_MALFORMED: i32 = -6;
/// A required pointer was null.
pub const ERR_NULL_PTR: i32 = -7;
/// An internal failure (I/O) that the caller cannot fix.
pub const ERR_INTERNAL: i32 = -8;

/// Every code this version can return, for exhaustive consumer switches.
pub const ALL: [i32; 9] = [
    OK,
    ERR_VERIFICATION,
    ERR_CHAIN,
    ERR_PROOF,
    ERR_UNKNOWN_ALG,
    ERR_POLICY,
    ERR_MALFORMED,
    ERR_NULL_PTR,
    ERR_INTERNAL,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_are_unique_and_pinned_for_a_stable_contract() {
        let unique: std::collections::BTreeSet<i32> = ALL.into_iter().collect();
        assert_eq!(unique.len(), ALL.len(), "codes never repeat");
        assert_eq!(
            ALL,
            [0, -1, -2, -3, -4, -5, -6, -7, -8],
            "codes never renumber: a shipped consumer compiled against them"
        );
    }
}
