// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The log events that the request loop in `dispatch` emits.

use std::{
    fmt::{self, Debug, Display},
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

use serde_json::Value;

use crate::{
    CallError,
    dispatch::{escape_controls_within, header_str, headers_redacted, redacted_url, request_id},
    error::Part,
    time::Instant,
    wire::secrets_of,
};

const TARGET: &str = concat!(env!("CARGO_CRATE_NAME"), "::http");
const BODY_TARGET: &str = concat!(env!("CARGO_CRATE_NAME"), "::http::body");

/// For bodies of this size or more, only the size is logged.
const MAX_BODY: usize = 1024 * 1024;

/// Request headers whose values are logged.
const SAFE_HEADERS: &[&str] = &[
    "accept",
    "content-length",
    "content-type",
    "traceparent",
    "user-agent",
    "anthropic-beta",
    "anthropic-version",
];

/// The log of one call. Its events repeat the same fields instead of sharing a tracing span,
/// because tracing-opentelemetry would export that span as an extra level below the call's span.
#[derive(Clone)]
pub(crate) struct CallLog {
    number: usize,
    operation: Option<&'static str>,
    conversation_id: Option<Arc<str>>,
    /// `false` for a token request.
    bodies: bool,
}

#[derive(Clone, Copy)]
pub(crate) struct Retry {
    pub(crate) wait: Duration,
    pub(crate) taken: u32,
    pub(crate) allowed: u32,
}

macro_rules! log {
    ($level:ident, $log:expr, [$($head:tt)+], $($field:tt)+) => {
        tracing::$level!(
            $($head)+,
            call = $log.number,
            operation = $log.operation,
            conversation_id = $log.conversation_id.as_deref(),
            $($field)+
        )
    };
}

impl CallLog {
    pub(crate) fn new(
        operation: Option<&'static str>,
        conversation_id: Option<&str>,
        bodies: bool,
    ) -> Self {
        static CALLS: AtomicUsize = AtomicUsize::new(1);
        Self {
            number: CALLS.fetch_add(1, Ordering::Relaxed),
            operation,
            conversation_id: conversation_id.map(Into::into),
            bodies,
        }
    }

    pub(crate) fn is_token_request(&self) -> bool {
        !self.bodies
    }

    pub(crate) fn sending(&self, method: &http::Method, url: &url::Url, headers: &http::HeaderMap) {
        log!(
            debug, self, [target: TARGET],
            %method,
            url = redacted_url(url.as_str()),
            headers = ?RequestHeaders(headers),
            "sending request"
        );
    }

    pub(crate) fn leaving_origin(&self, url: &url::Url) {
        log!(
            debug, self, [target: TARGET],
            url = redacted_url(url.as_str()),
            "the request URL and the base URL have different origins, so the client's credentials are omitted"
        );
    }

    pub(crate) fn answered(&self, head: &http::response::Parts, since: Instant) {
        log!(
            debug, self, [target: TARGET],
            status = head.status.as_u16(),
            request_id = request_id(&head.headers),
            elapsed_ms = millis(since.elapsed()),
            headers = ?ResponseHeaders(&head.headers),
            "received response"
        );
    }

    pub(crate) fn retrying_response(&self, head: &http::response::Parts, retry: Retry) {
        log!(
            info, self, [target: TARGET],
            status = head.status.as_u16(),
            request_id = request_id(&head.headers),
            should_retry = header_str(&head.headers, "x-should-retry"),
            attempt = retry.taken + 1,
            retries_left = retry.allowed - retry.taken,
            wait_ms = millis(retry.wait),
            "retrying request"
        );
    }

    pub(crate) fn retrying_failure(&self, error: &CallError, retry: Retry) {
        log!(
            info, self, [target: TARGET],
            error = %Reason(error.part()),
            request_id = error.request_id(),
            attempt = retry.taken + 1,
            retries_left = retry.allowed - retry.taken,
            wait_ms = millis(retry.wait),
            "retrying request"
        );
    }

    /// Logged once per process, because this failure can recur each time a token is revoked.
    pub(crate) fn stream_refused(&self) {
        static WARNED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        if !WARNED.swap(true, Ordering::Relaxed) {
            log!(
                warn, self, [target: TARGET],
                "the API rejected the access token, and the request's streamed body cannot be sent again; this call fails, and the next one uses a new token"
            );
        }
    }

    pub(crate) fn failed(&self, error: &CallError) {
        log!(
            debug, self, [target: TARGET],
            error = %Reason(error.part()),
            status = error.status().filter(|status| !status.is_success()).map(|status| status.as_u16()),
            request_id = error.request_id(),
            retryable = error.is_retryable(),
            "request failed"
        );
    }

    /// For forms and files, only the size is logged.
    pub(crate) fn request_body(&self, bytes: &[u8]) {
        self.body("request body", Masked { bytes, text: false });
    }

    pub(crate) fn response_body(&self, bytes: &[u8]) {
        self.body("response body", Masked { bytes, text: true });
    }

    /// The event has no parent span, so that span exporters do not receive the body.
    fn body(&self, what: &str, body: Masked<'_>) {
        if self.bodies && !body.bytes.is_empty() {
            log!(
                trace, self, [target: BODY_TARGET, parent: None],
                bytes = body.bytes.len(),
                %body,
                "{what}"
            );
        }
    }
}

fn millis(duration: Duration) -> u64 {
    duration.as_millis().try_into().unwrap_or(u64::MAX)
}

/// Uses an allow-list, because callers can add any header.
struct RequestHeaders<'a>(&'a http::HeaderMap);

