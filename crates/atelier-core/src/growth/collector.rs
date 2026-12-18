//! Collector pipeline of first-party growth events.
//!
//! Ports `cleanGrowthStr`, `sanitizeSiteId`, `sanitizeEventName`,
//! `sanitizePathOrUrl`, `classifyUserAgent`, and `classifyTrafficChannel` from
//! `server.ts`, plus the coercion the collect handler applies to the request
//! body. No I/O: the request body arrives as JSON and the User-Agent header as
//! a string.
//!
//! Classification rules transcribed from the server:
//!
//! - Bot categories are checked in order and the first match wins:
//!   `Headless / Scraper` (hint `scraper` or a headless/scripting UA),
//!   `Search Crawler` (hint `crawler` or a search-engine UA),
//!   `Social Preview Bot` (hint `social-bot` or a social-preview UA), and
//!   `Monitor / Audit Bot` (hint `monitor`, a monitoring UA, or a `bot` word).
//! - A bot is always `device = bot`, `os = Automated`, and its browser is the
//!   bot category.
//! - Humans are classified by UA: tablet before mobile, `iOS`/`Android`/`macOS`/
//!   `Windows`/`Linux` for the OS, and `Edge`/`Chrome`/`Firefox`/`Safari` for the
//!   browser, with `Desktop OS` and `Modern Browser` as fallbacks. The
//!   `bot_category` of a human is the literal `Human Verified`.
//! - The traffic channel is `Paid Ads`, `Email`, `Social`, `Search (SEO)`,
//!   `Referral`, or `Direct`, in that precedence, matching UTM source, UTM
//!   medium, and referrer substrings after lowercasing.

use crate::model::growth::{GrowthDevice, GrowthEventRecord, GrowthTrafficClass};
use crate::ports::{GrowthError, GrowthEventInput};

/// Marker stored in `botCategory` for human traffic.
pub const HUMAN_BOT_CATEGORY: &str = "Human Verified";

/// Default site identifier when the payload has no valid one.
pub const DEFAULT_SITE_ID: &str = "atelier-default";

/// Default event name when the payload has no valid one.
pub const DEFAULT_EVENT_NAME: &str = "page_view";

/// Default locale when the payload has no valid one.
pub const DEFAULT_LOCALE: &str = "es";

/// Traffic attribution of a User-Agent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserAgentProfile {
    /// Human or bot.
    pub traffic_quality: GrowthTrafficClass,
    /// Bot category, or [`HUMAN_BOT_CATEGORY`] for humans.
    pub bot_category: String,
    /// Device class; `bot` for bots.
    pub device: GrowthDevice,
    /// Operating system, or `Automated` for bots.
    pub os: String,
    /// Browser, or the bot category for bots.
    pub browser: String,
}

/// One event after the collector sanitized and classified it.
///
/// It holds every field of [`GrowthEventRecord`] except `id` and `timestamp`,
/// which the storage adapter assigns when it persists the event. Use
/// [`Self::into_record`] to complete it.
#[derive(Debug, Clone, PartialEq)]
pub struct SanitizedGrowthEvent {
    /// Site identifier.
    pub site_id: String,
    /// Event name.
    pub event_name: String,
    /// Page path.
    pub path: String,
    /// Referrer.
    pub referrer: String,
    /// Traffic channel.
    pub channel: String,
    /// UTM source.
    pub utm_source: String,
    /// UTM medium.
    pub utm_medium: String,
    /// UTM campaign.
    pub utm_campaign: String,
    /// UTM content.
    pub utm_content: String,
    /// UTM term.
    pub utm_term: String,
    /// Device class.
    pub device: GrowthDevice,
    /// Operating system.
    pub os: String,
    /// Browser.
    pub browser: String,
    /// Locale.
    pub locale: String,
    /// Human or bot.
    pub traffic_quality: GrowthTrafficClass,
    /// Bot category.
    pub bot_category: String,
    /// Validated HTTP status code, when the payload had one in `100..=599`.
    pub status_code: Option<u16>,
    /// Error message, when the payload had a non-empty one.
    pub error_message: Option<String>,
}

