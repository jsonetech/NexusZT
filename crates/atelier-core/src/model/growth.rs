//! Growth analytics, UTM tracking, campaigns, and SDK platforms.
//!
//! Ports the growth-facing types of `studio.models.ts`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Growth sub-tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GrowthSubTab {
    /// Analytics.
    #[serde(rename = "analytics")]
    Analytics,
    /// Funnels.
    #[serde(rename = "funnels")]
    Funnels,
    /// UTM links.
    #[serde(rename = "utm")]
    Utm,
    /// Campaigns.
    #[serde(rename = "campaigns")]
    Campaigns,
    /// SDKs.
    #[serde(rename = "sdks")]
    Sdks,
}

/// Traffic-quality filter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GrowthTrafficQuality {
    /// All traffic.
    #[serde(rename = "all")]
    All,
    /// Human traffic.
    #[serde(rename = "human")]
    Human,
    /// Bot traffic.
    #[serde(rename = "bot")]
    Bot,
}

/// Reporting range.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GrowthRange {
    /// Last 24 hours.
    #[serde(rename = "24h")]
    Hours24,
    /// Last 7 days.
    #[serde(rename = "7d")]
    Days7,
    /// Last 30 days.
    #[serde(rename = "30d")]
    Days30,
    /// All time.
    #[serde(rename = "all")]
    All,
}

/// Device class of a growth event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GrowthDevice {
    /// Desktop.
    #[serde(rename = "desktop")]
    Desktop,
    /// Tablet.
    #[serde(rename = "tablet")]
    Tablet,
    /// Mobile.
    #[serde(rename = "mobile")]
    Mobile,
    /// Bot.
    #[serde(rename = "bot")]
    Bot,
}

/// Traffic classification of a single growth event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GrowthTrafficClass {
    /// Human.
    #[serde(rename = "human")]
    Human,
    /// Bot.
    #[serde(rename = "bot")]
    Bot,
}

/// One recorded growth event.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrowthEventRecord {
    /// Stable identifier.
    pub id: String,
    /// Site identifier.
    pub site_id: String,
    /// Event timestamp.
    pub timestamp: String,
    /// Event name.
    pub event_name: String,
    /// Page path.
    pub path: String,
    /// Referrer.
    pub referrer: String,
    /// Channel.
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
    /// Traffic classification.
    pub traffic_quality: GrowthTrafficClass,
    /// Bot category.
    pub bot_category: String,
    /// Optional HTTP status code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status_code: Option<f64>,
    /// Optional error message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_message: Option<String>,
}

/// Named count with its share of the total.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrowthCountItem {
    /// Item name.
    pub name: String,
    /// Event count.
    pub count: f64,
    /// Share of the total, as a percentage.
    pub share_pct: f64,
}

/// One row of the UTM table.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrowthUtmRow {
    /// UTM source.
    pub source: String,
    /// UTM medium.
    pub medium: String,
    /// UTM campaign.
    pub campaign: String,
    /// Channel.
    pub channel: String,
    /// Hits.
    pub hits: f64,
    /// Conversions.
    pub conversions: f64,
    /// Conversion percentage.
    pub conversion_pct: f64,
}

/// Webmaster issue kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GrowthWebmasterIssueType {
    /// HTTP error.
    #[serde(rename = "http_error")]
    HttpError,
    /// JavaScript error.
    #[serde(rename = "js_error")]
    JsError,
}

/// Webmaster issue recorded for a site.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrowthWebmasterIssue {
    /// Stable identifier.
    pub id: String,
    /// Issue timestamp.
    pub timestamp: String,
    /// Issue kind; the source field is named `type`.
    #[serde(rename = "type")]
    pub issue_type: GrowthWebmasterIssueType,
    /// HTTP status code.
    pub status_code: f64,
    /// Page path.
    pub path: String,
    /// Issue message.
    pub message: String,
    /// Device class.
    pub device: String,
}

