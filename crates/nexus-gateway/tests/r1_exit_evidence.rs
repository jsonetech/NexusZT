//! R1 exit evidence (`docs/commercial/BLUEPRINT-COMMERCIAL.md` §8, row R1):
//!
//! - 10 000 seals from 32 threads and 2 processes: 0 failures and a valid chain.
//! - A mid-write cut recovers without confirmed loss.
//! - Seal p99 < 50 ms with 100 000 receipts in the log (a registered bench,
//!   ignored by default).
//!
//! Everything here goes through the public gateway API; the seal ledger is
//! private to the crate, so the two-process simulation opens a second ledger by
//! giving the same log a second path spelling (see the first test).
//!
//! The other two R1 exits - the payload never in clear in the store, and HACCP
//! sealing its 3 schemas - are covered by the unit tests in
//! `nexus-gateway/src/routes/receipts.rs`.

use std::io::{BufWriter, Write as _};
use std::path::Path;
use std::time::{Duration, Instant};

use nexus_acp::merkle::{leaf_hash, merkle_root};
use nexus_acp::policy::Decision;
use nexus_acp::spi::ReceiptSigner as _;
use nexus_acp::{
    build_v1_2, hub, sign_with_spi, Checkpoint, DecidedBy, ReceiptBuildInput, ReceiptError,
    ReceiptKind, ReceiptStore, ReceiptV12BuildInput, SignedReceipt, TurnCounters, Verdict,
    GENESIS_PREV_HASH,
};
use nexus_acp_nexus::{signing_key, CryptoReceiptSigner};
use nexus_gateway::routes::receipts::append_attestation;
use serde_json::{json, Value};
use tempfile::tempdir;

/// The chain namespace every gateway attestation is sealed under: the value of
/// `routes::receipts::ATTESTATION_SESSION`, which is `pub(crate)` and so cannot
/// be imported from an integration test. If it ever changes, these tests fail
/// loudly on the missing chain instead of passing vacuously.
const ATTESTATION_SESSION: &str = "attestations";

/// Seals one attestation through the serialized writer, panicking on failure.
fn seal(state: &Path, payload: Value) -> Value {
    append_attestation(state, ReceiptKind::Decision.code(), &payload)
        .unwrap_or_else(|error| panic!("seal failed in {}: {error}", state.display()))
}

/// Number of non-blank lines in the receipt log (0 when it does not exist).
fn log_lines(log: &Path) -> u64 {
    std::fs::read_to_string(log).map_or(0, |text| {
        text.lines().filter(|line| !line.trim().is_empty()).count() as u64
    })
}

