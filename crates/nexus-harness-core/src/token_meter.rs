// SPDX-License-Identifier: Apache-2.0
//! Production-grade clean-room port of `deepseek-ai/deepseek-harness`
//! (`packages/llm/token-meter`, MIT).
//!
//! Computes detached, immutable request-pressure and surface-node token
//! measurements anchored to either conservative provider usage or the fixed
//! UTF-8 heuristic.

use serde::{Deserialize, Serialize};

use crate::session::{SessionEvent, SessionLog};

/// Baseline anchor used for a [`TokenMeasurement`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TokenMeasurementBaseline {
    Usage {
        provider_tokens: u64,
        anchor_surface_tokens: u64,
        envelope_hash: String,
    },
    Estimated,
}

/// One token-priced node in the ordered session surface.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TokenSurfaceNode {
    pub seq: u64,
    pub tokens: u64,
    pub heuristic_tokens: u64,
}

/// Detached immutable snapshot of request pressure and surface token pricing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TokenMeasurement {
    pub log_revision: usize,
    pub baseline: TokenMeasurementBaseline,
    pub surface_delta_tokens: i64,
    pub total_tokens: u64,
    pub surface_tokens: u64,
    pub nodes: Vec<TokenSurfaceNode>,
}

/// Approximate context occupancy projection for status bars and alerts.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContextPressureProjection {
    pub pressure_tokens: Option<u64>,
    pub projected_tokens: Option<u64>,
    pub context_window: Option<u64>,
}

/// Fixed service heuristic pricing one text string (UTF-8 aware, role-agnostic).
/// Uses ~4 bytes per token rounded up with a minimum of 1 for non-empty text.
#[must_use]
pub fn estimate_text_tokens(text: &str) -> u64 {
    if text.is_empty() {
        return 0;
    }
    ((text.len() as u64).saturating_add(3)) / 4
}

/// Estimates one model-visible event payload plus fixed role-framing overhead.
#[must_use]
pub fn estimate_event_tokens(ev: &SessionEvent, image_tokens_override: Option<u64>) -> u64 {
    const ROLE_FRAMING: u64 = 4;
    let text_tokens = match ev.payload.get("text").and_then(|v| v.as_str()) {
        Some(s) => estimate_text_tokens(s),
        None => estimate_text_tokens(&ev.payload.to_string()),
    };
    let images = ev
        .payload
        .get("image_count")
        .and_then(|v| v.as_u64())
        .unwrap_or(0);
    let per_image = image_tokens_override.unwrap_or(256);
    ROLE_FRAMING
        .saturating_add(text_tokens)
        .saturating_add(images.saturating_mul(per_image))
}

/// Measures request pressure and surface nodes through the durable tail of `log`.
///
/// Reuses a logged provider `usage` anchor **only** when its `envelope_hash`
/// matches `envelope_hash` and `provider_tokens >= anchor_surface_tokens`.
#[must_use]
pub fn measure_tokens(
    log: &SessionLog,
    envelope_hash: &str,
    route_image_price: Option<u64>,
) -> TokenMeasurement {
    let events = log.events();
    let mut nodes = Vec::with_capacity(events.len());
    let mut surface_tokens = 0u64;
    let mut latest_usage: Option<(u64, u64, String)> = None;

    for ev in events {
        let heuristic = estimate_event_tokens(ev, None);
        let priced = estimate_event_tokens(ev, route_image_price);
        surface_tokens = surface_tokens.saturating_add(priced);
        nodes.push(TokenSurfaceNode {
            seq: ev.seq,
            tokens: priced,
            heuristic_tokens: heuristic,
        });

        if let Some(u) = ev.payload.get("usage") {
            let prompt = u.get("prompt_tokens").and_then(|v| v.as_u64()).unwrap_or(0);
            let cache_r = u
                .get("cache_read_tokens")
                .and_then(|v| v.as_u64())
                .unwrap_or(0);
            let cache_w = u
                .get("cache_write_tokens")
                .and_then(|v| v.as_u64())
                .unwrap_or(0);
            let env = u
                .get("envelope_hash")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_owned();
            let provider_total = prompt.saturating_add(cache_r).saturating_add(cache_w);
            latest_usage = Some((provider_total, surface_tokens, env));
        }
    }

    let (baseline, surface_delta_tokens, total_tokens) = match latest_usage {
        Some((provider_tokens, anchor_surface, env))
            if env == envelope_hash && provider_tokens >= anchor_surface =>
        {
            let delta = (surface_tokens as i128 - anchor_surface as i128)
                .clamp(i64::MIN as i128, i64::MAX as i128) as i64;
            let total = (provider_tokens as i128 + delta as i128).max(0) as u64;
            (
                TokenMeasurementBaseline::Usage {
                    provider_tokens,
                    anchor_surface_tokens: anchor_surface,
                    envelope_hash: env,
                },
                delta,
                total,
            )
        }
        _ => (TokenMeasurementBaseline::Estimated, 0, surface_tokens),
    };

    TokenMeasurement {
        log_revision: events.len(),
        baseline,
        surface_delta_tokens,
        total_tokens,
        surface_tokens,
        nodes,
    }
}