impl SanitizedGrowthEvent {
    /// Completes the event into the stored record shape.
    #[must_use]
    pub fn into_record(self, id: String, timestamp: String) -> GrowthEventRecord {
        GrowthEventRecord {
            id,
            site_id: self.site_id,
            timestamp,
            event_name: self.event_name,
            path: self.path,
            referrer: self.referrer,
            channel: self.channel,
            utm_source: self.utm_source,
            utm_medium: self.utm_medium,
            utm_campaign: self.utm_campaign,
            utm_content: self.utm_content,
            utm_term: self.utm_term,
            device: self.device,
            os: self.os,
            browser: self.browser,
            locale: self.locale,
            traffic_quality: self.traffic_quality,
            bot_category: self.bot_category,
            status_code: self.status_code.map(f64::from),
            error_message: self.error_message,
        }
    }
}

// ── String cleaning ─────────────────────────────────────────────────────

/// Characters trimmed by the JavaScript `String.prototype.trim`.
fn is_js_whitespace(ch: char) -> bool {
    matches!(
        ch,
        '\u{0009}'
            | '\u{000A}'
            | '\u{000B}'
            | '\u{000C}'
            | '\u{000D}'
            | '\u{0020}'
            | '\u{00A0}'
            | '\u{1680}'
            | '\u{2000}'
            ..='\u{200A}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202F}'
                | '\u{205F}'
                | '\u{3000}'
                | '\u{FEFF}'
    )
}

/// Trims exactly the ECMAScript whitespace set.
fn js_trim(value: &str) -> String {
    value.trim_matches(is_js_whitespace).to_string()
}

/// Ports `cleanGrowthStr`: drops control characters (C0 and DEL), keeps at
/// most `max_len` UTF-16 code units, then trims ECMAScript whitespace.
///
/// The length budget counts UTF-16 code units like the TypeScript
/// `out.length`, so an astral character consumes two units.
pub fn clean_growth_str(input: &str, max_len: usize) -> String {
    let mut out = String::with_capacity(input.len().min(max_len));
    let mut units = 0usize;
    for ch in input.chars() {
        if units >= max_len {
            break;
        }
        let code = ch as u32;
        if code >= 32 && code != 127 {
            out.push(ch);
            units += ch.len_utf16();
        }
    }
    js_trim(&out)
}

/// Ports `sanitizeSiteId`: `[a-zA-Z0-9_-]{2,64}` or [`DEFAULT_SITE_ID`].
pub fn sanitize_site_id(raw: &str) -> String {
    let cleaned = clean_growth_str(raw, 64);
    let valid_length = (2..=64).contains(&cleaned.chars().count());
    let valid_chars = cleaned
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-');
    if valid_length && valid_chars {
        cleaned
    } else {
        DEFAULT_SITE_ID.to_string()
    }
}

/// Validates a site identifier supplied when registering or addressing a site.
///
/// Only the canonical form [`sanitize_site_id`] produces is accepted
/// (`[a-zA-Z0-9_-]{2,64}`), so a registered site is always addressable by the
/// identifiers the collector stores. Returns [`GrowthError::InvalidSiteId`]
/// otherwise.
pub fn validate_site_id(raw: &str) -> Result<&str, GrowthError> {
    if raw.is_empty() || sanitize_site_id(raw) != raw {
        return Err(GrowthError::InvalidSiteId(
            "site id must be 2-64 characters of [a-zA-Z0-9_-]".to_string(),
        ));
    }
    Ok(raw)
}

/// Ports `sanitizeEventName`: `[a-zA-Z0-9_.:-]{1,64}` or
/// [`DEFAULT_EVENT_NAME`].
pub fn sanitize_event_name(raw: &str) -> String {
    let cleaned = clean_growth_str(raw, 64);
    let valid_length = (1..=64).contains(&cleaned.chars().count());
    let valid_chars = cleaned
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '.' | ':' | '-'));
    if valid_length && valid_chars {
        cleaned
    } else {
        DEFAULT_EVENT_NAME.to_string()
    }
}

