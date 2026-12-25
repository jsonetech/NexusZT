//! The bundle scripts on a real receipt log: `make-bundle.sh` exports a real
//! receipt and `verify-bundle.sh` accepts the bundle, then refuses it once any
//! evidence field is altered.
//!
//! Needs bash and openssl (the demo TSA of make-bundle). On Windows the test
//! requires Git Bash (WSL bash is a different path world and is skipped).

use std::path::{Path, PathBuf};
use std::process::Command;

mod common;

/// The bash to run the scripts with: on Windows a Git Bash (its path world is
/// the one the scripts are written for), never WSL.
fn bash() -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(configured) = std::env::var_os("NEXUS_TEST_BASH") {
        candidates.push(PathBuf::from(configured));
    }
    if cfg!(windows) {
        candidates.push(PathBuf::from(r"C:\Program Files\Git\bin\bash.exe"));
        candidates.push(PathBuf::from(r"C:\Program Files (x86)\Git\bin\bash.exe"));
    } else {
        candidates.push(PathBuf::from("bash"));
    }
    candidates.into_iter().find(|candidate| {
        Command::new(candidate)
            .args(["-c", "uname -s 2>/dev/null || echo unknown"])
            .output()
            .map(|output| {
                let system = String::from_utf8_lossy(&output.stdout).to_lowercase();
                // On Windows, WSL answers "linux": its /c/... is not this repo's.
                !cfg!(windows) || system.contains("mingw") || system.contains("msys")
            })
            .unwrap_or(false)
    })
}

/// Runs `script args...` with `env`, answering `(success, stdout+stderr)`.
fn run_script(script: &Path, args: &[&str], env: &[(&str, &str)]) -> (bool, String) {
    let bash = bash().expect("checked by the caller");
    let mut command = Command::new(bash);
    command
        .arg(script.to_string_lossy().replace('\\', "/"))
        .args(args);
    // No inherited ACP state: the test names everything the scripts read.
    for name in [
        "NEXUS_ACP_STATE_DIR",
        "NEXUS_ACP_RECEIPT_LOG",
        "NEXUS_TSA_URL",
        "NEXUS_TSA_ROOTS",
        "NEXUS_BUNDLE_TENANT",
        "NEXUS_BUNDLE_INDEX",
        "NEXUS_BUNDLE_RECEIPT_ID",
        "NEXUS_BUNDLE_LOG",
        "NEXUS_BUNDLE_STATE_DIR",
    ] {
        command.env_remove(name);
    }
    for (name, value) in env {
        command.env(name, value);
    }
    let output = command.output().expect("run the script");
    (
        output.status.success(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        ),
    )
}

/// Recursively copies `from` into `to`.
fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("copy dir");
    for entry in std::fs::read_dir(from).expect("read dir") {
        let entry = entry.expect("entry");
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).expect("copy file");
        }
    }
}

/// Alters one field of the canonical receipt: its hash no longer matches the
/// envelope's `payloadSha256`.
fn alter_receipt(dir: &Path) {
    let path = dir.join("receipt.canonical.json");
    let mut receipt: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).expect("read")).expect("receipt JSON");
    receipt["ruleId"] = serde_json::json!("K2.deny");
    std::fs::write(&path, serde_json::to_vec(&receipt).expect("serialize")).expect("write");
}

/// Flips the first hex digit of the envelope's signature: same length, wrong
/// signature.
fn flip_signature(dir: &Path) {
    let path = dir.join("receipt.envelope.json");
    let text = std::fs::read_to_string(&path).expect("envelope");
    let envelope: serde_json::Value = serde_json::from_str(&text).expect("envelope JSON");
    let signature = envelope["signatureHex"].as_str().expect("signatureHex");
    let mut bytes = signature.as_bytes().to_vec();
    bytes[0] = if bytes[0] == b'0' { b'1' } else { b'0' };
    let flipped = String::from_utf8(bytes).expect("hex");
    std::fs::write(&path, text.replace(signature, &flipped)).expect("write envelope");
}

/// Flips the first hex digit of the first sibling: the proof no longer walks
/// to the checkpoint root.
fn flip_proof(dir: &Path) {
    let path = dir.join("inclusion-proof.txt");
    let text = std::fs::read_to_string(&path).expect("proof");
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let first = lines.first_mut().expect("a proof line");
    let replacement = if first.starts_with('0') { "1" } else { "0" };
    first.replace_range(..1, replacement);
    std::fs::write(&path, format!("{}\n", lines.join("\n"))).expect("write proof");
}

/// Flips one byte of `root.bin`: it no longer carries the checkpoint root.
fn flip_root(dir: &Path) {
    let path = dir.join("root.bin");
    let mut bytes = std::fs::read(&path).expect("read");
    bytes[0] ^= 0x01;
    std::fs::write(&path, bytes).expect("write");
}

/// Edits one numeric field of `checkpoint.json`.
fn edit_checkpoint(dir: &Path, edit: impl FnOnce(&mut serde_json::Value)) {
    let path = dir.join("checkpoint.json");
    let mut checkpoint: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).expect("read")).expect("checkpoint JSON");
    edit(&mut checkpoint);
    std::fs::write(&path, serde_json::to_vec(&checkpoint).expect("serialize")).expect("write");
}

/// Moves `leaf_index` one leaf: the proof is walked from the wrong position.
fn bump_leaf_index(dir: &Path) {
    edit_checkpoint(dir, |checkpoint| {
        checkpoint["leaf_index"] = serde_json::json!(3)
    });
}

