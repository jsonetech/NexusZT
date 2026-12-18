//! Unit and golden tests for the growth collector, bot classification, and
//! tracker emitter.
//!
//! Expected values were transcribed from the growth section of `server.ts`.

use atelier_core::*;
use serde_json::json;

// ---------------------------------------------------------------------------
// clean_growth_str
// ---------------------------------------------------------------------------

#[test]
fn clean_growth_str_drops_control_characters() {
    assert_eq!(clean_growth_str("  h\u{0}i\u{7f}  ", 10), "hi");
    // Tab and newline are control characters too: only code >= 32 survives.
    assert_eq!(clean_growth_str("a\tb\nc", 10), "abc");
}

#[test]
fn clean_growth_str_caps_utf16_units() {
    assert_eq!(clean_growth_str("abcdef", 3), "abc");
    // An astral character consumes two UTF-16 code units.
    assert_eq!(clean_growth_str("\u{1F600}ab", 2), "\u{1F600}");
    assert_eq!(clean_growth_str("\u{1F600}ab", 3), "\u{1F600}a");
    // Control characters do not consume the budget.
    assert_eq!(clean_growth_str("\u{1}\u{2}abc", 2), "ab");
}

#[test]
fn clean_growth_str_trims_the_ecmascript_whitespace_set() {
    // BOM and ideographic space are JavaScript whitespace.
    assert_eq!(clean_growth_str("\u{feff}x\u{feff}", 10), "x");
    assert_eq!(clean_growth_str("\u{3000}x\u{3000}", 10), "x");
    // NEL is not ECMAScript whitespace, even though Rust's trim removes it.
    assert_eq!(clean_growth_str("\u{85}x\u{85}", 10), "\u{85}x\u{85}");
}

// ---------------------------------------------------------------------------
// sanitize_site_id / sanitize_event_name / sanitize_path_or_url
// ---------------------------------------------------------------------------

#[test]
fn sanitize_site_id_accepts_the_documented_alphabet() {
    assert_eq!(sanitize_site_id("atelier-01"), "atelier-01");
    assert_eq!(sanitize_site_id("site_A-1"), "site_A-1");
    // Exactly 64 characters is valid; the 65th is truncated.
    let long = "a".repeat(70);
    assert_eq!(sanitize_site_id(&long), "a".repeat(64));
}

#[test]
fn sanitize_site_id_falls_back() {
    for raw in ["", "a", "bad site", "site!", "ñandú", "\u{1}\u{2}"] {
        assert_eq!(sanitize_site_id(raw), DEFAULT_SITE_ID, "input {raw:?}");
    }
}

#[test]
fn sanitize_event_name_accepts_the_documented_alphabet() {
    assert_eq!(sanitize_event_name("page_view"), "page_view");
    assert_eq!(sanitize_event_name("a.b:c-d_e"), "a.b:c-d_e");
    assert_eq!(sanitize_event_name(&"e".repeat(70)), "e".repeat(64));
}

#[test]
fn sanitize_event_name_falls_back() {
    for raw in ["", "bad name", "event!", "ñ", "\u{7f}"] {
        assert_eq!(
            sanitize_event_name(raw),
            DEFAULT_EVENT_NAME,
            "input {raw:?}"
        );
    }
}

#[test]
fn sanitize_path_or_url_keeps_safe_values() {
    assert_eq!(sanitize_path_or_url("/checkout?x=1", "/"), "/checkout?x=1");
    assert_eq!(
        sanitize_path_or_url("https://example.com/a", ""),
        "https://example.com/a"
    );
    assert_eq!(
        sanitize_path_or_url("//cdn.example/x", "/"),
        "//cdn.example/x"
    );
}

