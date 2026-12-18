//! Aggregation of stored growth events into the report the analytics view
//! consumes.
//!
//! Ports the `/api/growth/report` handler of `server.ts`: range filtering
//! (`24h`, `7d`, `30d`, `all`), quality filtering (`all`, `human`, `bot`),
//! event/channel/device/browser/bot breakdowns, the UTM table, webmaster
//! issues, and the recent-events feed. Count lists keep the server's insertion
//! order on ties because its `Array.prototype.sort` is stable, and every list
//! is capped exactly where the server caps it (10, 15, 15, and 25 entries).
//!
//! The clock is injected through [`aggregate_report_at`] so the range filter is
//! testable; [`aggregate_report`] reads the system clock like the server.

use std::collections::{BTreeMap, HashSet};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::model::growth::{
    GrowthCountItem, GrowthDevice, GrowthEventRecord, GrowthRange, GrowthReportSummary,
    GrowthTrafficClass, GrowthTrafficQuality, GrowthUtmRow, GrowthWebmasterIssue,
    GrowthWebmasterIssueType,
};

/// Maximum number of entries of a count breakdown list.
pub const COUNT_LIST_LIMIT: usize = 10;
/// Maximum number of UTM rows.
pub const UTM_TABLE_LIMIT: usize = 15;
/// Maximum number of webmaster issues.
pub const WEBMASTER_ISSUE_LIMIT: usize = 15;
/// Maximum number of recent events.
pub const RECENT_EVENT_LIMIT: usize = 25;

/// Fallback message of a webmaster issue without an error message.
pub const WEBMASTER_ISSUE_FALLBACK_MESSAGE: &str = "Error registrado en runtime del cliente";

/// Ports the report handler using the system clock.
#[must_use]
pub fn aggregate_report(
    events: &[GrowthEventRecord],
    site_id: &str,
    range: GrowthRange,
    quality: GrowthTrafficQuality,
) -> GrowthReportSummary {
    aggregate_report_at(events, site_id, range, quality, now_ms())
}

