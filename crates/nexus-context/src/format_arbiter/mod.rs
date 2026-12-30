//! Format-agnostic, round-trip-safe conversion to TOON (F12).
//!
//! [`FormatArbiter`] accepts a block of text, detects its format, parses it
//! safely under a resource profile, and decides whether converting it to TOON
//! is worthwhile. The decision is **auditable** ([`ArbiterDecision`] exposes
//! every sub-factor and any blockers) and **safe**: a block becomes TOON only
//! when the mandatory `decode(encode(v)) == v` round-trip holds and the block
//! is beneficial and within limits. On *any* mismatch, parse error, or limit
//! violation the **original bytes are returned unchanged** — never a panic.
//!
//! Supported input formats:
//! - [`Format::Json`] — parsed with `serde_json`.
//! - [`Format::Yaml`] — parsed with `serde_yaml` (strict; structured values only).
//! - [`Format::Toon`] — decoded with the real `toon-format` 0.7.0.
//! - [`Format::Xml`] / [`Format::Csv`] — detected and typed, but not parsed or
//!   converted (kept as the original).
//! - [`Format::PlainText`] / [`Format::Unknown`] — kept as the original.
//!
//! Detection is multi-stage and zero-copy where possible: a [`Span`] borrows the
//! input, numbers can be parsed exactly without passing through `f64`
//! ([`exact_integer`]), and UTF-8 is validated with `std::str::from_utf8`
//! (never lossy) on the byte entry point.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use toon_format::{decode, encode, DecodeOptions, EncodeOptions};

use crate::token_estimator::{Provider, TokenEstimate, TokenSavingsEstimator};

pub mod audit;
pub mod builder;
pub mod cache;
pub mod decision;
pub mod document;
pub mod error;
pub mod limits;

pub use audit::{
    fnv1a, AuditConfig, AuditLog, AuditRecord, AuditSinks, RecentErrorEntry, RecentErrorsRing,
    RotatingAuditLog, RotationPolicy,
};
pub use builder::{ToonBuilder, ToonFragment};
pub use cache::{CacheKey, CacheMetrics, TtlCache};
pub use decision::{sanitize_factor, ArbiterDecision, ArbiterFactors, Blocker};
pub use document::{
    content_hash_bytes, index_hash, Document, FlatEntry, FlatFrame, FlatValue, FrameState, Node,
    NodeHandle, NodeKind, NumberNode,
};
pub use error::{line_column, ArbiterError, ArbiterErrorWithOrigin, RecoveryAction};
pub use limits::ToonLimits;

/// Default conversion threshold: a block converts when its score is `>= 0.5`.
pub const DEFAULT_THRESHOLD: f64 = 0.5;

/// Default time-to-live for the arbiter's decision cache.
pub const DEFAULT_CACHE_TTL: Duration = Duration::from_secs(300);

/// Default cache capacity (number of cached block decisions).
pub const DEFAULT_CACHE_CAPACITY: usize = 256;

/// Default audit deduplication window.
pub const DEFAULT_AUDIT_WINDOW: Duration = Duration::from_secs(60);

/// Default audit bound (maximum retained signatures).
pub const DEFAULT_AUDIT_CAPACITY: usize = 1024;

/// A zero-copy byte span into an input buffer.
///
/// `start` and `len` are byte offsets; use [`Span::get`] to borrow the slice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    /// Start byte offset.
    pub start: u32,
    /// Length in bytes.
    pub len: u32,
}

impl Span {
    /// Build a span from a start offset and length.
    #[must_use]
    pub const fn new(start: u32, len: u32) -> Self {
        Self { start, len }
    }

    /// The exclusive end offset (`start + len`).
    #[must_use]
    pub const fn end(self) -> u32 {
        self.start + self.len
    }

    /// Borrow the `&str` slice this span points into, or `""` if out of range.
    ///
    /// This never panics: an out-of-bounds span yields an empty slice.
    #[must_use]
    pub fn get<'a>(&self, input: &'a str) -> &'a str {
        let start = (self.start as usize).min(input.len());
        let end = (self.end() as usize).min(input.len());
        input.get(start..end).unwrap_or("")
    }
}

/// A detected input format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Format {
    /// JSON (parsed with `serde_json`).
    Json,
    /// YAML (parsed with `serde_yaml`; structured values only).
    Yaml,
    /// TOON (decoded with `toon-format` 0.7.0).
    Toon,
    /// XML (detected/typed only; not parsed or converted).
    Xml,
    /// CSV (detected/typed only; not parsed or converted).
    Csv,
    /// Plain text with no detected structure.
    PlainText,
    /// Unrecognized input.
    Unknown,
}

impl Format {
    /// Stable lowercase label for logging and metrics.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Json => "json",
            Self::Yaml => "yaml",
            Self::Toon => "toon",
            Self::Xml => "xml",
            Self::Csv => "csv",
            Self::PlainText => "plaintext",
            Self::Unknown => "unknown",
        }
    }

    /// A stable `u8` discriminant for use in cache keys.
    #[must_use]
    pub const fn discriminant(self) -> u8 {
        match self {
            Self::Json => 0,
            Self::Yaml => 1,
            Self::Toon => 2,
            Self::Xml => 3,
            Self::Csv => 4,
            Self::PlainText => 5,
            Self::Unknown => 6,
        }
    }

    /// Whether this format can be converted to TOON by the arbiter.
    #[must_use]
    pub const fn is_toon_convertible(self) -> bool {
        matches!(self, Self::Json | Self::Yaml | Self::Toon)
    }
}