#[test]
fn sanitize_path_or_url_rejects_active_schemes() {
    for raw in [
        "javascript:alert(1)",
        "JavaScript:alert(1)",
        "JAVASCRIPT:alert(1)",
        "data:text/html;base64,AAA",
        "DATA:image/png;base64,AAA",
        "vbscript:msgbox(1)",
        "  vbscript:msgbox(1)  ",
    ] {
        assert_eq!(sanitize_path_or_url(raw, "/"), "/", "input {raw:?}");
        assert_eq!(sanitize_path_or_url(raw, ""), "", "input {raw:?}");
    }
}

#[test]
fn sanitize_path_or_url_uses_the_fallback_when_empty() {
    assert_eq!(sanitize_path_or_url("", "/"), "/");
    assert_eq!(sanitize_path_or_url("   ", "/"), "/");
    assert_eq!(sanitize_path_or_url("\u{1}\u{2}", "/"), "/");
    assert_eq!(sanitize_path_or_url("", ""), "");
}

#[test]
fn sanitize_path_or_url_caps_at_280() {
    let long = format!("/{}", "a".repeat(400));
    assert_eq!(sanitize_path_or_url(&long, "/").chars().count(), 280);
}

// ---------------------------------------------------------------------------
// classify_user_agent
// ---------------------------------------------------------------------------

#[test]
fn bot_user_agents_are_classified_in_precedence_order() {
    let crawler = classify_user_agent(
        "Mozilla/5.0 (compatible; Googlebot/2.1; +http://www.google.com/bot.html)",
        "",
    );
    assert_eq!(crawler.traffic_quality, GrowthTrafficClass::Bot);
    assert_eq!(crawler.bot_category, "Search Crawler");
    assert_eq!(crawler.device, GrowthDevice::Bot);
    assert_eq!(crawler.os, "Automated");
    assert_eq!(crawler.browser, "Search Crawler");

    let scraper = classify_user_agent("curl/8.4.0", "");
    assert_eq!(scraper.bot_category, "Headless / Scraper");

    let social = classify_user_agent("Twitterbot/1.0", "");
    assert_eq!(social.bot_category, "Social Preview Bot");

    let monitor = classify_user_agent("UptimeRobot/2.0", "");
    assert_eq!(monitor.bot_category, "Monitor / Audit Bot");

    // `bot\b`: a word boundary is required after `bot`.
    assert_eq!(
        classify_user_agent("somebot", "").bot_category,
        "Monitor / Audit Bot"
    );
    assert_eq!(
        classify_user_agent("botnet", "").traffic_quality,
        GrowthTrafficClass::Human
    );
}

#[test]
fn bot_hints_are_cleaned_and_lowercased() {
    assert_eq!(
        classify_user_agent("Mozilla/5.0", "  SCRAPER ").bot_category,
        "Headless / Scraper"
    );
    assert_eq!(
        classify_user_agent("Mozilla/5.0", "crawler").bot_category,
        "Search Crawler"
    );
    assert_eq!(
        classify_user_agent("Mozilla/5.0", "social-bot").bot_category,
        "Social Preview Bot"
    );
    assert_eq!(
        classify_user_agent("Mozilla/5.0", "monitor").bot_category,
        "Monitor / Audit Bot"
    );
    assert_eq!(
        classify_user_agent("Mozilla/5.0", "unknown").traffic_quality,
        GrowthTrafficClass::Human
    );
}

#[test]
fn first_bot_category_wins() {
    // `headless` is checked before the crawler hint.
    assert_eq!(
        classify_user_agent("HeadlessChrome", "crawler").bot_category,
        "Headless / Scraper"
    );
    // A crawler UA is checked before the monitor hint.
    assert_eq!(
        classify_user_agent("Googlebot/2.1", "monitor").bot_category,
        "Search Crawler"
    );
}