/// Ports `sanitizePathOrUrl`: cleans to 280 characters, falls back when empty
/// or when the value starts with `javascript:`, `data:`, or `vbscript:`
/// (ASCII case-insensitive).
pub fn sanitize_path_or_url(raw: &str, fallback: &str) -> String {
    let cleaned = clean_growth_str(raw, 280);
    if cleaned.is_empty() {
        return fallback.to_string();
    }
    for scheme in ["javascript", "data", "vbscript"] {
        if starts_with_ignore_ascii_case(&cleaned, scheme)
            && cleaned.as_bytes().get(scheme.len()) == Some(&b':')
        {
            return fallback.to_string();
        }
    }
    cleaned
}

/// ASCII case-insensitive `starts_with` that never splits a UTF-8 boundary.
fn starts_with_ignore_ascii_case(value: &str, prefix: &str) -> bool {
    value
        .get(..prefix.len())
        .is_some_and(|head| head.eq_ignore_ascii_case(prefix))
}

fn contains_any(haystack: &str, needles: &[&str]) -> bool {
    needles.iter().any(|needle| haystack.contains(needle))
}

/// Matches the TypeScript `/bot\b/`: the word `bot` followed by a non-word
/// character or the end of the string.
fn contains_bot_word(haystack: &str) -> bool {
    let mut start = 0usize;
    while let Some(index) = haystack[start..].find("bot") {
        let end = start + index + "bot".len();
        let boundary = haystack[end..]
            .chars()
            .next()
            .is_none_or(|ch| !(ch.is_ascii_alphanumeric() || ch == '_'));
        if boundary {
            return true;
        }
        start = end - 2;
    }
    false
}

// ── Classification ──────────────────────────────────────────────────────

/// Ports `classifyUserAgent`.
pub fn classify_user_agent(user_agent: &str, bot_hint: &str) -> UserAgentProfile {
    let hint = clean_growth_str(bot_hint, 40).to_lowercase();
    let ua = user_agent.to_lowercase();

    let bot_category = if hint == "scraper"
        || contains_any(
            &ua,
            &[
                "headless",
                "puppeteer",
                "playwright",
                "selenium",
                "scrapy",
                "python-requests",
                "curl",
                "wget",
            ],
        ) {
        Some("Headless / Scraper")
    } else if hint == "crawler"
        || contains_any(
            &ua,
            &[
                "googlebot",
                "bingbot",
                "yandex",
                "duckduckbot",
                "baiduspider",
                "applebot",
                "crawler",
                "spider",
            ],
        )
    {
        Some("Search Crawler")
    } else if hint == "social-bot"
        || contains_any(
            &ua,
            &[
                "facebookexternalhit",
                "twitterbot",
                "linkedinbot",
                "slackbot",
                "whatsapp",
                "discordbot",
            ],
        )
    {
        Some("Social Preview Bot")
    } else if hint == "monitor"
        || contains_any(&ua, &["uptimerobot", "pingdom", "lighthouse", "gtmetrix"])
        || contains_bot_word(&ua)
    {
        Some("Monitor / Audit Bot")
    } else {
        None
    };

    if let Some(category) = bot_category {
        return UserAgentProfile {
            traffic_quality: GrowthTrafficClass::Bot,
            bot_category: category.to_string(),
            device: GrowthDevice::Bot,
            os: "Automated".to_string(),
            browser: category.to_string(),
        };
    }

    let device = if contains_any(&ua, &["ipad", "tablet", "playbook", "silk"]) {
        GrowthDevice::Tablet
    } else if contains_any(&ua, &["mobile", "iphone", "android"]) {
        GrowthDevice::Mobile
    } else {
        GrowthDevice::Desktop
    };

    let os = if contains_any(&ua, &["iphone", "ipad", "ios"]) {
        "iOS"
    } else if ua.contains("android") {
        "Android"
    } else if contains_any(&ua, &["mac os", "macintosh"]) {
        "macOS"
    } else if ua.contains("windows") {
        "Windows"
    } else if ua.contains("linux") {
        "Linux"
    } else {
        "Desktop OS"
    };

    let browser = if ua.contains("edg/") {
        "Edge"
    } else if contains_any(&ua, &["chrome", "crios"]) {
        "Chrome"
    } else if contains_any(&ua, &["firefox", "fxios"]) {
        "Firefox"
    } else if ua.contains("safari") {
        "Safari"
    } else {
        "Modern Browser"
    };

    UserAgentProfile {
        traffic_quality: GrowthTrafficClass::Human,
        bot_category: HUMAN_BOT_CATEGORY.to_string(),
        device,
        os: os.to_string(),
        browser: browser.to_string(),
    }
}

