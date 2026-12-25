//! RFC 3161 Time-Stamp Protocol support.
//!
//! `tst` parses a DER `TimeStampResp` into the facts the anchor contract
//! needs: the PKI status, the `TSTInfo` (policy, `messageImprint`, `genTime`,
//! nonce) and the certificates the token carries. Verifying the CMS
//! signature and the X.509 chain needs RSA/ECDSA verification support and is
//! added separately.

pub mod ocsp;
pub mod provider;
pub mod transport;
pub mod tst;
pub mod verify;
