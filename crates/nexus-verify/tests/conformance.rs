//! The conformance corpus: for every committed vector the Rust library and the
//! CLI must produce the same verdict, and it must be the expected one.
//!
//! The corpus is generated and pre-verified by `tests/regen_vectors.rs`; this
//! test is the contract that a change to a check cannot silently diverge from
//! the corpus or between the two entry points.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use nexus_verify::bundle::Bundle;
use nexus_verify::exit;
use nexus_verify::verdict::{CheckStatus, CHECK_IDS};
use nexus_verify::verify_bundle;
use serde::Deserialize;
use serde_json::Value;

/// The whole corpus file.
#[derive(Deserialize)]
struct Corpus {
    /// Corpus format tag.
    format: String,
    /// The vectors.
    vectors: Vec<Vector>,
}

/// One conformance vector.
#[derive(Deserialize)]
struct Vector {
    /// Unique name.
    name: String,
    /// Failure class the vector covers.
    class: String,
    /// What the vector shows.
    description: String,
    /// A well-formed bundle, or `None` for an unparsable input.
    #[serde(default)]
    bundle: Option<Value>,
    /// Unparsable input text, or `None` for a well-formed bundle.
    #[serde(default)]
    raw: Option<String>,
    /// What the verdict must be.
    expected: Expected,
}

/// The expected verdict.
#[derive(Deserialize)]
struct Expected {
    /// Whether the bundle is valid.
    valid: bool,
    /// Per check id, the expected status name; empty for unparsable input.
    #[serde(default)]
    checks: BTreeMap<String, String>,
}

/// Reads the corpus next to this test.
fn corpus() -> Corpus {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/vectors/conformance.json");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    serde_json::from_str(&text).expect("the corpus is JSON")
}

/// The corpus name of a status.
fn status_name(status: CheckStatus) -> String {
    serde_json::to_value(status)
        .expect("status serializes")
        .as_str()
        .expect("status is a string")
        .to_owned()
}

/// A scratch directory for the CLI inputs, unique per test.
fn scratch_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "nexus-verify-conformance-{}-{label}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).expect("scratch dir");
    dir
}

/// Runs the CLI on `file` with `extra` arguments.
fn run_cli(file: &Path, extra: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_nexus-verify"))
        .arg(file)
        .args(extra)
        .output()
        .expect("the CLI runs")
}

#[test]
fn the_corpus_is_complete_and_named_once() {
    let corpus = corpus();
    assert_eq!(corpus.format, "nexus-verify-conformance/1");
    assert!(
        corpus.vectors.len() >= 30,
        "the blueprint requires at least 30 vectors, got {}",
        corpus.vectors.len()
    );
    let names: BTreeSet<&str> = corpus
        .vectors
        .iter()
        .map(|vector| vector.name.as_str())
        .collect();
    assert_eq!(names.len(), corpus.vectors.len(), "vector names are unique");
    for vector in &corpus.vectors {
        assert!(!vector.class.is_empty(), "{}: no class", vector.name);
        assert!(
            !vector.description.is_empty(),
            "{}: no description",
            vector.name
        );
    }
}

#[test]
fn every_vector_gets_its_expected_verdict_from_the_library() {
    for vector in corpus().vectors {
        match (&vector.bundle, &vector.raw) {
            (Some(bundle_value), None) => {
                let bundle: Bundle = serde_json::from_value(bundle_value.clone())
                    .unwrap_or_else(|error| panic!("{}: {error}", vector.name));
                let verdict = verify_bundle(&bundle);
                assert_eq!(
                    verdict.valid, vector.expected.valid,
                    "{} ({}): valid",
                    vector.name, vector.class
                );
                assert_eq!(
                    vector.expected.checks.len(),
                    CHECK_IDS.len(),
                    "{}: every check is expected",
                    vector.name
                );
                for id in CHECK_IDS {
                    let expected = vector
                        .expected
                        .checks
                        .get(id)
                        .unwrap_or_else(|| panic!("{}: no expectation for {id}", vector.name));
                    let actual = verdict
                        .check(id)
                        .unwrap_or_else(|| panic!("{}: no check {id}", vector.name));
                    assert_eq!(
                        status_name(actual.status),
                        *expected,
                        "{} ({}) check {id}: {actual:?}",
                        vector.name,
                        vector.class
                    );
                }
            }
            (None, Some(raw)) => {
                assert!(
                    Bundle::from_json(raw).is_err(),
                    "{}: the raw input must not parse as a bundle",
                    vector.name
                );
                assert!(
                    vector.expected.checks.is_empty(),
                    "{}: unparsable input has no per-check verdict",
                    vector.name
                );
                assert!(
                    !vector.expected.valid,
                    "{}: unparsable input is not valid",
                    vector.name
                );
            }
            _ => panic!(
                "{}: a vector carries either a bundle or raw text",
                vector.name
            ),
        }
    }
}

