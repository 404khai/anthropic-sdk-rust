// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::time::Duration;

use http::StatusCode;

use crate::{Client, dispatch::retries::*};

fn headers(pairs: &[(&str, &str)]) -> http::HeaderMap {
    let mut map = http::HeaderMap::new();
    for (name, value) in pairs {
        map.insert(
            http::HeaderName::from_bytes(name.as_bytes()).unwrap(),
            http::HeaderValue::from_str(value).unwrap(),
        );
    }
    map
}

fn retried(status: u16, headers: &http::HeaderMap) -> bool {
    should_retry(StatusCode::from_u16(status).unwrap(), headers)
}

#[test]
fn the_status_says_whether_to_retry_unless_x_should_retry_does() {
    let none = headers(&[]);
    for status in [408, 409, 429, 500, 501, 502, 503, 504, 529, 599] {
        assert!(retried(status, &none), "{status}");
    }
    for status in [400, 401, 403, 404, 410, 413, 422, 499] {
        assert!(!retried(status, &none), "{status}");
    }
    for (said, status, expected) in [
        ("true", 400, true),
        ("false", 500, false),
        ("yes", 400, false),
        ("", 503, true),
    ] {
        let headers = headers(&[("x-should-retry", said)]);
        assert_eq!(retried(status, &headers), expected, "{said} {status}");
    }
}

#[test]
fn the_server_can_name_any_wait_longer_than_none() {
    let (secs, millis) = (Duration::from_secs, Duration::from_millis);
    let cases: &[(&str, &str, Option<Duration>)] = &[
        ("retry-after", "20", Some(secs(20))),
        ("retry-after", "3600", Some(secs(3600))),
        ("retry-after", " 2.5 ", Some(millis(2500))),
        ("retry-after", "+5", Some(secs(5))),
        ("retry-after", "0", None),
        ("retry-after", "-10", None),
        ("retry-after", "1e-10", None),
        ("retry-after", "99999999999999999999999999999999999", None),
        ("retry-after", "inf", None),
        ("retry-after", "NaN", None),
        ("retry-after", "5s", None),
        ("retry-after", "Zun, 29 Sep 2023 16:26:27 GMT", None),
        ("retry-after", "Sun Nov  6 08:49:37 1994", None),
        ("retry-after", "", None),
        ("retry-after-ms", "1500", Some(millis(1500))),
        ("retry-after-ms", "3600000", Some(secs(3600))),
        ("retry-after-ms", "0.0001", Some(Duration::from_nanos(100))),
        ("retry-after-ms", "0", None),
        ("retry-after-ms", "1e400", None),
        ("retry-after-ms", "soon", None),
    ];
    for (name, value, expected) in cases {
        let delay = server_delay(&headers(&[(name, value)]));
        assert_eq!(delay, *expected, "{name}: {value:?}");
    }
    // Milliseconds that are a number count, even if they name no wait.
    let both = |ms: &str, seconds: &str| {
        server_delay(&headers(&[
            ("retry-after-ms", ms),
            ("retry-after", seconds),
        ]))
    };
    assert_eq!(both("1500", "10"), Some(millis(1500)));
    for ms in ["0", "-5", "NaN", "inf"] {
        assert_eq!(both(ms, "3"), None, "{ms}");
    }
    for ms in ["soon", "", " "] {
        assert_eq!(both(ms, "3"), Some(secs(3)), "{ms}");
    }
}

#[test]
fn retry_after_http_dates_are_measured_from_now_and_only_the_future_counts() {
    use std::time::SystemTime;
    let at = |offset: i64| {
        let now = SystemTime::now();
        let when = if offset >= 0 {
            now + Duration::from_secs(offset.unsigned_abs())
        } else {
            now - Duration::from_secs(offset.unsigned_abs())
        };
        server_delay(&headers(&[("retry-after", &httpdate::fmt_http_date(when))]))
    };
    let in_20 = at(20).expect("a near-future date is obeyed");
    assert!(
        (Duration::from_secs(10)..=Duration::from_secs(20)).contains(&in_20),
        "{in_20:?}"
    );
    let in_an_hour = at(3600).expect("a distant date is obeyed too: no cap");
    assert!(
        (Duration::from_secs(3590)..=Duration::from_secs(3600)).contains(&in_an_hour),
        "{in_an_hour:?}"
    );
    assert_eq!(
        at(0),
        None,
        "a date that is not in the future is no hint: backoff"
    );
    assert_eq!(at(-10), None, "the past means backoff, not retry now");
    // All three HTTP-date forms are read (one far-future instant,
    // so the rows stay true for decades).
    let day = Duration::from_hours(24);
    for form in [
        "Thu, 01 Jan 2060 00:00:00 GMT",
        "Thursday, 01-Jan-60 00:00:00 GMT",
        "Thu Jan  1 00:00:00 2060",
    ] {
        let delay = server_delay(&headers(&[("retry-after", form)]));
        assert!(delay.is_some_and(|d| d > day), "{form}: {delay:?}");
    }
}

#[test]
fn backoff_keeps_to_the_delays_of_the_client() {
    let millis = Duration::from_millis;
    let client = Client::builder()
        .initial_retry_delay(millis(40))
        .max_retry_delay(millis(100))
        .build_offline();
    for (retries_taken, most) in [(0, 40), (1, 80), (2, 100), (9, 100)] {
        let wait = client.backoff(retries_taken);
        assert!(
            (millis(most * 3 / 4)..=millis(most)).contains(&wait),
            "{retries_taken}: {wait:?}"
        );
    }
}