/// Ports the report handler with an explicit `now` in milliseconds since the
/// Unix epoch.
///
/// The range filter mirrors `Date.parse`: an event whose timestamp cannot be
/// parsed is kept, and an event in the future is kept.
#[must_use]
pub fn aggregate_report_at(
    events: &[GrowthEventRecord],
    site_id: &str,
    range: GrowthRange,
    quality: GrowthTrafficQuality,
    now_ms: i64,
) -> GrowthReportSummary {
    let range_ms: Option<i64> = match range {
        GrowthRange::Hours24 => Some(24 * 3600 * 1000),
        GrowthRange::Days7 => Some(7 * 24 * 3600 * 1000),
        GrowthRange::Days30 => Some(30 * 24 * 3600 * 1000),
        GrowthRange::All => None,
    };

    let site_events: Vec<&GrowthEventRecord> = events
        .iter()
        .filter(|event| {
            if event.site_id != site_id {
                return false;
            }
            if let Some(range_ms) = range_ms {
                if let Some(timestamp) = parse_iso8601_ms(&event.timestamp) {
                    if now_ms - timestamp > range_ms {
                        return false;
                    }
                }
            }
            true
        })
        .collect();

    let human_events_total = site_events
        .iter()
        .filter(|event| event.traffic_quality == GrowthTrafficClass::Human)
        .count();
    let bot_events_total = site_events
        .iter()
        .filter(|event| event.traffic_quality == GrowthTrafficClass::Bot)
        .count();

    let filtered: Vec<&GrowthEventRecord> = site_events
        .iter()
        .copied()
        .filter(|event| match quality {
            GrowthTrafficQuality::All => true,
            GrowthTrafficQuality::Human => event.traffic_quality == GrowthTrafficClass::Human,
            GrowthTrafficQuality::Bot => event.traffic_quality == GrowthTrafficClass::Bot,
        })
        .collect();

    let mut event_counts: BTreeMap<String, u32> = BTreeMap::new();
    let mut paths: HashSet<&str> = HashSet::new();
    let mut channels: Vec<(String, u32)> = Vec::new();
    let mut devices: Vec<(String, u32)> = Vec::new();
    let mut browsers: Vec<(String, u32)> = Vec::new();
    let mut bot_categories: Vec<(String, u32)> = Vec::new();
    let mut utm_entries: Vec<UtmEntry> = Vec::new();
    let mut webmaster_issues: Vec<GrowthWebmasterIssue> = Vec::new();

    for event in &filtered {
        *event_counts.entry(event.event_name.clone()).or_insert(0) += 1;
        paths.insert(event.path.as_str());
        bump(&mut channels, &event.channel);
        bump(&mut devices, device_label(event.device));
        bump(&mut browsers, &event.browser);

        if event.traffic_quality == GrowthTrafficClass::Bot {
            bump(&mut bot_categories, &event.bot_category);
        }

        if !event.utm_source.is_empty()
            || !event.utm_campaign.is_empty()
            || !event.utm_medium.is_empty()
        {
            let source = or_default(&event.utm_source, "(direct)");
            let medium = or_default(&event.utm_medium, "(none)");
            let campaign = or_default(&event.utm_campaign, "(sin campaña)");
            let key = format!("{source}|{medium}|{campaign}");
            let position = match utm_entries.iter().position(|entry| entry.key == key) {
                Some(position) => position,
                None => {
                    utm_entries.push(UtmEntry {
                        key,
                        source,
                        medium,
                        campaign,
                        channel: event.channel.clone(),
                        hits: 0,
                        conversions: 0,
                    });
                    utm_entries.len() - 1
                }
            };
            let entry = &mut utm_entries[position];
            entry.hits += 1;
            if event.event_name == "purchase" || event.event_name == "conversion" {
                entry.conversions += 1;
            }
        }

        let status_code = event.status_code.unwrap_or(0.0);
        if event.event_name == "js_error" || status_code >= 400.0 {
            let status_code = if status_code == 0.0 || status_code.is_nan() {
                500.0
            } else {
                status_code
            };
            webmaster_issues.push(GrowthWebmasterIssue {
                id: event.id.clone(),
                timestamp: event.timestamp.clone(),
                issue_type: if event.event_name == "js_error" {
                    GrowthWebmasterIssueType::JsError
                } else {
                    GrowthWebmasterIssueType::HttpError
                },
                status_code,
                path: event.path.clone(),
                message: match &event.error_message {
                    Some(message) if !message.is_empty() => message.clone(),
                    _ => WEBMASTER_ISSUE_FALLBACK_MESSAGE.to_string(),
                },
                device: device_label(event.device).to_string(),
            });
        }
    }

    let page_views = f64::from(event_counts.get("page_view").copied().unwrap_or(0));
    let purchases = f64::from(
        event_counts.get("purchase").copied().unwrap_or(0)
            + event_counts.get("conversion").copied().unwrap_or(0),
    );
    let base_for_rate = if page_views > 0.0 {
        page_views
    } else {
        filtered.len() as f64
    };
    let conversion_rate_pct = if base_for_rate > 0.0 {
        round_tenth((purchases / base_for_rate) * 1000.0)
    } else {
        0.0
    };

    utm_entries.sort_by_key(|entry| std::cmp::Reverse(entry.hits));
    utm_entries.truncate(UTM_TABLE_LIMIT);
    let utm_table: Vec<GrowthUtmRow> = utm_entries
        .into_iter()
        .map(|entry| GrowthUtmRow {
            source: entry.source,
            medium: entry.medium,
            campaign: entry.campaign,
            channel: entry.channel,
            hits: f64::from(entry.hits),
            conversions: f64::from(entry.conversions),
            conversion_pct: if entry.hits > 0 {
                round_tenth(f64::from(entry.conversions) / f64::from(entry.hits) * 1000.0)
            } else {
                0.0
            },
        })
        .collect();

    let webmaster_issues: Vec<GrowthWebmasterIssue> = webmaster_issues
        .into_iter()
        .rev()
        .take(WEBMASTER_ISSUE_LIMIT)
        .collect();
    let recent_events: Vec<GrowthEventRecord> = filtered
        .iter()
        .rev()
        .take(RECENT_EVENT_LIMIT)
        .map(|event| (*event).clone())
        .collect();

    GrowthReportSummary {
        site_id: site_id.to_string(),
        range,
        quality,
        total_events: filtered.len() as f64,
        human_events: human_events_total as f64,
        bot_events: bot_events_total as f64,
        unique_paths: paths.len() as f64,
        conversion_rate_pct,
        event_counts,
        channels: to_count_list(&channels, filtered.len() as f64),
        devices: to_count_list(&devices, filtered.len() as f64),
        browsers: to_count_list(&browsers, filtered.len() as f64),
        bot_categories: to_count_list(&bot_categories, bot_events_total as f64),
        utm_table,
        webmaster_issues,
        recent_events,
    }
}

