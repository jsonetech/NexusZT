//! Byte-identical Verdict JSON conformance for the WASM binding.
//!
//! The Rust library, the CLI and the WASM export must serialize the exact same
//! JSON string for every vector of `crates/nexus-verify/tests/vectors/conformance.json`.
//! `expected-verdicts.json` holds the library's compact Verdict JSON per vector
//! name (empty string for raw inputs that are not valid bundles) and is consumed
//! by `tests/ui/verify-wasm-conformance.test.mjs` when checking the compiled
//! `.wasm` module in Node.
//!
//! Regenerate the expectation file after an intentional verdict change with:
//!
//! ```sh
//! cargo test -p nexus-verify-wasm --test conformance -- --ignored
//! ```

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use nexus_verify::bundle::Bundle;
use nexus_verify::verdict::CHECK_IDS;
use nexus_verify::verify_bundle;
use nexus_verify_wasm::verify_bundle_json;
use serde::Deserialize;
use serde_json::Value;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
}

fn corpus_path() -> PathBuf {
    repo_root().join("crates/nexus-verify/tests/vectors/conformance.json")
}

fn expected_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/vectors/expected-verdicts.json")
}

#[derive(Deserialize)]
struct Corpus {
    format: String,
    vectors: Vec<Vector>,
}

#[derive(Deserialize)]
struct Vector {
    name: String,
    #[serde(default)]
    bundle: Option<Value>,
    #[serde(default)]
    raw: Option<String>,
    expected: Expected,
}

#[derive(Deserialize)]
struct Expected {
    valid: bool,
    #[serde(default)]
    checks: BTreeMap<String, String>,
}

/// The expected compact Verdict JSON string for every vector, from the library.
fn library_verdicts(corpus: &Corpus) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for vector in &corpus.vectors {
        let json = match (&vector.bundle, &vector.raw) {
            (Some(value), None) => {
                let bundle: Bundle = serde_json::from_value(value.clone())
                    .unwrap_or_else(|error| panic!("{}: {error}", vector.name));
                serde_json::to_string(&verify_bundle(&bundle)).expect("verdict serializes")
            }
            (None, Some(raw)) => {
                assert!(
                    Bundle::from_json(raw).is_err(),
                    "{}: raw input must not parse as a bundle",
                    vector.name
                );
                String::new()
            }
            _ => panic!(
                "{}: a vector carries either a bundle or raw text",
                vector.name
            ),
        };
        out.insert(vector.name.clone(), json);
    }
    out
}

/// Regenerates `tests/vectors/expected-verdicts.json` from the Rust library.
#[test]
#[ignore = "maintenance: regenerate the committed expectation file"]
fn regenerate_expected_verdicts() {
    let text = std::fs::read_to_string(corpus_path()).expect("read corpus");
    let corpus: Corpus = serde_json::from_str(&text).expect("parse corpus");
    let expected = library_verdicts(&corpus);
    let content = format!(
        "{}\n",
        serde_json::to_string_pretty(&expected).expect("serialize")
    );
    std::fs::write(expected_path(), content).expect("write expectation file");
}

#[test]
fn every_vector_is_byte_identical_between_library_and_wasm_binding() {
    let text = std::fs::read_to_string(corpus_path()).expect("read corpus");
    let corpus: Corpus = serde_json::from_str(&text).expect("parse corpus");
    assert_eq!(corpus.format, "nexus-verify-conformance/1");
    assert_eq!(corpus.vectors.len(), 38, "the full committed corpus");

    let expected_text = std::fs::read_to_string(expected_path()).expect("read expectation file");
    let expected: BTreeMap<String, String> =
        serde_json::from_str(&expected_text).expect("parse expectation file");
    let expected_names: BTreeSet<&str> = expected.keys().map(String::as_str).collect();
    let corpus_names: BTreeSet<&str> = corpus.vectors.iter().map(|v| v.name.as_str()).collect();
    assert_eq!(
        expected_names, corpus_names,
        "every vector has an expectation"
    );

    let library = library_verdicts(&corpus);
    for vector in &corpus.vectors {
        let input = match (&vector.bundle, &vector.raw) {
            (Some(value), None) => serde_json::to_string(value).expect("bundle json"),
            (None, Some(raw)) => raw.clone(),
            _ => panic!(
                "{}: a vector carries either a bundle or raw text",
                vector.name
            ),
        };
        let actual = verify_bundle_json(&input);
        assert_eq!(
            actual, expected[&vector.name],
            "{}: the WASM binding differs from the committed expectation",
            vector.name
        );
        assert_eq!(
            actual, library[&vector.name],
            "{}: the WASM binding differs from the Rust library",
            vector.name
        );
        if actual.is_empty() {
            assert!(
                !vector.expected.valid,
                "{}: malformed input cannot be valid",
                vector.name
            );
            assert!(vector.expected.checks.is_empty());
            continue;
        }
        let verdict: Value = serde_json::from_str(&actual).expect("verdict json");
        assert_eq!(
            verdict["valid"],
            Value::Bool(vector.expected.valid),
            "{}",
            vector.name
        );
        assert_eq!(
            verdict["checks"].as_array().map(Vec::len),
            Some(CHECK_IDS.len()),
            "{}: every check is present",
            vector.name
        );
        for id in CHECK_IDS {
            let check = verdict["checks"]
                .as_array()
                .expect("checks")
                .iter()
                .find(|check| check["id"] == id)
                .unwrap_or_else(|| panic!("{}: no check {id}", vector.name));
            assert_eq!(
                check["status"],
                Value::String(
                    vector
                        .expected
                        .checks
                        .get(id)
                        .unwrap_or_else(|| panic!("{}: no expectation for {id}", vector.name))
                        .clone()
                ),
                "{}: check {id}",
                vector.name
            );
        }
    }
}
