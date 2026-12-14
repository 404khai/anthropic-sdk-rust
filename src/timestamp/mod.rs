// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Timestamps and dates.

use std::{
    cmp::Ordering,
    fmt,
    time::{Duration, SystemTime},
};

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[cfg(any(feature = "jiff-0_2", feature = "time-0_3"))]
mod crates;
mod date;
#[cfg(test)]
mod tests;

pub use date::Date;

/// A point in time, such as `2026-11-01T00:00:00Z`.
///
/// A `Timestamp` is parsed from RFC 3339 text and written in UTC. Two shorter forms are accepted
/// too: a date and time without an offset means UTC, and a date alone means midnight UTC.
///
/// ```
/// use anthropic::Timestamp;
///
/// let time = Timestamp::try_from("2026-11-01T00:00:00Z")?;
/// assert!(time < Timestamp::try_from("2026-11-02")?);
/// assert!(Timestamp::try_from("tomorrow").is_err());
/// # Ok::<(), anthropic::error::ParseTimestampError>(())
/// ```
///
/// A timestamp converts to and from [`SystemTime`] and can be compared with it. The `jiff-0_2`
/// and `time-0_3` Cargo features add conversions and comparisons for `jiff::Timestamp` and
/// `time::OffsetDateTime`. A conversion to `Timestamp` clamps the time to the years 0 to 9999.
#[doc(alias("DateTime", "jiff"))]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Timestamp {
    /// Since the Unix epoch.
    seconds: i64,
    nanos: u32,
}

impl Timestamp {
    pub(crate) const UNIX_EPOCH: Self = Self {
        seconds: 0,
        nanos: 0,
    };

    /// Returns the current time.
    #[must_use]
    pub fn now() -> Self {
        crate::time::now().into()
    }

    /// Converts to a `SystemTime`, or returns `None` if the timestamp is outside the range of
    /// `SystemTime`, which depends on the operating system.
    #[must_use]
    pub fn to_system_time(self) -> Option<SystemTime> {
        let whole = Duration::from_secs(self.seconds.unsigned_abs());
        let time = if self.seconds < 0 {
            SystemTime::UNIX_EPOCH.checked_sub(whole)
        } else {
            SystemTime::UNIX_EPOCH.checked_add(whole)
        };
        time?.checked_add(Duration::from_nanos(self.nanos.into()))
    }

    fn from_unix_time(seconds: i64, nanos: u32) -> Self {
        let clamped = seconds.clamp(MIN_SECONDS, MAX_SECONDS);
        Self {
            seconds: clamped,
            nanos: if clamped == seconds { nanos } else { 0 },
        }
    }

    fn out_of_range(self, target: &'static str) -> ParseTimestampError {
        ParseTimestampError::new(&self.to_string(), Reason::OutOfRange { target })
    }
}

/// An error from parsing or converting a [`Timestamp`] or a [`Date`].
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{text:?} is {reason}")]
pub struct ParseTimestampError {
    text: String,
    reason: Reason,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
enum Reason {
    #[error("not {expected}")]
    Invalid { expected: &'static str },
    #[error("out of the range of {target}")]
    OutOfRange { target: &'static str },
}

impl ParseTimestampError {
    fn new(text: &str, reason: Reason) -> Self {
        let text = text.to_owned();
        Self { text, reason }
    }
}

impl std::str::FromStr for Timestamp {
    type Err = ParseTimestampError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let expected = "a date and time such as 2026-11-01T00:00:00Z";
        parse_rfc3339(text.as_bytes())
            .filter(|time| (MIN_SECONDS..=MAX_SECONDS).contains(&time.seconds))
            .ok_or_else(|| ParseTimestampError::new(text, Reason::Invalid { expected }))
    }
}

impl TryFrom<&str> for Timestamp {
    type Error = ParseTimestampError;

    fn try_from(text: &str) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl From<SystemTime> for Timestamp {
    fn from(time: SystemTime) -> Self {
        let (seconds, nanos) = match time.duration_since(SystemTime::UNIX_EPOCH) {
            Ok(after) => (
                i64::try_from(after.as_secs()).unwrap_or(i64::MAX),
                after.subsec_nanos(),
            ),
            Err(error) => {
                let before = error.duration();
                let seconds = -i64::try_from(before.as_secs()).unwrap_or(i64::MAX);
                match before.subsec_nanos() {
                    0 => (seconds, 0),
                    nanos => (seconds - 1, 1_000_000_000 - nanos),
                }
            }
        };
        Self::from_unix_time(seconds, nanos)
    }
}

impl TryFrom<Timestamp> for SystemTime {
    type Error = ParseTimestampError;

