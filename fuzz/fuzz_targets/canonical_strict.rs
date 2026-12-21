//! Fuzz the canonical serializer: any parseable JSON must return Ok or Err, never panic.
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(value) = serde_json::from_slice::<serde_json::Value>(data) {
        let _ = nexus_acp::receipt::canonical_strict(&value);
    }
});
