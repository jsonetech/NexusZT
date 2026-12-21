//! Fuzz the RFC 3161 response parser: network bytes must never panic it.
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let _ = nexus_gateway::tsa::tst::parse_timestamp_response(data);
});