/// The outcome of arbitrating one block.
#[derive(Debug, Clone, PartialEq)]
pub struct ArbiterOutput {
    /// The detected format.
    pub format: Format,
    /// The auditable decision.
    pub decision: ArbiterDecision,
    /// The output text: TOON when converted, otherwise the original input.
    pub text: String,
    /// Whether the output is TOON (`true`) or the original (`false`).
    pub converted: bool,
    /// Estimated token counts before/after.
    pub estimate: TokenEstimate,
}

/// The cached value type: a shared successful output or a typed error.
type Cached = Result<Arc<ArbiterOutput>, ArbiterError>;

/// Configuration snapshot used by the (borrow-free) compute step.
struct ComputeCfg {
    limits: ToonLimits,
    threshold: f64,
    min_block_size: usize,
    min_array_len: usize,
    provider_weight: f64,
    provider: Provider,
    encode_options: EncodeOptions,
    decode_options: DecodeOptions,
}

/// A format-agnostic, round-trip-safe converter to TOON.
///
/// The arbiter is cheap to construct and safe to share behind a `Mutex` (its
/// internal cache and audit log use interior mutability). It never panics: all
/// failures are typed and recoverable, and the original input is preserved on
/// any error.
pub struct FormatArbiter {
    limits: ToonLimits,
    threshold: f64,
    min_block_size: usize,
    min_array_len: usize,
    provider_weight: f64,
    provider: Provider,
    encode_options: EncodeOptions,
    decode_options: DecodeOptions,
    cache: Mutex<TtlCache<Cached>>,
    audit: Mutex<AuditLog>,
    recent_errors: Mutex<RecentErrorsRing>,
    toon_disabled: AtomicBool,
}

impl Default for FormatArbiter {
    fn default() -> Self {
        Self::new(ToonLimits::desk(), DEFAULT_THRESHOLD)
    }
}

impl FormatArbiter {
    /// Create an arbiter with the given resource `limits` and conversion
    /// `threshold`.
    #[must_use]
    pub fn new(limits: ToonLimits, threshold: f64) -> Self {
        Self {
            limits,
            threshold: sanitize_factor(threshold),
            min_block_size: 120,
            min_array_len: 2,
            provider_weight: 1.0,
            provider: Provider::OpenAi,
            encode_options: EncodeOptions::default(),
            decode_options: DecodeOptions::default(),
            cache: Mutex::new(TtlCache::new(DEFAULT_CACHE_TTL, DEFAULT_CACHE_CAPACITY)),
            audit: Mutex::new(AuditLog::new(DEFAULT_AUDIT_WINDOW, DEFAULT_AUDIT_CAPACITY)),
            recent_errors: Mutex::new(RecentErrorsRing::new(100)),
            toon_disabled: AtomicBool::new(false),
        }
    }

    /// Set the minimum raw block size (bytes) for a block to be considered.
    #[must_use]
    pub fn with_min_block_size(mut self, min_block_size: usize) -> Self {
        self.min_block_size = min_block_size;
        self
    }

    /// Set the minimum array length for a uniform array to be beneficial.
    #[must_use]
    pub fn with_min_array_len(mut self, min_array_len: usize) -> Self {
        self.min_array_len = min_array_len.max(1);
        self
    }

    /// Set the per-provider preference weight in `[0, 1]`.
    #[must_use]
    pub fn with_provider_weight(mut self, weight: f64) -> Self {
        self.provider_weight = sanitize_factor(weight);
        self
    }

    /// Set the provider used for token-savings estimation.
    #[must_use]
    pub fn with_provider(mut self, provider: Provider) -> Self {
        self.provider = provider;
        self
    }

    /// The active resource limits.
    #[must_use]
    pub const fn limits(&self) -> ToonLimits {
        self.limits
    }

    /// The active conversion threshold.
    #[must_use]
    pub const fn threshold(&self) -> f64 {
        self.threshold
    }

    fn compute_cfg(&self) -> ComputeCfg {
        ComputeCfg {
            limits: self.limits,
            threshold: self.threshold,
            min_block_size: self.min_block_size,
            min_array_len: self.min_array_len,
            provider_weight: self.provider_weight,
            provider: self.provider.clone(),
            encode_options: self.encode_options.clone(),
            decode_options: self.decode_options.clone(),
        }
    }