#[test]
fn human_user_agents_are_classified_by_platform() {
    let chrome_windows = classify_user_agent(
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0 Safari/537.36",
        "",
    );
    assert_eq!(chrome_windows.traffic_quality, GrowthTrafficClass::Human);
    assert_eq!(chrome_windows.bot_category, HUMAN_BOT_CATEGORY);
    assert_eq!(chrome_windows.device, GrowthDevice::Desktop);
    assert_eq!(chrome_windows.os, "Windows");
    assert_eq!(chrome_windows.browser, "Chrome");

    let iphone = classify_user_agent(
        "Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.0 Mobile/15E148 Safari/604.1",
        "",
    );
    assert_eq!(iphone.device, GrowthDevice::Mobile);
    assert_eq!(iphone.os, "iOS");
    assert_eq!(iphone.browser, "Safari");

    let ipad = classify_user_agent(
        "Mozilla/5.0 (iPad; CPU OS 17_0 like Mac OS X) AppleWebKit/605.1.15 Safari/604.1",
        "",
    );
    assert_eq!(ipad.device, GrowthDevice::Tablet);
    assert_eq!(ipad.os, "iOS");

    let android = classify_user_agent(
        "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 Chrome/120.0 Mobile Safari/537.36",
        "",
    );
    assert_eq!(android.device, GrowthDevice::Mobile);
    assert_eq!(android.os, "Android");
    assert_eq!(android.browser, "Chrome");

    let edge = classify_user_agent(
        "Mozilla/5.0 (Windows NT 10.0) AppleWebKit/537.36 Chrome/120.0 Safari/537.36 Edg/120.0",
        "",
    );
    assert_eq!(edge.browser, "Edge");

    let firefox = classify_user_agent("Mozilla/5.0 (X11; Linux x86_64) Firefox/121.0", "");
    assert_eq!(firefox.os, "Linux");
    assert_eq!(firefox.browser, "Firefox");

    let mac_safari = classify_user_agent(
        "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 Safari/605.1",
        "",
    );
    assert_eq!(mac_safari.os, "macOS");
    assert_eq!(mac_safari.browser, "Safari");

    let unknown = classify_user_agent("", "");
    assert_eq!(unknown.device, GrowthDevice::Desktop);
    assert_eq!(unknown.os, "Desktop OS");
    assert_eq!(unknown.browser, "Modern Browser");
}

// ---------------------------------------------------------------------------
// classify_traffic_channel
// ---------------------------------------------------------------------------

#[test]
fn traffic_channels_follow_the_server_precedence() {
    assert_eq!(classify_traffic_channel("meta_ads", "", ""), "Paid Ads");
    assert_eq!(classify_traffic_channel("", "cpc", ""), "Paid Ads");
    assert_eq!(classify_traffic_channel("newsletter", "email", ""), "Email");
    assert_eq!(classify_traffic_channel("mailchimp", "", ""), "Email");
    assert_eq!(
        classify_traffic_channel("instagram", "organic_social", ""),
        "Social"
    );
    assert_eq!(
        classify_traffic_channel("", "", "https://tiktok.com/x"),
        "Social"
    );
    assert_eq!(
        classify_traffic_channel("google", "organic", ""),
        "Search (SEO)"
    );
    assert_eq!(
        classify_traffic_channel("", "", "https://google.com/x"),
        "Search (SEO)"
    );
    assert_eq!(
        classify_traffic_channel("", "", "https://blog.example/x"),
        "Referral"
    );
    assert_eq!(classify_traffic_channel("", "", "/internal"), "Direct");
    assert_eq!(classify_traffic_channel("", "", ""), "Direct");
    // Paid Ads wins over Email when both match.
    assert_eq!(classify_traffic_channel("mailchimp", "cpc", ""), "Paid Ads");
    // Matching is case-insensitive.
    assert_eq!(classify_traffic_channel("Instagram", "BIO", ""), "Social");
}

// ---------------------------------------------------------------------------
// collector_input
// ---------------------------------------------------------------------------

