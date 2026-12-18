//! Tests for the growth report aggregation.
//!
//! Expected values mirror the `/api/growth/report` handler of `server.ts`:
//! range filtering with an injected clock, quality filtering that leaves the
//! human/bot totals untouched, stable descending count lists, capped and
//! reversed issue/recent feeds, and the UTM table.

use atelier_core::*;

// ---------------------------------------------------------------------------
// Fixtures
// ---------------------------------------------------------------------------

const NOW: &str = "2026-12-18T12:00:00.000Z";

fn now_ms() -> i64 {
    parse_iso8601_ms(NOW).unwrap()
}

fn event(id: &str, timestamp: &str) -> GrowthEventRecord {
    GrowthEventRecord {
        id: id.to_string(),
        site_id: "site-a".to_string(),
        timestamp: timestamp.to_string(),
        event_name: "page_view".to_string(),
        path: "/".to_string(),
        referrer: String::new(),
        channel: "Direct".to_string(),
        utm_source: String::new(),
        utm_medium: String::new(),
        utm_campaign: String::new(),
        utm_content: String::new(),
        utm_term: String::new(),
        device: GrowthDevice::Desktop,
        os: "Windows".to_string(),
        browser: "Chrome".to_string(),
        locale: "es".to_string(),
        traffic_quality: GrowthTrafficClass::Human,
        bot_category: "Human Verified".to_string(),
        status_code: None,
        error_message: None,
    }
}

fn report(
    events: &[GrowthEventRecord],
    range: GrowthRange,
    quality: GrowthTrafficQuality,
) -> GrowthReportSummary {
    aggregate_report_at(events, "site-a", range, quality, now_ms())
}

// ---------------------------------------------------------------------------
// ISO-8601 parsing
// ---------------------------------------------------------------------------

#[test]
fn parse_iso8601_accepts_the_stored_format() {
    assert_eq!(parse_iso8601_ms("1970-01-01T00:00:00.000Z"), Some(0));
    assert_eq!(parse_iso8601_ms("1970-01-02"), Some(86_400_000));
    assert_eq!(parse_iso8601_ms("1970-01-01T00:00:00.5Z"), Some(500));
    assert_eq!(
        parse_iso8601_ms("2026-12-18T12:00:00.000Z"),
        parse_iso8601_ms("2026-12-18T14:00:00+02:00")
    );
    assert_eq!(
        parse_iso8601_ms("2026-12-18T12:00:00Z"),
        parse_iso8601_ms("2026-12-18T12:00:00.000Z")
    );
    // A timestamp without a timezone is read as UTC.
    assert_eq!(
        parse_iso8601_ms("2026-12-18T12:00:00"),
        parse_iso8601_ms("2026-12-18T12:00:00Z")
    );
}

#[test]
fn parse_iso8601_rejects_non_iso_input() {
    for raw in [
        "",
        "not a date",
        "18/12/2026",
        "2026-13-01T00:00:00Z",
        "2026-12-18T25:00:00Z",
        "2026-12-18T12:00:00Z trailing",
    ] {
        assert_eq!(parse_iso8601_ms(raw), None, "input {raw:?}");
    }
}

// ---------------------------------------------------------------------------
// Range and quality filters
// ---------------------------------------------------------------------------

#[test]
fn range_filter_keeps_recent_future_and_unparseable_events() {
    let events = vec![
        event("1h", "2026-12-18T11:00:00.000Z"),
        event("25h", "2026-12-17T11:00:00.000Z"),
        event("8d", "2026-12-10T12:00:00.000Z"),
        event("31d", "2026-11-17T12:00:00.000Z"),
        event("garbage", "not a timestamp"),
        event("future", "2026-12-19T12:00:00.000Z"),
    ];

    assert_eq!(
        report(&events, GrowthRange::Hours24, GrowthTrafficQuality::All).total_events,
        3.0
    );
    assert_eq!(
        report(&events, GrowthRange::Days7, GrowthTrafficQuality::All).total_events,
        4.0
    );
    assert_eq!(
        report(&events, GrowthRange::Days30, GrowthTrafficQuality::All).total_events,
        5.0
    );
    assert_eq!(
        report(&events, GrowthRange::All, GrowthTrafficQuality::All).total_events,
        6.0
    );
}

#[test]
fn range_filter_is_inclusive_at_the_boundary() {
    // Exactly 24h old is kept: the server drops only `now - ts > rangeMs`.
    let events = vec![event("edge", "2026-12-17T12:00:00.000Z")];
    assert_eq!(
        report(&events, GrowthRange::Hours24, GrowthTrafficQuality::All).total_events,
        1.0
    );
}