    /// Detect, validate, and decide on a UTF-8 `input` block.
    ///
    /// The result is cached per `(block_id, format, SHA-256 of input)`. The
    /// caller-chosen `block_id` alone never identifies content, so two
    /// different inputs sharing an id can never see each other's output. A hard
    /// limit violation is returned as a typed [`ArbiterError`]; every other
    /// condition yields an [`ArbiterOutput`] that keeps the original text.
    pub fn arbitrate(&self, block_id: u64, input: &str) -> Cached {
        let format = detect_format(input);
        if self.toon_disabled.load(Ordering::Relaxed) {
            return Ok(Arc::new(build_original(
                input,
                format,
                Blocker::RoundtripFailed,
                self.provider_weight,
            )));
        }
        let content: [u8; 32] = Sha256::digest(input.as_bytes()).into();
        let key = CacheKey::with_content(block_id, format.discriminant(), content);
        let cfg = self.compute_cfg();
        let cached = {
            let mut cache = self
                .cache
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            cache.get_or_set(key, || compute(input, format, &cfg))
        };
        let signature = audit_signature(&cached, format);
        let mut audit = self
            .audit
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        audit.record(&signature);
        if let Err(err) = &cached {
            let mut ring = self
                .recent_errors
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            ring.record(err.clone());
        }
        cached
    }

    /// Byte entry point: validates UTF-8 with `std::str::from_utf8` (never
    /// lossy) and then arbitrates.
    ///
    /// # Errors
    ///
    /// Returns [`ArbiterError::InvalidString`] when `bytes` is not valid UTF-8,
    /// otherwise the same result as [`FormatArbiter::arbitrate`].
    pub fn arbitrate_bytes(&self, block_id: u64, bytes: &[u8]) -> Cached {
        match std::str::from_utf8(bytes) {
            Ok(text) => self.arbitrate(block_id, text),
            Err(_) => Err(ArbiterError::InvalidString {
                byte_offset: 0,
                detail: "input is not valid UTF-8".to_owned(),
            }),
        }
    }

    /// Infallible variant: never returns an error.
    ///
    /// On a hard limit/parse error the original `input` is returned unchanged
    /// with a decision carrying the matching blocker.
    #[must_use]
    pub fn arbitrate_or_original(&self, block_id: u64, input: &str) -> ArbiterOutput {
        match self.arbitrate(block_id, input) {
            Ok(output) => (*output).clone(),
            Err(error) => {
                let blocker = blocker_for_error(&error);
                build_original(input, detect_format(input), blocker, self.provider_weight)
            }
        }
    }

    /// Clock-free stateless arbitration (safe for `wasm32-unknown-unknown`).
    #[must_use]
    pub fn arbitrate_stateless(
        limits: ToonLimits,
        threshold: f64,
        min_block_size: usize,
        min_array_len: usize,
        input: &str,
    ) -> ArbiterOutput {
        let format = detect_format(input);
        let cfg = ComputeCfg {
            limits,
            threshold: sanitize_factor(threshold),
            min_block_size: min_block_size.max(1),
            min_array_len: min_array_len.max(1),
            provider_weight: 1.0,
            provider: Provider::OpenAi,
            encode_options: EncodeOptions::default(),
            decode_options: DecodeOptions::default(),
        };
        match compute(input, format, &cfg) {
            Ok(output) => (*output).clone(),
            Err(error) => {
                let blocker = blocker_for_error(&error);
                build_original(input, format, blocker, 1.0)
            }
        }
    }

    /// Infallible byte variant: validates strict UTF-8, then arbitrates.
    ///
    /// When `bytes` is not valid UTF-8 the original lossy-decoded text is
    /// returned unchanged with a [`Blocker::RoundtripFailed`] decision; this
    /// never panics and never surfaces an error.
    #[must_use]
    pub fn arbitrate_bytes_or_original(&self, block_id: u64, bytes: &[u8]) -> ArbiterOutput {
        match std::str::from_utf8(bytes) {
            Ok(text) => self.arbitrate_or_original(block_id, text),
            Err(_) => build_original(
                &String::from_utf8_lossy(bytes),
                Format::Unknown,
                Blocker::RoundtripFailed,
                self.provider_weight,
            ),
        }
    }

    /// Introspect which format `block_id` is currently cached under, preferring
    /// `Toon > Json > Yaml > Xml > Csv` (B5).
    #[must_use]
    pub fn format_of(&self, block_id: u64) -> Option<Format> {
        let cache = self
            .cache
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        [
            Format::Toon,
            Format::Json,
            Format::Yaml,
            Format::Xml,
            Format::Csv,
        ]
        .into_iter()
        .find(|f| cache.contains_format(block_id, f.discriminant()))
    }

    /// Number of entries currently held in the arbiter's cache (D15).
    #[must_use]
    pub fn cache_size(&self) -> usize {
        self.cache
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .len()
    }

    /// Startup round-trip self-test over `fixtures` (B8).
    ///
    /// If any fixture fails `decode(encode(v)) == v`, this arbiter degrades to
    /// JSON-only (`toon_disabled = true`) instead of panicking.
    ///
    /// # Errors
    ///
    /// Returns [`ArbiterError::RoundtripFailed`] after setting `toon_disabled`.
    pub fn self_test(&self, fixtures: &[(&str, Value)]) -> Result<(), ArbiterError> {
        for (name, expected) in fixtures {
            let encoded = encode(expected, &self.encode_options).map_err(|err| {
                self.toon_disabled.store(true, Ordering::Relaxed);
                ArbiterError::RoundtripFailed {
                    byte_offset: 0,
                    detail: format!("self-test encode failed for '{name}': {err}"),
                }
            })?;
            let decoded: Value = decode(&encoded, &self.decode_options).map_err(|err| {
                self.toon_disabled.store(true, Ordering::Relaxed);
                ArbiterError::RoundtripFailed {
                    byte_offset: 0,
                    detail: format!("self-test decode failed for '{name}': {err}"),
                }
            })?;
            if &decoded != expected {
                self.toon_disabled.store(true, Ordering::Relaxed);
                return Err(ArbiterError::RoundtripFailed {
                    byte_offset: 0,
                    detail: format!("self-test round-trip mismatch for '{name}'"),
                });
            }
        }
        Ok(())
    }

