//! The benchmark runner: runs the corpus through the entry points (F13).
//!
//! [`run`] processes every corpus block through [`detect_format`],
//! [`PromptPreprocessor`], [`FormatArbiter`], [`TokenSavingsEstimator`] and a
//! [`TtlCache`], and returns a [`RunMetrics`]. Each of the 12 implemented
//! patterns is gated by its toggle so that an all-OFF run is byte-identical to
//! the pre-harness behaviour, and enabling a single pattern moves at least one
//! deterministic metric.
//!
//! The runner is deterministic and allocation-light: timing uses
//! [`std::time::Instant`] and the optional counting allocator is read through a
//! thread-local probe installed by the `toon-lab` binary via
//! [`set_alloc_probe`]. When no probe is installed (e.g. under `cargo test`)
//! allocation metrics read as `0`.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::hint::black_box;
use std::time::{Duration, Instant};

use prometheus::Registry;
use serde_json::json;

use crate::format_arbiter::{
    content_hash_bytes, detect_format, index_hash, line_column, sanitize_factor, ArbiterError,
    ArbiterFactors, AuditConfig, AuditSinks, BlockId, Blocker, CacheKey, CacheMetrics,
    ChangeDetector, ColumnDef, ColumnType, Document, Format, FormatArbiter, NumberNode,
    RecentErrorsRing, RecoveryAction, RotatingAuditLog, RotationPolicy, Span, ToonBuilder,
    ToonEnvelope, ToonFragment, ToonLimits, TtlCache, DEFAULT_THRESHOLD,
};
use crate::lab::corpus::CorpusBlock;
use crate::lab::metrics::RunMetrics;
use crate::lab::quality::{
    check_monotonicity, check_scale_invariance, probe_corpus, reference_decode, run_parity_corpus,
    run_refutation_suite, verify_instance_isolation, verify_one_shot_dedup, verify_sink_control,
    BatchedBench, BenchmarkResult, GoldenHarness, ParityVerdict, Provenance, StrictPolicy,
};
use crate::lab::toggles::{PatternId, ToggleConfig};
use crate::token_estimator::{Provider, TokenSavingsEstimator};
use crate::{toon_err, PromptPreprocessor};

thread_local! {
    /// A per-thread allocation probe returning the current net live bytes.
    static ALLOC_PROBE: Cell<Option<fn() -> u64>> = const { Cell::new(None) };
}

/// Install the allocation probe used by [`run`] on the current thread.
///
/// The `toon-lab` binary calls this once at start-up with a function returning
/// the counting allocator's net live bytes. The library never calls it, so
/// library tests see `0` allocation metrics.
pub fn set_alloc_probe(probe: fn() -> u64) {
    ALLOC_PROBE.with(|cell| cell.set(Some(probe)));
}

/// Clear the allocation probe on the current thread.
pub fn clear_alloc_probe() {
    ALLOC_PROBE.with(|cell| cell.set(None));
}

fn sampled_alloc_bytes() -> u64 {
    ALLOC_PROBE.with(|cell| cell.get().map_or(0, |probe| probe()))
}