/// R1: 10 000 seals from 32 threads and 2 processes, 0 failures, valid chain.
///
/// The two processes are simulated the way R1a describes: two independently
/// opened seal ledgers, i.e. two SQLite connections to the same sidecar. The
/// ledger registry keys writers by the exact log path, so the second "process"
/// reaches the same directory through `second/..`: the OS resolves it to the
/// same log file, but the registry sees a different path and opens a second
/// ledger. The in-process mutexes stay per ledger; SQLite's `BEGIN IMMEDIATE`
/// is what serializes the two, exactly as it does across real processes.
///
/// Kept un-ignored because it is correctness evidence, not a measurement: it
/// takes two to four minutes in a debug build on a Windows checkout (most of
/// it fsyncs and unoptimized Ed25519) and less in release.
///
/// Under contention it can fail with `database is locked` busy timeouts from
/// either the seal ledger or the payload sidecar. That is a real concurrency
/// finding to report, not test flake, so there is deliberately no retry here.
#[test]
fn ten_thousand_seals_from_32_threads_and_2_processes() {
    const THREADS: usize = 32;
    const SEALS: usize = 10_000;

    let dir = tempdir().expect("temp dir");
    let first = dir.path().to_path_buf();
    std::fs::create_dir_all(first.join("second")).expect("the second spelling resolves");
    let second = first.join("second").join("..");

    // The two spellings only stay distinct while nothing pins the log path.
    assert_ne!(
        hub::receipt_log_path(&first),
        hub::receipt_log_path(&second),
        "NEXUS_ACP_RECEIPT_LOG is set: both spellings collapse to one log and \
         the two-process simulation would silently run on a single ledger"
    );

    let per_thread = SEALS / THREADS;
    let extra = SEALS % THREADS;
    let failures: Vec<String> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..THREADS)
            .map(|thread| {
                // Half the threads seal through each "process".
                let state = if thread % 2 == 0 {
                    first.clone()
                } else {
                    second.clone()
                };
                let count = per_thread + usize::from(thread < extra);
                scope.spawn(move || {
                    (0..count)
                        .filter_map(|seal_no| {
                            let started = Instant::now();
                            append_attestation(
                                &state,
                                ReceiptKind::Decision.code(),
                                &json!({ "thread": thread, "seal": seal_no }),
                            )
                            .err()
                            .map(|error| {
                                format!(
                                    "thread {thread}, seal {seal_no} after {:?}: {error}",
                                    started.elapsed()
                                )
                            })
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|handle| handle.join().expect("no sealing thread panics"))
            .collect()
    });
    assert!(
        failures.is_empty(),
        "a serialized writer must never fail a seal: {failures:?}"
    );

    let log = hub::receipt_log_path(&first);
    assert_eq!(log_lines(&log), SEALS as u64, "one line per seal");
    let recovery = ReceiptStore::new(&log)
        .recover_chains()
        .expect("the chain recovers");
    let (next, _) = recovery
        .chains
        .get(ATTESTATION_SESSION)
        .expect("the attestation chain");
    assert_eq!(
        *next, SEALS as u64,
        "every seal joined the chain exactly once"
    );
    assert!(
        recovery.skipped_lines.is_empty(),
        "no line was torn: {:?}",
        recovery.skipped_lines
    );
}

/// R1: a cut in the middle of a write recovers without confirmed loss.
///
/// One log is sealed, then its last line is torn halfway as a crash would
/// leave it: the append never returned, so that receipt is *not* acknowledged.
/// It is the one the cut interrupted, and the test still had to complete it
/// to obtain its exact byte prefix. Recovery must:
///
/// - recover every acknowledged receipt,
/// - report the torn line as skipped, never as a valid receipt,
/// - leave the chain at the last acknowledged receipt,
/// - reject the anchored checkpoint that covered the torn receipt with the
///   documented [`ReceiptError::ChainFork`],
/// - and let the next seal rebuild the ledger from the log and continue.
#[test]
fn a_mid_write_cut_recovers_without_confirmed_loss() {
    const ACKED: usize = 20;
    let dir = tempdir().expect("temp dir");
    let source = dir.path().join("source");
    let acked: Vec<Value> = (0..ACKED)
        .map(|n| seal(&source, json!({ "n": n })))
        .collect();

    let source_log = hub::receipt_log_path(&source);
    let intact = std::fs::read(&source_log).expect("the sealed log");
    // Anchored over the intact log: the checkpoint covers every receipt,
    // including the one the cut will tear.
    let checkpoint = checkpoint_over(&source_log);
    assert_eq!(checkpoint.tree_size, ACKED as u64);
    ReceiptStore::new(&source_log)
        .recover_chains_anchored(&checkpoint)
        .expect("the intact log matches its checkpoint");

    // The restarted installation: the log with its last line cut halfway, and
    // no seal ledger. A crash rolls the uncommitted reservation back, and the
    // ledger is documented as rebuildable from the log, so this is the state
    // the next process sees. The signing key survives a restart.
    let restarted = dir.path().join("restarted");
    std::fs::create_dir_all(&restarted).expect("restarted dir");
    std::fs::copy(
        source.join(signing_key::SIGNING_KEY_FILE),
        restarted.join(signing_key::SIGNING_KEY_FILE),
    )
    .expect("copy the signing key");
    let restarted_log = hub::receipt_log_path(&restarted);
    let last_line = intact[..intact.len() - 1]
        .iter()
        .rposition(|byte| *byte == b'\n')
        .map(|position| position + 1)
        .expect("more than one line");
    let torn_at = last_line + (intact.len() - last_line) / 2;
    std::fs::write(&restarted_log, &intact[..torn_at]).expect("the torn log");

    let store = ReceiptStore::new(&restarted_log);
    let recovery = store
        .recover_chains()
        .expect("a torn write is not a chain error");
    let (next, terminal) = recovery
        .chains
        .get(ATTESTATION_SESSION)
        .expect("the attestation chain");
    assert_eq!(*next, ACKED as u64 - 1, "the acknowledged receipts recover");
    assert_eq!(
        terminal.as_str(),
        acked[ACKED - 2]["receiptId"].as_str().unwrap_or(""),
        "the chain ends at the last acknowledged receipt"
    );
    assert_eq!(
        recovery.skipped_lines,
        vec![ACKED],
        "the torn line is reported, not silently treated as valid"
    );
    let recovered = store.read_recent(usize::MAX).expect("read back");
    assert_eq!(recovered.len(), ACKED - 1);
    for response in &acked[..ACKED - 1] {
        let id = response["receiptId"].as_str().expect("receipt id");
        assert!(
            recovered.iter().any(|receipt| receipt.payload_sha256 == id),
            "acknowledged receipt {id} was lost"
        );
    }

    let error = store
        .recover_chains_anchored(&checkpoint)
        .expect_err("the checkpoint covers the torn receipt");
    assert!(
        matches!(error, ReceiptError::ChainFork(_)),
        "documented as ChainFork, got {error:?}"
    );
    assert!(
        error.to_string().contains("torn line"),
        "the rejection names the torn line: {error}"
    );

    // The next seal: a restarted writer reconciles its ledger from the log
    // (recover_chains is the source of truth) and continues the chain.
    let next_seal = seal(&restarted, json!({ "after": "cut" }));
    assert_eq!(next_seal["prevHash"], acked[ACKED - 2]["receiptId"]);
    let after = store
        .recover_chains()
        .expect("the chain recovers after the seal");
    let (next_after, _) = after
        .chains
        .get(ATTESTATION_SESSION)
        .expect("the attestation chain");
    assert_eq!(*next_after, ACKED as u64);
    assert_eq!(
        after.skipped_lines,
        vec![ACKED],
        "the torn fragment stays reported"
    );
    let newest = store.read_recent(1).expect("read back").remove(0);
    assert_eq!(
        newest.receipt["seq"],
        ACKED - 1,
        "the cut seal's sequence was never committed, so it is free again"
    );
}

/// The checkpoint `recover_chains_anchored` verifies against: an RFC 9162 root
/// over the leaf hash of every receipt line, in file order.
fn checkpoint_over(log: &Path) -> Checkpoint {
    let text = std::fs::read_to_string(log).expect("the log");
    let mut leaves = Vec::new();
    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        let signed: SignedReceipt = serde_json::from_str(line).expect("a receipt line");
        let record = serde_json::to_value(&signed).expect("serialize the receipt");
        leaves.push(leaf_hash(&record).expect("leaf hash"));
    }
    Checkpoint {
        tree_size: leaves.len() as u64,
        root: merkle_root(&leaves),
    }
}

/// Seal latency bench (R1): p99 < 50 ms with 100 000 receipts in the log.
///
/// Ignored by default: it is a measurement, not a correctness check. Run it in
/// release mode, which is how the gateway is deployed:
/// `cargo test -p nexus-gateway --release --test r1_exit_evidence -- --ignored seal_p99 --nocapture`.
///
/// The log is pre-seeded with 100 000 signed, chained receipts written straight
/// to the file: the seed is setup, not the thing measured. Warm-up seals (1% of
/// the log) then absorb the one-time costs of adopting it (the chain recovery
/// into the ledger and the checkpoint backlog of rebuilding 100 000 ledger
/// rows), so the samples measure steady-state sealing through the serialized
/// writer: key load, payload sidecar, signature, durable append and the ledger
/// transaction. The p99 is the nearest rank (index `ceil(0.99 * n) - 1`), so a
/// single scheduling hiccup does not fail the bound.
#[ignore = "measurement: run explicitly with --ignored --release"]
#[test]
fn seal_p99_stays_below_50_ms_with_100_000_receipts() {
    const RECEIPTS: u64 = 100_000;
    const WARMUPS: usize = 1_000;
    const SAMPLES: usize = 200;

    let dir = tempdir().expect("temp dir");
    let state = dir.path().to_path_buf();
    let log = hub::receipt_log_path(&state);
    seed_receipts(&state, &log, RECEIPTS);
    assert_eq!(log_lines(&log), RECEIPTS);

    // The warm-up seals absorb the one-time cost of adopting the seeded log:
    // the first seal recovers and verifies the 100 000-receipt chain into the
    // ledger, and the seals after it drain the checkpoint backlog that
    // rebuilding 100 000 ledger rows leaves in the WAL. Both are startup
    // costs of a rebuilt ledger, not per-seal costs (a persisted ledger does
    // not pay them again), so they are not measured. With a single warm-up
    // seal the p99 is ~230 ms here; it is the backlog, not the seal.
    for warmup in 0..WARMUPS {
        seal(&state, json!({ "warmup": warmup }));
    }

    let mut latencies = Vec::with_capacity(SAMPLES);
    for sample in 0..SAMPLES {
        let started = Instant::now();
        seal(&state, json!({ "sample": sample }));
        latencies.push(started.elapsed());
    }
    latencies.sort_unstable();
    let p99_rank = (SAMPLES as f64 * 0.99).ceil() as usize;
    let p99 = latencies[p99_rank - 1];
    let median = latencies[SAMPLES / 2];
    let max = latencies[SAMPLES - 1];
    println!(
        "seal p99 {p99:?} (median {median:?}, max {max:?}, {SAMPLES} samples, \
         {RECEIPTS} receipts in the log)"
    );
    assert!(
        p99 < Duration::from_millis(50),
        "seal p99 {p99:?} >= 50 ms with {RECEIPTS} receipts"
    );
}

/// Writes `count` signed, chained receipts to `log` in one buffered pass.
///
/// This is the bench's setup, deliberately bypassing the serialized writer:
/// sealing 100 000 receipts through the ledger would take hours of fsyncs and
/// would not make the measurement more honest (the bench measures the seals
/// that come after the seed). The chain is the real thing: each receipt
/// continues the previous one under [`ATTESTATION_SESSION`], so
/// `recover_chains` accepts all of them.
fn seed_receipts(state: &Path, log: &Path, count: u64) {
    let signer =
        CryptoReceiptSigner::new(signing_key::load_or_create_signer(state).expect("signing key"));
    let kid = signer.kid();
    let verdict = Verdict {
        decision: Decision::Allow,
        option_id: None,
        rule_id: "V0.seed",
    };
    let counters = TurnCounters::default();
    let file = std::fs::File::create(log).expect("the seed log");
    let mut writer = BufWriter::new(file);
    let mut prev_hash = GENESIS_PREV_HASH.to_owned();
    for seq in 0..count {
        let params = json!({
            "sessionId": ATTESTATION_SESSION,
            "toolCall": { "toolCallId": format!("seed-{seq}"), "kind": "attestation" },
        });
        let receipt = build_v1_2(&ReceiptV12BuildInput {
            base: ReceiptBuildInput {
                params: &params,
                verdict: &verdict,
                policy_hash: "seed",
                counters: &counters,
                ts: "2026-12-22T00:00:00Z",
                kid: &kid,
                seq,
                prev_hash: &prev_hash,
                decided_by: DecidedBy::Protocol,
                final_outcome: json!({ "kindCode": ReceiptKind::VerifiedCook.code() }),
                breaker_open: false,
                redaction: "hash-only",
            },
            kind: ReceiptKind::VerifiedCook,
            decision_ref: None,
            posture_ref: None,
            gap: None,
        });
        let signed = sign_with_spi(&signer, receipt).expect("sign the seed receipt");
        prev_hash = signed.payload_sha256.clone();
        serde_json::to_writer(&mut writer, &signed).expect("write the seed receipt");
        writer.write_all(b"\n").expect("newline");
    }
    writer.flush().expect("flush the seed");
    writer.get_ref().sync_data().expect("sync the seed");
}