    /// Whether startup self-test degraded this arbiter to original/JSON-only (B8).
    #[must_use]
    pub fn is_toon_disabled(&self) -> bool {
        self.toon_disabled.load(Ordering::Relaxed)
    }

    /// Runtime kill-switch to disable or re-enable TOON conversion.
    pub fn set_toon_disabled(&self, disabled: bool) {
        self.toon_disabled.store(disabled, Ordering::Relaxed);
    }

    /// Snapshot of the most recent errors recorded by this arbiter (C6).
    #[must_use]
    pub fn recent_errors(&self) -> Vec<RecentErrorEntry> {
        self.recent_errors
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .snapshot()
            .into_iter()
            .cloned()
            .collect()
    }

    /// Observed error rate per second across the retained ring buffer (C6).
    #[must_use]
    pub fn error_rate_per_second(&self) -> f64 {
        self.recent_errors
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .rate_per_second()
    }

    /// Arbitrate `input` and wrap the resulting TOON payload in a self-describing
    /// [`ToonEnvelope`] (B6).
    ///
    /// # Errors
    ///
    /// Returns [`ArbiterError`] if arbitration fails.
    pub fn to_envelope(&self, block_id: u64, input: &str) -> Result<ToonEnvelope, ArbiterError> {
        let out = self.arbitrate(block_id, input)?;
        Ok(ToonEnvelope {
            toon_version: "1.4".to_owned(),
            schema: BTreeMap::new(),
            body: out.text.clone(),
        })
    }

    /// Parse JSON `input` with the zero-copy [`Document`] FSM and flatten it to
    /// a [`FlatFrame`] for Prometheus/ledger/auditor consumers (B11).
    ///
    /// # Errors
    ///
    /// Returns [`ArbiterError`] on invalid UTF-8, duplicate keys, or limit
    /// violations.
    pub fn to_flat_frame(&self, input: &str) -> Result<FlatFrame, ArbiterError> {
        let doc = Document::parse(input.as_bytes(), self.limits)?;
        let root = doc
            .root
            .ok_or(ArbiterError::EmptyBlock { byte_offset: 0 })?;
        Ok(doc.to_flat_frame(root))
    }
}

/// Construction-validated block identifier (non-empty, `<= 256` bytes) (B10).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BlockId(String);

impl BlockId {
    /// Maximum allowed length in bytes.
    pub const MAX_LEN: usize = 256;

    /// Validate and construct a [`BlockId`] (B10).
    ///
    /// # Errors
    ///
    /// Returns [`KeyError::Empty`] or [`KeyError::TooLong`].
    pub fn new(id: impl Into<String>) -> Result<Self, KeyError> {
        let s = id.into();
        if s.is_empty() {
            return Err(KeyError::Empty);
        }
        if s.len() > Self::MAX_LEN {
            return Err(KeyError::TooLong {
                max: Self::MAX_LEN,
                actual: s.len(),
            });
        }
        Ok(Self(s))
    }

    /// Borrow the validated identifier string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Validation error for [`BlockId::new`] (B10).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum KeyError {
    /// Identifier was empty.
    #[error("block id is empty")]
    Empty,
    /// Identifier exceeded [`BlockId::MAX_LEN`].
    #[error("block id exceeds {max} bytes (got {actual})")]
    TooLong {
        /// Configured maximum bytes.
        max: usize,
        /// Actual byte length.
        actual: usize,
    },
}

/// Self-describing versioned envelope for persisted TOON blocks (B6).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToonEnvelope {
    /// TOON specification version (e.g. `"1.4"`).
    pub toon_version: String,
    /// Column definitions per named tabular array.
    pub schema: BTreeMap<String, Vec<ColumnDef>>,
    /// Canonical TOON payload.
    pub body: String,
}

/// Column schema entry inside [`ToonEnvelope`] (B6).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ColumnDef {
    /// Column name.
    pub name: String,
    /// Column value type.
    pub ty: ColumnType,
}

/// Column type tag inside [`ColumnDef`] (B6).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ColumnType {
    /// Integer column.
    Int,
    /// Floating-point column.
    Float,
    /// String column.
    Str,
    /// Boolean column.
    Bool,
    /// Opaque / unrecognized type preserved verbatim.
    Opaque(String),
}

/// Raw-byte SHA-256 change detector to skip recomputing unchanged blocks (C10).
#[derive(Debug, Clone)]
pub struct ChangeDetector {
    last_hash: Option<[u8; 32]>,
    last_seen: Instant,
}

impl Default for ChangeDetector {
    fn default() -> Self {
        Self::new()
    }
}