#[test]
fn quality_filter_does_not_change_the_human_and_bot_totals() {
    let mut events = Vec::new();
    for index in 0..3 {
        events.push(event(&format!("h{index}"), NOW));
    }
    for index in 0..2 {
        let mut bot = event(&format!("b{index}"), NOW);
        bot.traffic_quality = GrowthTrafficClass::Bot;
        bot.bot_category = "Search Crawler".to_string();
        bot.device = GrowthDevice::Bot;
        events.push(bot);
    }
    let mut other_site = event("other", NOW);
    other_site.site_id = "site-b".to_string();
    events.push(other_site);

    let all = report(&events, GrowthRange::All, GrowthTrafficQuality::All);
    assert_eq!(
        (all.total_events, all.human_events, all.bot_events),
        (5.0, 3.0, 2.0)
    );

    let human = report(&events, GrowthRange::All, GrowthTrafficQuality::Human);
    assert_eq!(
        (human.total_events, human.human_events, human.bot_events),
        (3.0, 3.0, 2.0)
    );

    let bot = report(&events, GrowthRange::All, GrowthTrafficQuality::Bot);
    assert_eq!(
        (bot.total_events, bot.human_events, bot.bot_events),
        (2.0, 3.0, 2.0)
    );

    let other = aggregate_report_at(
        &events,
        "site-b",
        GrowthRange::All,
        GrowthTrafficQuality::All,
        now_ms(),
    );
    assert_eq!(other.total_events, 1.0);
}

// ---------------------------------------------------------------------------
// Metrics
// ---------------------------------------------------------------------------

#[test]
fn report_metrics_match_the_server() {
    let mut first = event("e1", NOW);
    first.path = "/".to_string();
    first.channel = "Social".to_string();
    first.device = GrowthDevice::Mobile;
    first.browser = "Safari".to_string();

    let mut second = event("e2", NOW);
    second.path = "/precios".to_string();
    second.channel = "Social".to_string();

    let mut purchase = event("e3", NOW);
    purchase.path = "/gracias".to_string();
    purchase.event_name = "purchase".to_string();
    purchase.channel = "Email".to_string();

    let mut bot = event("e4", NOW);
    bot.path = "/api/probe".to_string();
    bot.event_name = "lead_download".to_string();
    bot.traffic_quality = GrowthTrafficClass::Bot;
    bot.bot_category = "Headless / Scraper".to_string();
    bot.device = GrowthDevice::Bot;
    bot.browser = "Headless / Scraper".to_string();

    let events = vec![first, second, purchase, bot];
    let summary = report(&events, GrowthRange::All, GrowthTrafficQuality::All);

    assert_eq!(summary.site_id, "site-a");
    assert_eq!(summary.range, GrowthRange::All);
    assert_eq!(summary.quality, GrowthTrafficQuality::All);
    assert_eq!(summary.total_events, 4.0);
    assert_eq!(summary.human_events, 3.0);
    assert_eq!(summary.bot_events, 1.0);
    assert_eq!(summary.unique_paths, 4.0);
    // 2 page views, 1 purchase -> round(1 / 2 * 1000) / 10 = 50.
    assert_eq!(summary.conversion_rate_pct, 50.0);

    assert_eq!(summary.event_counts["page_view"], 2);
    assert_eq!(summary.event_counts["purchase"], 1);
    assert_eq!(summary.event_counts["lead_download"], 1);

    assert_eq!(
        summary.channels,
        vec![
            GrowthCountItem {
                name: "Social".to_string(),
                count: 2.0,
                share_pct: 50.0
            },
            GrowthCountItem {
                name: "Email".to_string(),
                count: 1.0,
                share_pct: 25.0
            },
            GrowthCountItem {
                name: "Direct".to_string(),
                count: 1.0,
                share_pct: 25.0
            },
        ]
    );
    assert_eq!(summary.devices[0].name, "desktop");
    assert_eq!(summary.devices[0].count, 2.0);
    assert_eq!(summary.browsers[0].name, "Chrome");
    assert_eq!(summary.bot_categories.len(), 1);
    assert_eq!(summary.bot_categories[0].name, "Headless / Scraper");
    // The share is over the bot total, not the filtered total.
    assert_eq!(summary.bot_categories[0].share_pct, 100.0);
    assert!(summary.utm_table.is_empty());
    assert!(summary.webmaster_issues.is_empty());
}