/// Aggregated growth report.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrowthReportSummary {
    /// Site identifier.
    pub site_id: String,
    /// Reporting range.
    pub range: GrowthRange,
    /// Traffic-quality filter.
    pub quality: GrowthTrafficQuality,
    /// Total events.
    pub total_events: f64,
    /// Human events.
    pub human_events: f64,
    /// Bot events.
    pub bot_events: f64,
    /// Unique paths.
    pub unique_paths: f64,
    /// Conversion rate, as a percentage.
    pub conversion_rate_pct: f64,
    /// Event counts by event name.
    pub event_counts: BTreeMap<String, u32>,
    /// Channel breakdown.
    pub channels: Vec<GrowthCountItem>,
    /// Device breakdown.
    pub devices: Vec<GrowthCountItem>,
    /// Browser breakdown.
    pub browsers: Vec<GrowthCountItem>,
    /// Bot-category breakdown.
    pub bot_categories: Vec<GrowthCountItem>,
    /// UTM table.
    pub utm_table: Vec<GrowthUtmRow>,
    /// Webmaster issues.
    pub webmaster_issues: Vec<GrowthWebmasterIssue>,
    /// Recent events.
    pub recent_events: Vec<GrowthEventRecord>,
}

/// One stage of a funnel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FunnelStage {
    /// Stable identifier.
    pub id: String,
    /// Stage label.
    pub label: String,
    /// Event name that advances the stage.
    pub event_name: String,
    /// Benchmark percentage.
    pub benchmark_pct: f64,
}

/// Saved UTM link.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UtmLinkRecord {
    /// Stable identifier.
    pub id: String,
    /// Display label.
    pub label: String,
    /// Base URL.
    pub base_url: String,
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
    /// Full URL with the UTM parameters applied.
    pub full_url: String,
    /// Creation timestamp.
    pub created_at: String,
}

/// Zone where a campaign is displayed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CampaignZoneType {
    /// Top bar.
    #[serde(rename = "top-bar")]
    TopBar,
    /// Inline card.
    #[serde(rename = "inline-card")]
    InlineCard,
    /// Slide-in.
    #[serde(rename = "slide-in")]
    SlideIn,
}

/// Device targeting of a campaign.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CampaignDeviceTarget {
    /// All devices.
    #[serde(rename = "all")]
    All,
    /// Desktop.
    #[serde(rename = "desktop")]
    Desktop,
    /// Mobile.
    #[serde(rename = "mobile")]
    Mobile,
}

/// Locale targeting of a campaign.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CampaignLocaleTarget {
    /// All locales.
    #[serde(rename = "all")]
    All,
    /// Spanish.
    #[serde(rename = "es")]
    Es,
    /// English.
    #[serde(rename = "en")]
    En,
    /// Portuguese.
    #[serde(rename = "pt")]
    Pt,
    /// French.
    #[serde(rename = "fr")]
    Fr,
}

/// Display frequency of a campaign.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CampaignFrequency {
    /// Always.
    #[serde(rename = "always")]
    Always,
    /// Once per session.
    #[serde(rename = "once-session")]
    OnceSession,
}

/// Targeting rules of a campaign.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CampaignTargetingRules {
    /// Device target.
    pub device: CampaignDeviceTarget,
    /// Locale target.
    pub locale: CampaignLocaleTarget,
    /// UTM source filter.
    pub utm_source: String,
    /// Delay before showing, in seconds.
    pub delay_seconds: f64,
    /// Display frequency.
    pub frequency: CampaignFrequency,
}

/// Campaign configuration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CampaignConfig {
    /// Stable identifier.
    pub id: String,
    /// Campaign name.
    pub name: String,
    /// Display zone.
    pub zone_type: CampaignZoneType,
    /// Badge text.
    pub badge_text: String,
    /// Headline.
    pub headline: String,
    /// Subtext.
    pub subtext: String,
    /// Call-to-action label.
    pub cta_label: String,
    /// Variant B headline.
    pub variant_b_headline: String,
    /// Variant B call to action.
    pub variant_b_cta: String,
    /// Split ratio toward variant A.
    pub split_ratio_a: f64,
    /// Destination URL.
    pub destination_url: String,
    /// Targeting rules.
    pub targeting: CampaignTargetingRules,
}

/// SDK platform identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SdkPlatformId {
    /// JavaScript client.
    #[serde(rename = "js-client")]
    JsClient,
    /// Node SDK.
    #[serde(rename = "node-sdk")]
    NodeSdk,
    /// PHP SDK.
    #[serde(rename = "php-sdk")]
    PhpSdk,
    /// ASP.NET Core.
    #[serde(rename = "asp-net-core")]
    AspNetCore,
    /// ASP.NET Framework.
    #[serde(rename = "asp-net-framework")]
    AspNetFramework,
    /// iOS Swift.
    #[serde(rename = "ios-swift")]
    IosSwift,
    /// Android Kotlin.
    #[serde(rename = "android-kotlin")]
    AndroidKotlin,
    /// CMS plugins.
    #[serde(rename = "cms-plugins")]
    CmsPlugins,
}
