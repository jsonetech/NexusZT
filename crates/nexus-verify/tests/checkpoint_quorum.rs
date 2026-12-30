//! F5/D2 offline witness quorum evidence on a real conformance bundle: no
//! network, no witness call, no operator state; split view and legacy notes
//! fail closed for the WITNESSED level.
//!
//! The D2 note uses an opaque origin (`nexus-zt.log/<hex>`), an em-dash
//! signature prefix, a blank separator and a key id embedded in every line.
//! The pre-D2 legacy reader is still exercised here, but a legacy note is
//! reported as not WITNESSED.

use ed25519_dalek::{Signer as _, SigningKey};

use nexus_verify::checkpoint_note::{
    cosignature_message, key_id, opaque_log_id, MlDsa44Verifier, SignatureType,
};
use nexus_verify::{
    verify_bundle_with_quorum, verify_cosignatures, verify_note_quorum,
    verify_note_quorum_with_mldsa, Bundle, CosignatureEvidence, MlDsa44Cosignature, NoteBody,
    QuorumFailure, WitnessDirectory, WitnessKey, DEFAULT_QUORUM, LOG_ORIGIN_PREFIX,
};

fn corpus() -> serde_json::Value {
    let text = std::fs::read_to_string("tests/vectors/conformance.json").expect("corpus");
    serde_json::from_str(&text).expect("corpus JSON")
}

fn valid_basic_bundle() -> Bundle {
    let corpus = corpus();
    let vector = corpus["vectors"]
        .as_array()
        .expect("vectors")
        .iter()
        .find(|entry| entry["name"] == "valid_basic")
        .expect("valid_basic");
    serde_json::from_value(vector["bundle"].clone()).expect("bundle")
}

fn witness_set() -> (WitnessDirectory, Vec<SigningKey>) {
    let keys: Vec<SigningKey> = (1..=3u8)
        .map(|byte| SigningKey::from_bytes(&[byte; 32]))
        .collect();
    let witnesses = keys
        .iter()
        .enumerate()
        .map(|(index, key)| {
            WitnessKey::new(
                format!("witness-{}", index + 1),
                format!("operator-{}", index + 1),
                key.verifying_key().to_bytes(),
            )
        })
        .collect();
    (WitnessDirectory { witnesses }, keys)
}

fn cosign(
    key: &SigningKey,
    witness_id: &str,
    body: &NoteBody,
    timestamp: u64,
) -> CosignatureEvidence {
    CosignatureEvidence::ed25519(
        witness_id,
        body.clone(),
        &key.verifying_key().to_bytes(),
        timestamp,
        key.sign(cosignature_message(timestamp, body).as_bytes())
            .to_bytes(),
    )
}

fn d2_body(bundle: &Bundle) -> NoteBody {
    NoteBody::new_opaque_from_log("tenant-acme", bundle.tree_size, {
        let mut root = [0u8; 32];
        root.copy_from_slice(&nexus_acp::receipt::decode_hex(&bundle.root).expect("root hex"));
        root
    })
    .expect("d2 body")
}

#[test]
fn a_bundle_with_a_2_of_3_d2_quorum_verifies_offline() {
    let bundle = valid_basic_bundle();
    let body = d2_body(&bundle);
    assert!(body.origin.starts_with(LOG_ORIGIN_PREFIX));
    assert!(!body.origin.contains("tenant-acme"));
    assert_eq!(opaque_log_id("tenant-acme"), body.log_id);
    let (directory, keys) = witness_set();
    let evidence = vec![
        cosign(&keys[0], "witness-1", &body, 1_700_000_000),
        cosign(&keys[1], "witness-2", &body, 1_700_000_001),
    ];
    let verdict = verify_bundle_with_quorum(&bundle, &directory, &evidence, DEFAULT_QUORUM);
    assert!(verdict.valid, "{verdict:?}");
    assert_eq!(verdict.checks.len(), 8);
    let check = verdict
        .checks
        .iter()
        .find(|check| check.id == "witness_quorum")
        .expect("quorum check");
    assert_eq!(check.status, nexus_verify::CheckStatus::Ok);
    assert!(check.detail.contains("distinct operators"));
}