impl Debug for RequestHeaders<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let shown = self.0.iter().map(|(name, value)| {
            let name = name.as_str();
            let is_safe = SAFE_HEADERS.contains(&name) || name.starts_with("x-stainless-");
            let value = value.to_str().ok().filter(|_| is_safe);
            (name, value.unwrap_or("REDACTED"))
        });
        f.debug_map().entries(shown).finish()
    }
}

struct ResponseHeaders<'a>(&'a http::HeaderMap);

impl Debug for ResponseHeaders<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_map().entries(headers_redacted(self.0)).finish()
    }
}

/// Displays an error without text from the API or the application, because that text may quote a
/// body.
pub(crate) struct Reason<'a>(pub(crate) Part<'a>);

impl Display for Reason<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            Part::Timeout(error) => Display::fmt(error, f),
            Part::Connection(error) => Display::fmt(error, f),
            Part::Api(error) => write!(f, "the API returned an error: {:?}", error.kind()),
            Part::Event(error) => write!(f, "the API returned an error: {:?}", error.kind()),
            Part::Request(error) => write!(f, "request not sent: {}", error.variant()),
            Part::Credentials(_) => f.write_str("request not sent: Credentials"),
            Part::Decode(error) if error.is_too_large() => f.write_str("the response is too large"),
            Part::Decode(_) => f.write_str("could not deserialize the response"),
            Part::ParseJson(_) => f.write_str("could not parse JSON"),
            Part::Config(error) => write!(f, "invalid configuration: {}", error.variant()),
            Part::Other(_) | Part::Plain(_) => {
                f.write_str("a middleware or the HTTP client failed")
            }
        }
    }
}

#[derive(Clone, Copy)]
struct Masked<'a> {
    bytes: &'a [u8],
    /// Whether a plain-text body is shown.
    text: bool,
}

impl Display for Masked<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Error bodies are cut at 1 MiB, so a body of exactly that size can be a cut one.
        if self.bytes.len() >= MAX_BODY {
            return f.write_str("<too long>");
        }
        let bytes = self.bytes.strip_prefix("\u{feff}".as_bytes());
        let bytes = bytes.unwrap_or(self.bytes);
        if let Ok(mut json) = crate::wire::from_slice(bytes) {
            mask(&mut json);
            return f.write_str(&escape_controls_within(json.to_string(), MAX_BODY));
        }
        let is_broken_json = matches!(bytes.trim_ascii_start(), [b'{' | b'[', ..]);
        match std::str::from_utf8(bytes) {
            Ok(text) if self.text && !is_broken_json => Display::fmt(&text.escape_debug(), f),
            _ => f.write_str("<not JSON>"),
        }
    }
}

fn mask(value: &mut Value) {
    match value {
        Value::Array(items) => items.iter_mut().for_each(mask),
        Value::Object(fields) => {
            let is_secret = secrets_of(fields);
            for (name, field) in fields {
                if !field.is_null() && !field.is_boolean() && is_secret(name) {
                    *field = "REDACTED".into();
                } else {
                    mask(field);
                }
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::{MAX_BODY, Masked};

    fn shown(bytes: &[u8], text: bool) -> String {
        Masked { bytes, text }.to_string()
    }

    #[test]
    fn secret_fields_are_masked_at_any_depth() {
        let body =
            br#"{"auth":[{"client_secret":"b","notoken":"c"}],"headers":{"a":"b"},"tokens":"d"}"#;
        let masked = r#"{"auth":[{"client_secret":"REDACTED","notoken":"c"}],"headers":"REDACTED","tokens":"d"}"#;
        assert_eq!(shown(body, false), masked);
    }

    #[test]
    fn json_cannot_break_or_reorder_a_line_of_the_log() {
        let body = "[\"a\u{85}b\u{9b}c\u{2028}d\u{202e}\"]";
        let escaped = r#"["a\u{85}b\u{9b}c\u{2028}d\u{202e}"]"#;
        assert_eq!(shown(body.as_bytes(), false), escaped);
    }

    #[test]
    fn what_cannot_be_masked_is_shown_only_if_it_is_plain_text_of_a_response() {
        assert_eq!(shown(b"a\nb", true), "a\\nb");
        assert_eq!(shown(b"client_secret=a", false), "<not JSON>");
        assert_eq!(shown(br#" {"token":"a"#, true), "<not JSON>");
        assert_eq!(shown(&[0xff], true), "<not JSON>");
        assert_eq!(shown(&vec![b'a'; MAX_BODY], true), "<too long>");
    }
}
