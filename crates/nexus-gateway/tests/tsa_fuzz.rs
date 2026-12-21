//! Property tests for the TSA and OCSP parsers: arbitrary bytes never panic.
//!
//! These parsers consume DER from the network, and the unit tests all use
//! well-formed OpenSSL fixtures. Here the input is arbitrary bytes, so a
//! panic, an index error or an overflow in `tst.rs`, `ocsp.rs` or `verify.rs`
//! surfaces without a hand-written case.

use std::time::Duration;

use der::Decode;
use nexus_gateway::tsa::ocsp::check_ocsp_response;
use nexus_gateway::tsa::tst::parse_timestamp_response;
use proptest::prelude::*;
use x509_cert::Certificate;

fn fixture(name: &str) -> Vec<u8> {
    let path = format!("{}/tests/fixtures/ocsp/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(path).expect("read fixture")
}

fn ca() -> Certificate {
    Certificate::from_der(&fixture("ca.der")).expect("parse ca")
}

fn signer() -> Certificate {
    Certificate::from_der(&fixture("signer.der")).expect("parse signer")
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// Arbitrary bytes either parse or return an error - never a panic.
    #[test]
    fn parse_timestamp_response_never_panics(bytes in prop::collection::vec(any::<u8>(), 0..512)) {
        let _ = parse_timestamp_response(&bytes);
    }

    /// Arbitrary OCSP response bytes against real certificates - never a panic.
    #[test]
    fn check_ocsp_response_never_panics(bytes in prop::collection::vec(any::<u8>(), 0..512)) {
        let _ = check_ocsp_response(&bytes, &signer(), &ca(), Duration::from_secs(1_767_225_600));
    }
}