#[test]
fn collector_input_reads_string_fields() {
    let body = json!({
        "siteId": "atelier-1",
        "eventName": "page_view",
        "path": "/",
        "referrer": "https://x.test",
        "utmSource": "instagram",
        "utmMedium": "organic_social",
        "utmCampaign": "q4",
        "utmContent": "c",
        "utmTerm": "t",
        "locale": "es",
        "deviceHint": "mobile",
        "botHint": "crawler",
        "statusCode": 404,
        "errorMessage": "boom"
    });
    let input = collector_input(&body);
    assert_eq!(input.site_id, "atelier-1");
    assert_eq!(input.event_name, "page_view");
    assert_eq!(input.device_hint.as_deref(), Some("mobile"));
    assert_eq!(input.bot_hint.as_deref(), Some("crawler"));
    assert_eq!(input.status_code, Some(404));
    assert_eq!(input.error_message.as_deref(), Some("boom"));
    assert!(input.user_agent.is_none());
}

#[test]
fn collector_input_coerces_non_string_fields_to_empty() {
    let body = json!({
        "siteId": 123,
        "eventName": ["page_view"],
        "path": null,
        "deviceHint": 42,
        "botHint": true,
        "errorMessage": {"message": "x"}
    });
    let input = collector_input(&body);
    assert_eq!(input.site_id, "");
    assert_eq!(input.event_name, "");
    assert_eq!(input.path, "");
    assert!(input.device_hint.is_none());
    assert!(input.bot_hint.is_none());
    assert!(input.error_message.is_none());
}

#[test]
fn collector_input_applies_javascript_number_semantics_to_status_code() {
    let status =
        |value: serde_json::Value| collector_input(&json!({ "statusCode": value })).status_code;
    assert_eq!(status(json!("404")), Some(404));
    assert_eq!(status(json!(404.9)), Some(404));
    assert_eq!(status(json!(" 404 ")), Some(404));
    assert_eq!(status(json!(true)), Some(1));
    assert_eq!(status(json!([])), Some(0));
    assert_eq!(status(json!([404])), Some(404));
    // Out of the u16 window or not a number.
    assert_eq!(status(json!("abc")), None);
    assert_eq!(status(json!(-5)), None);
    assert_eq!(status(json!({})), None);
    assert_eq!(status(json!([1, 2])), None);
    assert_eq!(status(json!(700)), Some(700));
    assert_eq!(status(json!(1e9)), None);
}

#[test]
fn collector_input_of_a_non_object_is_all_defaults() {
    assert_eq!(collector_input(&json!(5)), GrowthEventInput::default());
    assert_eq!(collector_input(&json!(null)), GrowthEventInput::default());
}

// ---------------------------------------------------------------------------
// sanitize_event
// ---------------------------------------------------------------------------

#[test]
fn sanitize_event_fills_every_default() {
    let event = sanitize_event(&GrowthEventInput::default());
    assert_eq!(event.site_id, DEFAULT_SITE_ID);
    assert_eq!(event.event_name, DEFAULT_EVENT_NAME);
    assert_eq!(event.path, "/");
    assert_eq!(event.referrer, "");
    assert_eq!(event.channel, "Direct");
    assert_eq!(event.locale, DEFAULT_LOCALE);
    assert_eq!(event.device, GrowthDevice::Desktop);
    assert_eq!(event.os, "Desktop OS");
    assert_eq!(event.browser, "Modern Browser");
    assert_eq!(event.traffic_quality, GrowthTrafficClass::Human);
    assert_eq!(event.bot_category, HUMAN_BOT_CATEGORY);
    assert_eq!(event.status_code, None);
    assert_eq!(event.error_message, None);
}