impl ChangeDetector {
    /// Create a fresh [`ChangeDetector`].
    #[must_use]
    pub fn new() -> Self {
        Self {
            last_hash: None,
            last_seen: Instant::now(),
        }
    }

    /// Returns `true` if `content` differs from the previous observation (C10).
    pub fn has_changed(&mut self, content: &[u8]) -> bool {
        let hash: [u8; 32] = Sha256::digest(content).into();
        if self.last_hash == Some(hash) {
            false
        } else {
            self.last_hash = Some(hash);
            self.last_seen = Instant::now();
            true
        }
    }

    /// Timestamp of the last observed change.
    #[must_use]
    pub fn last_seen(&self) -> Instant {
        self.last_seen
    }
}

/// Detect the format of `input` with a multi-stage, zero-copy scan.
///
/// Stages, in order: TOON marker (`[N]{` / `[N]:`) → JSON → XML → YAML →
/// CSV → [`Format::Unknown`]. Empty input is [`Format::PlainText`].
#[must_use]
pub fn detect_format(input: &str) -> Format {
    if input.trim().is_empty() {
        return Format::PlainText;
    }
    if looks_like_toon(input) {
        return Format::Toon;
    }
    if serde_json::from_str::<Value>(input).is_ok() {
        return Format::Json;
    }
    let trimmed = input.trim_start();
    if looks_like_xml(trimmed) {
        return Format::Xml;
    }
    if let Ok(value) = serde_saphyr::from_str::<serde_json::Value>(input) {
        if matches!(
            value,
            serde_json::Value::Object(_) | serde_json::Value::Array(_)
        ) {
            return Format::Yaml;
        }
    }
    if looks_like_csv(input) {
        return Format::Csv;
    }
    Format::Unknown
}

/// Whether `input` begins with a TOON header marker `[N]{` or `[N]:`.
#[must_use]
pub fn looks_like_toon(input: &str) -> bool {
    let bytes = input.trim_start().as_bytes();
    if bytes.first() != Some(&b'[') {
        return false;
    }
    let mut i = 1;
    let digits_start = i;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i == digits_start {
        return false;
    }
    if bytes.get(i) != Some(&b']') {
        return false;
    }
    i += 1;
    matches!(bytes.get(i), Some(b'{') | Some(b':'))
}

/// Parse a base-10 integer token exactly, without passing through `f64`.
///
/// Returns `None` for empty input, a sign without digits, non-digit characters
/// (including a decimal point or exponent), or a magnitude outside `i128`.
/// This preserves full integer precision (e.g. `2^53 + 1`) that an `f64`
/// round-trip would silently lose (upstream issue #61).
#[must_use]
pub fn exact_integer(token: &str) -> Option<i128> {
    let trimmed = token.trim();
    if trimmed.is_empty() {
        return None;
    }
    let (negative, digits) = match trimmed.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, trimmed.strip_prefix('+').unwrap_or(trimmed)),
    };
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let magnitude: i128 = digits.parse().ok()?;
    Some(if negative { -magnitude } else { magnitude })
}

fn looks_like_xml(trimmed: &str) -> bool {
    trimmed.starts_with('<') && trimmed.ends_with('>')
}

fn looks_like_csv(input: &str) -> bool {
    let mut lines = input.lines().filter(|line| !line.trim().is_empty());
    let Some(first) = lines.next() else {
        return false;
    };
    let first_trimmed = first.trim_start();
    if first_trimmed.starts_with('{') || first_trimmed.starts_with('[') {
        return false;
    }
    let columns = first.matches(',').count();
    if columns == 0 {
        return false;
    }
    let mut data_rows = 0;
    for line in lines {
        if line.matches(',').count() != columns {
            return false;
        }
        data_rows += 1;
    }
    data_rows >= 1
}

fn compute(input: &str, format: Format, cfg: &ComputeCfg) -> Cached {
    if input.len() as u64 > cfg.limits.max_input_bytes {
        return Err(ArbiterError::BlockTooLarge {
            byte_offset: 0,
            size: input.len() as u64,
            max: cfg.limits.max_input_bytes,
        });
    }
    if !format.is_toon_convertible() {
        return Ok(Arc::new(build_original(
            input,
            format,
            Blocker::NotConvertibleFormat,
            cfg.provider_weight,
        )));
    }
    if input.len() < cfg.min_block_size {
        return Ok(Arc::new(build_original(
            input,
            format,
            Blocker::BelowSizeThreshold,
            cfg.provider_weight,
        )));
    }
    let value = match parse_value(input, format, cfg.limits) {
        Ok(value) => value,
        Err(
            err @ (ArbiterError::DepthLimit { .. }
            | ArbiterError::BlockTooLarge { .. }
            | ArbiterError::DuplicateKey { .. }
            | ArbiterError::InvalidString { .. }),
        ) if format == Format::Json => {
            return Err(err);
        }
        Err(_) => {
            return Ok(Arc::new(build_original(
                input,
                format,
                Blocker::RoundtripFailed,
                cfg.provider_weight,
            )));
        }
    };
    validate_value(&value, cfg.limits)?;
    if !is_beneficial(&value, cfg.min_array_len) {
        return Ok(Arc::new(build_original(
            input,
            format,
            Blocker::NotBeneficial,
            cfg.provider_weight,
        )));
    }
    let Some(toon) = roundtrip(&value, &cfg.encode_options, &cfg.decode_options) else {
        return Ok(Arc::new(build_original(
            input,
            format,
            Blocker::RoundtripFailed,
            cfg.provider_weight,
        )));
    };

    let estimator = TokenSavingsEstimator::heuristic(cfg.provider.clone());
    let estimate = estimator.estimate(input, &toon);
    let factors = ArbiterFactors {
        size: (input.len() as f64 / 1024.0).clamp(0.0, 1.0),
        uniformity: uniformity(&value),
        provider: cfg.provider_weight,
        reliability: 1.0,
        savings: ratio(estimate.saved, estimate.before),
        roundtrip: 1.0,
    };
    let decision = ArbiterDecision::compose(factors, Vec::new());
    let converted = decision.should_convert(cfg.threshold);
    let text = if converted { toon } else { input.to_owned() };
    Ok(Arc::new(ArbiterOutput {
        format,
        decision,
        text,
        converted,
        estimate,
    }))
}

