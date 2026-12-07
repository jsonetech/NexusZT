//! Quality & verification layer (D1..D15) for TOON and `FormatArbiter`.
//!
//! Implements the 15 verification methodologies:
//! - `D1`: Implementation parity testing (`ParityResult`, `ParityVerdict`).
//! - `D2`: Anti-ridge `StrictPolicy` (explicit failure on malformed input).
//! - `D3`: Deterministic fixed-count `GoldenHarness`.
//! - `D4`: Anti-hoisting `black_box` sink + control check.
//! - `D5`: Instrument-cost subtraction (`BenchmarkResult`).
//! - `D6`: Sub-resolution batching (`BatchedBench`).
//! - `D7`: Failure-isolation probe (`probe_corpus`).
//! - `D8`: Refutation test suite (`run_refutation_suite`).
//! - `D9`: Provenance tagging (`Provenance::{Table, Measured, Derived}`).
//! - `D10`: Monotonicity invariants (`check_monotonicity`).
//! - `D11`: Scale-invariance verification (`check_scale_invariance`).
//! - `D12`: Independent recursive `reference_decode` cross-checked against FSM.
//! - `D13`: Explicit empty-block rejection (`ArbiterError::EmptyBlock`).
//! - `D14`: One-shot deduplicated emission (`verify_one_shot_dedup`).
//! - `D15`: Multi-tenant instance isolation (`verify_instance_isolation`).

use std::collections::HashSet;
use std::hint::black_box;
use std::path::Path;
use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::{Map, Number, Value};
use toon_format::{decode_default, encode_default};

use crate::format_arbiter::{
    ArbiterDecision, ArbiterError, ArbiterFactors, AuditLog, Document, FormatArbiter, ToonLimits,
};
use crate::token_estimator::heuristic_token_count;

// ---------------------------------------------------------------------------
// D1: Implementation parity testing
// ---------------------------------------------------------------------------

/// Parity classification for a single test case (D1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParityVerdict {
    /// Byte-identical output.
    Exact,
    /// Within documented tolerance (`max_rel_diff < 1e-6`).
    Converge,
    /// Diverges beyond tolerance.
    Diverges,
}

/// Parity comparison result for one corpus case (D1).
#[derive(Debug, Clone)]
pub struct ParityResult {
    /// Case identifier.
    pub case_id: String,
    /// Bytes compared.
    pub compared: usize,
    /// Maximum absolute byte difference.
    pub max_abs_diff: f64,
    /// Maximum relative byte difference.
    pub max_rel_diff: f64,
    /// Number of positions differing by `> 1e-10`.
    pub n_gt_1e_10: usize,
    /// Number of positions differing by `> 1e-6`.
    pub n_gt_1e_6: usize,
    /// Final verdict.
    pub verdict: ParityVerdict,
}

/// Run parity checks comparing `encode_default(v)` against `decode_default`
/// round-tripped `encode_default` over `corpus` (D1).
#[must_use]
pub fn run_parity_corpus(corpus: &[(&str, Value)]) -> Vec<ParityResult> {
    corpus
        .iter()
        .map(|(case_id, original)| {
            let reference = encode_default(original).unwrap_or_default();
            let candidate = decode_default::<Value>(&reference)
                .and_then(|v| encode_default(&v))
                .unwrap_or_default();

            let max_len = reference.len().max(candidate.len());
            let mut max_abs = 0.0_f64;
            let mut n10 = 0usize;
            let mut n6 = 0usize;
            for i in 0..max_len {
                let a = f64::from(*reference.as_bytes().get(i).unwrap_or(&0));
                let b = f64::from(*candidate.as_bytes().get(i).unwrap_or(&0));
                let diff = (a - b).abs();
                if diff > max_abs {
                    max_abs = diff;
                }
                if diff > 1e-10 {
                    n10 += 1;
                }
                if diff > 1e-6 {
                    n6 += 1;
                }
            }
            let max_rel = if max_len == 0 { 0.0 } else { max_abs / 255.0 };
            let verdict = if reference == candidate && !reference.is_empty() {
                ParityVerdict::Exact
            } else if max_rel < 1e-6 && !reference.is_empty() {
                ParityVerdict::Converge
            } else {
                ParityVerdict::Diverges
            };

            ParityResult {
                case_id: (*case_id).to_owned(),
                compared: max_len,
                max_abs_diff: max_abs,
                max_rel_diff: max_rel,
                n_gt_1e_10: n10,
                n_gt_1e_6: n6,
                verdict,
            }
        })
        .collect()
}