#[test]
fn conversion_rate_falls_back_to_the_filtered_length() {
    let mut events = Vec::new();
    for index in 0..3 {
        let mut record = event(&format!("v{index}"), NOW);
        record.event_name = "lead_download".to_string();
        events.push(record);
    }
    let mut purchase = event("p1", NOW);
    purchase.event_name = "purchase".to_string();
    events.push(purchase);
    let mut conversion = event("p2", NOW);
    conversion.event_name = "conversion".to_string();
    events.push(conversion);

    // No page_view: base is the 5 filtered events, 2 conversions -> 40.
    let summary = report(&events, GrowthRange::All, GrowthTrafficQuality::All);
    assert_eq!(summary.conversion_rate_pct, 40.0);
}

#[test]
fn empty_report_is_zeroed() {
    let summary = report(&[], GrowthRange::Days7, GrowthTrafficQuality::Bot);
    assert_eq!(summary.site_id, "site-a");
    assert_eq!(summary.range, GrowthRange::Days7);
    assert_eq!(summary.quality, GrowthTrafficQuality::Bot);
    assert_eq!(summary.total_events, 0.0);
    assert_eq!(summary.conversion_rate_pct, 0.0);
    assert!(summary.event_counts.is_empty());
    assert!(summary.channels.is_empty());
    assert!(summary.utm_table.is_empty());
    assert!(summary.recent_events.is_empty());
}

// ---------------------------------------------------------------------------
// Count lists
// ---------------------------------------------------------------------------

#[test]
fn count_lists_sort_descending_keep_ties_stable_and_cap_at_ten() {
    let names = [
        "n01", "n02", "n03", "n04", "n05", "n06", "n07", "n08", "n09", "n10", "n11", "n12",
    ];
    let mut events = Vec::new();
    // n01 appears once, n02 twice, ..., n12 twelve times.
    for (position, name) in names.iter().enumerate() {
        for hit in 0..=position {
            let mut record = event(&format!("{name}-{hit}"), NOW);
            record.browser = (*name).to_string();
            events.push(record);
        }
    }
    // Two tied browsers keep insertion order.
    let mut tie_a = event("tie-a", NOW);
    tie_a.browser = "tie-first".to_string();
    events.push(tie_a);
    let mut tie_b = event("tie-b", NOW);
    tie_b.browser = "tie-second".to_string();
    events.push(tie_b);

    let summary = report(&events, GrowthRange::All, GrowthTrafficQuality::All);
    assert_eq!(summary.browsers.len(), 10);
    assert_eq!(summary.browsers[0].name, "n12");
    assert_eq!(summary.browsers[0].count, 12.0);
    assert_eq!(summary.browsers[9].name, "n03");
    // n12 has 12 of the 80 events -> round(12 / 80 * 1000) / 10 = 15.0.
    assert_eq!(summary.browsers[0].share_pct, 15.0);
}

// ---------------------------------------------------------------------------
// UTM table
// ---------------------------------------------------------------------------

#[test]
fn utm_table_sorts_by_hits_caps_and_computes_conversions() {
    let mut events = Vec::new();
    // One campaign with 3 hits, one with 2 hits (1 purchase), and 14 others.
    for hit in 0..3 {
        let mut record = event(&format!("hot-{hit}"), NOW);
        record.utm_source = "instagram".to_string();
        record.utm_medium = "organic_social".to_string();
        record.utm_campaign = "hot".to_string();
        record.channel = "Social".to_string();
        events.push(record);
    }
    for hit in 0..2 {
        let mut record = event(&format!("warm-{hit}"), NOW);
        record.utm_source = "newsletter".to_string();
        record.utm_medium = "email".to_string();
        record.utm_campaign = "warm".to_string();
        record.event_name = if hit == 0 {
            "purchase".to_string()
        } else {
            "page_view".to_string()
        };
        events.push(record);
    }
    for index in 0..14 {
        let mut record = event(&format!("cold-{index}"), NOW);
        record.utm_campaign = format!("cold-{index}");
        events.push(record);
    }

    let summary = report(&events, GrowthRange::All, GrowthTrafficQuality::All);
    assert_eq!(summary.utm_table.len(), 15);
    assert_eq!(summary.utm_table[0].campaign, "hot");
    assert_eq!(summary.utm_table[0].hits, 3.0);
    assert_eq!(summary.utm_table[0].conversion_pct, 0.0);
    assert_eq!(summary.utm_table[1].campaign, "warm");
    assert_eq!(summary.utm_table[1].hits, 2.0);
    assert_eq!(summary.utm_table[1].conversions, 1.0);
    assert_eq!(summary.utm_table[1].conversion_pct, 50.0);
}

