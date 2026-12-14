// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::time::Duration;

use super::headers::header_str;
use crate::client::Client;

/// Parses `x-should-retry`.
pub(super) fn retry_directive(headers: &http::HeaderMap) -> Option<bool> {
    match header_str(headers, "x-should-retry") {
        Some("true") => Some(true),
        Some("false") => Some(false),
        _ => None,
    }
}

pub(crate) fn should_retry(status: http::StatusCode, headers: &http::HeaderMap) -> bool {
    retry_directive(headers)
        .unwrap_or(matches!(status.as_u16(), 408 | 409 | 429) || status.as_u16() >= 500)
}

/// Returns the delay that the server asks for, uncapped: `retry-after-ms` if it is a number,
/// otherwise `retry-after` as seconds or a date. Returns `None` unless the delay is positive.
pub(crate) fn server_delay(headers: &http::HeaderMap) -> Option<Duration> {
    fn positive(secs: f64) -> Option<Duration> {
        Duration::try_from_secs_f64(secs)
            .ok()
            .filter(|delay| !delay.is_zero())
    }
    let value = |name: &str| header_str(headers, name).map(str::trim_ascii);
    if let Some(ms) = value("retry-after-ms").and_then(|ms| ms.parse::<f64>().ok()) {
        return positive(ms / 1000.0);
    }
    let value = value("retry-after")?;
    if let Ok(secs) = value.parse::<f64>() {
        return positive(secs);
    }
    let when = httpdate::parse_http_date(value).ok()?;
    when.duration_since(crate::time::now())
        .ok()
        .filter(|delay| !delay.is_zero())
}

/// Returns the delay for exponential backoff from `first` up to `cap`, with up to 25% subtracted
/// as jitter.
pub(crate) fn backoff(retries_taken: u32, first: Duration, cap: Duration) -> Duration {
    let doubled = first.saturating_mul(2_u32.saturating_pow(retries_taken));
    doubled
        .min(cap)
        .mul_f64(1.0 - 0.25 * crate::random::fraction())
}

impl Client {
    /// Returns the delay before a retry when the server does not specify a delay.
    pub(super) fn backoff(&self, retries_taken: u32) -> Duration {
        let config = &self.inner.config;
        backoff(
            retries_taken,
            config
                .initial_retry_delay
                .unwrap_or(Client::DEFAULT_INITIAL_RETRY_DELAY),
            config
                .max_retry_delay
                .unwrap_or(Client::DEFAULT_MAX_RETRY_DELAY),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backoff_doubles_up_to_the_cap_and_loses_at_most_a_quarter() {
        let (first, cap) = (Duration::from_millis(500), Duration::from_secs(8));
        for (retries_taken, seconds) in [
            (0, 0.5),
            (1, 1.0),
            (3, 4.0),
            (4, 8.0),
            (5, 8.0),
            (31, 8.0),
            (u32::MAX, 8.0),
        ] {
            for _ in 0..32 {
                let wait = backoff(retries_taken, first, cap).as_secs_f64();
                assert!(
                    (seconds * 0.75..=seconds).contains(&wait),
                    "{retries_taken}: {wait}"
                );
            }
        }
    }

    #[test]
    fn backoff_varies() {
        let second = Duration::from_secs(1);
        let first = backoff(0, second, second);
        assert!((0..32).any(|_| backoff(0, second, second) != first));
    }
}