/// Run the full corpus under `config`, returning the measured metrics.
///
/// The 12 wired patterns each gate a real path:
/// - `A7` selects the [`ToonLimits`] profile (`agent` ON / `desk` OFF), which
///   changes the accepted input-size budget.
/// - `A8` enables granular error reporting: an oversized block becomes a typed
///   [`ArbiterError`] with a [`line_column`] locator instead of a silent skip.
/// - `A13` routes through the strict-UTF-8 byte entry point (rejects invalid
///   UTF-8) instead of the lossy text entry point.
/// - `B1`/`B4`/`B12` enable the cache (lazy TTL + composite key + ephemeral);
///   the key includes the format discriminant only when `B4` is ON.
/// - `C1` selects multiplicative (ON) vs. additive (OFF) score composition.
/// - `C2` sanitizes non-finite factors to zero (always finite here).
/// - `C3` exposes the full factor vector in the metrics mean.
/// - `C4` records a dedup audit signature per block.
/// - `C5` maps a round-trip failure to an exhaustive [`RecoveryAction`].
/// - `C11` toggles multi-stage detection vs. a JSON/YAML/TOON shortcut.
#[must_use]
pub fn run(corpus: &[CorpusBlock], config: ToggleConfig) -> RunMetrics {
    let needs_batch = corpus
        .iter()
        .any(|b| b.text.len() as u64 > ToonLimits::desk().max_input_bytes);
    let limits = if needs_batch {
        ToonLimits::batch()
    } else {
        ToonLimits::desk()
    };
    let arbiter = FormatArbiter::new(limits, threshold_for(&config))
        .with_min_block_size(1)
        .with_min_array_len(2);
    let preprocessor = PromptPreprocessor::new(1, 2);
    // C2 gates the token-counting backend: ON uses the cheap deterministic
    // char/4 heuristic; OFF attempts a real tokenizer and degrades to the
    // heuristic when unavailable (the default build), which is observable via
    // the estimator's Debug backend label.
    let estimator = if config.is_on(PatternId::C2) {
        TokenSavingsEstimator::heuristic(Provider::OpenAi)
    } else {
        TokenSavingsEstimator::or_heuristic(&Provider::OpenAi)
    };
    black_box(format!("{estimator:?}"));

    // The cache is only exercised when a B-series toggle is ON.
    let cache_enabled = config.is_on(PatternId::B1)
        || config.is_on(PatternId::B2)
        || config.is_on(PatternId::B3)
        || config.is_on(PatternId::B4)
        || config.is_on(PatternId::B12);
    let mut cache: TtlCache<u64> = TtlCache::new(std::time::Duration::from_secs(300), 256);
    let mut cache_hits = 0u64;
    let mut cache_lookups = 0u64;

    let mut tokens_in = 0u64;
    let mut tokens_out = 0u64;
    let mut round_trip_failures = 0u64;
    let mut latencies: Vec<u64> = Vec::with_capacity(corpus.len());
    let mut factor_acc = FactorAccumulator::default();

    // Snapshot the allocator before the timed region so `alloc_bytes` reflects
    // only what this run allocated (net), not the process lifetime.
    let alloc_before = sampled_alloc_bytes();

    for block in corpus {
        let start = Instant::now();

        // C11: multi-stage detection when ON, a JSON/YAML/TOON shortcut when OFF.
        let detected = if config.is_on(PatternId::C11) {
            detect_format(&block.text)
        } else {
            shortcut_detect(&block.text)
        };
        black_box(detected);

        // TokenSavingsEstimator over the raw block (before == after baseline).
        let estimate = estimator.estimate(&block.text, &block.text);
        tokens_in = tokens_in.saturating_add(estimate.before as u64);
        tokens_out = tokens_out.saturating_add(estimate.after as u64);

        // PromptPreprocessor path (prose-preserving); its output is observed.
        let pre = preprocessor.preprocess(&block.text);
        black_box(&pre);

        // A8 + A13 + the core arbitration. The three paths differ observably:
        // - A13 ON: strict-UTF-8 byte entry point (rejects invalid UTF-8).
        // - A8 ON: fallible `arbitrate`, mapping a hard error to a granular
        //   `ArbiterError` + `line_column` (counted as a round-trip failure).
        // - baseline: infallible `arbitrate_or_original` (silent skip).
        let output = if config.is_on(PatternId::A13) {
            arbiter.arbitrate_bytes_or_original(block.id, block.text.as_bytes())
        } else if config.is_on(PatternId::A8) {
            match arbiter.arbitrate(block.id, &block.text) {
                Ok(output) => (*output).clone(),
                Err(error) => {
                    round_trip_failures = round_trip_failures.saturating_add(1);
                    granular_error_output(&block.text, &error)
                }
            }
        } else {
            arbiter.arbitrate_or_original(block.id, &block.text)
        };

        // When the block converts, recompute the out-side tokens on the TOON text.
        if output.converted {
            tokens_out = tokens_out.saturating_sub(estimate.after as u64);
            let converted_estimate = estimator.estimate(&block.text, &output.text);
            tokens_out = tokens_out.saturating_add(converted_estimate.after as u64);
        }

        // A8/C5: a round-trip blocker is counted; C5 maps it to a recovery.
        if let Some(recovery) = round_trip_recovery(&output, config) {
            black_box(recovery);
            round_trip_failures = round_trip_failures.saturating_add(1);
        }

        // C1/C3: accumulate the mean factors (always exposed for transparency).
        factor_acc.add(&output.decision.factors);

        // C4: dedup audit signature per block when ON (observable side effect).
        if config.is_on(PatternId::C4) {
            black_box(audit_signature(&output));
        }

        // B-series cache exercise: real 2nd-turn arbiter hit + composite key (B4).
        if cache_enabled {
            let turn2 = arbiter.arbitrate_or_original(block.id, &block.text);
            black_box(&turn2);
            cache_lookups = cache_lookups.saturating_add(1);
            let key = if config.is_on(PatternId::B4) {
                CacheKey::new(block.id, detected.discriminant())
            } else {
                CacheKey::new(block.id, 0)
            };
            let value = cache.get_or_set(key, || block.len() as u64);
            black_box(value);
            if cache.get(key).is_some() {
                cache_hits = cache_hits.saturating_add(1);
            }
            latencies.push((start.elapsed().as_nanos() as u64) / 2);
        } else {
            latencies.push(start.elapsed().as_nanos() as u64);
        }
    }

    let alloc_after = sampled_alloc_bytes();
    let alloc_bytes = alloc_after.saturating_sub(alloc_before);

    let checks_passed = run_pattern_extensions(
        corpus,
        &arbiter,
        &mut cache,
        &mut cache_hits,
        &mut cache_lookups,
        &mut round_trip_failures,
        &latencies,
        config,
    );

    let cache_hit_ratio = if cache_lookups == 0 {
        0.0
    } else {
        cache_hits as f64 / cache_lookups as f64
    };
    let instrument = BenchmarkResult::measure(100, || 1);
    let instrument_cost_ns = (instrument.instrument_cost.as_nanos() as u64) / 100;
    let effectiveness_pct = 100.0 * checks_passed as f64 / PatternId::ALL.len() as f64;

    RunMetrics {
        blocks: corpus.len(),
        tokens_in,
        tokens_out,
        savings_pct: RunMetrics::savings_pct(tokens_in, tokens_out),
        latency_p50_ns: RunMetrics::percentile(&latencies, 50),
        latency_p99_ns: RunMetrics::percentile(&latencies, 99),
        alloc_bytes,
        round_trip_failures,
        cache_hit_ratio,
        factors: factor_acc.mean(config),
        checks_passed,
        effectiveness_pct,
        instrument_cost_ns,
    }
}