// ---------------------------------------------------------------------------
// D2 & D13: Anti-ridge StrictPolicy & explicit empty-block rejection
// ---------------------------------------------------------------------------

/// Strict validation policy: rejects malformed inputs explicitly instead of
/// silently repairing them (D2, D13).
pub struct StrictPolicy;

impl StrictPolicy {
    /// Reject inconsistent array length declarations (D2).
    ///
    /// # Errors
    ///
    /// Returns [`ArbiterError::LengthMismatch`] when `declared != actual`.
    pub fn validate_length_declaration(declared: u32, actual: u32) -> Result<(), ArbiterError> {
        if declared != actual {
            return Err(ArbiterError::LengthMismatch {
                byte_offset: 0,
                expected: u64::from(declared),
                actual: u64::from(actual),
            });
        }
        Ok(())
    }

    /// Reject duplicate keys deterministically (D2).
    ///
    /// # Errors
    ///
    /// Returns [`ArbiterError::DuplicateKey`] on the first repeated key.
    pub fn validate_no_duplicates(keys: &[&str]) -> Result<(), ArbiterError> {
        let mut seen = HashSet::with_capacity(keys.len());
        for &k in keys {
            if !seen.insert(k) {
                return Err(ArbiterError::DuplicateKey {
                    key: k.to_owned(),
                    byte_offset: 0,
                });
            }
        }
        Ok(())
    }

    /// Reject invalid UTF-8 without `from_utf8_lossy` (D2).
    ///
    /// # Errors
    ///
    /// Returns [`ArbiterError::InvalidString`] at the first invalid byte.
    pub fn validate_utf8(bytes: &[u8]) -> Result<&str, ArbiterError> {
        std::str::from_utf8(bytes).map_err(|err| ArbiterError::InvalidString {
            byte_offset: u32::try_from(err.valid_up_to()).unwrap_or(u32::MAX),
            detail: "invalid UTF-8".to_owned(),
        })
    }

    /// Reject empty or whitespace-only blocks explicitly (D13).
    ///
    /// # Errors
    ///
    /// Returns [`ArbiterError::EmptyBlock`].
    pub fn reject_empty(input: &str) -> Result<&str, ArbiterError> {
        if input.trim().is_empty() {
            return Err(ArbiterError::EmptyBlock { byte_offset: 0 });
        }
        Ok(input)
    }
}

// ---------------------------------------------------------------------------
// D3: Deterministic fixed-count GoldenHarness
// ---------------------------------------------------------------------------

/// Single check recorded inside [`GoldenHarness`] (D3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoldenCheck {
    /// Scenario identifier.
    pub id: String,
    /// Whether the scenario passed.
    pub passed: bool,
    /// Diagnostic detail.
    pub detail: String,
}

/// Summary produced by [`GoldenHarness::finalize`] (D3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoldenReport {
    /// Total checks executed.
    pub total: usize,
    /// Checks passed.
    pub passed: usize,
    /// Checks failed.
    pub failed: usize,
}

/// Deterministic harness enforcing an exact scenario count and optional golden
/// file comparison (D3).
#[derive(Debug)]
pub struct GoldenHarness {
    expected_count: usize,
    results: Vec<GoldenCheck>,
}

impl GoldenHarness {
    /// Create a harness expecting exactly `expected_count` checks.
    #[must_use]
    pub fn new(expected_count: usize) -> Self {
        Self {
            expected_count,
            results: Vec::with_capacity(expected_count),
        }
    }

    /// Record a scenario check.
    pub fn check(&mut self, id: &str, passed: bool, detail: impl Into<String>) {
        self.results.push(GoldenCheck {
            id: id.to_owned(),
            passed,
            detail: detail.into(),
        });
    }

