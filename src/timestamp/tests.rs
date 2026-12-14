// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

fn at(text: &str) -> Timestamp {
    text.parse().unwrap()
}

#[test]
fn timestamps_compare_chronologically() {
    let noon = at("2026-11-01T12:00:00Z");
    for same in [
        "2026-11-01T12:00:00.000Z",
        "2026-11-01T14:00:00+02:00",
        "2026-11-01t06:30:00-05:30",
        "2026-11-01T12:00:00",
    ] {
        assert_eq!(noon, at(same));
    }
    assert!(at("2026-11-01T12:59:59+01:00") < noon && noon < at("2026-11-01T12:00:00.000000001Z"));
    assert_eq!(at("2026-11-01"), at("2026-11-01T00:00:00Z"));
    assert_eq!(at("2026-12-31T23:59:60Z"), at("2027-01-01T00:00:00Z"));
    assert!(at("2024-02-29T00:00:00Z") < at("2024-03-01T00:00:00Z"));
    assert!(at("1969-12-31T23:59:59.5Z") < at("1970-01-01T00:00:00Z"));
}

#[test]
fn other_text_is_no_timestamp() {
    for text in [
        "",
        "soon",
        "2026-13-01T00:00:00Z",
        "2026-02-29T00:00:00Z",
        "2026-00-10T00:00:00Z",
        "2026-11-00T00:00:00Z",
        "2026-11-01T24:00:00Z",
        "2026-11-01T12:60:00Z",
        "2026-11-01T12:00:00.Z",
        "2026-11-01T12:00:00+2:00",
        "2026-11-01T12:00:00Zz",
        "+026-11-01T12:00:00Z",
        "2026-11-01T12:00:00é",
        "0000-01-01T00:00:00+01:00",
        "9999-12-31T23:59:60Z",
    ] {
        assert!(text.parse::<Timestamp>().is_err(), "{text}");
        assert!(serde_json::from_value::<Timestamp>(text.into()).is_err());
    }
    assert_eq!(
        "soon".parse::<Timestamp>().unwrap_err().to_string(),
        "\"soon\" is not a date and time such as 2026-11-01T00:00:00Z"
    );
}

#[test]
fn json_holds_the_time_in_utc() {
    let value: Timestamp = serde_json::from_str("\"2026-11-01T14:00:00.120+02:00\"").unwrap();
    assert_eq!(
        serde_json::to_string(&value).unwrap(),
        "\"2026-11-01T12:00:00.120Z\""
    );
    assert_eq!(
        format!("{value} {value:?}"),
        "2026-11-01T12:00:00.120Z 2026-11-01T12:00:00.120Z"
    );
    assert!(serde_json::from_str::<Timestamp>("7").is_err());
}

#[test]
fn timestamps_convert_to_and_from_system_time() {
    for (seconds, nanos, text) in [
        (0, 0, "1970-01-01T00:00:00Z"),
        (1_793_534_400, 120_000_000, "2026-11-01T12:00:00.120Z"),
        (-1, 500_000, "1969-12-31T23:59:59.000500Z"),
        (-2_203_891_201, 1, "1900-02-28T23:59:59.000000001Z"),
        (951_782_400, 0, "2000-02-29T00:00:00Z"),
        (MIN_SECONDS, 0, "0000-01-01T00:00:00Z"),
        (MAX_SECONDS, 0, "9999-12-31T23:59:59Z"),
    ] {
        assert_eq!(at(text), Timestamp { seconds, nanos });
        assert_eq!(at(text).to_string(), text);
    }
    for text in ["2026-11-01T12:00:00.123456Z", "1969-12-31T23:59:59.500Z"] {
        let time = at(text).to_system_time().unwrap();
        assert_eq!(Timestamp::from(time).to_string(), text);
        assert_eq!(at(text), time);
        assert_eq!(SystemTime::try_from(at(text)), Ok(time));
        let later = time + Duration::from_secs(1);
        assert!(at(text) < later);
    }
    let distant = SystemTime::UNIX_EPOCH + Duration::new(300_000_000_000, 5);
    assert_eq!(Timestamp::from(distant), at("9999-12-31T23:59:59Z"));
    assert!(Timestamp::now() > at("2026-01-01"));
}

#[test]
fn a_time_has_limits_on_its_second_and_its_offset() {
    for (text, is_valid) in [
        ("2026-12-31T23:59:60Z", true),
        ("2026-12-31T23:59:61Z", false),
        ("2026-11-01T12:00:00+23:59", true),
        ("2026-11-01T12:00:00+24:00", false),
        ("2026-11-01T12:00:00-00:60", false),
    ] {
        assert_eq!(text.parse::<Timestamp>().is_ok(), is_valid, "{text}");
    }
}

#[test]
fn system_times_before_the_year_0_are_clamped() {
    for (before, text) in [
        (1, "1969-12-31T23:59:59Z"),
        (62_167_219_200, "0000-01-01T00:00:00Z"),
        (70_000_000_000, "0000-01-01T00:00:00Z"),
        (1 << 63, "0000-01-01T00:00:00Z"),
    ] {
        // Not every platform's clock goes back so far.
        if let Some(time) = SystemTime::UNIX_EPOCH.checked_sub(Duration::from_secs(before)) {
            assert_eq!(Timestamp::from(time), at(text));
        }
    }
}

#[cfg(feature = "jiff-0_2")]
#[test]
fn dates_before_the_year_0_are_clamped() {
    for (year, text) in [(-1, "0000-01-01"), (0, "0000-06-15"), (9999, "9999-06-15")] {
        let day = jiff::civil::date(year, 6, 15);
        assert_eq!(Date::from(day).to_string(), text);
    }
}