#[test]
fn a_d2_note_text_round_trips_through_the_parser() {
    let bundle = valid_basic_bundle();
    let body = d2_body(&bundle);
    let (directory, keys) = witness_set();
    let mut note = nexus_verify::CheckpointNote::unsigned(body.clone());
    for (index, key) in keys.iter().take(2).enumerate() {
        note.cosignatures.push(cosign(
            key,
            &format!("witness-{}", index + 1),
            &body,
            1_700_000_100 + index as u64,
        ));
    }
    let text = note.to_note_text();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 6, "3 body lines + blank + 2 signature lines");
    assert!(lines[0].starts_with(LOG_ORIGIN_PREFIX));
    assert!(!lines[0].contains("tenant-acme"));
    assert_eq!(lines[3], "", "the blank separator must be present");
    assert!(lines[4].starts_with('—'), "signature lines must use U+2014");
    assert!(!lines[4].starts_with("-- "));
    let parsed = nexus_verify::CheckpointNote::from_note_text(&text).expect("parse");
    assert_eq!(parsed, note);
    assert!(!parsed.is_legacy());
    let verdict = verify_note_quorum(
        &parsed,
        &directory,
        Some((body.log_id.as_str(), bundle.tree_size, &{
            let mut root = [0u8; 32];
            root.copy_from_slice(&nexus_acp::receipt::decode_hex(&bundle.root).expect("root"));
            root
        })),
        DEFAULT_QUORUM,
    );
    assert!(verdict.ok, "{verdict:?}");
    assert!(verdict.witnessed);
}

#[test]
fn the_key_id_is_sha256_name_0a_04_pubkey_prefix4() {
    let key = SigningKey::from_bytes(&[7u8; 32]);
    let public_key = key.verifying_key().to_bytes();
    let body = NoteBody::new_opaque_from_log("tenant-a", 3, [0x42; 32]).expect("body");
    let evidence = cosign(&key, "witness-x", &body, 42);
    let expected = key_id("witness-x", SignatureType::Ed25519Cosignature, &public_key);
    assert_eq!(evidence.signature.key_id(), expected);
    assert_eq!(SignatureType::Ed25519Cosignature.code(), 0x04);
    assert_eq!(SignatureType::MlDsa44Cosignature.code(), 0x06);
    assert_eq!(SignatureType::Log.code(), 0x01);
}

#[test]
fn a_tampered_known_signature_rejects_the_whole_note() {
    let bundle = valid_basic_bundle();
    let body = d2_body(&bundle);
    let (directory, keys) = witness_set();
    let mut note = nexus_verify::CheckpointNote::unsigned(body.clone());
    note.cosignatures
        .push(cosign(&keys[0], "witness-1", &body, 100));
    note.cosignatures
        .push(cosign(&keys[1], "witness-2", &body, 101));
    let text = note.to_note_text();
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let line = &lines[4];
    let payload = line
        .strip_prefix("— ")
        .expect("em dash")
        .split_once(' ')
        .expect("name payload")
        .1
        .to_owned();
    let mut bytes = nexus_gateway_b64_decode(&payload).expect("payload");
    bytes[40] ^= 0x01;
    let name = line
        .strip_prefix("— ")
        .expect("em dash")
        .split_once(' ')
        .expect("name")
        .0;
    lines[4] = format!("— {name} {}", nexus_gateway_b64_encode(&bytes));
    let tampered = lines.join("\n") + "\n";
    let parsed = nexus_verify::CheckpointNote::from_note_text(&tampered).expect("parse");
    let verdict = verify_note_quorum(&parsed, &directory, None, DEFAULT_QUORUM);
    assert!(!verdict.ok);
    assert_eq!(verdict.failure, Some(QuorumFailure::InvalidSignature));
}

#[test]
fn an_unknown_witness_signature_is_ignored_not_counted() {
    let bundle = valid_basic_bundle();
    let body = d2_body(&bundle);
    let (directory, keys) = witness_set();
    let mut note = nexus_verify::CheckpointNote::unsigned(body.clone());
    note.cosignatures
        .push(cosign(&keys[0], "witness-1", &body, 200));
    note.cosignatures
        .push(cosign(&keys[1], "witness-2", &body, 201));
    // A well-formed signature from a witness that is not in the directory.
    let rogue = CosignatureEvidence::ed25519(
        "rogue",
        body.clone(),
        &[0x5a; 32],
        202,
        keys[2]
            .sign(cosignature_message(202, &body).as_bytes())
            .to_bytes(),
    );
    note.cosignatures.push(rogue);
    let text = note.to_note_text();
    let parsed = nexus_verify::CheckpointNote::from_note_text(&text).expect("parse");
    let verdict = verify_note_quorum(&parsed, &directory, None, DEFAULT_QUORUM);
    assert!(verdict.ok, "{verdict:?}");
    assert_eq!(verdict.operators.len(), 2);
    assert!(verdict.detail.contains("ignored"));
}