// ── Query parameter parsing ─────────────────────────────────────────────

/// Ports the report handler's `range` parsing: `24h`, `7d`, `30d`, `all`,
/// otherwise `30d`.
#[must_use]
pub fn parse_range_param(raw: &str) -> GrowthRange {
    match crate::growth::clean_growth_str(raw, 10).as_str() {
        "24h" => GrowthRange::Hours24,
        "7d" => GrowthRange::Days7,
        "all" => GrowthRange::All,
        _ => GrowthRange::Days30,
    }
}

/// Ports the report handler's `quality` parsing: `human`, `bot`, `all`,
/// otherwise `all`.
#[must_use]
pub fn parse_quality_param(raw: &str) -> GrowthTrafficQuality {
    match crate::growth::clean_growth_str(raw, 10).as_str() {
        "human" => GrowthTrafficQuality::Human,
        "bot" => GrowthTrafficQuality::Bot,
        _ => GrowthTrafficQuality::All,
    }
}

// ── Helpers ─────────────────────────────────────────────────────────────

/// One UTM row while it is being aggregated.
struct UtmEntry {
    key: String,
    source: String,
    medium: String,
    campaign: String,
    channel: String,
    hits: u32,
    conversions: u32,
}

/// JavaScript `Math.round(value) / 10`, i.e. one decimal of a per-mille value.
fn round_tenth(per_mille: f64) -> f64 {
    per_mille.round() / 10.0
}

fn or_default(value: &str, fallback: &str) -> String {
    if value.is_empty() {
        fallback.to_string()
    } else {
        value.to_string()
    }
}

fn bump(counts: &mut Vec<(String, u32)>, key: &str) {
    if let Some(entry) = counts.iter_mut().find(|(name, _)| name == key) {
        entry.1 += 1;
    } else {
        counts.push((key.to_string(), 1));
    }
}

/// Ports `toCountList`: stable sort by descending count, cap, and share of the
/// given total.
fn to_count_list(counts: &[(String, u32)], total: f64) -> Vec<GrowthCountItem> {
    let mut sorted = counts.to_vec();
    sorted.sort_by_key(|entry| std::cmp::Reverse(entry.1));
    sorted.truncate(COUNT_LIST_LIMIT);
    sorted
        .into_iter()
        .map(|(name, count)| GrowthCountItem {
            name,
            count: f64::from(count),
            share_pct: if total > 0.0 {
                round_tenth(f64::from(count) / total * 1000.0)
            } else {
                0.0
            },
        })
        .collect()
}

/// Wire label of a device class.
fn device_label(device: GrowthDevice) -> &'static str {
    match device {
        GrowthDevice::Desktop => "desktop",
        GrowthDevice::Tablet => "tablet",
        GrowthDevice::Mobile => "mobile",
        GrowthDevice::Bot => "bot",
    }
}

/// Current time in milliseconds since the Unix epoch.
fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|elapsed| i64::try_from(elapsed.as_millis()).ok())
        .unwrap_or(0)
}

// ── ISO-8601 parsing ────────────────────────────────────────────────────

