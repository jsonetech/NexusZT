//! Civil dates, registry freshness and the temporal anchor (§P00.2).
//!
//! The crate never reads the system clock: every time-dependent rule receives
//! the operational date from the caller.

use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::violation::{UpaViolation, ViolationCode};

/// A proleptic Gregorian calendar date without a time zone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CivilDate {
    year: i32,
    month: u32,
    day: u32,
}

/// Why a string or tuple is not a valid [`CivilDate`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DateError {
    /// The text is not exactly `YYYY-MM-DD` with ASCII digits.
    Malformed,
    /// The year/month/day combination does not exist in the Gregorian calendar.
    OutOfRange,
}

impl fmt::Display for DateError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Malformed => formatter.write_str("date must be formatted as YYYY-MM-DD"),
            Self::OutOfRange => formatter.write_str("date is outside the Gregorian calendar"),
        }
    }
}

fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 0,
    }
}

fn parse_digits(bytes: &[u8]) -> Result<i32, DateError> {
    let mut value = 0i32;
    for &byte in bytes {
        if !byte.is_ascii_digit() {
            return Err(DateError::Malformed);
        }
        value = value * 10 + i32::from(byte - b'0');
    }
    Ok(value)
}

impl CivilDate {
    /// Builds a date after checking that it exists in the Gregorian calendar.
    pub fn new(year: i32, month: u32, day: u32) -> Result<Self, DateError> {
        if !(1..=12).contains(&month) || day == 0 || day > days_in_month(year, month) {
            return Err(DateError::OutOfRange);
        }
        Ok(Self { year, month, day })
    }

    /// Parses exactly `YYYY-MM-DD`.
    pub fn parse(text: &str) -> Result<Self, DateError> {
        let bytes = text.as_bytes();
        if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
            return Err(DateError::Malformed);
        }
        let year = parse_digits(&bytes[0..4])?;
        let month =
            u32::try_from(parse_digits(&bytes[5..7])?).map_err(|_| DateError::OutOfRange)?;
        let day = u32::try_from(parse_digits(&bytes[8..10])?).map_err(|_| DateError::OutOfRange)?;
        Self::new(year, month, day)
    }

    pub fn year(self) -> i32 {
        self.year
    }

    pub fn month(self) -> u32 {
        self.month
    }

    pub fn day(self) -> u32 {
        self.day
    }

    /// Days since 1970-01-01 (Howard Hinnant's civil calendar algorithm).
    pub fn day_number(self) -> i64 {
        let mut year = i64::from(self.year);
        let month = i64::from(self.month);
        let day = i64::from(self.day);
        year -= if month <= 2 { 1 } else { 0 };
        let era = if year >= 0 { year } else { year - 399 } / 400;
        let year_of_era = year - era * 400;
        let day_of_year = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
        let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
        era * 146_097 + day_of_era - 719_468
    }

    /// Inverse of [`CivilDate::day_number`].
    pub fn from_day_number(days: i64) -> Self {
        let shifted = days + 719_468;
        let era = if shifted >= 0 {
            shifted
        } else {
            shifted - 146_096
        } / 146_097;
        let day_of_era = shifted - era * 146_097;
        let year_of_era =
            (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let year = year_of_era + era * 400;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let month_prime = (5 * day_of_year + 2) / 153;
        let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
        let month = if month_prime < 10 {
            month_prime + 3
        } else {
            month_prime - 9
        };
        let year = year + i64::from(month <= 2);
        Self {
            year: year as i32,
            month: month as u32,
            day: day as u32,
        }
    }

    /// Adds a signed number of calendar days.
    pub fn add_days(self, days: i64) -> Self {
        Self::from_day_number(self.day_number() + days)
    }

    /// Signed distance in days: positive when `later` is after `self`.
    pub fn days_until(self, later: Self) -> i64 {
        later.day_number() - self.day_number()
    }
}

impl fmt::Display for CivilDate {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{:04}-{:02}-{:02}",
            self.year, self.month, self.day
        )
    }
}

impl Serialize for CivilDate {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for CivilDate {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Self::parse(&text).map_err(serde::de::Error::custom)
    }
}

/// Freshness of the temporal registry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum RegistryState {
    /// Age is below the staleness limit.
    Fresh,
    /// Age reached the staleness limit: the registry expires today.
    Stale,
    /// Age is past the staleness limit.
    Expired,
}

impl RegistryState {
    pub fn is_fresh(self) -> bool {
        matches!(self, Self::Fresh)
    }

