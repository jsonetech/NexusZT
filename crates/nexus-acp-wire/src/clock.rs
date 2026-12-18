// SPDX-License-Identifier: Apache-2.0
//! The production [`Clock`]: wall-clock UTC time as an RFC 3339 timestamp.

use std::time::{SystemTime, UNIX_EPOCH};

use nexus_acp::Clock;

/// Default [`Clock`] implementation: the system clock, in UTC, to the second
/// (`2026-12-12T09:30:00Z`).
///
/// A system clock set before 1970 reads as the epoch, so a receipt stamped
/// `1970-01-01T00:00:00Z` points at a broken clock rather than at a real time.
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now_rfc3339(&self) -> String {
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_secs());
        format_rfc3339_utc(secs)
    }
}

/// Formats `unix_secs` (seconds since 1970-01-01T00:00:00Z) as an RFC 3339 UTC
/// timestamp, `YYYY-MM-DDTHH:MM:SSZ`.
///
/// Receipts are signed over this string, so it must be a timestamp other tools
/// can parse. It is computed here, from the civil-calendar algorithm, because the
/// crate does not otherwise need a date-time dependency.
#[must_use]
pub fn format_rfc3339_utc(unix_secs: u64) -> String {
    const SECS_PER_DAY: u64 = 86_400;
    let days = unix_secs / SECS_PER_DAY;
    let secs_of_day = unix_secs % SECS_PER_DAY;
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        secs_of_day / 3_600,
        secs_of_day % 3_600 / 60,
        secs_of_day % 60,
    )
}

/// Converts a count of days since 1970-01-01 into a proleptic-Gregorian
/// `(year, month, day)` (Howard Hinnant's `civil_from_days`).
fn civil_from_days(days_since_epoch: u64) -> (u64, u64, u64) {
    // Shift the epoch to 0000-03-01 so that the leap day is the last day of a year.
    let z = days_since_epoch + 719_468;
    let era = z / 146_097;
    let day_of_era = z % 146_097; // [0, 146_096]
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365; // [0, 399]
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100); // [0, 365]
    let shifted_month = (5 * day_of_year + 2) / 153; // [0, 11], March = 0
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1; // [1, 31]
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * 400 + u64::from(month <= 2);
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_known_instants() {
        for (secs, expected) in [
            (0, "1970-01-01T00:00:00Z"),
            (1, "1970-01-01T00:00:01Z"),
            (86_399, "1970-01-01T23:59:59Z"),
            (86_400, "1970-01-02T00:00:00Z"),
            // 2000 is a leap year (divisible by 400).
            (951_782_399, "2000-02-28T23:59:59Z"),
            (951_782_400, "2000-02-29T00:00:00Z"),
            (951_868_800, "2000-03-01T00:00:00Z"),
            (1_700_000_000, "2023-11-14T22:13:20Z"),
            (1_781_222_400, "2026-06-12T00:00:00Z"),
            // 2100 is not a leap year (divisible by 100 but not 400).
            (4_102_444_800, "2100-01-01T00:00:00Z"),
            (4_107_542_400, "2100-03-01T00:00:00Z"),
            (253_402_300_799, "9999-12-31T23:59:59Z"),
        ] {
            assert_eq!(format_rfc3339_utc(secs), expected, "{secs}");
        }
    }

    #[test]
    fn the_system_clock_emits_a_well_formed_timestamp() {
        let now = SystemClock.now_rfc3339();
        let bytes = now.as_bytes();
        assert_eq!(bytes.len(), 20, "{now}");
        for (i, b) in bytes.iter().enumerate() {
            match i {
                4 | 7 => assert_eq!(*b, b'-', "{now}"),
                10 => assert_eq!(*b, b'T', "{now}"),
                13 | 16 => assert_eq!(*b, b':', "{now}"),
                19 => assert_eq!(*b, b'Z', "{now}"),
                _ => assert!(b.is_ascii_digit(), "{now}"),
            }
        }
        // Not the epoch placeholder the clock used to hide behind.
        assert!(now.as_str() > "2024-01-01T00:00:00Z", "{now}");
    }
}