#[test]
fn the_cli_and_the_library_agree_on_every_vector() {
    let scratch = scratch_dir("cli");
    for vector in corpus().vectors {
        let file = scratch.join(format!("{}.json", vector.name));
        if let Some(raw) = &vector.raw {
            std::fs::write(&file, raw).expect("write the raw input");
            let output = run_cli(&file, &["--json"]);
            assert_eq!(
                output.status.code(),
                Some(i32::from(exit::MALFORMED)),
                "{}: the CLI refuses unparsable input: {}",
                vector.name,
                String::from_utf8_lossy(&output.stderr)
            );
            assert!(
                output.stdout.is_empty(),
                "{}: no verdict is printed for unparsable input",
                vector.name
            );
            continue;
        }
        let bundle_value = vector.bundle.expect("a bundle or raw text");
        std::fs::write(&file, serde_json::to_vec(&bundle_value).expect("json")).expect("write");
        let bundle: Bundle = serde_json::from_value(bundle_value).expect("bundle");
        let verdict = verify_bundle(&bundle);

        let output = run_cli(&file, &["--json"]);
        assert_eq!(
            output.status.code(),
            Some(i32::from(exit::of_verdict(&verdict))),
            "{}: the CLI exit code is the first failed check's class: {}",
            vector.name,
            String::from_utf8_lossy(&output.stderr)
        );
        let printed: Value = serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
            panic!(
                "{}: stdout is not a verdict: {error}\n{}",
                vector.name,
                String::from_utf8_lossy(&output.stdout)
            )
        });
        assert_eq!(
            printed,
            serde_json::to_value(&verdict).expect("the library verdict serializes"),
            "{}: the CLI verdict differs from the library's",
            vector.name
        );
        assert_eq!(
            printed["valid"],
            Value::Bool(vector.expected.valid),
            "{}: the CLI agrees with the corpus",
            vector.name
        );
        let _ = std::fs::remove_file(&file);
    }
    let _ = std::fs::remove_dir_all(&scratch);
}

#[test]
fn the_human_output_names_every_check_and_the_verdict() {
    let scratch = scratch_dir("human");
    let valid = corpus()
        .vectors
        .into_iter()
        .find(|vector| vector.name == "valid_basic")
        .expect("the valid_basic vector");
    let file = scratch.join("valid_basic.json");
    std::fs::write(
        &file,
        serde_json::to_vec(&valid.bundle.expect("bundle")).expect("json"),
    )
    .expect("write");
    let output = run_cli(&file, &[]);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(output.status.code(), Some(0), "{stdout}");
    assert!(stdout.contains("verdict: VALID"), "{stdout}");
    for id in CHECK_IDS {
        assert!(stdout.contains(id), "the human output names {id}: {stdout}");
    }
    assert!(stdout.contains("proves:"), "{stdout}");
    assert!(stdout.contains("does not prove:"), "{stdout}");

    let invalid = corpus()
        .vectors
        .into_iter()
        .find(|vector| vector.name == "wrong_root")
        .expect("the wrong_root vector");
    let file = scratch.join("wrong_root.json");
    std::fs::write(
        &file,
        serde_json::to_vec(&invalid.bundle.expect("bundle")).expect("json"),
    )
    .expect("write");
    let output = run_cli(&file, &[]);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(
        output.status.code(),
        Some(i32::from(exit::MERKLE_INCLUSION)),
        "the first failed check in verdict order names the exit code: {stdout}"
    );
    assert!(stdout.contains("verdict: INVALID"), "{stdout}");
    let _ = std::fs::remove_dir_all(&scratch);
}

#[test]
fn a_key_directory_file_overrides_the_embedded_one() {
    // The unknown_kid vector embeds a directory that does not list the
    // receipt key; an external directory that does list it turns the check
    // green, which proves the file format and the override.
    let scratch = scratch_dir("keys");
    let vector = corpus()
        .vectors
        .into_iter()
        .find(|vector| vector.name == "unknown_kid")
        .expect("the unknown_kid vector");
    let bundle: Bundle = serde_json::from_value(vector.bundle.expect("bundle")).expect("bundle");
    let file = scratch.join("unknown_kid.json");
    std::fs::write(&file, serde_json::to_vec(&bundle).expect("json")).expect("write");

    let public_key =
        nexus_acp::receipt::decode_hex(&bundle.receipt.public_key_hex).expect("the receipt key");
    let public_key: [u8; 32] = public_key.try_into().expect("32 bytes");
    let keys = serde_json::json!({
        "keys": [{
            "kid": nexus_acp::receipt::compute_kid(&public_key),
            "publicKey": bundle.receipt.public_key_hex,
            "fingerprint": nexus_acp::receipt::sha256_hex(&public_key),
            "label": "external directory",
        }]
    });
    let keys_file = scratch.join("keys.json");
    std::fs::write(&keys_file, serde_json::to_vec(&keys).expect("json")).expect("write");

    let output = run_cli(
        &file,
        &["--json", "--keys", keys_file.to_str().expect("utf-8 path")],
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let verdict: Value = serde_json::from_slice(&output.stdout).expect("verdict");
    let key_directory = verdict["checks"]
        .as_array()
        .expect("checks")
        .iter()
        .find(|check| check["id"] == "key_directory")
        .expect("the key_directory check");
    assert_eq!(key_directory["status"], "ok");
    let _ = std::fs::remove_dir_all(&scratch);
}