#[test]
fn sanitize_event_honors_device_hints_only_for_humans() {
    let mut input = GrowthEventInput {
        device_hint: Some("tablet".to_string()),
        ..GrowthEventInput::default()
    };
    assert_eq!(sanitize_event(&input).device, GrowthDevice::Tablet);
    input.device_hint = Some("mobile".to_string());
    assert_eq!(sanitize_event(&input).device, GrowthDevice::Mobile);
    // Unknown hints fall back to the UA classification.
    input.device_hint = Some("phone".to_string());
    assert_eq!(sanitize_event(&input).device, GrowthDevice::Desktop);
    input.device_hint = None;
    assert_eq!(sanitize_event(&input).device, GrowthDevice::Desktop);

    // A bot always wins: its device is `bot`.
    let bot = GrowthEventInput {
        device_hint: Some("mobile".to_string()),
        bot_hint: Some("crawler".to_string()),
        ..GrowthEventInput::default()
    };
    assert_eq!(sanitize_event(&bot).device, GrowthDevice::Bot);
}

#[test]
fn sanitize_event_validates_status_code_and_error_message() {
    let status = |code: u16| {
        sanitize_event(&GrowthEventInput {
            status_code: Some(code),
            ..GrowthEventInput::default()
        })
        .status_code
    };
    assert_eq!(status(99), None);
    assert_eq!(status(100), Some(100));
    assert_eq!(status(404), Some(404));
    assert_eq!(status(599), Some(599));
    assert_eq!(status(600), None);

    let message = |raw: &str| {
        sanitize_event(&GrowthEventInput {
            error_message: Some(raw.to_string()),
            ..GrowthEventInput::default()
        })
        .error_message
    };
    assert_eq!(message("  boom\u{0} "), Some("boom".to_string()));
    assert_eq!(message("   "), None);
    assert_eq!(message(&"e".repeat(300)), Some("e".repeat(240)));
}

#[test]
fn sanitize_event_cleans_and_truncates_the_payload() {
    let input = GrowthEventInput {
        site_id: "site-1".to_string(),
        event_name: "purchase".to_string(),
        path: "javascript:alert(1)".to_string(),
        referrer: "data:text/html,x".to_string(),
        utm_source: "s".repeat(100),
        utm_medium: "m".repeat(100),
        utm_campaign: "c".repeat(120),
        utm_content: "x".repeat(120),
        utm_term: "t".repeat(120),
        locale: "l".repeat(20),
        ..GrowthEventInput::default()
    };
    let event = sanitize_event(&input);
    assert_eq!(event.path, "/");
    assert_eq!(event.referrer, "");
    assert_eq!(event.utm_source, "s".repeat(80));
    assert_eq!(event.utm_medium, "m".repeat(80));
    assert_eq!(event.utm_campaign, "c".repeat(100));
    assert_eq!(event.utm_content, "x".repeat(100));
    assert_eq!(event.utm_term, "t".repeat(100));
    assert_eq!(event.locale, "l".repeat(16));
}

#[test]
fn sanitize_event_uses_the_user_agent() {
    let input = GrowthEventInput {
        user_agent: Some("Mozilla/5.0 (Windows NT 10.0) Chrome/120.0 Safari/537.36".to_string()),
        ..GrowthEventInput::default()
    };
    let event = sanitize_event(&input);
    assert_eq!(event.os, "Windows");
    assert_eq!(event.browser, "Chrome");
}

#[test]
fn sanitized_event_completes_into_the_record() {
    let record = sanitize_event(&GrowthEventInput {
        event_name: "http_error".to_string(),
        status_code: Some(404),
        error_message: Some("missing".to_string()),
        ..GrowthEventInput::default()
    })
    .into_record("ev-1".to_string(), "2026-12-18T10:00:00.000Z".to_string());

    assert_eq!(record.id, "ev-1");
    assert_eq!(record.site_id, DEFAULT_SITE_ID);
    assert_eq!(record.timestamp, "2026-12-18T10:00:00.000Z");
    assert_eq!(record.event_name, "http_error");
    assert_eq!(record.status_code, Some(404.0));
    assert_eq!(record.error_message.as_deref(), Some("missing"));

    let json = serde_json::to_value(&record).unwrap();
    assert_eq!(json["siteId"], DEFAULT_SITE_ID);
    assert_eq!(json["trafficQuality"], "human");
    assert_eq!(json["statusCode"], 404.0);
    assert!(json.get("botCategory").is_some());
}