/// Synchronously projects display-oriented context occupancy from `log`.
#[must_use]
pub fn project_context_pressure(log: &SessionLog) -> ContextPressureProjection {
    let mut pressure_tokens = None;
    let mut context_window = None;
    let mut anchor_heuristic = 0u64;
    let mut total_heuristic = 0u64;

    for ev in log.events() {
        total_heuristic = total_heuristic.saturating_add(estimate_event_tokens(ev, None));
        if let Some(u) = ev.payload.get("usage") {
            let prompt = u.get("prompt_tokens").and_then(|v| v.as_u64()).unwrap_or(0);
            let cache_r = u
                .get("cache_read_tokens")
                .and_then(|v| v.as_u64())
                .unwrap_or(0);
            let cache_w = u
                .get("cache_write_tokens")
                .and_then(|v| v.as_u64())
                .unwrap_or(0);
            pressure_tokens = Some(prompt.saturating_add(cache_r).saturating_add(cache_w));
            anchor_heuristic = total_heuristic;
        }
        if let Some(win) = ev.payload.get("context_window").and_then(|v| v.as_u64()) {
            context_window = Some(win);
        }
    }

    let projected_tokens = pressure_tokens.map(|p| {
        let delta = total_heuristic.saturating_sub(anchor_heuristic);
        p.saturating_add(delta)
    });

    ContextPressureProjection {
        pressure_tokens,
        projected_tokens,
        context_window,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::SessionEventKind;
    use serde_json::json;
    use uuid::Uuid;

    #[test]
    fn token_meter_reuses_conservative_usage_anchor_and_tracks_delta() {
        let mut log = SessionLog::new(Uuid::nil());
        log.append(
            0,
            0,
            "m0",
            SessionEventKind::SystemMessage,
            1,
            json!({"text": "hello world", "image_count": 1}),
        );
        log.append(
            0,
            1,
            "u0",
            SessionEventKind::TurnEnd,
            2,
            json!({
                "context_window": 128_000,
                "usage": {
                    "prompt_tokens": 500,
                    "cache_read_tokens": 100,
                    "cache_write_tokens": 0,
                    "envelope_hash": "env-a"
                }
            }),
        );
        log.append(
            1,
            0,
            "m1",
            SessionEventKind::SystemMessage,
            3,
            json!({"text": "follow up message after usage anchor"}),
        );

        let m = measure_tokens(&log, "env-a", Some(128));
        assert_eq!(m.log_revision, 3);
        assert!(matches!(m.baseline, TokenMeasurementBaseline::Usage { provider_tokens: 600, .. }));
        assert!(m.surface_delta_tokens > 0);
        assert_eq!(m.total_tokens, (600i64 + m.surface_delta_tokens) as u64);

        // Envelope mismatch falls back to Estimated.
        let est = measure_tokens(&log, "env-b", Some(128));
        assert_eq!(est.baseline, TokenMeasurementBaseline::Estimated);
        assert_eq!(est.total_tokens, est.surface_tokens);

        let p = project_context_pressure(&log);
        assert_eq!(p.pressure_tokens, Some(600));
        assert_eq!(p.context_window, Some(128_000));
        assert!(p.projected_tokens.unwrap() > 600);
    }
}
