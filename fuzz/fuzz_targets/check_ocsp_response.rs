#![no_main]

use std::sync::OnceLock;
use std::time::Duration;

use der::Decode;
use libfuzzer_sys::fuzz_target;
use nexus_gateway::tsa::ocsp::check_ocsp_response;
use x509_cert::Certificate;

const CA: &[u8] = include_bytes!("../../crates/nexus-gateway/tests/fixtures/ocsp/ca.der");
const SIGNER: &[u8] = include_bytes!("../../crates/nexus-gateway/tests/fixtures/ocsp/signer.der");

fn certs() -> &'static (Certificate, Certificate) {
    static CERTS: OnceLock<(Certificate, Certificate)> = OnceLock::new();
    CERTS.get_or_init(|| {
        (
            Certificate::from_der(CA).expect("the ca fixture parses"),
            Certificate::from_der(SIGNER).expect("the signer fixture parses"),
        )
    })
}

fuzz_target!(|data: &[u8]| {
    let (ca, signer) = certs();
    let _ = check_ocsp_response(data, signer, ca, Duration::from_secs(1_767_225_600));
});