/// Ports `classifyTrafficChannel`.
pub fn classify_traffic_channel(utm_source: &str, utm_medium: &str, referrer: &str) -> String {
    let src = utm_source.to_lowercase();
    let med = utm_medium.to_lowercase();
    let reference = referrer.to_lowercase();

    if contains_any(&med, &["cpc", "ppc", "paid", "ads", "display", "sponsored"])
        || contains_any(&src, &["meta_ads", "google_ads", "tiktok_ads"])
    {
        return "Paid Ads".to_string();
    }
    if contains_any(&med, &["email", "newsletter", "drip", "digest"])
        || contains_any(&src, &["mailchimp", "convertkit", "substack", "beehiiv"])
    {
        return "Email".to_string();
    }
    if contains_any(&med, &["social", "organic_social", "bio"])
        || contains_any(
            &src,
            &[
                "instagram",
                "youtube",
                "tiktok",
                "linkedin",
                "twitter",
                "x.com",
                "facebook",
                "pinterest",
                "threads",
            ],
        )
        || contains_any(
            &reference,
            &[
                "instagram",
                "youtube",
                "tiktok",
                "linkedin",
                "twitter",
                "t.co",
                "facebook",
                "pinterest",
            ],
        )
    {
        return "Social".to_string();
    }
    if contains_any(&med, &["organic", "seo"])
        || contains_any(&src, &["google", "bing", "duckduckgo", "yahoo", "ecosia"])
        || contains_any(&reference, &["google.", "bing.", "duckduckgo.", "yahoo."])
    {
        return "Search (SEO)".to_string();
    }
    if !reference.is_empty() && !reference.starts_with('/') {
        return "Referral".to_string();
    }
    "Direct".to_string()
}

// ── Request coercion ────────────────────────────────────────────────────

/// Builds the collector input from a parsed request body.
///
/// Reproduces the handler's `typeof` checks: a field that is not a JSON
/// string becomes empty, exactly like `cleanGrowthStr` receiving a non-string.
/// `statusCode` goes through JavaScript `Number()` semantics before being
/// truncated to an unsigned 16-bit integer; the `100..=599` validation is
/// applied later by [`sanitize_event`].
pub fn collector_input(body: &serde_json::Value) -> GrowthEventInput {
    let object = body.as_object();
    let text = |key: &str| {
        object
            .and_then(|map| map.get(key))
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_string()
    };
    let optional_text = |key: &str| {
        object
            .and_then(|map| map.get(key))
            .and_then(serde_json::Value::as_str)
            .map(str::to_string)
    };

    GrowthEventInput {
        site_id: text("siteId"),
        event_name: text("eventName"),
        path: text("path"),
        referrer: text("referrer"),
        utm_source: text("utmSource"),
        utm_medium: text("utmMedium"),
        utm_campaign: text("utmCampaign"),
        utm_content: text("utmContent"),
        utm_term: text("utmTerm"),
        locale: text("locale"),
        device_hint: optional_text("deviceHint"),
        bot_hint: optional_text("botHint"),
        status_code: object
            .and_then(|map| map.get("statusCode"))
            .and_then(js_status_code),
        error_message: optional_text("errorMessage"),
        user_agent: None,
    }
}

/// JavaScript `Number()` over a JSON value.
fn js_number(value: &serde_json::Value) -> f64 {
    match value {
        serde_json::Value::Null => 0.0,
        serde_json::Value::Bool(true) => 1.0,
        serde_json::Value::Bool(false) => 0.0,
        serde_json::Value::Number(number) => number.as_f64().unwrap_or(f64::NAN),
        serde_json::Value::String(text) => js_string_number(text),
        // Number([]) is 0 and Number([x]) is Number(x); longer arrays are NaN.
        serde_json::Value::Array(items) => match items.as_slice() {
            [] => 0.0,
            [single] => js_number(single),
            _ => f64::NAN,
        },
        serde_json::Value::Object(_) => f64::NAN,
    }
}