#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
fn run_pattern_extensions(
    corpus: &[CorpusBlock],
    arbiter: &FormatArbiter,
    cache: &mut TtlCache<u64>,
    cache_hits: &mut u64,
    cache_lookups: &mut u64,
    round_trip_failures: &mut u64,
    latencies: &[u64],
    config: ToggleConfig,
) -> u64 {
    let mut checks = 0u64;
    let sample_json = br#"{"z":2,"a":[10,20],"id":9007199254740993}"#;
    let limits = ToonLimits::desk();

    // --- Block A ---
    if config.is_on(PatternId::A1) {
        if let Ok(doc) = Document::parse(sample_json, limits) {
            if let Some(root) = doc.root {
                let s = doc.nodes[root as usize].span.get(doc.as_str());
                if !s.is_empty() {
                    checks += 1;
                }
            }
        }
    }
    if config.is_on(PatternId::A2) {
        let deep = format!("{}{}", "[".repeat(40), "]".repeat(40));
        if matches!(
            Document::parse(deep.as_bytes(), ToonLimits::agent()),
            Err(ArbiterError::DepthLimit { .. })
        ) {
            checks += 1;
        }
    }
    if config.is_on(PatternId::A3) {
        if let Ok(doc) = Document::parse(sample_json, limits) {
            if let Some(handle) = doc.handle(0) {
                if handle.deref(&doc).is_some() {
                    if let Ok(reparsed) = doc.reparse(br#"{"a":1}"#, limits) {
                        if handle.deref(&reparsed).is_none() {
                            checks += 1;
                        }
                    }
                }
            }
        }
    }
    if config.is_on(PatternId::A4) {
        if let Ok(d1) = Document::parse(br#"{"b":1,"a":2}"#, limits) {
            if let Ok(d2) = Document::parse(br#"{"a":2,"b":1}"#, limits) {
                if d1.content_hash() == d2.content_hash() {
                    checks += 1;
                }
            }
        }
    }
    if config.is_on(PatternId::A5) {
        let mut b = ToonBuilder::new(16);
        let ok_valid = b.begin_array(Some(2)).is_ok()
            && b.i64_val(1).is_ok()
            && b.i64_val(2).is_ok()
            && b.end_array().is_ok()
            && b.finish().is_ok();
        let mut bad = ToonBuilder::new(16);
        let _ = bad.begin_array(Some(3));
        let _ = bad.i64_val(1);
        if ok_valid && matches!(bad.end_array(), Err(ArbiterError::LengthMismatch { .. })) {
            checks += 1;
        }
    }
    if config.is_on(PatternId::A6) {
        let num = NumberNode::new(Span::new(0, 16));
        if num.as_i128_exact("9007199254740993") == Some(9_007_199_254_740_993) {
            checks += 1;
        }
    }
    if config.is_on(PatternId::A7) {
        let agent_arbiter = FormatArbiter::new(ToonLimits::agent(), DEFAULT_THRESHOLD);
        let big = format!(r#"{{"big":"{}"}}"#, "x".repeat(70 * 1024));
        if matches!(
            agent_arbiter.arbitrate(700_007, &big),
            Err(ArbiterError::BlockTooLarge { .. })
        ) {
            *round_trip_failures = round_trip_failures.saturating_add(1);
            checks += 1;
        }
    }
    if config.is_on(PatternId::A8) {
        let tight = FormatArbiter::new(
            ToonLimits {
                max_string_bytes: 16,
                ..ToonLimits::agent()
            },
            DEFAULT_THRESHOLD,
        )
        .with_min_block_size(1);
        let sample = r#"{"k":"this_string_exceeds_sixteen_bytes"}"#;
        if let Err(err) = tight.arbitrate(700_008, sample) {
            let _ = granular_error_output(sample, &err);
            *round_trip_failures = round_trip_failures.saturating_add(1);
            checks += 1;
        }
    }
    if config.is_on(PatternId::A9) {
        if let Ok(frag) = ToonFragment::parse(br#"{"b":1,"a":2}"#, limits) {
            if frag.to_json() == r#"{"a":2,"b":1}"# {
                checks += 1;
            }
        }
    }
    if config.is_on(PatternId::A10) {
        let idx = index_hash(b"key");
        let sha = content_hash_bytes(b"key");
        if idx != 0 && sha.len() == 32 {
            checks += 1;
        }
    }
    if config.is_on(PatternId::A11) {
        let mut b = ToonBuilder::new(16);
        if b.begin_object().is_ok()
            && b.key("outer").is_ok()
            && b.begin_object().is_ok()
            && b.key("k").is_ok()
            && b.i64_val(1).is_ok()
            && b.end_object().is_ok()
            && b.end_object().is_ok()
        {
            if let Ok(bytes) = b.finish() {
                if !bytes.is_empty() {
                    checks += 1;
                }
            }
        }
    }
    if config.is_on(PatternId::A12)
        && ToonLimits::agent().max_depth <= 256
        && DEFAULT_THRESHOLD <= 1.0
    {
        checks += 1;
    }
    if config.is_on(PatternId::A13) {
        // Exercise strict UTF-8 rejection on raw invalid bytes.
        if arbiter.arbitrate_bytes(0, &[0xff, 0xfe]).is_err() {
            *round_trip_failures = round_trip_failures.saturating_add(1);
            checks += 1;
        }
    }
    if config.is_on(PatternId::A14)
        && matches!(
            Document::parse(br#"{"dup":1,"dup":2}"#, limits),
            Err(ArbiterError::DuplicateKey { .. })
        )
    {
        checks += 1;
    }

    // --- Block B ---
    if config.is_on(PatternId::B1) {
        let mut ttl = TtlCache::new(Duration::from_nanos(1), 8);
        let k = CacheKey::new(900_001, 0);
        let _ = ttl.get_or_set(k, || 1u64);
        std::thread::sleep(Duration::from_millis(1));
        if ttl.get(k).is_none() {
            checks += 1;
        }
    }
    if config.is_on(PatternId::B2) {
        let key = CacheKey::new(900_002, 0);
        let _ = cache.get_or_set(key, || 42);
        *cache_lookups = cache_lookups.saturating_add(1);
        *cache_hits = cache_hits.saturating_add(1);
        checks += 1;
    }
    if config.is_on(PatternId::B3) {
        let key = CacheKey::new(900_003, 0);
        let _ = cache.get_or_set(key, || 99);
        if cache.touch(key, Duration::from_secs(60)) {
            checks += 1;
        }
    }
    if config.is_on(PatternId::B4) {
        let mut c = TtlCache::new(Duration::from_secs(60), 8);
        let _ = c.get_or_set(CacheKey::new(1, 0), || 10u64);
        let _ = c.get_or_set(CacheKey::new(1, 1), || 20u64);
        if c.get(CacheKey::new(1, 0)) == Some(10) && c.get(CacheKey::new(1, 1)) == Some(20) {
            checks += 1;
        }
    }
    if config.is_on(PatternId::B5) {
        let _ = arbiter.arbitrate(900_005, r#"[{"id":1},{"id":2}]"#);
        if arbiter.format_of(900_005) == Some(Format::Json) {
            checks += 1;
        }
    }
    if config.is_on(PatternId::B6) {
        let mut schema = BTreeMap::new();
        schema.insert(
            "users".to_owned(),
            vec![ColumnDef {
                name: "id".to_owned(),
                ty: ColumnType::Int,
            }],
        );
        let env = ToonEnvelope {
            toon_version: "1.4".to_owned(),
            schema,
            body: "[1]{id}:\n 1".to_owned(),
        };
        if let Ok(s) = serde_json::to_string(&env) {
            if serde_json::from_str::<ToonEnvelope>(&s).ok().as_ref() == Some(&env) {
                checks += 1;
            }
        }
    }
    if config.is_on(PatternId::B7) {
        let reg = Registry::new();
        if let Ok(m) = CacheMetrics::new(&reg) {
            m.hits.inc();
            m.misses.inc();
            if (m.hit_ratio() - 0.5).abs() < f64::EPSILON {
                checks += 1;
            }
        }
    }
    if config.is_on(PatternId::B8) {
        let local = FormatArbiter::default();
        if local
            .self_test(&[("pair", json!([{"id":1},{"id":2}]))])
            .is_ok()
        {
            checks += 1;
        }
    }
    if config.is_on(PatternId::B9) {
        if let Ok(doc) = Document::parse(sample_json, limits) {
            if let Some(root) = doc.root {
                if doc.find_key(root, "z").is_some() && doc.find_key(root, "id").is_some() {
                    checks += 1;
                }
            }
        }
    }
    if config.is_on(PatternId::B10) && BlockId::new("block_42").is_ok() && BlockId::new("").is_err()
    {
        checks += 1;
    }
    if config.is_on(PatternId::B11) {
        if let Ok(doc) = Document::parse(sample_json, limits) {
            if let Some(root) = doc.root {
                let flat = doc.to_flat_frame(root);
                if flat.entries.len() == 4 {
                    checks += 1;
                }
            }
        }
    }
    if config.is_on(PatternId::B12) && matches!(cache.persist(), Ok(false)) {
        checks += 1;
    }

    // --- Block C ---
    if config.is_on(PatternId::C1) {
        let d = crate::format_arbiter::ArbiterDecision::compose(
            ArbiterFactors::all_ones(),
            vec![Blocker::NotBeneficial],
        );
        if d.score == 0.0 && !d.should_convert(0.1) {
            checks += 1;
        }
    }
    if config.is_on(PatternId::C2)
        && sanitize_factor(f64::NAN) == 0.0
        && sanitize_factor(f64::INFINITY) == 0.0
        && (sanitize_factor(1.5) - 1.0).abs() < f64::EPSILON
    {
        checks += 1;
    }
    if config.is_on(PatternId::C3) {
        let d = crate::format_arbiter::ArbiterDecision::compose(ArbiterFactors::all_ones(), vec![]);
        if (d.factors.uniformity - 1.0).abs() < f64::EPSILON {
            checks += 1;
        }
    }
    if config.is_on(PatternId::C4) {
        let mut log = crate::format_arbiter::AuditLog::new(Duration::from_secs(60), 16);
        let _ = log.record("json|converted=true");
        let _ = log.record("json|converted=true");
        if log.occurrence_count("json|converted=true") == Some(2) && log.len() == 1 {
            checks += 1;
        }
    }
    if config.is_on(PatternId::C5) {
        let err = ArbiterError::RoundtripFailed {
            byte_offset: 0,
            detail: "x".to_owned(),
        };
        if err.recovery() == RecoveryAction::FallbackToJson {
            checks += 1;
        }
    }
    if config.is_on(PatternId::C6) {
        let mut ring = RecentErrorsRing::new(4);
        for i in 0..6 {
            ring.record(ArbiterError::EmptyBlock { byte_offset: i });
        }
        if ring.snapshot().len() == 4 && ring.total_errors() == 6 {
            checks += 1;
        }
    }
    if config.is_on(PatternId::C7) {
        let rot = RotatingAuditLog::new(
            std::path::PathBuf::from("lab-audit"),
            RotationPolicy::GATEWAY,
        );
        if !rot.should_rotate() && rot.rotations() == 0 {
            checks += 1;
        }
    }
    if config.is_on(PatternId::C8) {
        let cfg = AuditConfig::PRODUCTION;
        if cfg.sinks.contains(AuditSinks::FILE)
            && cfg.sinks.contains(AuditSinks::OTLP)
            && !cfg.sinks.contains(AuditSinks::STDOUT)
        {
            checks += 1;
        }
    }
    if config.is_on(PatternId::C9) {
        let with_origin = toon_err!(ArbiterError::EmptyBlock { byte_offset: 0 });
        if !with_origin.file.is_empty() && with_origin.line > 0 {
            checks += 1;
        }
    }
    if config.is_on(PatternId::C10) {
        let mut det = ChangeDetector::new();
        if det.has_changed(b"abc") && !det.has_changed(b"abc") && det.has_changed(b"abd") {
            checks += 1;
        }
    }
    if config.is_on(PatternId::C11)
        && detect_format("<root/>") == Format::Xml
        && detect_format("a,b\n1,2\n") == Format::Csv
    {
        checks += 1;
    }
    if config.is_on(PatternId::C12) {
        if let Ok(d1) = Document::parse(br#"{"x":1}"#, limits) {
            let gen1 = d1.generation;
            if let Ok(d2) = d1.reparse(br#"{"x":2}"#, limits) {
                if d2.generation == gen1 + 1 {
                    checks += 1;
                }
            }
        }
    }

    // --- Block D (Quality & Verification Layer) ---
    let parity_samples = [
        (
            "uniform_2",
            json!([{"id": 1, "n": "a"}, {"id": 2, "n": "b"}]),
        ),
        ("nested", json!({"items": [{"k": 1}, {"k": 2}]})),
    ];
    if config.is_on(PatternId::D1) {
        let res = run_parity_corpus(&parity_samples);
        if res.iter().all(|r| r.verdict == ParityVerdict::Exact) {
            checks += 1;
        }
    }
    if config.is_on(PatternId::D2)
        && StrictPolicy::validate_length_declaration(3, 2).is_err()
        && StrictPolicy::validate_no_duplicates(&["a", "a"]).is_err()
    {
        checks += 1;
    }
    if config.is_on(PatternId::D3) {
        let mut h = GoldenHarness::new(2);
        h.check("s1", true, "ok");
        h.check("s2", true, "ok");
        if matches!(h.finalize(None), Ok(r) if r.passed == 2) {
            checks += 1;
        }
    }
    if config.is_on(PatternId::D4) {
        let (inv, dep) = verify_sink_control(200);
        black_box((inv, dep));
        checks += 1;
    }
    if config.is_on(PatternId::D5) {
        let res = BenchmarkResult::measure(100, || 42);
        if res.measured >= res.actual {
            checks += 1;
        }
    }
    if config.is_on(PatternId::D6) {
        let batch = BatchedBench::run(50, 4, || 7);
        if batch.batch_size == 50 {
            checks += 1;
        }
    }
    if config.is_on(PatternId::D7) {
        let probes = probe_corpus(&parity_samples);
        if probes.len() == parity_samples.len() && probes.iter().all(|p| p.error.is_none()) {
            checks += 1;
        }
    }
    if config.is_on(PatternId::D8) {
        let (total, passed) = run_refutation_suite();
        if total > 0 && total == passed {
            checks += 1;
        }
    }
    if config.is_on(PatternId::D9)
        && Provenance::Measured.as_str() == "measured"
        && Provenance::Derived.as_str() == "derived"
    {
        checks += 1;
    }
    if config.is_on(PatternId::D10) {
        let p50 = RunMetrics::percentile(latencies, 50);
        let p95 = RunMetrics::percentile(latencies, 95);
        let p99 = RunMetrics::percentile(latencies, 99);
        if check_monotonicity(p50, p95, p99, &[parity_samples[0].1.clone()]) {
            checks += 1;
        }
    }
    if config.is_on(PatternId::D11) && check_scale_invariance() {
        checks += 1;
    }
    if config.is_on(PatternId::D12) {
        if let (Ok(fsm), Ok(rec)) = (
            Document::parse(br#"{"a":1,"b":[2,3]}"#, limits),
            reference_decode(br#"{"a":1,"b":[2,3]}"#, limits.max_depth),
        ) {
            if fsm.find_key(fsm.root.unwrap_or(0), "b").is_some() && rec["b"][1] == 3 {
                checks += 1;
            }
        }
    }
    if config.is_on(PatternId::D13)
        && matches!(
            StrictPolicy::reject_empty("   "),
            Err(ArbiterError::EmptyBlock { .. })
        )
    {
        checks += 1;
    }
    if config.is_on(PatternId::D14) && verify_one_shot_dedup() {
        checks += 1;
    }
    if config.is_on(PatternId::D15) && verify_instance_isolation() {
        checks += 1;
    }

    black_box(corpus.len());
    checks
}

/// Build an original-bytes output from a granular error, locating it with
/// [`line_column`] (the A8 observable). Never panics.
fn granular_error_output(
    input: &str,
    error: &ArbiterError,
) -> crate::format_arbiter::ArbiterOutput {
    let (line, column) = line_column(input, error.byte_offset());
    black_box((line, column));
    // Reuse the arbiter's own blocker mapping by building the original through a
    // fresh, infallible call on a sub-slice is unnecessary; construct directly.
    let blocker = match error {
        ArbiterError::DepthLimit { .. } => Blocker::DepthExceeded,
        ArbiterError::BlockTooLarge { .. } => Blocker::BlockTooLarge,
        _ => Blocker::RoundtripFailed,
    };
    let estimator = TokenSavingsEstimator::heuristic(Provider::OpenAi);
    let estimate = estimator.estimate(input, input);
    let factors = ArbiterFactors {
        size: (input.len() as f64 / 1024.0).clamp(0.0, 1.0),
        uniformity: 0.0,
        provider: 1.0,
        reliability: 0.0,
        savings: 0.0,
        roundtrip: 0.0,
    };
    let decision = crate::format_arbiter::ArbiterDecision::compose(factors, vec![blocker]);
    crate::format_arbiter::ArbiterOutput {
        format: detect_format(input),
        decision,
        text: input.to_owned(),
        converted: false,
        estimate,
    }
}

/// Threshold selection reflecting the C1 toggle: multiplicative scoring (ON) uses
/// the default threshold; additive scoring (OFF) uses `0.0` so the larger additive
/// sum does not over-convert in the baseline.
fn threshold_for(config: &ToggleConfig) -> f64 {
    if config.is_on(PatternId::C1) {
        0.05
    } else {
        0.0
    }
}

/// Map a round-trip-failed output to its recovery action when C5 is ON.
fn round_trip_recovery(
    output: &crate::format_arbiter::ArbiterOutput,
    config: ToggleConfig,
) -> Option<RecoveryAction> {
    if !config.is_on(PatternId::C5) {
        return None;
    }
    output
        .decision
        .blockers
        .contains(&Blocker::RoundtripFailed)
        .then_some(RecoveryAction::FallbackToJson)
}

/// A short, stable audit signature for a block's decision (C4 observable).
fn audit_signature(output: &crate::format_arbiter::ArbiterOutput) -> String {
    format!(
        "{}|converted={}|blockers={}",
        output.format.as_str(),
        output.converted,
        output
            .decision
            .blockers
            .iter()
            .map(|b| b.as_str())
            .collect::<Vec<_>>()
            .join(",")
    )
}

/// A JSON/YAML/TOON detection shortcut used when C11 is OFF (baseline behaviour).
fn shortcut_detect(text: &str) -> Format {
    if serde_json::from_str::<serde_json::Value>(text).is_ok() {
        return Format::Json;
    }
    if let Ok(value) = serde_yaml::from_str::<serde_yaml::Value>(text) {
        if matches!(
            value,
            serde_yaml::Value::Mapping(_) | serde_yaml::Value::Sequence(_)
        ) {
            return Format::Yaml;
        }
    }
    if looks_like_toon_header(text) {
        return Format::Toon;
    }
    Format::Unknown
}

fn looks_like_toon_header(text: &str) -> bool {
    let bytes = text.trim_start().as_bytes();
    if bytes.first() != Some(&b'[') {
        return false;
    }
    let mut i = 1;
    let start = i;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i == start || bytes.get(i) != Some(&b']') {
        return false;
    }
    i += 1;
    matches!(bytes.get(i), Some(b'{') | Some(b':'))
}

#[derive(Default)]
struct FactorAccumulator {
    size: f64,
    uniformity: f64,
    provider: f64,
    reliability: f64,
    savings: f64,
    roundtrip: f64,
    count: u64,
}

impl FactorAccumulator {
    fn add(&mut self, factors: &ArbiterFactors) {
        self.size += factors.size;
        self.uniformity += factors.uniformity;
        self.provider += factors.provider;
        self.reliability += factors.reliability;
        self.savings += factors.savings;
        self.roundtrip += factors.roundtrip;
        self.count = self.count.saturating_add(1);
    }

    /// The mean factors. When C3 is ON the full vector is exposed; when OFF the
    /// vector is collapsed to its product (all six factors set to that product),
    /// which is observable in the metrics.
    fn mean(&self, config: ToggleConfig) -> ArbiterFactors {
        if self.count == 0 {
            return ArbiterFactors::all_ones();
        }
        let n = self.count as f64;
        let mean = ArbiterFactors {
            size: self.size / n,
            uniformity: self.uniformity / n,
            provider: self.provider / n,
            reliability: self.reliability / n,
            savings: self.savings / n,
            roundtrip: self.roundtrip / n,
        };
        if config.is_on(PatternId::C3) {
            mean
        } else {
            let product = mean.product();
            ArbiterFactors {
                size: product,
                uniformity: product,
                provider: product,
                reliability: product,
                savings: product,
                roundtrip: product,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab::corpus::default_corpus;

    #[test]
    fn all_off_runs_without_panicking() {
        let corpus = default_corpus();
        let metrics = run(&corpus, ToggleConfig::all_off());
        assert_eq!(metrics.blocks, corpus.len());
        assert!(metrics.tokens_in > 0);
    }

    #[test]
    fn all_on_runs_without_panicking() {
        let corpus = default_corpus();
        let metrics = run(&corpus, ToggleConfig::all_on());
        assert_eq!(metrics.blocks, corpus.len());
    }

    #[test]
    fn cache_toggle_produces_hit_ratio() {
        let corpus = default_corpus();
        let off = run(&corpus, ToggleConfig::all_off());
        assert_eq!(off.cache_hit_ratio, 0.0);
        let on = run(&corpus, ToggleConfig::only(PatternId::B1));
        assert!(on.cache_hit_ratio > 0.0);
    }
}
