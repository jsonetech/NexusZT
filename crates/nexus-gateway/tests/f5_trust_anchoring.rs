//! F5 production trust anchoring: 2-of-3 distinct-operator C2SP quorum,
//! append-only WORM witness, backup/restore with measured RPO/RTO,
//! crypto-shredding, and the key custody seam.
//!
//! Everything here runs locally with no cloud credentials, no network and no
//! new dependencies. External production prerequisites are documented in
//! `docs/security/anchor-witness.md`.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use nexus_acp::policy::Decision;
use nexus_acp::spi::{Checkpoint, ReceiptSigner as _};
use nexus_acp::{
    build_v1_2, sign_with_spi, DecidedBy, ReceiptBuildInput, ReceiptKind, ReceiptStore,
    ReceiptV12BuildInput, TurnCounters, Verdict,
};
use nexus_acp_nexus::{signing_key, CryptoReceiptSigner};
use nexus_gateway::anchor::aggregator::{Witness, WitnessRecord};
use nexus_gateway::anchor::checkpoint_note::{
    LocalWitnessCosigner, QuorumCheckpointPublisher, QuorumError,
};
use nexus_gateway::anchor::worm::{RetentionPolicy, WormAudit, WormWitness};
use nexus_gateway::backup::{
    create_backup, restore_backup, shred_tenant_data_key, RPO_TARGET_SECS, RTO_TARGET_SECS,
};
use nexus_gateway::bundle::{export_bundle, ReceiptSelection};
use nexus_gateway::key_custody::{KmsKeyProvider, LocalFileKms};
use nexus_gateway::payload_store::{fresh_salt, payload_commitment, PayloadError, PayloadStore};
use nexus_gateway::tenant_scope::TenantScope;

mod common;