/// Parses an ISO-8601 timestamp into milliseconds since the Unix epoch.
///
/// Supports `YYYY-MM-DD` and `YYYY-MM-DDTHH:MM[:SS[.fff]][Z|±HH:MM|±HHMM|±HH]`.
/// A timestamp without a timezone is treated as UTC (the JavaScript `Date`
/// would use local time). Returns `None` when the shape is not ISO-8601.
#[must_use]
pub fn parse_iso8601_ms(timestamp: &str) -> Option<i64> {
    let bytes = timestamp.as_bytes();
    let mut index = 0usize;

    let year = parse_digits(bytes, &mut index, 4)?;
    expect(bytes, &mut index, b'-')?;
    let month = parse_digits(bytes, &mut index, 2)?;
    expect(bytes, &mut index, b'-')?;
    let day = parse_digits(bytes, &mut index, 2)?;

    let mut hour = 0u32;
    let mut minute = 0u32;
    let mut second = 0u32;
    let mut millis = 0i64;
    let mut offset_minutes = 0i64;

    if index < bytes.len() {
        match bytes[index] {
            b'T' | b't' | b' ' => index += 1,
            _ => return None,
        }
        hour = parse_digits(bytes, &mut index, 2)?;
        expect(bytes, &mut index, b':')?;
        minute = parse_digits(bytes, &mut index, 2)?;
        if index < bytes.len() && bytes[index] == b':' {
            index += 1;
            second = parse_digits(bytes, &mut index, 2)?;
            if index < bytes.len() && bytes[index] == b'.' {
                index += 1;
                let start = index;
                while index < bytes.len() && bytes[index].is_ascii_digit() {
                    index += 1;
                }
                if index == start {
                    return None;
                }
                let mut scale = 100i64;
                for digit in timestamp[start..index].bytes().take(3) {
                    millis += i64::from(digit - b'0') * scale;
                    scale /= 10;
                }
            }
        }

        if index < bytes.len() {
            match bytes[index] {
                b'Z' | b'z' => index += 1,
                sign @ (b'+' | b'-') => {
                    index += 1;
                    let offset_hour = parse_digits(bytes, &mut index, 2)?;
                    if index < bytes.len() && bytes[index] == b':' {
                        index += 1;
                    }
                    let offset_minute = if index < bytes.len() {
                        parse_digits(bytes, &mut index, 2)?
                    } else {
                        0
                    };
                    let magnitude = i64::from(offset_hour) * 60 + i64::from(offset_minute);
                    offset_minutes = if sign == b'-' { -magnitude } else { magnitude };
                }
                _ => return None,
            }
        }
    }

    if index != bytes.len() {
        return None;
    }
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    if hour > 23 || minute > 59 || second > 59 {
        return None;
    }

    let days = days_from_civil(i64::from(year), month, day);
    let seconds =
        days * 86_400 + i64::from(hour) * 3_600 + i64::from(minute) * 60 + i64::from(second);
    Some((seconds - offset_minutes * 60) * 1000 + millis)
}

fn parse_digits(bytes: &[u8], index: &mut usize, count: usize) -> Option<u32> {
    let end = index.checked_add(count)?;
    let slice = bytes.get(*index..end)?;
    let mut value = 0u32;
    for &byte in slice {
        if !byte.is_ascii_digit() {
            return None;
        }
        value = value * 10 + u32::from(byte - b'0');
    }
    *index = end;
    Some(value)
}

fn expect(bytes: &[u8], index: &mut usize, expected: u8) -> Option<()> {
    if bytes.get(*index) == Some(&expected) {
        *index += 1;
        Some(())
    } else {
        None
    }
}

/// Days since 1970-01-01 of a proleptic Gregorian date.
///
/// Howard Hinnant's `days_from_civil` (public domain), the inverse of the
/// `civil_from_days` used by the adapters.
fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let year_of_era = year - era * 400;
    let month_prime = i64::from(if month > 2 { month - 3 } else { month + 9 });
    let day_of_year = (153 * month_prime + 2) / 5 + i64::from(day) - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}