// ---------------------------------------------------------------------------
// tracker_script golden
// ---------------------------------------------------------------------------

const SITE_ID: &str = "atelier-01";
const ORIGIN: &str = "https://studio.example";

fn tracker_golden() -> String {
    concat!(
        "(function(w,d){\n",
        "  if(w.AtelierGrowth)return;\n",
        "  var SITE_ID=\"atelier-01\";\n",
        "  var ENDPOINT=\"https://studio.example/api/growth/collect\";\n",
        "  var params=new URLSearchParams(w.location.search||'');\n",
        "  function send(eventName,extra){\n",
        "    try{\n",
        "      var payload=Object.assign({\n",
        "        siteId:SITE_ID,\n",
        "        eventName:String(eventName||'page_view').slice(0,64),\n",
        "        path:w.location.pathname||'/',\n",
        "        referrer:d.referrer||'',\n",
        "        utmSource:params.get('utm_source')||'',\n",
        "        utmMedium:params.get('utm_medium')||'',\n",
        "        utmCampaign:params.get('utm_campaign')||'',\n",
        "        utmContent:params.get('utm_content')||'',\n",
        "        utmTerm:params.get('utm_term')||'',\n",
        "        locale:(navigator.language||'es').slice(0,5)\n",
        "      },extra||{});\n",
        "      var body=JSON.stringify(payload);\n",
        "      if(navigator.sendBeacon){\n",
        "        navigator.sendBeacon(ENDPOINT,new Blob([body],{type:'text/plain'}));\n",
        "      }else{\n",
        "        fetch(ENDPOINT,{method:'POST',headers:{'Content-Type':'application/json'},body:body,keepalive:true}).catch(function(){});\n",
        "      }\n",
        "    }catch(_e){}\n",
        "  }\n",
        "  w.AtelierGrowth={track:send,siteId:SITE_ID};\n",
        "  if(d.readyState==='complete'||d.readyState==='interactive'){send('page_view');}\n",
        "  else{d.addEventListener('DOMContentLoaded',function(){send('page_view');});}\n",
        "  d.addEventListener('click',function(ev){\n",
        "    var el=ev.target&&ev.target.closest?ev.target.closest('[data-atelier-event]'):null;\n",
        "    if(el){send(el.getAttribute('data-atelier-event'));}\n",
        "  });\n",
        "  w.addEventListener('error',function(ev){\n",
        "    send('js_error',{statusCode:500,errorMessage:String((ev&&ev.message)||'Script Error').slice(0,200)});\n",
        "  });\n",
        "})(window,document);",
    )
    .to_string()
}

#[test]
fn tracker_script_matches_the_server_golden() {
    assert_eq!(tracker_script(SITE_ID, ORIGIN), tracker_golden());
    // The template literal has 38 lines and no trailing newline.
    assert_eq!(tracker_golden().lines().count(), 38);
    assert!(!tracker_golden().ends_with('\n'));
}

#[test]
fn tracker_script_uses_a_relative_endpoint_without_origin() {
    let script = tracker_script(SITE_ID, "");
    assert!(script.contains("var ENDPOINT=\"/api/growth/collect\";"));
    assert!(script.contains("var SITE_ID=\"atelier-01\";"));
}

#[test]
fn tracker_script_trims_a_trailing_origin_slash() {
    let script = tracker_script(SITE_ID, "https://studio.example/");
    assert!(script.contains("var ENDPOINT=\"https://studio.example/api/growth/collect\";"));
}

#[test]
fn tracker_script_json_encodes_both_interpolations() {
    let script = tracker_script("a\"b\\c", "https://x.example");
    assert!(script.contains("var SITE_ID=\"a\\\"b\\\\c\";"));
}