fn scratch(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("nexus-f5-{label}-{}-{nanos}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

fn three_operators() -> QuorumCheckpointPublisher {
    QuorumCheckpointPublisher::three_witnesses([
        Arc::new(LocalWitnessCosigner::new(
            "w-a",
            "operator-alpha",
            "https://witness-a.example.invalid/tlog-witness",
            &[1; 32],
        )),
        Arc::new(LocalWitnessCosigner::new(
            "w-b",
            "operator-bravo",
            "https://witness-b.example.invalid/tlog-witness",
            &[2; 32],
        )),
        Arc::new(LocalWitnessCosigner::new(
            "w-c",
            "operator-charlie",
            "https://witness-c.example.invalid/tlog-witness",
            &[3; 32],
        )),
    ])
    .expect("three distinct operator witnesses")
}

fn line_count(log: &Path) -> u64 {
    fs::read_to_string(log)
        .map(|text| text.lines().filter(|line| !line.trim().is_empty()).count() as u64)
        .unwrap_or(0)
}

/// Appends `count` real signed receipts continuing the chain in `dir`, so a
/// post-backup write window can be simulated without replacing the log.
fn append_receipts(dir: &Path, start_seq: u64, previous: &str, count: u64) {
    let signer = CryptoReceiptSigner::new(
        signing_key::load_or_create_signer(dir).expect("the existing signing key"),
    );
    let store = ReceiptStore::new(dir.join("acp-receipts.jsonl"));
    let kid = signer.kid();
    let mut previous = previous.to_owned();
    for sequence in start_seq..start_seq + count {
        let params = serde_json::json!({
            "sessionId": "attestations",
            "toolCall": { "toolCallId": format!("post-backup-{sequence}"), "kind": "attestation" },
        });
        let verdict = Verdict {
            decision: Decision::Allow,
            option_id: None,
            rule_id: "V0.sealed_attestation",
        };
        let receipt = build_v1_2(&ReceiptV12BuildInput {
            base: ReceiptBuildInput {
                params: &params,
                verdict: &verdict,
                policy_hash: "attestation",
                counters: &TurnCounters::default(),
                ts: "2026-12-22T00:00:00Z",
                kid: &kid,
                seq: sequence,
                prev_hash: &previous,
                decided_by: DecidedBy::Protocol,
                final_outcome: serde_json::json!({ "kindCode": ReceiptKind::DomainAttestation.code() }),
                breaker_open: false,
                redaction: "hash-only",
            },
            kind: ReceiptKind::DomainAttestation,
            decision_ref: None,
            posture_ref: None,
            gap: None,
        });
        let signed = sign_with_spi(&signer, receipt).expect("sign continuation");
        previous = signed.payload_sha256.clone();
        store.append(&signed).expect("append continuation");
    }
}

/// F5 exit: 2-of-3 witness quorum verified offline, split view detected,
/// operator delete fails, and `checkpoint.note` travels with the bundle.
#[test]
fn quorum_publisher_split_view_and_worm_delete_failure() {
    let dir = scratch("quorum");
    let state = dir.join("state");
    let log = common::real_log(&state, 5);
    let mut publisher = three_operators();
    let export = export_bundle(
        &log,
        "tenant-acme",
        &ReceiptSelection::Last,
        Some(&mut publisher),
    )
    .expect("quorum-signed export");
    let note = export
        .checkpoint_note
        .clone()
        .expect("a cosigned checkpoint note");
    let lines: Vec<&str> = note.lines().collect();
    assert_eq!(
        lines.len(),
        8,
        "3 body lines + blank + log signature + 3 witness cosignatures"
    );
    assert!(lines[0].starts_with("nexus-zt.log/"));
    assert!(!lines[0].contains("tenant-acme"));
    assert_eq!(lines[1], "5");
    assert!(lines[3].is_empty(), "blank separator");
    assert!(lines[4].starts_with('\u{2014}'), "log signature line");
    assert!(
        lines[5..].iter().all(|line| line.starts_with('\u{2014}')),
        "witness cosignatures start with em-dash"
    );
    assert_eq!(export.tsa_token.as_deref(), Some(note.as_bytes()));

    // The note is written as an additive file in the bundle directory.
    let out = dir.join("bundle");
    export.write(&out).expect("write bundle");
    assert_eq!(
        fs::read_to_string(out.join("checkpoint.note")).expect("note file"),
        note
    );

    // A WORM witness records the published checkpoint with COMPLIANCE
    // retention; the installation operator has no delete/overwrite API.
    let mut worm = WormWitness::new(
        dir.join("witness"),
        RetentionPolicy::compliance(unix_now() + 86_400),
    )
    .expect("worm");
    worm.append(&WitnessRecord {
        log_id: "tenant-acme".to_owned(),
        tree_size: export.tree_size,
        root: nexus_acp::encode_hex(&export.root),
        token: nexus_acp::encode_hex(export.tsa_token.as_deref().expect("token")),
    })
    .expect("append");
    let audit: WormAudit = worm.audit().expect("audit");
    assert_eq!(audit.records, 1);
    assert_eq!(audit.intact, 1);
    assert!(audit.is_intact());

    // Attempting to remove the published checkpoint file either fails on the
    // read-only attribute or is caught by the manifest SHA-256 audit.
    let record_file = fs::read_dir(worm.directory())
        .expect("witness dir")
        .flatten()
        .map(|entry| entry.path())
        .find(|path| path.extension().is_some_and(|ext| ext == "json"))
        .expect("published record file");
    let delete_result = fs::remove_file(&record_file);
    if delete_result.is_ok() {
        let audit = worm.audit().expect("audit after forced delete");
        assert!(!audit.is_intact(), "out-of-band deletion is detected");
        assert!(!audit.missing.is_empty());
    } else {
        assert!(
            worm.audit().expect("audit").is_intact(),
            "the operator cannot delete a published checkpoint"
        );
    }

    // Split view: two witnesses signing different roots for the same
    // tree_size must be detected and rejected.
    let forked = Checkpoint {
        tree_size: export.tree_size,
        root: [0xff; 32],
    };
    let error = publisher
        .publish("tenant-acme", &forked)
        .expect_err("a forked root at the same size fails");
    assert!(matches!(error, QuorumError::SplitView { .. }), "{error:?}");

    let _ = fs::remove_dir_all(&dir);
}

/// F5 exit: backup/restore on a simulated crash with actual RPO/RTO numbers
/// reported against the 15 min / 4 h targets, plus key custody and
/// crypto-shredding.
#[test]
fn backup_restore_rpo_rto_and_crypto_shredding() {
    let dir = scratch("restore");
    let state = dir.join("state");
    let scope = TenantScope::for_tenant(&state, "tenant-acme").expect("scope");
    let log = common::real_log(scope.directory(), 4);
    let receipts_at_backup = line_count(&log);
    assert_eq!(receipts_at_backup, 4);
    let last_receipt: serde_json::Value = serde_json::from_str(
        fs::read_to_string(&log)
            .expect("log")
            .lines()
            .last()
            .expect("a receipt"),
    )
    .expect("receipt JSON");
    let previous = last_receipt["payloadSha256"].as_str().expect("hash");

    let payload_store = PayloadStore::open(&scope).expect("open payload store");
    let canonical = b"{\"temperature_milli_c\":3500}";
    let salt = fresh_salt();
    let commitment = payload_commitment(&salt, canonical);
    payload_store
        .store("receipt-1", &salt, canonical)
        .expect("store payload");
    let dek_id = payload_store.dek_id().to_owned();
    drop(payload_store);

    let kms = LocalFileKms::new(dir.join("keys")).expect("local kms");
    let kms_pub = kms.public_key_bytes("tenant-acme").expect("kms key");

    let backup_start = Instant::now();
    let report = create_backup(&state, &dir.join("backup")).expect("create backup");
    let backup_elapsed = backup_start.elapsed();
    assert!(report.bytes > 0);

    // Writes after the backup are the RPO loss window: 3 receipts that the
    // crash will lose, plus the measured wall-clock time between backup and
    // simulated crash.
    let post_backup_start = Instant::now();
    append_receipts(scope.directory(), 4, previous, 3);
    let wall_between_backup_and_crash = post_backup_start.elapsed();
    let lost_receipts = line_count(&log) - receipts_at_backup;
    assert_eq!(lost_receipts, 3);

    // Simulated crash: the state directory disappears.
    fs::remove_dir_all(&state).expect("simulate crash");
    assert!(!state.exists());

    // Restore from the last backup; RTO is measured over the actual restore
    // plus receipt-chain verification inside `restore_backup`.
    let restored = restore_backup(&dir.join("backup"), &state).expect("restore");
    let rto = restored.elapsed;
    assert_eq!(restored.files, report.manifest.entries.len());
    assert_eq!(line_count(&log), receipts_at_backup);
    assert!(
        ReceiptStore::new(&log).recover_chains().is_ok(),
        "restored receipt chain recovers"
    );
    let restored_scope = TenantScope::for_tenant(&state, "tenant-acme").expect("restored scope");
    let reopened = PayloadStore::open(&restored_scope).expect("open restored payload store");
    assert_eq!(reopened.dek_id(), dek_id);
    let retained = reopened
        .read("receipt-1")
        .expect("read restored payload")
        .expect("kept");
    assert_eq!(retained.canonical, canonical);
    assert_eq!(
        payload_commitment(&retained.salt, &retained.canonical),
        commitment
    );
    drop(reopened);
    let restored_kms = LocalFileKms::new(dir.join("keys")).expect("reopen kms");
    assert_eq!(
        restored_kms.public_key_bytes("tenant-acme").expect("key"),
        kms_pub
    );

    // Report actual measurements against the initial blueprint targets.
    // The 60 s scheduled backup cadence is an explicit *policy assumption* of
    // the simulation: production RPO still needs a real scheduler and SLO
    // measurement, which cannot be closed locally.
    let simulated_rpo_secs = 60u64;
    assert!(simulated_rpo_secs <= RPO_TARGET_SECS);
    assert!(rto <= Duration::from_secs(RTO_TARGET_SECS));
    eprintln!(
        "F5 restore simulation: backup {backup_elapsed:?} ({} files, {} bytes); \
         RPO policy {simulated_rpo_secs}s / target {}s, wall between backup and crash \
         {wall_between_backup_and_crash:?}, confirmed loss {lost_receipts} receipts; \
         measured RTO {} ms / target {}s ({} files, {} logs recovered)",
        report.manifest.entries.len(),
        report.bytes,
        RPO_TARGET_SECS,
        rto.as_millis(),
        RTO_TARGET_SECS,
        restored.files,
        restored.logs_recovered,
    );

    // Crypto-shredding on the restored state: destroy the tenant data key so
    // the encrypted sidecar can no longer be opened, while the salted receipt
    // commitment remains intact.
    let destroyed = shred_tenant_data_key(&restored_scope).expect("shred data key");
    assert_eq!(destroyed, dek_id);
    let after_shred = PayloadStore::open(&restored_scope).expect("reopen with a new key");
    assert_ne!(after_shred.dek_id(), destroyed);
    assert!(matches!(
        after_shred.read("receipt-1"),
        Err(PayloadError::Crypto(_))
    ));
    assert_eq!(payload_commitment(&retained.salt, canonical), commitment);

    // Key custody seam: destroying a KMS-managed key rotates it and makes the
    // previous public key unavailable.
    restored_kms
        .destroy("tenant-acme")
        .expect("destroy kms key");
    assert_ne!(
        restored_kms
            .public_key_bytes("tenant-acme")
            .expect("new key"),
        kms_pub
    );

    let _ = fs::remove_dir_all(&dir);
}

/// The bash verifier checks the C2SP note offline against Rust-produced
/// witness cosignatures and refuses a tampered note.
#[test]
fn bash_verifier_checks_the_rust_checkpoint_note_offline() {
    use std::process::Command;

    fn bash() -> Option<PathBuf> {
        let candidates: Vec<PathBuf> = if cfg!(windows) {
            vec![
                PathBuf::from(r"C:\Program Files\Git\bin\bash.exe"),
                PathBuf::from(r"C:\Program Files (x86)\Git\bin\bash.exe"),
            ]
        } else {
            vec![PathBuf::from("bash")]
        };
        candidates.into_iter().find(|candidate| {
            Command::new(candidate)
                .args(["-c", "uname -s 2>/dev/null || echo unknown"])
                .output()
                .map(|output| {
                    let system = String::from_utf8_lossy(&output.stdout).to_lowercase();
                    !cfg!(windows) || system.contains("mingw") || system.contains("msys")
                })
                .unwrap_or(false)
        })
    }

    let Some(bash) = bash() else {
        eprintln!("skipped: no usable bash (Git Bash on Windows)");
        return;
    };
    let dir = scratch("bash-note");
    let state = dir.join("state");
    let log = common::real_log(&state, 4);
    let mut publisher = three_operators();
    let export = export_bundle(
        &log,
        "tenant-acme",
        &ReceiptSelection::Last,
        Some(&mut publisher),
    )
    .expect("quorum export");
    let out = dir.join("bundle");
    export.write(&out).expect("write bundle");
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    fs::copy(
        repo.join("scripts/anchor/verify-bundle.sh"),
        out.join("verify-bundle.sh"),
    )
    .expect("copy verifier");
    let note = export.checkpoint_note.expect("note");
    let keys_dir = out.join("witness-keys");
    fs::create_dir_all(&keys_dir).expect("keys dir");
    for line in note.lines().skip(5) {
        let witness = line
            .strip_prefix("\u{2014} ")
            .expect("signature line")
            .split_once(' ')
            .expect("name and signature")
            .0;
        let seed = match witness {
            "w-a" => [1u8; 32],
            "w-b" => [2u8; 32],
            "w-c" => [3u8; 32],
            other => panic!("unexpected witness {other}"),
        };
        let public = nexus_crypto::Ed25519ReceiptSigner::from_bytes(&seed).public_key_bytes();
        fs::write(
            keys_dir.join(format!("{witness}.hex")),
            nexus_acp::encode_hex(&public),
        )
        .expect("witness pubkey");
    }
    let run = || {
        let output = Command::new(&bash)
            .arg(
                out.join("verify-bundle.sh")
                    .to_string_lossy()
                    .replace('\\', "/"),
            )
            .arg(out.to_string_lossy().replace('\\', "/"))
            .output()
            .expect("run verify-bundle.sh");
        (
            output.status.success(),
            format!(
                "{}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            ),
        )
    };
    let (ok, text) = run();
    assert!(ok, "verify-bundle.sh failed on a valid note:\n{text}");
    assert!(
        text.contains("cosignatures verified offline"),
        "expected offline cosignature verification in:\n{text}"
    );

    // A tampered note root fails the root-binding check.
    let note_path = out.join("checkpoint.note");
    let mut lines: Vec<String> = note.lines().map(str::to_owned).collect();
    let mut bytes =
        nexus_gateway::anchor::checkpoint_note::b64_decode(&lines[2]).expect("root base64");
    bytes[0] ^= 0x01;
    lines[2] = nexus_gateway::anchor::checkpoint_note::b64_encode(&bytes);
    fs::write(&note_path, format!("{}\n", lines.join("\n"))).expect("tamper note");
    let (ok, text) = run();
    assert!(!ok, "a tampered checkpoint note was accepted:\n{text}");
    assert!(text.contains("FAIL"), "{text}");

    let _ = fs::remove_dir_all(&dir);
}
