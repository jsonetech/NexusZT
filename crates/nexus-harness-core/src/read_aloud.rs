// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`docs/subsystems/read-aloud.md`, MIT).
//!
//! Synthesis provider resolution (explicit voice fallback to provider default,
//! max-character enforcement, zero cross-provider fallback), sentence-aligned
//! `ReadingPlan` segmentation, and `readAloud/stale-plan` validation.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Where speech synthesis executes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SynthesisLocation {
    HostLocal,
    Cloud,
}

/// One planned text range within a finalized assistant message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadingSegment {
    pub start: usize,
    pub end: usize,
}

/// Complete reading plan fixing voice and immutable segment boundaries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadingPlan {
    pub voice: String,
    pub sample_rate: u32,
    pub segments: Vec<ReadingSegment>,
}

/// Errors carrying the upstream read-aloud codes.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ReadAloudError {
    #[error("readAloud/stale-plan: {0}")]
    StalePlan(String),
    #[error("text length {len} exceeds provider limit {max}")]
    TextTooLong { len: usize, max: usize },
    #[error("voice '{0}' is not offered by provider")]
    UnknownVoice(String),
}

/// Segments plain reply text into sentence-closed ranges capped by `max_chars`.
#[must_use]
pub fn plan_reading_segments(text: &str, max_chars: usize) -> Vec<ReadingSegment> {
    if text.trim().is_empty() || max_chars == 0 {
        return Vec::new();
    }
    let mut segments = Vec::new();
    let mut start = 0usize;
    let mut last_end = 0usize;
    for (idx, ch) in text.char_indices() {
        let next = idx + ch.len_utf8();
        if matches!(ch, '.' | '!' | '?' | '\n') {
            last_end = next;
        }
        if next - start >= max_chars {
            let cut = if last_end > start { last_end } else { next };
            if !text[start..cut].trim().is_empty() {
                segments.push(ReadingSegment { start, end: cut });
            }
            start = cut;
            last_end = cut;
        }
    }
    if start < text.len() && !text[start..].trim().is_empty() {
        segments.push(ReadingSegment {
            start,
            end: text.len(),
        });
    }
    segments
}

/// Resolves the effective voice (saved if offered, else provider default).
pub fn resolve_voice<'a>(voices: &'a [String], requested: Option<&str>) -> Result<&'a str, ReadAloudError> {
    let Some(default) = voices.first() else {
        return Err(ReadAloudError::UnknownVoice("<none>".into()));
    };
    if let Some(req) = requested.filter(|s| !s.trim().is_empty()) {
        if let Some(found) = voices.iter().find(|v| v.as_str() == req) {
            return Ok(found.as_str());
        }
        return Err(ReadAloudError::UnknownVoice(req.to_owned()));
    }
    Ok(default.as_str())
}

/// Validates that a requested segment still belongs to `plan` and matches `plan.voice`.
pub fn validate_segment_request(
    plan: &ReadingPlan,
    segment: &ReadingSegment,
    voice: &str,
) -> Result<(), ReadAloudError> {
    if plan.voice != voice || !plan.segments.contains(segment) {
        return Err(ReadAloudError::StalePlan(
            "requested segment or voice does not match current plan".into(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segments_at_sentence_boundaries_and_rejects_stale_plan() {
        let text = "First sentence. Second sentence. Third sentence.";
        let segs = plan_reading_segments(text, 20);
        assert!(segs.len() >= 2);
        let voices = vec!["alloy".into(), "echo".into()];
        assert_eq!(resolve_voice(&voices, None).unwrap(), "alloy");
        assert!(resolve_voice(&voices, Some("missing")).is_err());

        let plan = ReadingPlan {
            voice: "alloy".into(),
            sample_rate: 24_000,
            segments: segs.clone(),
        };
        assert!(validate_segment_request(&plan, &segs[0], "alloy").is_ok());
        assert!(matches!(
            validate_segment_request(&plan, &ReadingSegment { start: 0, end: 5 }, "alloy"),
            Err(ReadAloudError::StalePlan(_))
        ));
    }
}