fn parse_value(input: &str, format: Format, limits: ToonLimits) -> Result<Value, ArbiterError> {
    match format {
        Format::Json => {
            // Zero-copy iterative FSM pre-validation (A1, A2, A14): catches depth,
            // node/string limits, and duplicate keys before allocating Value.
            let _doc = Document::parse(input.as_bytes(), limits)?;
            serde_json::from_str(input).map_err(|error| ArbiterError::InvalidString {
                byte_offset: 0,
                detail: error.to_string(),
            })
        }
        Format::Yaml => {
            serde_saphyr::from_str(input).map_err(|error| ArbiterError::InvalidString {
                byte_offset: 0,
                detail: error.to_string(),
            })
        }
        Format::Toon => decode::<Value>(input, &DecodeOptions::default()).map_err(|error| {
            ArbiterError::InvalidString {
                byte_offset: 0,
                detail: error.to_string(),
            }
        }),
        _ => Err(ArbiterError::InvalidString {
            byte_offset: 0,
            detail: "format is not convertible".to_owned(),
        }),
    }
}

/// The mandatory round-trip: `Some(toon)` only when `decode(encode(v)) == v`.
fn roundtrip(
    value: &Value,
    encode_options: &EncodeOptions,
    decode_options: &DecodeOptions,
) -> Option<String> {
    let toon = encode(value, encode_options).ok()?;
    let decoded: Value = decode(&toon, decode_options).ok()?;
    if &decoded == value {
        Some(toon)
    } else {
        None
    }
}

/// Iterative (stack-based, non-recursive) validation of depth, node count, and
/// string sizes.
fn validate_value(value: &Value, limits: ToonLimits) -> Result<(), ArbiterError> {
    let mut stack: Vec<(&Value, u32)> = vec![(value, 0)];
    let mut nodes: u64 = 0;
    while let Some((node, depth)) = stack.pop() {
        nodes += 1;
        if nodes > limits.max_nodes {
            return Err(ArbiterError::BlockTooLarge {
                byte_offset: 0,
                size: nodes,
                max: limits.max_nodes,
            });
        }
        if depth > limits.max_depth {
            return Err(ArbiterError::DepthLimit {
                byte_offset: 0,
                max_depth: limits.max_depth,
            });
        }
        match node {
            Value::String(text) => {
                if text.len() as u64 > limits.max_string_bytes {
                    return Err(ArbiterError::InvalidString {
                        byte_offset: 0,
                        detail: format!(
                            "string of {} bytes exceeds limit {}",
                            text.len(),
                            limits.max_string_bytes
                        ),
                    });
                }
            }
            Value::Array(items) => {
                for item in items {
                    stack.push((item, depth + 1));
                }
            }
            Value::Object(map) => {
                for (key, item) in map {
                    if key.len() as u64 > limits.max_string_bytes {
                        return Err(ArbiterError::InvalidString {
                            byte_offset: 0,
                            detail: format!(
                                "key of {} bytes exceeds limit {}",
                                key.len(),
                                limits.max_string_bytes
                            ),
                        });
                    }
                    stack.push((item, depth + 1));
                }
            }
            _ => {}
        }
    }
    Ok(())
}

fn is_beneficial(value: &Value, min_array_len: usize) -> bool {
    match value {
        Value::Array(items) => is_uniform_object_array(items, min_array_len),
        Value::Object(map) => map
            .values()
            .any(|value| matches!(value, Value::Array(items) if is_uniform_object_array(items, min_array_len))),
        _ => false,
    }
}

fn is_uniform_object_array(items: &[Value], min_array_len: usize) -> bool {
    items.len() >= min_array_len && items.iter().all(Value::is_object)
}

fn uniformity(value: &Value) -> f64 {
    match value {
        Value::Array(items) => array_uniformity(items),
        Value::Object(map) => map
            .values()
            .filter_map(|value| match value {
                Value::Array(items) => Some(array_uniformity(items)),
                _ => None,
            })
            .fold(0.0_f64, f64::max),
        _ => 0.0,
    }
}

