// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{ParseTimestampError, Reason, parse_date};

/// A calendar date, such as `2026-11-01`.
///
/// The `jiff-0_2` and `time-0_3` Cargo features add conversions to and from the date
/// types of those crates. A conversion to `Date` clamps the date to the years 0 to 9999.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    year: i32,
    month: u8,
    day: u8,
}

impl Date {
    pub(crate) const UNIX_EPOCH: Self = Self {
        year: 1970,
        month: 1,
        day: 1,
    };

    /// Creates a date from a year, month and day.
    ///
    /// # Errors
    ///
    /// Returns an error if there is no such date in the years 0 to 9999.
    pub fn from_ymd(year: i32, month: u8, day: u8) -> Result<Self, ParseTimestampError> {
        format!("{year:04}-{month:02}-{day:02}").parse()
    }

    /// Returns the year, month and day.
    #[must_use]
    pub fn year_month_day(self) -> (i32, u8, u8) {
        (self.year, self.month, self.day)
    }

    #[cfg(any(feature = "jiff-0_2", feature = "time-0_3"))]
    pub(super) fn clamped(year: i32, month: u8, day: u8) -> Self {
        let (year, month, day) = match year {
            ..0 => (0, 1, 1),
            10_000.. => (9999, 12, 31),
            _ => (year, month, day),
        };
        Self { year, month, day }
    }
}

impl std::str::FromStr for Date {
    type Err = ParseTimestampError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let expected = "a date such as 2026-11-01";
        let (year, month, day) = parse_date(text.as_bytes())
            .ok_or_else(|| ParseTimestampError::new(text, Reason::Invalid { expected }))?;
        Ok(Self { year, month, day })
    }
}

impl TryFrom<&str> for Date {
    type Error = ParseTimestampError;

    fn try_from(text: &str) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(&format!(
            "{:04}-{:02}-{:02}",
            self.year, self.month, self.day
        ))
    }
}

impl fmt::Debug for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl Serialize for Date {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Date {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::wire::deserialize_request(deserializer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_dates_parse() {
        let leap = "2024-02-29";
        let date: Date = leap.parse().unwrap();
        assert_eq!(date.year_month_day(), (2024, 2, 29));
        assert_eq!(date.to_string(), leap);
        assert_eq!(Date::try_from(leap), Ok(date));
        for text in [
            "2023-02-29",
            "2024-2-1",
            "2024-13-01",
            "",
            "2024-01-01T00:00:00Z",
        ] {
            assert!(text.parse::<Date>().is_err(), "{text}");
        }
        assert_eq!(
            "soon".parse::<Date>().unwrap_err().to_string(),
            r#""soon" is not a date such as 2026-11-01"#
        );
    }

    #[test]
    fn from_ymd_rejects_dates_that_do_not_exist() {
        assert_eq!(Date::from_ymd(24, 2, 29).unwrap().to_string(), "0024-02-29");
        for (year, month, day) in [(2023, 2, 29), (-1, 1, 1), (10_000, 1, 1), (2024, 0, 1)] {
            assert!(Date::from_ymd(year, month, day).is_err());
        }
    }

    #[test]
    fn a_century_has_a_leap_day_once_in_four() {
        for century in 0..100 {
            let is_day = |day| format!("{century:02}00-{day}").parse::<Date>().is_ok();
            assert!(is_day("02-28") && is_day("03-01"), "{century}");
            assert_eq!(is_day("02-29"), century % 4 == 0, "{century}");
        }
    }
}
