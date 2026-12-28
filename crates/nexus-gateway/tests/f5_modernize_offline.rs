//! F5-5: offline end-to-end verification of `nexus-bundle modernize`.
//!
//! Drives the `nexus-bundle` binary as a subprocess (legacy \(\rightarrow\) D2
//! modernization), then verifies the produced D2 checkpoint note offline with
//! `nexus_verify::verify_note_quorum`. No network, no TSA, no witness calls.

use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use nexus_acp::encode_hex;
use nexus_gateway::anchor::checkpoint_note::{LocalWitnessCosigner, WitnessCosigner};
use nexus_verify::checkpoint_note::{
    CheckpointNote, CosignatureEvidence, NoteBody, WitnessDirectory, WitnessKey, DEFAULT_QUORUM,
};
use nexus_verify::verify_note_quorum;
use serde_json::Value;
use sha2::{Digest, Sha256};

static NEXT: AtomicU64 = AtomicU64::new(0);

fn scratch(label: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "nexus-f5-modernize-{label}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create the scratch dir");
    dir
}

/// Path to the built `nexus-bundle` binary. `cargo test` exposes it through
/// `CARGO_BIN_EXE_NEXUS_BUNDLE` when the whole package is tested; fall back to
/// the `target/debug` binary for a single `--test` invocation.
fn nexus_bundle_bin() -> std::path::PathBuf {
    // cargo sets `CARGO_BIN_EXE_<NAME>` for each bin target when testing a package.
    if let Ok(path) = std::env::var("CARGO_BIN_EXE_NEXUS_BUNDLE") {
        let path = std::path::PathBuf::from(path);
        if path.exists() {
            return path;
        }
    }
    // Fallback: workspace target/debug/nexus-bundle(.exe).
    // CARGO_MANIFEST_DIR is crates/nexus-gateway; pop twice to reach the
    // workspace root (crates/nexus-gateway -> crates -> NexusZT).
    let exe = if cfg!(windows) {
        "nexus-bundle.exe"
    } else {
        "nexus-bundle"
    };
    let mut path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.pop();
    path.pop();
    path.push("target");
    path.push("debug");
    path.push(exe);
    path
}

/// Builds a LF legacy note text with the origin `nexus-zt.tlog/v1/<log_id>`,
/// with dummy `-- ` legacy cosignature lines (structural only; the mapping
/// never verifies legacy signatures).
fn legacy_note_text(log_id: &str, tree_size: u64, root: [u8; 32]) -> String {
    let body = NoteBody::new_legacy(log_id, tree_size, root).expect("legacy body");
    let mut note = CheckpointNote::unsigned(body);
    for (index, witness) in ["legacy-w1", "legacy-w2"].iter().enumerate() {
        let mut signature = [0u8; 64];
        signature[0] = index as u8 + 1;
        note.cosignatures.push(CosignatureEvidence::legacy_ed25519(
            *witness,
            note.body.clone(),
            signature,
        ));
    }
    note.to_legacy_note_text()
}

/// Two witness specs from distinct operators with distinct 32-byte seeds.
fn witness_specs() -> (Vec<String>, [u8; 32], [u8; 32]) {
    let seed_a = [1u8; 32];
    let seed_b = [2u8; 32];
    let specs = vec![
        format!("w-a@org-a@https://w-a.example@{}", encode_hex(&seed_a)),
        format!("w-b@org-b@https://w-b.example@{}", encode_hex(&seed_b)),
    ];
    (specs, seed_a, seed_b)
}

fn run_modernize(
    bin: &Path,
    legacy: &Path,
    out: &Path,
    state: &Path,
    specs: &[String],
) -> std::process::ExitStatus {
    let mut cmd = Command::new(bin);
    cmd.arg("modernize")
        .arg("--log")
        .arg(legacy)
        .arg("--out")
        .arg(out)
        .arg("--state-dir")
        .arg(state)
        .arg("--witness")
        .arg(&specs[0])
        .arg("--witness")
        .arg(&specs[1]);
    cmd.status()
        .expect("nexus-bundle modernize runs as a subprocess")
}

