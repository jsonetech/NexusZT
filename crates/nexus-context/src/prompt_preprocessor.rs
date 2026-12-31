//! Embedded structured-block detection and compression.
//!
//! [`PromptPreprocessor`] scans a user prompt and compresses **only** the
//! embedded structured JSON blocks it finds, leaving all prose byte-for-byte
//! untouched. A "structured block" is either:
//!
//! - a fenced code block whose info string is `json` (```` ```json … ``` ````),
//!   where the block region spans the opening fence through the closing fence;
//! - a maximal run of consecutive non-blank lines whose first trimmed character
//!   is `{` or `[` and which parses as a single JSON value.
//!
//! Each block is compressed only when it is *beneficial* (an array of at least
//! `min_array_len` uniform objects, or an object containing such an array) and
//! its raw JSON is at least `min_block_size` bytes. Conversion goes through
//! [`ToonEncoder`], so the mandatory `decode(encode(v)) == v` round-trip is
//! enforced: a block that does not survive is kept as its **original** JSON
//! (silent fallback). No error is surfaced for a skipped or fallen-back block.

use serde_json::Value;

use crate::agent_safe::{Representation, ToonEncoder};
use crate::token_estimator::heuristic_token_count;

/// A logical segment of a prompt produced by [`scan_segments`].
///
/// Segments tile the input exactly: concatenating every [`Segment::Prose`] slice
/// and every [`Segment::JsonBlock`] string reproduces the original prompt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Segment<'a> {
    /// Verbatim prose (any text that is not part of a structured block).
    Prose(&'a str),
    /// A structured block, stored as its full raw region text (including any
    /// surrounding ```` ```json ```` fence markers).
    JsonBlock(String),
}

/// The result of preprocessing a prompt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreprocessedPrompt {
    /// The prompt with every beneficial, round-trip-safe block replaced by TOON.
    pub text: String,
    /// How many blocks were actually converted to TOON.
    pub blocks_converted: usize,
    /// Estimated tokens saved (heuristic char/4 before vs. after).
    pub tokens_saved_estimate: usize,
}

/// Detects and compresses embedded structured JSON blocks in a prompt.
///
/// Construct with [`PromptPreprocessor::new`] supplying the minimum block size
/// (in bytes of raw JSON) and the minimum array length, or use [`Default`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PromptPreprocessor {
    min_block_size: usize,
    min_array_len: usize,
}

impl Default for PromptPreprocessor {
    fn default() -> Self {
        Self {
            min_block_size: 120,
            min_array_len: 5,
        }
    }
}

impl PromptPreprocessor {
    /// Create a preprocessor with the given thresholds.
    ///
    /// `min_block_size` is the minimum length in bytes of the raw JSON payload
    /// for a block to be considered; `min_array_len` is the minimum number of
    /// uniform objects an array must hold to be considered beneficial.
    #[must_use]
    pub fn new(min_block_size: usize, min_array_len: usize) -> Self {
        Self {
            min_block_size,
            min_array_len,
        }
    }

    /// The minimum raw-JSON block size (bytes) currently in effect.
    #[must_use]
    pub fn min_block_size(&self) -> usize {
        self.min_block_size
    }

    /// The minimum array length currently in effect.
    #[must_use]
    pub fn min_array_len(&self) -> usize {
        self.min_array_len
    }

    /// Preprocess `prompt`, compressing every beneficial, safe block to TOON.
    ///
    /// Prose is preserved byte-for-byte. A block is replaced only when it is
    /// beneficial, large enough, and survives the round-trip; otherwise the
    /// original block text is kept unchanged.
    #[must_use]
    pub fn preprocess(&self, prompt: &str) -> PreprocessedPrompt {
        let segments = scan_segments(prompt);
        let mut text = String::with_capacity(prompt.len());
        let mut blocks_converted = 0;
        let mut tokens_saved_estimate = 0;

        for segment in segments {
            match segment {
                Segment::Prose(prose) => text.push_str(prose),
                Segment::JsonBlock(region) => match self.compress_block(&region) {
                    Some((toon, before, after)) => {
                        text.push_str(&toon);
                        blocks_converted += 1;
                        tokens_saved_estimate += before.saturating_sub(after);
                    }
                    None => text.push_str(&region),
                },
            }
        }

        PreprocessedPrompt {
            text,
            blocks_converted,
            tokens_saved_estimate,
        }
    }