fn array_uniformity(items: &[Value]) -> f64 {
    if items.is_empty() {
        return 0.0;
    }
    let object_items: Vec<&serde_json::Map<String, Value>> =
        items.iter().filter_map(Value::as_object).collect();
    if object_items.is_empty() {
        return 0.0;
    }
    let object_ratio = object_items.len() as f64 / items.len() as f64;
    let first_keys: Vec<&str> = object_items[0].keys().map(String::as_str).collect();
    let matching = object_items
        .iter()
        .filter(|map| {
            let keys: Vec<&str> = map.keys().map(String::as_str).collect();
            keys == first_keys
        })
        .count();
    let consistency = matching as f64 / object_items.len() as f64;
    object_ratio * consistency
}

fn ratio(numerator: usize, denominator: usize) -> f64 {
    if denominator == 0 {
        0.0
    } else {
        (numerator as f64 / denominator as f64).clamp(0.0, 1.0)
    }
}

fn build_original(
    input: &str,
    format: Format,
    blocker: Blocker,
    provider_weight: f64,
) -> ArbiterOutput {
    let estimator = TokenSavingsEstimator::heuristic(Provider::OpenAi);
    let estimate = estimator.estimate(input, input);
    let factors = ArbiterFactors {
        size: (input.len() as f64 / 1024.0).clamp(0.0, 1.0),
        uniformity: 0.0,
        provider: provider_weight,
        reliability: 0.0,
        savings: 0.0,
        roundtrip: 0.0,
    };
    let decision = ArbiterDecision::compose(factors, vec![blocker]);
    ArbiterOutput {
        format,
        decision,
        text: input.to_owned(),
        converted: false,
        estimate,
    }
}

fn blocker_for_error(error: &ArbiterError) -> Blocker {
    match error {
        ArbiterError::DepthLimit { .. } => Blocker::DepthExceeded,
        ArbiterError::BlockTooLarge { .. } => Blocker::BlockTooLarge,
        _ => Blocker::RoundtripFailed,
    }
}

fn audit_signature(cached: &Cached, format: Format) -> String {
    match cached {
        Ok(output) => {
            let blockers: Vec<&str> = output
                .decision
                .blockers
                .iter()
                .map(|b| b.as_str())
                .collect();
            format!(
                "{}|converted={}|blockers={}",
                format.as_str(),
                output.converted,
                blockers.join(",")
            )
        }
        Err(error) => format!(
            "{}|error={}|recovery={}",
            format.as_str(),
            error_name(error),
            error.recovery().as_str()
        ),
    }
}