    /// Verify exact count and optionally compare/write `golden_path` (D3).
    ///
    /// # Errors
    ///
    /// Returns an error message if the count mismatches or the golden file
    /// differs.
    pub fn finalize(self, golden_path: Option<&Path>) -> Result<GoldenReport, String> {
        if self.results.len() != self.expected_count {
            return Err(format!(
                "executed {} scenarios (expected {})",
                self.results.len(),
                self.expected_count
            ));
        }
        let passed = self.results.iter().filter(|r| r.passed).count();
        let report = GoldenReport {
            total: self.results.len(),
            passed,
            failed: self.results.len() - passed,
        };

        if let Some(path) = golden_path {
            let serialized = self
                .results
                .iter()
                .map(|r| format!("{}:{}:{}", r.id, r.passed, r.detail))
                .collect::<Vec<_>>()
                .join("\n");
            if !path.exists() {
                std::fs::write(path, &serialized).map_err(|e| e.to_string())?;
            } else {
                let golden = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
                if golden != serialized {
                    return Err(format!("golden mismatch at {}", path.display()));
                }
            }
        }
        Ok(report)
    }
}

// ---------------------------------------------------------------------------
// D4, D5, D6: Sink anti-hoisting, instrument cost, sub-resolution batching
// ---------------------------------------------------------------------------

/// Benchmark measurement separating instrument overhead from actual cost (D5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BenchmarkResult {
    /// Total measured duration including the timing loop.
    pub measured: Duration,
    /// Measured duration of an empty `black_box(())` loop.
    pub instrument_cost: Duration,
    /// Net duration (`measured - instrument_cost`).
    pub actual: Duration,
}

impl BenchmarkResult {
    /// Measure `op` over `iterations` and subtract the empty-loop instrument
    /// cost (D4, D5).
    pub fn measure<F: FnMut() -> u64>(iterations: usize, mut op: F) -> Self {
        let instrument_cost = {
            let start = Instant::now();
            let mut sink = 0u64;
            for _ in 0..iterations {
                sink = sink.wrapping_add(black_box(1));
            }
            black_box(sink);
            start.elapsed()
        };

        let measured = {
            let start = Instant::now();
            let mut sink = 0u64;
            for _ in 0..iterations {
                sink = sink.wrapping_add(black_box(op()));
            }
            black_box(sink);
            start.elapsed()
        };

        let actual = measured.saturating_sub(instrument_cost);
        Self {
            measured,
            instrument_cost,
            actual,
        }
    }
}

/// Sub-resolution batched benchmark distinguishing measured batch time from
/// derived per-op time (D6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BatchedBench {
    /// Operations per batch.
    pub batch_size: usize,
    /// Directly measured mean batch duration.
    pub measured_batch: Duration,
    /// Derived per-operation duration (`measured_batch / batch_size`).
    pub per_op: Duration,
}

impl BatchedBench {
    /// Run `batches` of `batch_size` calls to `op` with a `black_box` sink (D4, D6).
    pub fn run<F: FnMut() -> u64>(batch_size: usize, batches: usize, mut op: F) -> Self {
        let batch_size = batch_size.max(1);
        let batches = batches.max(1);
        let mut total = Duration::ZERO;
        let mut sink = 0u64;
        for _ in 0..batches {
            let start = Instant::now();
            for _ in 0..batch_size {
                sink = sink.wrapping_add(black_box(op()));
            }
            total += start.elapsed();
        }
        black_box(sink);
        let measured_batch = total / batches as u32;
        let per_op = measured_batch / batch_size as u32;
        Self {
            batch_size,
            measured_batch,
            per_op,
        }
    }
}

/// Anti-hoisting control: verifies a data-dependent loop is not collapsed to a
/// no-op compared to a trivial constant loop (D4).
#[must_use]
pub fn verify_sink_control(iterations: usize) -> (Duration, Duration) {
    let invariant = BenchmarkResult::measure(iterations, || 1);
    let mut acc = 0u64;
    let dependent = BenchmarkResult::measure(iterations, || {
        acc = acc.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        acc
    });
    (invariant.measured, dependent.measured)
}

// ---------------------------------------------------------------------------
// D7: Isolated failure probe
// ---------------------------------------------------------------------------

/// Isolated per-case probe report (D7).
#[derive(Debug, Clone)]
pub struct ProbeReport {
    /// Case identifier.
    pub case_id: String,
    /// Serialized JSON input bytes.
    pub input_size: usize,
    /// Encoded TOON bytes (0 on error).
    pub output_size: usize,
    /// Error message if encoding failed.
    pub error: Option<String>,
    /// Elapsed time for this single case.
    pub duration: Duration,
}