    /// STALE and EXPIRED both trigger the fallback protocol; EXPIRED blocks.
    pub fn requires_fallback_protocol(self) -> bool {
        !self.is_fresh()
    }
}

/// Verification date plus staleness limit (45 days by default, §P00.2).
///
/// Boundary semantics: `age` is the whole-day distance
/// `operational_date - verifiedAt`. `age < limit` is FRESH, `age == limit` is
/// STALE (the registry expires on `verifiedAt + limit`, which is the spec's
/// `expiresAt`), and `age > limit` is EXPIRED. Day 44 is therefore FRESH, day
/// 45 STALE and day 46 EXPIRED for the default 45-day limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TemporalAnchor {
    pub verified_at: CivilDate,
    pub staleness_limit_days: u32,
}

impl TemporalAnchor {
    pub const DEFAULT_STALENESS_LIMIT_DAYS: u32 = 45;

    pub fn age_days(&self, today: CivilDate) -> i64 {
        self.verified_at.days_until(today)
    }

    pub fn expires_at(&self) -> CivilDate {
        self.verified_at
            .add_days(i64::from(self.staleness_limit_days))
    }

    /// Computes the registry state at an injected date.
    pub fn state_at(&self, today: CivilDate) -> Result<RegistryState, UpaViolation> {
        let age = self.age_days(today);
        if age < 0 {
            return Err(UpaViolation::new(
                ViolationCode::TemporalAnchorInFuture,
                "verifiedAt",
                format!(
                    "verification date {} is after the operational date {today}",
                    self.verified_at
                ),
            ));
        }
        let limit = i64::from(self.staleness_limit_days);
        Ok(if age < limit {
            RegistryState::Fresh
        } else if age == limit {
            RegistryState::Stale
        } else {
            RegistryState::Expired
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(text: &str) -> CivilDate {
        CivilDate::parse(text).expect("test dates are valid")
    }

    #[test]
    fn parses_and_rejects_dates() {
        assert_eq!(date("2026-11-24").to_string(), "2026-11-24");
        assert_eq!(date("2024-02-29").to_string(), "2024-02-29");
        assert_eq!(CivilDate::parse("2023-02-29"), Err(DateError::OutOfRange));
        assert_eq!(CivilDate::parse("2026-13-01"), Err(DateError::OutOfRange));
        assert_eq!(CivilDate::parse("2026-1-01"), Err(DateError::Malformed));
        assert_eq!(CivilDate::parse("2026/01/01"), Err(DateError::Malformed));
    }

    #[test]
    fn day_numbers_round_trip_across_leap_boundaries() {
        let cases = [
            "1970-01-01",
            "2000-02-29",
            "2024-02-29",
            "2026-12-31",
            "2027-01-01",
        ];
        for text in cases {
            let original = date(text);
            assert_eq!(CivilDate::from_day_number(original.day_number()), original);
        }
        assert_eq!(date("1970-01-01").day_number(), 0);
        assert_eq!(date("1970-01-02").day_number(), 1);
    }

    #[test]
    fn boundary_day_44_fresh_day_45_stale_day_46_expired() {
        let anchor = TemporalAnchor {
            verified_at: date("2026-11-24"),
            staleness_limit_days: 45,
        };
        assert_eq!(anchor.expires_at(), date("2027-01-08"));
        assert_eq!(
            anchor.state_at(date("2027-01-07")),
            Ok(RegistryState::Fresh)
        );
        assert_eq!(
            anchor.state_at(date("2027-01-08")),
            Ok(RegistryState::Stale)
        );
        assert_eq!(
            anchor.state_at(date("2027-01-09")),
            Ok(RegistryState::Expired)
        );
        assert_eq!(anchor.age_days(date("2026-12-15")), 21);
    }

    #[test]
    fn verification_after_operational_date_is_an_error() {
        let anchor = TemporalAnchor {
            verified_at: date("2026-11-24"),
            staleness_limit_days: 45,
        };
        let error = anchor.state_at(date("2026-11-23")).unwrap_err();
        assert_eq!(error.code, ViolationCode::TemporalAnchorInFuture);
    }

    #[test]
    fn serializes_as_iso_date() {
        let json = serde_json::to_string(&date("2026-11-24")).unwrap();
        assert_eq!(json, "\"2026-11-24\"");
        let back: CivilDate = serde_json::from_str(&json).unwrap();
        assert_eq!(back, date("2026-11-24"));
    }
}