fn error_name(error: &ArbiterError) -> &'static str {
    match error {
        ArbiterError::LengthMismatch { .. } => "length_mismatch",
        ArbiterError::DuplicateKey { .. } => "duplicate_key",
        ArbiterError::DepthLimit { .. } => "depth_limit",
        ArbiterError::InvalidString { .. } => "invalid_string",
        ArbiterError::BlockTooLarge { .. } => "block_too_large",
        ArbiterError::RoundtripFailed { .. } => "roundtrip_failed",
        ArbiterError::EmptyBlock { .. } => "empty_block",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn small_arbiter() -> FormatArbiter {
        // Threshold 0.0 so any beneficial, round-trip-safe block converts in
        // tests; blockers still force the score to 0 in the negative cases.
        FormatArbiter::new(ToonLimits::desk(), 0.0)
            .with_min_block_size(1)
            .with_min_array_len(2)
    }

    #[test]
    fn detects_each_format() {
        assert_eq!(detect_format(r#"{"a":1}"#), Format::Json);
        assert_eq!(
            detect_format("users:\n  - id: 1\n    name: Alice\n"),
            Format::Yaml
        );
        assert_eq!(
            detect_format("[2]{id,name}:\n  1,Alice\n  2,Bob"),
            Format::Toon
        );
        assert_eq!(detect_format("<root><a>1</a></root>"), Format::Xml);
        assert_eq!(detect_format("a,b,c\n1,2,3\n4,5,6"), Format::Csv);
        assert_eq!(detect_format("   \n  "), Format::PlainText);
        assert!(matches!(
            detect_format("just some words"),
            Format::PlainText | Format::Unknown
        ));
    }

    #[test]
    fn looks_like_toon_matches_header_markers() {
        assert!(looks_like_toon("[3]{a,b}:"));
        assert!(looks_like_toon("  [10]: x,y"));
        assert!(!looks_like_toon("[abc]:"));
        assert!(!looks_like_toon("[]:"));
        assert!(!looks_like_toon("[2] x"));
        assert!(!looks_like_toon("{}"));
    }

    #[test]
    fn exact_integer_preserves_full_precision() {
        // 2^53 + 1 cannot be represented exactly as f64; exact parsing keeps it.
        assert_eq!(
            exact_integer("9007199254740993"),
            Some(9_007_199_254_740_993)
        );
        assert_eq!(exact_integer("-42"), Some(-42));
        assert_eq!(exact_integer("+7"), Some(7));
        assert_eq!(exact_integer("1.0"), None);
        assert_eq!(exact_integer("1e3"), None);
        assert_eq!(exact_integer(""), None);
        assert_eq!(exact_integer("12a"), None);
    }

    #[test]
    fn converts_a_beneficial_json_array() {
        let arbiter = small_arbiter();
        let input = r#"[{"id":1,"name":"a"},{"id":2,"name":"b"}]"#;
        let output = arbiter.arbitrate_or_original(1, input);
        assert_eq!(output.format, Format::Json);
        assert!(output.converted);
        assert!(output.text.contains("[2]{"));
        assert!(output.decision.blockers.is_empty());
    }

    #[test]
    fn keeps_original_for_a_non_beneficial_block() {
        let arbiter = small_arbiter();
        // A short object (not a uniform array) is not beneficial.
        let input = r#"{"single":"value"}"#;
        let output = arbiter.arbitrate_or_original(2, input);
        assert!(!output.converted);
        assert_eq!(output.text, input);
        assert!(output.decision.blockers.contains(&Blocker::NotBeneficial));
    }

    #[test]
    fn falls_back_to_original_on_a_round_trip_corruption() {
        // `100000.0` is normalized by the encoder to an integer token, so the
        // round-trip is lossy; the arbiter must keep the original JSON.
        let arbiter = small_arbiter();
        let input = r#"[{"score":100000.0},{"score":200000.0}]"#;
        let output = arbiter.arbitrate_or_original(3, input);
        assert!(!output.converted);
        assert_eq!(output.text, input);
        assert!(output.decision.blockers.contains(&Blocker::RoundtripFailed));
    }

    #[test]
    fn rejects_oversized_input_with_a_typed_error() {
        let limits = ToonLimits {
            max_input_bytes: 8,
            ..ToonLimits::desk()
        };
        let arbiter = FormatArbiter::new(limits, DEFAULT_THRESHOLD).with_min_block_size(1);
        let input = r#"[{"id":1,"name":"a"}]"#;
        let error = arbiter
            .arbitrate(9, input)
            .expect_err("oversized input must error");
        assert!(matches!(error, ArbiterError::BlockTooLarge { .. }));
        // The infallible variant still returns the original bytes.
        let output = arbiter.arbitrate_or_original(9, input);
        assert_eq!(output.text, input);
        assert!(!output.converted);
    }

    #[test]
    fn rejects_excessive_depth_with_a_typed_error() {
        let limits = ToonLimits {
            max_depth: 1,
            ..ToonLimits::desk()
        };
        let arbiter = FormatArbiter::new(limits, DEFAULT_THRESHOLD).with_min_block_size(1);
        let error = arbiter
            .arbitrate(10, "[[[1]]]")
            .expect_err("deep nesting must error");
        assert!(matches!(error, ArbiterError::DepthLimit { .. }));
    }

    #[test]
    fn arbitrate_bytes_rejects_invalid_utf8() {
        let arbiter = small_arbiter();
        let error = arbiter
            .arbitrate_bytes(11, &[0xff, 0xfe])
            .expect_err("invalid utf-8 must error");
        assert!(matches!(error, ArbiterError::InvalidString { .. }));
    }

    #[test]
    fn same_block_id_with_different_content_never_shares_a_cache_entry() {
        // Regression: the cache used to be keyed on (block_id, format) only, so
        // the second call below returned the first call's output.
        let arbiter = small_arbiter();
        let first = r#"[{"id":1,"name":"alice"},{"id":2,"name":"bob"}]"#;
        let second = r#"[{"id":7,"name":"mallory"},{"id":8,"name":"trent"}]"#;
        let a = arbiter.arbitrate_or_original(1, first);
        let b = arbiter.arbitrate_or_original(1, second);
        assert_ne!(a.text, b.text);
        assert!(b.text.contains("mallory"));
        assert!(!b.text.contains("alice"));
        assert_eq!(arbiter.cache_size(), 2);
        // Each input is still a cache hit on repeat.
        assert_eq!(arbiter.arbitrate_or_original(1, first), a);
        assert_eq!(arbiter.arbitrate_or_original(1, second), b);
        assert_eq!(arbiter.cache_size(), 2);
    }

    #[test]
    fn identical_content_under_one_block_id_is_cached_once() {
        let arbiter = small_arbiter();
        let input = r#"[{"id":1,"v":"a"},{"id":2,"v":"b"}]"#;
        let _ = arbiter.arbitrate_or_original(5, input);
        let _ = arbiter.arbitrate_or_original(5, input);
        assert_eq!(arbiter.cache_size(), 1);
        assert_eq!(arbiter.format_of(5), Some(Format::Json));
    }

    #[test]
    fn repeated_arbitration_is_stable() {
        let arbiter = small_arbiter();
        let input = r#"[{"id":1,"v":"a"},{"id":2,"v":"b"}]"#;
        let first = arbiter.arbitrate_or_original(12, input);
        let second = arbiter.arbitrate_or_original(12, input);
        assert_eq!(first, second);
    }

    #[test]
    fn span_borrows_input_without_panicking() {
        let input = "hello world";
        let span = Span::new(6, 5);
        assert_eq!(span.get(input), "world");
        // Out-of-range spans yield an empty slice, never a panic.
        assert_eq!(Span::new(100, 5).get(input), "");
    }
}