/// Grows `tree_size` by one: the proof no longer reaches the tree size.
fn bump_tree_size(dir: &Path) {
    edit_checkpoint(dir, |checkpoint| {
        checkpoint["tree_size"] = serde_json::json!(5)
    });
}

/// One altered-field case: the field, how it is altered, and the message the
/// verifier must produce.
type TamperCase = (&'static str, fn(&Path), &'static str);

#[test]
fn the_bundle_scripts_export_a_real_receipt_and_refuse_tampering() {
    let Some(_bash) = bash() else {
        eprintln!("skipped: no usable bash (Git Bash on Windows)");
        return;
    };
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let make = repo.join("scripts/anchor/make-bundle.sh");
    let scratch = std::env::temp_dir().join(format!(
        "nexus-anchor-scripts-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|elapsed| elapsed.as_nanos())
            .unwrap_or(0)
    ));
    let log = common::real_log(&scratch.join("state"), 4);
    let bundle = scratch.join("bundle");

    let log_native = log.to_string_lossy().replace('\\', "/");
    let bin = env!("CARGO_BIN_EXE_nexus-bundle").replace('\\', "/");
    let (made, output) = run_script(
        &make,
        &[bundle.to_str().expect("utf-8 path")],
        &[
            ("NEXUS_BUNDLE_LOG", &log_native),
            ("NEXUS_BUNDLE_INDEX", "2"),
            ("NEXUS_BUNDLE_BIN", &bin),
            ("NEXUS_ALLOW_DEV_TSA", "1"),
        ],
    );
    assert!(made, "make-bundle.sh failed:\n{output}");

    // The bundle is the real receipt at index 2 of a tree of 4.
    let checkpoint = std::fs::read_to_string(bundle.join("checkpoint.json")).expect("checkpoint");
    assert!(checkpoint.contains("\"tree_size\":4"), "{checkpoint}");
    assert!(checkpoint.contains("\"leaf_index\":2"), "{checkpoint}");
    for file in [
        "receipt.canonical.json",
        "receipt.envelope.json",
        "receipt.leaf.canonical.json",
        "inclusion-proof.txt",
        "root.bin",
        "token-1.tsr",
        "roots.pem",
        "signer.pem",
        "verify-bundle.sh",
    ] {
        assert!(bundle.join(file).exists(), "missing {file}");
    }

    let verify = bundle.join("verify-bundle.sh");
    let (verified, output) = run_script(&verify, &[bundle.to_str().expect("utf-8 path")], &[]);
    assert!(verified, "verify-bundle.sh failed:\n{output}");
    assert!(output.contains("VERIFIED"), "{output}");

    // Every evidence field is load-bearing: altering it fails the bundle.
    let cases = [
        "receipt.canonical.json",
        "inclusion-proof.txt",
        "checkpoint.json",
        "receipt.envelope.json",
        "root.bin",
        "token-1.tsr",
    ];
    for (index, file) in cases.iter().enumerate() {
        let tampered = scratch.join(format!("tampered-{index}"));
        copy_dir(&bundle, &tampered);
        let path = tampered.join(file);
        let bytes = std::fs::read(&path).expect("read");
        let mut altered = bytes.clone();
        // Flip one byte of the middle of the file (a text or DER field).
        let position = altered.len() / 2;
        altered[position] ^= 0x01;
        std::fs::write(&path, &altered).expect("write");
        let (verified, output) = run_script(&verify, &[tampered.to_str().expect("utf-8")], &[]);
        assert!(!verified, "tampering with {file} was not caught:\n{output}");
        assert!(output.contains("FAIL"), "{file}: {output}");
    }

    // Each altered bundle field is caught by its own check, with its own
    // message - not just "something failed".
    let cases: [TamperCase; 6] = [
        ("receipt", alter_receipt, "receipt.canonical.json hashes to"),
        (
            "signature",
            flip_signature,
            "the receipt's Ed25519 signature does not verify against the key it carries",
        ),
        ("proof", flip_proof, "the receipt and proof rebuild"),
        (
            "root",
            flip_root,
            "root.bin does not carry the checkpoint root",
        ),
        (
            "leafIndex",
            bump_leaf_index,
            "the receipt and proof rebuild",
        ),
        (
            "treeSize",
            bump_tree_size,
            "the proof does not reach the tree size",
        ),
    ];
    let mut failure_lines = Vec::new();
    for (label, mutate, expected) in cases {
        let tampered = scratch.join(format!("field-{label}"));
        copy_dir(&bundle, &tampered);
        mutate(&tampered);
        let (verified, output) = run_script(
            &tampered.join("verify-bundle.sh"),
            &[tampered.to_str().expect("utf-8")],
            &[],
        );
        assert!(!verified, "altering {label} was not caught:\n{output}");
        assert!(
            output.contains(expected),
            "{label}: expected {expected:?} in:\n{output}"
        );
        failure_lines.push((
            label,
            output
                .lines()
                .find(|line| line.starts_with("FAIL"))
                .unwrap_or("")
                .to_owned(),
        ));
    }
    // The proof and the leaf index fail differently: each names the root it
    // rebuilt from its own (wrong) walk.
    let line_of = |label: &str| {
        failure_lines
            .iter()
            .find(|(name, _)| *name == label)
            .map(|(_, line)| line.clone())
            .unwrap_or_default()
    };
    assert_ne!(
        line_of("proof"),
        line_of("leafIndex"),
        "the proof and the leaf index are distinguished by the rebuilt root"
    );

    let _ = std::fs::remove_dir_all(&scratch);
}