    fn try_from(value: Timestamp) -> Result<Self, Self::Error> {
        value
            .to_system_time()
            .ok_or_else(|| value.out_of_range("SystemTime"))
    }
}

// There is no `impl PartialEq<Timestamp> for SystemTime`, because it would break type inference in
// callers' code such as `time == other.into()`.
impl PartialEq<SystemTime> for Timestamp {
    fn eq(&self, other: &SystemTime) -> bool {
        self.to_system_time().is_some_and(|time| time == *other)
    }
}

impl PartialOrd<SystemTime> for Timestamp {
    fn partial_cmp(&self, other: &SystemTime) -> Option<Ordering> {
        Some(self.to_system_time()?.cmp(other))
    }
}

impl fmt::Display for Timestamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(&format_rfc3339(self.seconds, self.nanos))
    }
}

impl fmt::Debug for Timestamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl Serialize for Timestamp {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Timestamp {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::wire::deserialize_request(deserializer)
    }
}

/// The first second of the year 0.
const MIN_SECONDS: i64 = -62_167_219_200;
/// The last second of the year 9999.
const MAX_SECONDS: i64 = 253_402_300_799;

fn parse_rfc3339(text: &[u8]) -> Option<Timestamp> {
    let (date, rest) = text.split_at_checked(10)?;
    let (year, month, day) = parse_date(date)?;
    let midnight = days_from_civil(year.into(), month.into(), day.into()) * 86_400;
    if rest.is_empty() {
        return Some(Timestamp {
            seconds: midnight,
            nanos: 0,
        });
    }
    let (time, rest) = rest.split_at_checked(9)?;
    let &[b'T' | b't' | b' ', h0, h1, b':', m0, m1, b':', s0, s1] = time else {
        return None;
    };
    let hour = parse_digits(&[h0, h1])?;
    let minute = parse_digits(&[m0, m1])?;
    let second = parse_digits(&[s0, s1])?;
    // A leap second (:60) counts as the first second of the next minute.
    if hour > 23 || minute > 59 || second > 60 {
        return None;
    }
    let (fraction, zone) = match rest {
        [b'.', digits @ ..] => {
            digits.split_at(digits.iter().take_while(|c| c.is_ascii_digit()).count())
        }
        _ => (&b"0"[..], rest),
    };
    if fraction.is_empty() {
        return None;
    }
    let offset = match *zone {
        [] | [b'Z' | b'z'] => 0,
        [sign @ (b'+' | b'-'), h0, h1, b':', m0, m1] => {
            let hours = parse_digits(&[h0, h1])?;
            let minutes = parse_digits(&[m0, m1])?;
            if hours > 23 || minutes > 59 {
                return None;
            }
            let seconds = hours * 3_600 + minutes * 60;
            if sign == b'+' { seconds } else { -seconds }
        }
        _ => return None,
    };
    let mut nanos = [b'0'; 9];
    for (place, digit) in nanos.iter_mut().zip(fraction) {
        *place = *digit;
    }
    Some(Timestamp {
        seconds: midnight + hour * 3_600 + minute * 60 + second - offset,
        nanos: parse_digits(&nanos)?.try_into().ok()?,
    })
}

fn parse_date(text: &[u8]) -> Option<(i32, u8, u8)> {
    let &[y0, y1, y2, y3, b'-', m0, m1, b'-', d0, d1] = text else {
        return None;
    };
    let year = parse_digits(&[y0, y1, y2, y3])?;
    let month = parse_digits(&[m0, m1])?;
    let day = parse_digits(&[d0, d1])?;
    // An impossible date, such as February 30, changes when converted to days and back.
    if civil_from_days(days_from_civil(year, month, day)) != (year, month, day) {
        return None;
    }
    Some((
        year.try_into().ok()?,
        month.try_into().ok()?,
        day.try_into().ok()?,
    ))
}

fn parse_digits(digits: &[u8]) -> Option<i64> {
    digits.iter().try_fold(0, |number, digit| {
        digit
            .is_ascii_digit()
            .then(|| number * 10 + i64::from(digit - b'0'))
    })
}

fn format_rfc3339(seconds: i64, nanos: u32) -> String {
    let (year, month, day) = civil_from_days(seconds.div_euclid(86_400));
    let time = seconds.rem_euclid(86_400);
    let (hour, minute, second) = (time / 3_600, time / 60 % 60, time % 60);
    let fraction = match nanos {
        0 => String::new(),
        n if n % 1_000_000 == 0 => format!(".{:03}", n / 1_000_000),
        n if n % 1_000 == 0 => format!(".{:06}", n / 1_000),
        n => format!(".{n:09}"),
    };
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}{fraction}Z")
}

// These two functions follow <https://howardhinnant.github.io/date_algorithms.html>, whose author
// donated the formulas to the public domain.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let day_of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    era * 146_097 + year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year - 719_468
}

fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let days = days + 719_468;
    let era = days.div_euclid(146_097);
    let day_of_era = days - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_from_march = (5 * day_of_year + 2) / 153;
    let month = (month_from_march + 2) % 12 + 1;
    let day = day_of_year - (153 * month_from_march + 2) / 5 + 1;
    (year_of_era + era * 400 + i64::from(month <= 2), month, day)
}