#[test]
fn a_split_view_fails_closed() {
    let bundle = valid_basic_bundle();
    let body = d2_body(&bundle);
    let (directory, keys) = witness_set();
    let forked = NoteBody::new_opaque_from_log("tenant-acme", bundle.tree_size, [0x77; 32])
        .expect("fork body");
    let evidence = vec![
        cosign(&keys[0], "witness-1", &body, 300),
        cosign(&keys[1], "witness-2", &forked, 301),
        cosign(&keys[2], "witness-3", &body, 302),
    ];
    let verdict = verify_cosignatures(&evidence, &directory, DEFAULT_QUORUM);
    assert!(!verdict.ok);
    assert_eq!(verdict.failure, Some(QuorumFailure::SplitView));
}

#[test]
fn a_legacy_note_is_parsed_but_not_witnessed() {
    let bundle = valid_basic_bundle();
    let root: [u8; 32] = nexus_acp::receipt::decode_hex(&bundle.root)
        .expect("root hex")
        .try_into()
        .expect("root bytes");
    let body = NoteBody::new_legacy("tenant-acme", bundle.tree_size, root).expect("legacy body");
    let (directory, keys) = witness_set();
    let evidence: Vec<CosignatureEvidence> = keys
        .iter()
        .take(2)
        .enumerate()
        .map(|(index, key)| {
            CosignatureEvidence::legacy_ed25519(
                format!("witness-{}", index + 1),
                body.clone(),
                key.sign(body.canonical_text().as_bytes()).to_bytes(),
            )
        })
        .collect();
    let verdict = verify_cosignatures(&evidence, &directory, DEFAULT_QUORUM);
    assert!(verdict.ok, "legacy signatures verify: {verdict:?}");
    assert!(verdict.legacy);
    assert!(!verdict.witnessed, "a legacy note must not be WITNESSED");

    // The additive quorum check refuses to report a legacy note as witnessed.
    let additive = verify_bundle_with_quorum(&bundle, &directory, &evidence, DEFAULT_QUORUM);
    assert!(!additive.valid);
    let check = additive
        .checks
        .iter()
        .find(|check| check.id == "witness_quorum")
        .expect("quorum check");
    assert_eq!(check.status, nexus_verify::CheckStatus::Failed);
    assert!(check.detail.contains("not WITNESSED"), "{check:?}");
}

#[test]
fn an_em_dash_cosignature_for_ml_dsa44_has_its_own_structure() {
    let body = NoteBody::new_opaque_from_log("tenant-a", 5, [0x42; 32]).expect("body");
    let ml_dsa_key = [0x66u8; 1312];
    let key_id = key_id("w-mldsa", SignatureType::MlDsa44Cosignature, &ml_dsa_key);
    let timestamp: u64 = 1_700_000_000;
    let mut payload = Vec::new();
    payload.extend_from_slice(&key_id);
    payload.extend_from_slice(&timestamp.to_be_bytes());
    payload.extend_from_slice(&[0x11u8; 2420]);
    let text = format!(
        "{}\n\n— w-mldsa {}\n",
        body.canonical_text(),
        nexus_gateway_b64_encode(&payload)
    );
    let parsed = nexus_verify::CheckpointNote::from_note_text(&text).expect("parse 0x06 line");
    assert!(matches!(
        parsed.cosignatures[0].signature,
        nexus_verify::Cosignature::MlDsa44(MlDsa44Cosignature {
            key_id: embedded,
            timestamp: embedded_time,
            ..
        }) if embedded == key_id && embedded_time == timestamp
    ));

    struct AcceptAll;
    impl MlDsa44Verifier for AcceptAll {
        fn verify(
            &self,
            _witness_id: &str,
            _body: &NoteBody,
            _timestamp: u64,
            _public_key: &[u8; 1312],
            _signature: &[u8; 2420],
        ) -> bool {
            true
        }
    }

    let directory = WitnessDirectory {
        witnesses: vec![WitnessKey::with_ml_dsa44(
            "w-mldsa",
            "operator-mldsa",
            [0x01; 32],
            ml_dsa_key,
        )],
    };
    // Without a verifier the pure path refuses to guess: explicit failure.
    let verdict = verify_note_quorum(&parsed, &directory, None, 1);
    assert!(!verdict.ok);
    assert_eq!(verdict.failure, Some(QuorumFailure::MlDsa44Unavailable));
    let verdict = verify_note_quorum_with_mldsa(&parsed, &directory, None, 1, Some(&AcceptAll));
    assert!(verdict.ok, "{verdict:?}");
}