/// JavaScript `Number(string)`.
fn js_string_number(text: &str) -> f64 {
    let trimmed = js_trim(text);
    if trimmed.is_empty() {
        return 0.0;
    }
    match trimmed.as_str() {
        "Infinity" | "+Infinity" => return f64::INFINITY,
        "-Infinity" => return f64::NEG_INFINITY,
        _ => {}
    }
    for (prefix, radix) in [("0x", 16), ("0b", 2), ("0o", 8)] {
        if let Some(digits) = trimmed
            .strip_prefix(prefix)
            .or_else(|| trimmed.strip_prefix(&prefix.to_uppercase()))
        {
            return u64::from_str_radix(digits, radix)
                .map(|number| number as f64)
                .unwrap_or(f64::NAN);
        }
    }
    trimmed.parse::<f64>().unwrap_or(f64::NAN)
}

/// JavaScript `Number()` truncated into the `u16` the input DTO carries.
///
/// The `100..=599` range check the server performs stays in [`sanitize_event`]
/// so the sanitizer owns the final decision.
fn js_status_code(value: &serde_json::Value) -> Option<u16> {
    let number = js_number(value);
    if !number.is_finite() {
        return None;
    }
    let truncated = number.trunc();
    if (0.0..=f64::from(u16::MAX)).contains(&truncated) {
        Some(truncated as u16)
    } else {
        None
    }
}

/// Ports the collect handler's sanitization and classification.
///
/// The returned event is not yet stored: `id` and `timestamp` are assigned by
/// the storage adapter through [`SanitizedGrowthEvent::into_record`].
pub fn sanitize_event(input: &GrowthEventInput) -> SanitizedGrowthEvent {
    let site_id = sanitize_site_id(&input.site_id);
    let event_name = sanitize_event_name(&input.event_name);
    let path = sanitize_path_or_url(&input.path, "/");
    let referrer = sanitize_path_or_url(&input.referrer, "");
    let utm_source = clean_growth_str(&input.utm_source, 80);
    let utm_medium = clean_growth_str(&input.utm_medium, 80);
    let utm_campaign = clean_growth_str(&input.utm_campaign, 100);
    let utm_content = clean_growth_str(&input.utm_content, 100);
    let utm_term = clean_growth_str(&input.utm_term, 100);
    let locale = {
        let cleaned = clean_growth_str(&input.locale, 16);
        if cleaned.is_empty() {
            DEFAULT_LOCALE.to_string()
        } else {
            cleaned
        }
    };
    let device_hint = clean_growth_str(input.device_hint.as_deref().unwrap_or(""), 16);
    let bot_hint = clean_growth_str(input.bot_hint.as_deref().unwrap_or(""), 32);
    let user_agent = clean_growth_str(input.user_agent.as_deref().unwrap_or(""), 300);

    let profile = classify_user_agent(&user_agent, &bot_hint);
    let device = if profile.traffic_quality == GrowthTrafficClass::Bot {
        GrowthDevice::Bot
    } else if matches!(device_hint.as_str(), "mobile" | "tablet" | "desktop") {
        match device_hint.as_str() {
            "mobile" => GrowthDevice::Mobile,
            "tablet" => GrowthDevice::Tablet,
            _ => GrowthDevice::Desktop,
        }
    } else {
        profile.device
    };

    let status_code = input.status_code.filter(|code| (100..=599).contains(code));
    let error_message = {
        let cleaned = clean_growth_str(input.error_message.as_deref().unwrap_or(""), 240);
        if cleaned.is_empty() {
            None
        } else {
            Some(cleaned)
        }
    };
    let channel = classify_traffic_channel(&utm_source, &utm_medium, &referrer);

    SanitizedGrowthEvent {
        site_id,
        event_name,
        path,
        referrer,
        channel,
        utm_source,
        utm_medium,
        utm_campaign,
        utm_content,
        utm_term,
        device,
        os: profile.os,
        browser: profile.browser,
        locale,
        traffic_quality: profile.traffic_quality,
        bot_category: profile.bot_category,
        status_code,
        error_message,
    }
}
