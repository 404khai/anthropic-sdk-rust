// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Conversions to and from jiff and time.

use std::cmp::Ordering;

use super::{Date, ParseTimestampError, Timestamp};

const NANOS_PER_SECOND: i128 = 1_000_000_000;

impl Timestamp {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // both ranges fit
    fn from_unix_nanos(nanos: i128) -> Self {
        Self::from_unix_time(
            nanos.div_euclid(NANOS_PER_SECOND) as i64,
            nanos.rem_euclid(NANOS_PER_SECOND) as u32,
        )
    }

    fn unix_nanos(self) -> i128 {
        i128::from(self.seconds) * NANOS_PER_SECOND + i128::from(self.nanos)
    }
}

macro_rules! convert {
    ($feature:literal, $from:ty => $to:ty, |$value:ident| $converted:expr) => {
        #[cfg(feature = $feature)]
        #[cfg_attr(docsrs, doc(cfg(feature = $feature)))]
        impl From<$from> for $to {
            fn from($value: $from) -> Self {
                $converted
            }
        }
    };
}

/// Implements `==` and `<` with `Timestamp` on the left only. Impls with the other type on the
/// left would break type inference in callers' code.
macro_rules! compare {
    ($feature:literal, $theirs:ty, $nanos:ident) => {
        #[cfg(feature = $feature)]
        #[cfg_attr(docsrs, doc(cfg(feature = $feature)))]
        impl PartialEq<$theirs> for Timestamp {
            fn eq(&self, other: &$theirs) -> bool {
                self.unix_nanos() == other.$nanos()
            }
        }

        #[cfg(feature = $feature)]
        #[cfg_attr(docsrs, doc(cfg(feature = $feature)))]
        impl PartialOrd<$theirs> for Timestamp {
            fn partial_cmp(&self, other: &$theirs) -> Option<Ordering> {
                Some(self.unix_nanos().cmp(&other.$nanos()))
            }
        }
    };
}

convert!("jiff-0_2", jiff::Timestamp => Timestamp, |time| {
    Self::from_unix_nanos(time.as_nanosecond())
});

#[cfg(feature = "jiff-0_2")]
#[cfg_attr(docsrs, doc(cfg(feature = "jiff-0_2")))]
impl TryFrom<Timestamp> for jiff::Timestamp {
    type Error = ParseTimestampError;

    /// Fails in the last 26 hours of the year 9999.
    fn try_from(time: Timestamp) -> Result<Self, Self::Error> {
        let nanos = time.nanos.cast_signed();
        Self::new(time.seconds, nanos).map_err(|_| time.out_of_range("jiff::Timestamp"))
    }
}

compare!("jiff-0_2", jiff::Timestamp, as_nanosecond);

#[cfg(feature = "jiff-0_2")]
#[cfg_attr(docsrs, doc(cfg(feature = "jiff-0_2")))]
impl From<&jiff::Zoned> for Timestamp {
    fn from(time: &jiff::Zoned) -> Self {
        time.timestamp().into()
    }
}

#[cfg(feature = "jiff-0_2")]
#[cfg_attr(docsrs, doc(cfg(feature = "jiff-0_2")))]
impl From<jiff::Zoned> for Timestamp {
    fn from(time: jiff::Zoned) -> Self {
        time.timestamp().into()
    }
}

convert!("jiff-0_2", jiff::civil::Date => Date, |date| Self::clamped(
    date.year().into(),
    date.month().unsigned_abs(),
    date.day().unsigned_abs(),
));

convert!("jiff-0_2", Date => jiff::civil::Date, |date| {
    let (year, month, day) = date.year_month_day();
    #[allow(clippy::cast_possible_truncation)] // the years 0 to 9999 fit
    Self::constant(year as i16, month.cast_signed(), day.cast_signed())
});

convert!("time-0_3", time::OffsetDateTime => Timestamp, |time| {
    Self::from_unix_nanos(time.unix_timestamp_nanos())
});

convert!("time-0_3", Timestamp => time::OffsetDateTime, |value| {
    Self::UNIX_EPOCH + time::Duration::new(value.seconds, value.nanos.cast_signed())
});

compare!("time-0_3", time::OffsetDateTime, unix_timestamp_nanos);

convert!("time-0_3", time::Date => Date, |date| {
    Self::clamped(date.year(), u8::from(date.month()), date.day())
});

convert!("time-0_3", Date => time::Date, |date| {
    let (year, month, day) = date.year_month_day();
    let days = super::days_from_civil(year.into(), month.into(), day.into());
    (time::OffsetDateTime::UNIX_EPOCH + time::Duration::days(days)).date()
});

#[cfg(test)]
mod tests {
    use super::*;

    fn round_trips<Time, Day>()
    where
        Time: TryFrom<Timestamp, Error: std::fmt::Debug> + Into<Timestamp>,
        Timestamp: PartialOrd<Time>,
        Day: From<Date> + Into<Date>,
    {
        for text in [
            "2026-11-01T12:30:00.250Z",
            "1969-12-31T23:59:59.999Z",
            "0000-01-01T00:00:00Z",
        ] {
            let time: Timestamp = text.parse().unwrap();
            let theirs = Time::try_from(time).unwrap();
            let later = Timestamp::try_from("2100-01-01").unwrap();
            assert!(time == theirs && later > theirs);
            assert_eq!(theirs.into().to_string(), text);
        }
        for text in ["0000-01-01", "9999-12-31"] {
            let date: Date = text.parse().unwrap();
            assert_eq!(Day::from(date).into(), date);
        }
    }

    #[cfg(feature = "jiff-0_2")]
    #[test]
    fn jiff() {
        round_trips::<jiff::Timestamp, jiff::civil::Date>();
        let epoch = jiff::Timestamp::UNIX_EPOCH;
        assert_eq!(epoch, "1970-01-01T00:00:00Z".parse().unwrap());
        let error = jiff::Timestamp::try_from(Timestamp::try_from("9999-12-31T23:59:59Z").unwrap());
        assert_eq!(
            error.unwrap_err().to_string(),
            r#""9999-12-31T23:59:59Z" is out of the range of jiff::Timestamp"#
        );
    }

    #[cfg(feature = "time-0_3")]
    #[test]
    fn time() {
        round_trips::<time::OffsetDateTime, time::Date>();
    }
}