#[test]
fn duplicate_witness_id_is_rejected_even_with_distinct_keys() {
    let bundle = valid_basic_bundle();
    let body = d2_body(&bundle);
    let (directory, keys) = witness_set();
    // Two cosignatures claiming the same witness_id but signed by different
    // keys: a replay / impersonation attempt that must fail closed.
    let evidence = vec![
        cosign(&keys[0], "witness-1", &body, 1_700_000_000),
        cosign(&keys[1], "witness-1", &body, 1_700_000_001),
    ];
    let verdict = verify_cosignatures(&evidence, &directory, DEFAULT_QUORUM);
    assert!(!verdict.ok, "{verdict:?}");
}

#[test]
fn invalid_signature_rejects_the_whole_quorum() {
    let bundle = valid_basic_bundle();
    let body = d2_body(&bundle);
    let (directory, keys) = witness_set();
    // One valid cosignature and one with a corrupted signature byte.
    let good = cosign(&keys[0], "witness-1", &body, 1_700_000_000);
    let mut bad = cosign(&keys[1], "witness-2", &body, 1_700_000_001);
    if let nexus_verify::Cosignature::Ed25519 {
        ref mut signature, ..
    } = bad.signature
    {
        signature[0] ^= 0xff;
    }
    let evidence = vec![good, bad];
    let verdict = verify_cosignatures(&evidence, &directory, DEFAULT_QUORUM);
    assert!(!verdict.ok, "{verdict:?}");
    assert!(
        matches!(
            verdict.failure,
            Some(nexus_verify::QuorumFailure::InvalidSignature)
        ),
        "expected InvalidSignature, got {verdict:?}"
    );
}

#[test]
fn timestamp_out_of_range_is_rejected() {
    let bundle = valid_basic_bundle();
    let body = d2_body(&bundle);
    let (directory, keys) = witness_set();
    // A cosignature with a timestamp far outside the acceptable window.
    let evidence = vec![cosign(&keys[0], "witness-1", &body, u64::MAX / 2)];
    let verdict = verify_cosignatures(&evidence, &directory, DEFAULT_QUORUM);
    assert!(!verdict.ok, "{verdict:?}");
}

// Tiny base64 helpers so the integration test does not depend on the private
// module helpers; they mirror the strict RFC 4648 encoder/decoder.
fn nexus_gateway_b64_encode(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let n = (chunk[0] as u32) << 16
            | (chunk.get(1).copied().unwrap_or(0) as u32) << 8
            | chunk.get(2).copied().unwrap_or(0) as u32;
        out.push(ALPHABET[((n >> 18) & 0x3f) as usize] as char);
        out.push(ALPHABET[((n >> 12) & 0x3f) as usize] as char);
        out.push(if chunk.len() > 1 {
            ALPHABET[((n >> 6) & 0x3f) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            ALPHABET[(n & 0x3f) as usize] as char
        } else {
            '='
        });
    }
    out
}

fn nexus_gateway_b64_decode(text: &str) -> Result<Vec<u8>, String> {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let bytes = text.as_bytes();
    if !bytes.len().is_multiple_of(4) || text.is_empty() {
        return Err("length".to_owned());
    }
    let last = bytes.len() / 4 - 1;
    let mut out = Vec::new();
    for (index, chunk) in bytes.as_chunks::<4>().0.iter().enumerate() {
        let mut values = [0u8; 4];
        for (position, byte) in chunk.iter().enumerate() {
            values[position] = ALPHABET
                .iter()
                .position(|candidate| candidate == byte)
                .map(|value| value as u8)
                // Padding '=' is only valid trailing in the final chunk.
                .or({
                    if *byte == b'=' && index == last && position >= 2 {
                        Some(0)
                    } else {
                        None
                    }
                })
                .ok_or_else(|| format!("bad b64 char {byte}"))?;
        }
        let n = (values[0] as u32) << 18
            | (values[1] as u32) << 12
            | (values[2] as u32) << 6
            | values[3] as u32;
        out.push((n >> 16) as u8);
        if chunk[2] != b'=' {
            out.push((n >> 8) as u8);
        }
        if chunk[3] != b'=' {
            out.push(n as u8);
        }
    }
    Ok(out)
}