    /// Compress a single block region, returning `(toon, tokens_before,
    /// tokens_after)` when the block is beneficial and round-trips, or `None`
    /// to keep the original region.
    fn compress_block(&self, region: &str) -> Option<(String, usize, usize)> {
        let payload = strip_structured_fence(region).trim();
        if payload.len() < self.min_block_size {
            return None;
        }
        let value: Value = serde_json::from_str(payload).ok().or_else(|| {
            let options = serde_saphyr::options! {
                duplicate_keys: serde_saphyr::DuplicateKeyPolicy::Error,
                require_indent: serde_saphyr::RequireIndent::Even,
                budget: serde_saphyr::budget! {
                    max_events: 1_000_000,
                    max_aliases: 50_000,
                    max_anchors: 50_000,
                },
            };
            let yaml = serde_saphyr::from_str_with_options::<Value>(payload, options).ok()?;
            matches!(yaml, Value::Object(_) | Value::Array(_)).then_some(yaml)
        })?;
        if !is_beneficial(&value, self.min_array_len) {
            return None;
        }
        let encoded = ToonEncoder::new().encode(&value).ok()?;
        if encoded.representation != Representation::Toon {
            return None;
        }
        let before = heuristic_token_count(region);
        let after = heuristic_token_count(&encoded.text);
        // Preserve the region's trailing newline so following prose keeps its
        // separation from the compressed block.
        let mut toon = encoded.text;
        toon.push_str(trailing_newline(region));
        Some((toon, before, after))
    }
}

/// Split `input` into [`Segment::Prose`] and [`Segment::JsonBlock`] segments.
///
/// The segments tile the input exactly: concatenating them reproduces `input`.
#[must_use]
pub fn scan_segments(input: &str) -> Vec<Segment<'_>> {
    let lines: Vec<&str> = input.split_inclusive('\n').collect();
    let mut offsets = Vec::with_capacity(lines.len() + 1);
    let mut running = 0;
    for line in &lines {
        offsets.push(running);
        running += line.len();
    }
    offsets.push(running);

    // Ranges are collected first so adjacent prose can be merged before the
    // borrowed slices are produced.
    enum Raw {
        Prose(usize, usize),
        Block(usize, usize),
    }
    let mut raw: Vec<Raw> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let trimmed = lines[i].trim();

        if is_structured_fence_open(trimmed) {
            if let Some(close) = find_fence_close(&lines, i + 1) {
                raw.push(Raw::Block(offsets[i], offsets[close + 1]));
                i = close + 1;
                continue;
            }
            // Unterminated fence: treat the line as prose.
            raw.push(Raw::Prose(offsets[i], offsets[i + 1]));
            i += 1;
            continue;
        }

        if trimmed.starts_with('{') || trimmed.starts_with('[') {
            if let Some(end) = parse_json_run(&lines, i) {
                raw.push(Raw::Block(offsets[i], offsets[end + 1]));
                i = end + 1;
                continue;
            }
            raw.push(Raw::Prose(offsets[i], offsets[i + 1]));
            i += 1;
            continue;
        }

        raw.push(Raw::Prose(offsets[i], offsets[i + 1]));
        i += 1;
    }

    // Merge adjacent prose ranges so the caller sees maximal prose slices.
    let mut merged: Vec<Raw> = Vec::with_capacity(raw.len());
    for seg in raw {
        if let (Some(Raw::Prose(_, prev_end)), Raw::Prose(start, end)) = (merged.last(), &seg) {
            if *prev_end == *start {
                if let Some(Raw::Prose(prev_start, _)) = merged.pop() {
                    merged.push(Raw::Prose(prev_start, *end));
                }
                continue;
            }
        }
        merged.push(seg);
    }

    merged
        .into_iter()
        .map(|seg| match seg {
            Raw::Prose(start, end) => Segment::Prose(&input[start..end]),
            Raw::Block(start, end) => Segment::JsonBlock(input[start..end].to_owned()),
        })
        .collect()
}

/// Returns the inner JSON/YAML text of a block region, stripping a
/// ```` ```json ```` / ```` ```yaml ```` / ```` ```yml ```` fence when present.
#[must_use]
pub fn strip_structured_fence(region: &str) -> &str {
    let Some(nl) = region.find('\n') else {
        return region;
    };
    if !region[..nl].trim().starts_with("```") {
        return region;
    }
    let rest = &region[nl + 1..];
    match rest.rfind("```") {
        Some(close) => &rest[..close],
        None => rest,
    }
}

/// Returns the trailing newline sequence (`\n` / `\r\n`) of a region, or `""`.
fn trailing_newline(region: &str) -> &str {
    let end = region.trim_end_matches(['\n', '\r']).len();
    &region[end..]
}

fn is_structured_fence_open(trimmed: &str) -> bool {
    let Some(rest) = trimmed.strip_prefix("```") else {
        return false;
    };
    matches!(rest.trim(), "json" | "yaml" | "yml")
}

fn find_fence_close(lines: &[&str], from: usize) -> Option<usize> {
    (from..lines.len()).find(|&idx| lines[idx].trim() == "```")
}

/// Try to parse a single JSON value from consecutive lines starting at `start`.
/// Returns the index of the last line consumed on success.
fn parse_json_run(lines: &[&str], start: usize) -> Option<usize> {
    let mut buf = String::new();
    let mut idx = start;
    while idx < lines.len() {
        if idx > start && lines[idx].trim().is_empty() {
            return None;
        }
        buf.push_str(lines[idx]);
        if serde_json::from_str::<Value>(buf.trim()).is_ok() {
            return Some(idx);
        }
        idx += 1;
    }
    None
}