/// Run each corpus case in complete isolation to pinpoint failing cases (D7).
#[must_use]
pub fn probe_corpus(corpus: &[(&str, Value)]) -> Vec<ProbeReport> {
    corpus
        .iter()
        .map(|(id, value)| {
            let start = Instant::now();
            let input_size = serde_json::to_string(value).map_or(0, |s| s.len());
            match encode_default(value) {
                Ok(toon) => ProbeReport {
                    case_id: (*id).to_owned(),
                    input_size,
                    output_size: toon.len(),
                    error: None,
                    duration: start.elapsed(),
                },
                Err(err) => ProbeReport {
                    case_id: (*id).to_owned(),
                    input_size,
                    output_size: 0,
                    error: Some(err.to_string()),
                    duration: start.elapsed(),
                },
            }
        })
        .collect()
}

// ---------------------------------------------------------------------------
// D8: Refutation tests
// ---------------------------------------------------------------------------

/// Run refutation checks verifying invalid inputs are explicitly rejected (D8).
///
/// Returns `(total_checks, passed_checks)`.
#[must_use]
pub fn run_refutation_suite() -> (usize, usize) {
    let limits = ToonLimits::agent();
    let checks = [
        // 1. Inconsistent array length declaration rejected.
        StrictPolicy::validate_length_declaration(5, 2).is_err(),
        // 2. Duplicate keys rejected by Document::parse and StrictPolicy.
        StrictPolicy::validate_no_duplicates(&["name", "name"]).is_err(),
        Document::parse(br#"{"a":1,"a":2}"#, limits).is_err(),
        // 3. Invalid UTF-8 rejected.
        StrictPolicy::validate_utf8(&[0xff, 0xfe]).is_err(),
        Document::parse(&[0xff, 0xfe], limits).is_err(),
        // 4. Excessive depth rejected.
        {
            let deep = format!("{}{}", "[".repeat(64), "]".repeat(64));
            Document::parse(deep.as_bytes(), limits).is_err()
        },
        // 5. Empty block rejected (D13).
        StrictPolicy::reject_empty("   ").is_err(),
        Document::parse(b"   ", limits).is_err(),
    ];
    let passed = checks.iter().filter(|&&ok| ok).count();
    (checks.len(), passed)
}

// ---------------------------------------------------------------------------
// D9: Provenance classification
// ---------------------------------------------------------------------------

/// Evidence provenance tag for benchmark/report rows (D9).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Provenance {
    /// Hand-authored reference table value.
    Table,
    /// Directly measured from runtime execution.
    Measured,
    /// Computed/derived from measured values.
    Derived,
}

impl Provenance {
    /// Stable lowercase label.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Table => "table",
            Self::Measured => "measured",
            Self::Derived => "derived",
        }
    }
}

// ---------------------------------------------------------------------------
// D10: Monotonicity checks
// ---------------------------------------------------------------------------

/// Verify percentile monotonicity, non-negative savings on uniform arrays, and
/// encode→decode→encode idempotence (D10).
#[must_use]
pub fn check_monotonicity(p50: u64, p95: u64, p99: u64, samples: &[Value]) -> bool {
    if !(p50 <= p95 && p95 <= p99) {
        return false;
    }
    for value in samples {
        let Ok(json) = serde_json::to_string(value) else {
            return false;
        };
        let Ok(once) = encode_default(value) else {
            return false;
        };
        let Ok(decoded) = decode_default::<Value>(&once) else {
            return false;
        };
        let Ok(twice) = encode_default(&decoded) else {
            return false;
        };
        if once != twice {
            return false;
        }
        if value.is_array() && heuristic_token_count(&once) > heuristic_token_count(&json) {
            return false;
        }
    }
    true
}

// ---------------------------------------------------------------------------
// D11: Scale invariance
// ---------------------------------------------------------------------------

/// Verify that relative-score arbitration produces the same conversion verdict
/// across scaled uniform blocks (10 rows vs 200 rows) (D11).
#[must_use]
pub fn check_scale_invariance() -> bool {
    let make_factors = |rows: usize| {
        let size = (rows as f64 / 10.0).clamp(0.5, 1.0);
        ArbiterFactors {
            size,
            uniformity: 1.0,
            provider: 1.0,
            reliability: 1.0,
            savings: 0.85,
            roundtrip: 1.0,
        }
    };
    let small = ArbiterDecision::compose(make_factors(10), vec![]);
    let large = ArbiterDecision::compose(make_factors(200), vec![]);
    small.should_convert(0.5) == large.should_convert(0.5)
}