#[test]
fn utm_table_fills_the_missing_parts_of_the_key() {
    let mut record = event("e1", NOW);
    record.utm_source = String::new();
    record.utm_medium = String::new();
    record.utm_campaign = "solo-campaign".to_string();
    let summary = report(&[record], GrowthRange::All, GrowthTrafficQuality::All);
    assert_eq!(summary.utm_table[0].source, "(direct)");
    assert_eq!(summary.utm_table[0].medium, "(none)");
    assert_eq!(summary.utm_table[0].campaign, "solo-campaign");
}

// ---------------------------------------------------------------------------
// Webmaster issues and recent events
// ---------------------------------------------------------------------------

#[test]
fn webmaster_issues_keep_the_last_fifteen_reversed() {
    let mut events = Vec::new();
    for index in 0..20 {
        let mut record = event(&format!("err{index}"), NOW);
        record.event_name = "http_error".to_string();
        record.status_code = Some(404.0);
        record.error_message = Some(format!("missing {index}"));
        events.push(record);
    }
    let mut js_error = event("js", NOW);
    js_error.event_name = "js_error".to_string();
    events.push(js_error);

    let summary = report(&events, GrowthRange::All, GrowthTrafficQuality::All);
    assert_eq!(summary.webmaster_issues.len(), 15);
    assert_eq!(summary.webmaster_issues[0].id, "js");
    assert_eq!(
        summary.webmaster_issues[0].issue_type,
        GrowthWebmasterIssueType::JsError
    );
    // `statusCode || 500` for an absent status.
    assert_eq!(summary.webmaster_issues[0].status_code, 500.0);
    assert_eq!(
        summary.webmaster_issues[0].message,
        WEBMASTER_ISSUE_FALLBACK_MESSAGE
    );
    assert_eq!(summary.webmaster_issues[1].id, "err19");
    assert_eq!(summary.webmaster_issues[14].id, "err6");
    assert_eq!(
        summary.webmaster_issues[1].issue_type,
        GrowthWebmasterIssueType::HttpError
    );
    assert_eq!(summary.webmaster_issues[1].status_code, 404.0);
}

#[test]
fn recent_events_keep_the_last_twenty_five_reversed() {
    let events: Vec<GrowthEventRecord> = (0..30)
        .map(|index| event(&format!("e{index}"), NOW))
        .collect();
    let summary = report(&events, GrowthRange::All, GrowthTrafficQuality::All);
    assert_eq!(summary.recent_events.len(), 25);
    assert_eq!(summary.recent_events[0].id, "e29");
    assert_eq!(summary.recent_events[24].id, "e5");
}

// ---------------------------------------------------------------------------
// Query parameter parsing
// ---------------------------------------------------------------------------

#[test]
fn range_and_quality_params_default_like_the_server() {
    assert_eq!(parse_range_param("24h"), GrowthRange::Hours24);
    assert_eq!(parse_range_param("7d"), GrowthRange::Days7);
    assert_eq!(parse_range_param("30d"), GrowthRange::Days30);
    assert_eq!(parse_range_param("all"), GrowthRange::All);
    assert_eq!(parse_range_param(""), GrowthRange::Days30);
    assert_eq!(parse_range_param("24H"), GrowthRange::Days30);
    assert_eq!(parse_range_param(" 7d "), GrowthRange::Days7);

    assert_eq!(parse_quality_param("human"), GrowthTrafficQuality::Human);
    assert_eq!(parse_quality_param("bot"), GrowthTrafficQuality::Bot);
    assert_eq!(parse_quality_param("all"), GrowthTrafficQuality::All);
    assert_eq!(parse_quality_param(""), GrowthTrafficQuality::All);
    assert_eq!(parse_quality_param("HUMAN"), GrowthTrafficQuality::All);
}

// ---------------------------------------------------------------------------
// Wire shape
// ---------------------------------------------------------------------------

#[test]
fn report_serializes_with_the_browser_field_names() {
    let summary = report(&[], GrowthRange::Days7, GrowthTrafficQuality::Human);
    let json = serde_json::to_value(&summary).unwrap();
    assert_eq!(json["siteId"], "site-a");
    assert_eq!(json["range"], "7d");
    assert_eq!(json["quality"], "human");
    assert_eq!(json["totalEvents"], 0.0);
    assert_eq!(json["eventCounts"], serde_json::json!({}));
}