/// A block is beneficial when it is an array of at least `min_array_len` uniform
/// objects, or an object that contains such an array.
fn is_beneficial(value: &Value, min_array_len: usize) -> bool {
    match value {
        Value::Array(items) => is_uniform_object_array(items, min_array_len),
        Value::Object(map) => map.values().any(
            |v| matches!(v, Value::Array(items) if is_uniform_object_array(items, min_array_len)),
        ),
        _ => false,
    }
}

fn is_uniform_object_array(items: &[Value], min_array_len: usize) -> bool {
    items.len() >= min_array_len && items.iter().all(Value::is_object)
}

#[cfg(test)]
mod tests {
    use super::*;

    const BENEFICIAL: &str = "Here is the data:\n```json\n{\"users\":[{\"id\":1,\"name\":\"Alice\",\"role\":\"admin\"},{\"id\":2,\"name\":\"Bob\",\"role\":\"user\"},{\"id\":3,\"name\":\"Cara\",\"role\":\"ops\"},{\"id\":4,\"name\":\"Dan\",\"role\":\"dev\"},{\"id\":5,\"name\":\"Eve\",\"role\":\"qa\"}]}\n```\nThanks!";

    #[test]
    fn leaves_prose_without_blocks_entirely_untouched() {
        let prompt = "Just a plain sentence.\nAnd a second line with no JSON at all.\n";
        let pre = PromptPreprocessor::default();
        let result = pre.preprocess(prompt);
        assert_eq!(result.text, prompt);
        assert_eq!(result.blocks_converted, 0);
        assert_eq!(result.tokens_saved_estimate, 0);
    }

    #[test]
    fn converts_a_beneficial_embedded_array_and_keeps_prose() {
        let pre = PromptPreprocessor::default();
        let result = pre.preprocess(BENEFICIAL);

        assert_eq!(result.blocks_converted, 1);
        assert!(result.tokens_saved_estimate > 0);
        // Prose before and after the block is preserved verbatim.
        assert!(result.text.starts_with("Here is the data:\n"));
        assert!(result.text.ends_with("\nThanks!"));
        // The TOON tabular header replaces the JSON array.
        assert!(result.text.contains("users[5]{id,name,role}:"));
        assert!(!result.text.contains("\"users\""));
    }

    #[test]
    fn skips_blocks_below_the_array_threshold() {
        // Only two objects: below the default min_array_len of 5.
        let prompt = "data:\n```json\n{\"users\":[{\"id\":1},{\"id\":2}]}\n```\n";
        let pre = PromptPreprocessor::default();
        let result = pre.preprocess(prompt);
        assert_eq!(result.text, prompt);
        assert_eq!(result.blocks_converted, 0);
    }

    #[test]
    fn skips_blocks_below_the_size_threshold() {
        // Five objects but the raw JSON is tiny, below min_block_size.
        let prompt = "```json\n[{\"a\":1},{\"a\":2},{\"a\":3},{\"a\":4},{\"a\":5}]\n```";
        let pre = PromptPreprocessor::new(120, 5);
        let result = pre.preprocess(prompt);
        assert_eq!(result.text, prompt);
        assert_eq!(result.blocks_converted, 0);
    }

    #[test]
    fn keeps_original_json_when_round_trip_would_corrupt() {
        // A float that the encoder normalizes to an integer token is lossy, so the
        // block must be kept as the original JSON rather than emitted as TOON.
        let block = "[{\"score\":100000.0},{\"score\":200000.0},{\"score\":300000.0},{\"score\":400000.0},{\"score\":500000.0}]";
        let prompt = format!("values:\n{block}\n");
        let pre = PromptPreprocessor::new(1, 5);
        let result = pre.preprocess(&prompt);

        assert_eq!(result.blocks_converted, 0);
        assert_eq!(result.text, prompt);
    }

    #[test]
    fn scan_segments_tiles_the_input_exactly() {
        let segments = scan_segments(BENEFICIAL);
        let mut rebuilt = String::new();
        let mut saw_block = false;
        for segment in &segments {
            match segment {
                Segment::Prose(s) => rebuilt.push_str(s),
                Segment::JsonBlock(s) => {
                    saw_block = true;
                    rebuilt.push_str(s);
                }
            }
        }
        assert!(saw_block);
        assert_eq!(rebuilt, BENEFICIAL);
    }

    #[test]
    fn converts_a_standalone_bare_array_block() {
        let pre = PromptPreprocessor::new(1, 5);
        let prompt = "prefix\n[{\"id\":1,\"v\":\"a\"},{\"id\":2,\"v\":\"b\"},{\"id\":3,\"v\":\"c\"},{\"id\":4,\"v\":\"d\"},{\"id\":5,\"v\":\"e\"}]\nsuffix\n";
        let result = pre.preprocess(prompt);
        assert_eq!(result.blocks_converted, 1);
        assert!(result.text.starts_with("prefix\n"));
        assert!(result.text.ends_with("\nsuffix\n"));
    }
}