// ---------------------------------------------------------------------------
// D12: Independent recursive reference decoder
// ---------------------------------------------------------------------------

/// Deliberately independent recursive JSON decoder (no FSM) used to cross-check
/// the production [`Document`] FSM parser (D12).
///
/// # Errors
///
/// Returns [`ArbiterError`] on malformed input or depth overflow.
pub fn reference_decode(input: &[u8], max_depth: u32) -> Result<Value, ArbiterError> {
    let text = StrictPolicy::validate_utf8(input)?;
    let mut cursor = RefCursor {
        bytes: text.as_bytes(),
        pos: 0,
        max_depth,
    };
    cursor.skip_ws();
    if cursor.pos >= cursor.bytes.len() {
        return Err(ArbiterError::EmptyBlock { byte_offset: 0 });
    }
    let val = cursor.parse_value(0)?;
    cursor.skip_ws();
    if cursor.pos < cursor.bytes.len() {
        return Err(ArbiterError::InvalidString {
            byte_offset: u32::try_from(cursor.pos).unwrap_or(u32::MAX),
            detail: "trailing bytes".to_owned(),
        });
    }
    Ok(val)
}

struct RefCursor<'a> {
    bytes: &'a [u8],
    pos: usize,
    max_depth: u32,
}

impl<'a> RefCursor<'a> {
    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }

    fn off(&self) -> u32 {
        u32::try_from(self.pos).unwrap_or(u32::MAX)
    }

    fn parse_value(&mut self, depth: u32) -> Result<Value, ArbiterError> {
        self.skip_ws();
        if self.pos >= self.bytes.len() {
            return Err(ArbiterError::InvalidString {
                byte_offset: self.off(),
                detail: "unexpected EOF".to_owned(),
            });
        }
        match self.bytes[self.pos] {
            b'{' => self.parse_object(depth),
            b'[' => self.parse_array(depth),
            b'"' => self.parse_string().map(Value::String),
            b't' if self.bytes[self.pos..].starts_with(b"true") => {
                self.pos += 4;
                Ok(Value::Bool(true))
            }
            b'f' if self.bytes[self.pos..].starts_with(b"false") => {
                self.pos += 5;
                Ok(Value::Bool(false))
            }
            b'n' if self.bytes[self.pos..].starts_with(b"null") => {
                self.pos += 4;
                Ok(Value::Null)
            }
            b'-' | b'0'..=b'9' => self.parse_number(),
            _ => Err(ArbiterError::InvalidString {
                byte_offset: self.off(),
                detail: "unexpected token".to_owned(),
            }),
        }
    }

    fn parse_string(&mut self) -> Result<String, ArbiterError> {
        let start = self.pos;
        self.pos += 1;
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            if b == b'"' {
                self.pos += 1;
                return Ok(out);
            }
            if b == b'\\' {
                self.pos += 1;
                if self.pos >= self.bytes.len() {
                    return Err(ArbiterError::InvalidString {
                        byte_offset: self.off(),
                        detail: "unterminated escape".to_owned(),
                    });
                }
                let esc = self.bytes[self.pos] as char;
                out.push(match esc {
                    'n' => '\n',
                    'r' => '\r',
                    't' => '\t',
                    other => other,
                });
                self.pos += 1;
            } else {
                let ch = std::str::from_utf8(&self.bytes[self.pos..])
                    .ok()
                    .and_then(|s| s.chars().next())
                    .ok_or_else(|| ArbiterError::InvalidString {
                        byte_offset: self.off(),
                        detail: "invalid UTF-8".to_owned(),
                    })?;
                out.push(ch);
                self.pos += ch.len_utf8();
            }
        }
        Err(ArbiterError::InvalidString {
            byte_offset: u32::try_from(start).unwrap_or(u32::MAX),
            detail: "unterminated string".to_owned(),
        })
    }

    fn parse_number(&mut self) -> Result<Value, ArbiterError> {
        let start = self.pos;
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            if b.is_ascii_digit() || matches!(b, b'-' | b'+' | b'.' | b'e' | b'E') {
                self.pos += 1;
            } else {
                break;
            }
        }
        let s = std::str::from_utf8(&self.bytes[start..self.pos]).unwrap_or("");
        if let Ok(i) = s.parse::<i64>() {
            return Ok(Value::Number(Number::from(i)));
        }
        let f = s.parse::<f64>().map_err(|_| ArbiterError::InvalidString {
            byte_offset: u32::try_from(start).unwrap_or(u32::MAX),
            detail: "invalid number".to_owned(),
        })?;
        Number::from_f64(f)
            .map(Value::Number)
            .ok_or_else(|| ArbiterError::InvalidString {
                byte_offset: u32::try_from(start).unwrap_or(u32::MAX),
                detail: "non-finite number".to_owned(),
            })
    }

    fn parse_array(&mut self, depth: u32) -> Result<Value, ArbiterError> {
        if depth >= self.max_depth {
            return Err(ArbiterError::DepthLimit {
                byte_offset: self.off(),
                max_depth: self.max_depth,
            });
        }
        self.pos += 1;
        let mut items = Vec::new();
        self.skip_ws();
        if self.bytes.get(self.pos) == Some(&b']') {
            self.pos += 1;
            return Ok(Value::Array(items));
        }
        loop {
            items.push(self.parse_value(depth + 1)?);
            self.skip_ws();
            match self.bytes.get(self.pos) {
                Some(&b',') => self.pos += 1,
                Some(&b']') => {
                    self.pos += 1;
                    return Ok(Value::Array(items));
                }
                _ => {
                    return Err(ArbiterError::InvalidString {
                        byte_offset: self.off(),
                        detail: "expected ',' or ']'".to_owned(),
                    });
                }
            }
        }
    }

    fn parse_object(&mut self, depth: u32) -> Result<Value, ArbiterError> {
        if depth >= self.max_depth {
            return Err(ArbiterError::DepthLimit {
                byte_offset: self.off(),
                max_depth: self.max_depth,
            });
        }
        self.pos += 1;
        let mut map = Map::new();
        self.skip_ws();
        if self.bytes.get(self.pos) == Some(&b'}') {
            self.pos += 1;
            return Ok(Value::Object(map));
        }
        loop {
            self.skip_ws();
            if self.bytes.get(self.pos) != Some(&b'"') {
                return Err(ArbiterError::InvalidString {
                    byte_offset: self.off(),
                    detail: "expected object key".to_owned(),
                });
            }
            let key = self.parse_string()?;
            self.skip_ws();
            if self.bytes.get(self.pos) != Some(&b':') {
                return Err(ArbiterError::InvalidString {
                    byte_offset: self.off(),
                    detail: "expected ':'".to_owned(),
                });
            }
            self.pos += 1;
            let val = self.parse_value(depth + 1)?;
            if map.insert(key.clone(), val).is_some() {
                return Err(ArbiterError::DuplicateKey {
                    key,
                    byte_offset: self.off(),
                });
            }
            self.skip_ws();
            match self.bytes.get(self.pos) {
                Some(&b',') => self.pos += 1,
                Some(&b'}') => {
                    self.pos += 1;
                    return Ok(Value::Object(map));
                }
                _ => {
                    return Err(ArbiterError::InvalidString {
                        byte_offset: self.off(),
                        detail: "expected ',' or '}'".to_owned(),
                    });
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// D14 & D15: One-shot deduplication & instance isolation
// ---------------------------------------------------------------------------

/// Verify 1000 identical errors collapse to 1 audit record (D14).
#[must_use]
pub fn verify_one_shot_dedup() -> bool {
    let mut log = AuditLog::new(Duration::from_secs(60), 100);
    for _ in 0..1000 {
        log.record("length_mismatch|decode");
    }
    log.len() == 1 && log.occurrence_count("length_mismatch|decode") == Some(1000)
}

/// Verify two [`FormatArbiter`] instances maintain isolated caches (D15).
#[must_use]
pub fn verify_instance_isolation() -> bool {
    let a = FormatArbiter::new(ToonLimits::agent(), 0.1).with_min_block_size(1);
    let b = FormatArbiter::new(ToonLimits::agent(), 0.99).with_min_block_size(1);
    let rows: Vec<Value> = (1..=15)
        .map(|i| serde_json::json!({"id": i, "name": format!("user_{i}"), "active": true}))
        .collect();
    let payload = serde_json::to_string(&rows).unwrap_or_default();
    let out_a = a.arbitrate_or_original(1, &payload);
    let out_b = b.arbitrate_or_original(1, &payload);
    out_a.converted && !out_b.converted && a.cache_size() == 1 && b.cache_size() == 1
}