/// Rebuilds the witness directory from the same seeds the CLI used, so the
/// offline verifier checks the same public keys the publisher signed with.
fn witness_directory(seed_a: &[u8; 32], seed_b: &[u8; 32]) -> WitnessDirectory {
    let w_a = LocalWitnessCosigner::new("w-a", "org-a", "https://w-a.example", seed_a);
    let w_b = LocalWitnessCosigner::new("w-b", "org-b", "https://w-b.example", seed_b);
    WitnessDirectory {
        witnesses: vec![
            WitnessKey::new(w_a.witness_id(), w_a.operator_id(), w_a.public_key()),
            WitnessKey::new(w_b.witness_id(), w_b.operator_id(), w_b.public_key()),
        ],
    }
}

#[test]
fn modernize_produces_a_d2_note_that_passes_offline_quorum_verification() {
    let dir = scratch("ok");
    let legacy = dir.join("legacy.note");
    let text = legacy_note_text("legacy-acme", 9, [0x42; 32]);
    std::fs::write(&legacy, text.as_bytes()).expect("write legacy note");
    let out = dir.join("out");
    let state = dir.join("state");
    let bin = nexus_bundle_bin();
    let (specs, seed_a, seed_b) = witness_specs();

    let status = run_modernize(&bin, &legacy, &out, &state, &specs);
    assert!(
        status.success(),
        "modernize must succeed for a valid LF legacy note"
    );

    // checkpoint.note is a standard D2 note, LF-terminated.
    let note_path = out.join("checkpoint.note");
    let note_text = std::fs::read_to_string(&note_path).expect("read checkpoint.note");
    assert!(note_text.ends_with('\n'), "checkpoint.note ends with LF");
    let note = CheckpointNote::from_note_text(&note_text).expect("reparse d2 note");
    assert!(!note.is_legacy(), "the modernized note is D2, not legacy");
    assert!(
        note.log_signature.is_some(),
        "a fresh log signature is present"
    );
    assert_eq!(note.cosignatures.len(), 2, "two witness cosignatures");
    assert_eq!(note.body.tree_size, 9, "checkpoint tree size preserved");
    assert_eq!(note.body.root, [0x42; 32], "checkpoint root preserved");

    // The provenance record sits next to the note.
    let prov: Value = serde_json::from_str(
        &std::fs::read_to_string(out.join("modernization-provenance.json"))
            .expect("read modernization-provenance.json"),
    )
    .expect("parse modernization-provenance.json");
    assert_eq!(
        prov["oldOrigin"].as_str().expect("oldOrigin"),
        "nexus-zt.tlog/v1/legacy-acme"
    );
    assert_eq!(
        prov["newOrigin"].as_str().expect("newOrigin"),
        note.body.origin.as_str()
    );

    // legacy_note_sha256 is the hex SHA-256 of the verbatim legacy note bytes.
    let expected_sha = encode_hex(&Sha256::digest(text.as_bytes()));
    assert_eq!(
        prov["legacyNoteSha256"].as_str().expect("legacyNoteSha256"),
        expected_sha,
        "provenance records the verbatim legacy bytes digest"
    );

    // Offline quorum verification: quorum >= 2 distinct operators, witnessed,
    // not legacy, split-view fail-closed by construction.
    let directory = witness_directory(&seed_a, &seed_b);
    let verdict = verify_note_quorum(&note, &directory, None, DEFAULT_QUORUM);
    assert!(
        verdict.ok,
        "offline quorum verification: {}",
        verdict.detail
    );
    assert!(verdict.witnessed);
    assert!(!verdict.legacy);
    assert!(
        verdict.operators.len() >= 2,
        "at least two distinct operators verified, got {}",
        verdict.operators.len()
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn crlf_legacy_input_fails_closed_and_writes_nothing() {
    let dir = scratch("crlf");
    let legacy = dir.join("legacy.note");
    let lf = legacy_note_text("legacy-acme", 9, [0x42; 32]);
    let crlf = lf.replace('\n', "\r\n");
    std::fs::write(&legacy, crlf.as_bytes()).expect("write crlf legacy note");
    let out = dir.join("out");
    let state = dir.join("state");
    let bin = nexus_bundle_bin();
    let (specs, _, _) = witness_specs();

    let status = run_modernize(&bin, &legacy, &out, &state, &specs);
    assert!(!status.success(), "CRLF legacy input must fail closed");

    // A failed run creates no output directory and writes no files.
    assert!(!out.exists(), "a failed run creates no output directory");

    let _ = std::fs::remove_dir_all(&dir);
}
