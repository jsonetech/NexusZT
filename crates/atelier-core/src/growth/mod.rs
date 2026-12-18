//! Growth utilities shared by the collector, the report, and the UTM/SDK
//! exporters.
//!
//! Ports the pure helpers of `growth-service.ts` (`sanitizeExternalUrl`,
//! `buildUtmCsv`, `buildTrackerScriptTag`) and of the growth section of
//! `server.ts` (event sanitization, bot classification, channel attribution,
//! report aggregation, and the tracker emitter). Browser state
//! (`window.location.origin`) and the clock are never read implicitly: the
//! origin is a parameter and the report accepts an explicit `now`.

pub mod collector;
pub mod report;
pub mod sdk;
pub mod tracker;
pub mod utm;

pub use collector::{
    classify_traffic_channel, classify_user_agent, clean_growth_str, collector_input,
    sanitize_event, sanitize_event_name, sanitize_path_or_url, sanitize_site_id, validate_site_id,
    SanitizedGrowthEvent, UserAgentProfile, DEFAULT_EVENT_NAME, DEFAULT_LOCALE, DEFAULT_SITE_ID,
    HUMAN_BOT_CATEGORY,
};
pub use report::{
    aggregate_report, aggregate_report_at, parse_iso8601_ms, parse_quality_param,
    parse_range_param, COUNT_LIST_LIMIT, RECENT_EVENT_LIMIT, UTM_TABLE_LIMIT,
    WEBMASTER_ISSUE_FALLBACK_MESSAGE, WEBMASTER_ISSUE_LIMIT,
};
pub use sdk::{build_sdk_snippet, SdkSnippet};
pub use tracker::tracker_script;
pub use utm::{
    build_tracker_script_tag, build_utm_csv, sanitize_external_url,
    sanitize_external_url_with_fallback, DEFAULT_URL_FALLBACK,
};
