//! Fuzz the OCSP response checker with a fixed issuer and signer.
#![no_main]

use std::time::Duration;

use der::Decode;
use libfuzzer_sys::fuzz_target;
use x509_cert::Certificate;

fuzz_target!(|data: &[u8]| {
    let Ok(ca) = Certificate::from_der(include_bytes!(
        "../../crates/nexus-gateway/tests/fixtures/ocsp/ca.der"
    )) else {
        return;
    };
    let Ok(signer) = Certificate::from_der(include_bytes!(
        "../../crates/nexus-gateway/tests/fixtures/ocsp/signer.der"
    )) else {
        return;
    };
    let _ = nexus_gateway::tsa::ocsp::check_ocsp_response(data, &signer, &ca, Duration::ZERO);
});
