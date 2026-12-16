// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::{error::Error as _, time::Duration};

use super::*;
use crate::{error::excerpt::EXCERPT_CHARS, unvalidated::Head};

#[test]
fn the_error_enum_prints_its_value_and_does_not_chain_it() {
    let error = CallError::Api(api(Some(429), &[], &typed_body("rate_limit_error")));
    assert_eq!(
        error.to_string(),
        "429 it broke (request_id: req_unit, type: rate_limit_error)"
    );
    assert!(
        error.source().is_none(),
        "the message is complete; nothing to chain"
    );

    let in_stream = CallError::Api(api(None, &[], ""));
    assert_eq!(
        in_stream.to_string(),
        "error event (no body) (request_id: req_unit)"
    );
}

#[test]
fn is_retryable_matches_the_retry_loop() {
    let retryable = |error: ApiError| CallError::Api(error).is_retryable();
    for (status, headers, expected) in [
        (400, &[][..], false),
        (409, &[], true),
        (429, &[], true),
        (429, &[("x-should-retry", "false")], false),
        (500, &[], true),
        (400, &[("x-should-retry", "true")], true),
    ] {
        assert_eq!(
            retryable(api(Some(status), headers, "")),
            expected,
            "{status} {headers:?}"
        );
    }
    // An error event in a stream has only its type, and its request.
    let event = |may_retry, error_type| {
        let sent = Sent {
            may_retry,
            ..Sent::default()
        };
        made(
            sent,
            None,
            None,
            ::http::HeaderMap::new(),
            typed_body(error_type),
        )
    };
    assert!(!retryable(event(false, "overloaded_error")));
    assert!(!retryable(event(true, "invalid_request_error")));
    // What the loop decided about this request counts.
    assert!(
        !CallError::Api(api(Some(500), &[], ""))
            .with_retryable(false)
            .is_retryable()
    );
}

/// What a transport reports, two levels deep (io::Error would forward
/// Display and source to its inner error).
#[derive(Debug)]
struct Outer(std::io::Error);

impl std::fmt::Display for Outer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("error sending request")
    }
}

impl std::error::Error for Outer {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

fn outer(cause: &str) -> Outer {
    Outer(std::io::Error::other(cause.to_owned()))
}

#[test]
fn a_custom_error_has_the_source_of_the_inner_error() {
    let error = CallError::other(outer("disk full"));
    assert_eq!(error.to_string(), "error sending request");
    assert!(
        error
            .source()
            .is_some_and(|source| source.to_string() == "disk full")
    );
    assert!(error.is::<Outer>() && !error.is::<std::io::Error>());
}

#[test]
fn a_timeout_inside_an_io_error_makes_a_custom_error_retryable() {
    let timeout = || std::io::Error::other(CallError::from(TransportError::timeout("too slow")));
    assert!(CallError::other(timeout()).is_retryable());
    assert!(CallError::other(Outer(timeout())).is_retryable());
    assert!(!CallError::other(outer("disk full")).is_retryable());
    let spent = CallError::other(timeout()).with_retryable(false);
    assert!(!CallError::other(Outer(std::io::Error::other(spent))).is_retryable());
    let CallError::Other(spent) = CallError::other(timeout()).with_retryable(false) else {
        panic!("a custom error");
    };
    assert!(!CallError::other(std::sync::Arc::new(spent)).is_retryable());
}

#[test]
fn a_timeout_behind_a_pointer_may_have_been_received() {
    let spent = CallError::from(TransportError::timeout("too slow")).with_retryable(false);
    let error = CallError::retryable(std::sync::Arc::new(spent));
    assert!(matches!(&error, CallError::Other(error) if error.retryable && !error.unsent));

    let timeout = CallError::from(TransportError::timeout("too slow"));
    let spent = CallError::other(std::io::Error::other(timeout)).with_retryable(false);
    let error = CallError::retryable(std::sync::Arc::new(spent));
    assert!(matches!(&error, CallError::Other(error) if error.retryable && !error.unsent));
}

#[test]
fn a_failed_connection_can_be_made_retryable_again() {
    let spent = CallError::truncated_event("api.example.test").with_retryable(false);
    let error = CallError::retryable(spent);
    assert!(
        matches!(&error, CallError::Connection(e) if e.is_incomplete_body())
            && error.is_retryable()
    );
}

#[test]
fn the_api_has_not_seen_a_request_that_waited_for_its_token() {
    let late = RequestError::no_token_within(std::time::Duration::from_secs(1));
    assert!(CallError::from(late).is_unsent());
    assert!(!CallError::from(RequestError::insecure_redirect("http://h.test/x")).is_unsent());
    let slow = CallError::from(TransportError::timeout(outer("slow")));
    let caused = RequestError::no_host_token("no token", std::sync::Arc::new(slow));
    assert!(CallError::retryable(caused).is_unsent());
    assert!(!CallError::retryable(RequestError::insecure_redirect("http://h.test/x")).is_unsent());
}

#[test]
fn connection_errors_say_what_failed_and_where() {
    let transport = |kind| TransportError::new(kind, outer("connection refused"));
    let host = "api.example.test";
    // (error, message, is_connect, is_timeout, is_incomplete_body)
    for (error, message, flags) in [
        (
            CallError::from_transport(host, transport(TransportErrorKind::Connect)),
            "connection to api.example.test failed: connection refused",
            (true, false, false),
        ),
        (
            CallError::from_transport(host, transport(TransportErrorKind::Io)),
            "connection to api.example.test failed: connection refused",
            (false, false, false),
        ),
        (
            CallError::from_transport(host, transport(TransportErrorKind::Timeout)),
            "request to api.example.test timed out",
            (false, true, false),
        ),
        (
            CallError::from_transport(host, transport(TransportErrorKind::ConnectTimeout)),
            "connection to api.example.test timed out",
            (true, true, false),
        ),
        (
            CallError::attempt_timeout(host, Duration::from_secs(600)),
            "request to api.example.test timed out after 600s",
            (false, true, false),
        ),
        (
            CallError::read_timeout(host, Duration::from_secs(60)),
            "request to api.example.test timed out: no data received for 60s (raise read_timeout on the client or the call to wait longer)",
            (false, true, false),
        ),
        (
            CallError::from_body(host, Box::new(outer("unexpected EOF"))),
            "connection to api.example.test failed: unexpected EOF (while reading the response)",
            (false, false, true),
        ),
        (
            CallError::from_body(host, Box::new(transport(TransportErrorKind::Timeout))),
            "request to api.example.test timed out",
            (false, true, false),
        ),
        (
            CallError::truncated_event(host),
            "connection to api.example.test failed: the stream ended in the middle of an event",
            (false, false, true),
        ),
        (
            CallError::from_body("", Box::new(outer("unexpected EOF"))).or_host(host),
            "connection to api.example.test failed: unexpected EOF",
            (false, false, true),
        ),
        // A host that is not known is left out, and a cause is escaped.
        (
            CallError::from_body("", Box::new(outer("line\nbreak"))),
            r"line\u{a}break",
            (false, false, true),
        ),
    ] {
        assert_eq!(error.to_string(), message);
        assert_eq!(
            (
                error.is_connect(),
                error.is_timeout(),
                matches!(&error, CallError::Connection(e) if e.is_incomplete_body())
            ),
            flags,
            "{message}"
        );
        assert!(error.is_retryable(), "{message}");
    }
    let error = CallError::from_transport(host, transport(TransportErrorKind::Connect));
    assert!(
        error
            .source()
            .is_some_and(|source| source.to_string() == "error sending request")
    );
    for error in [
        CallError::truncated_event(host),
        CallError::attempt_timeout(host, Duration::from_secs(1)),
    ] {
        assert!(error.source().is_none(), "{error}");
        let error = error
            .with_retryable(false)
            .with_request_id(Some("req_1".to_string()));
        assert_eq!(error.request_id(), Some("req_1"));
        assert!(!error.is_retryable(), "{error}");
        let host_of = match &error {
            CallError::Timeout(e) => e.host(),
            CallError::Connection(e) => e.host(),
            other => panic!("{other:?}"),
        };
        assert_eq!(host_of, Some(host));
    }
}

#[test]
fn a_cause_with_a_line_break_is_not_shown_twice() {
    let cause = std::io::Error::other("line one\nline two");
    let error = CallError::from_body("", Box::new(cause));
    assert_eq!(error.to_string(), r"line one\u{a}line two");
    assert!(error.source().is_none());

    let too_long = format!("line one\n{}", "x".repeat(300));
    let error = CallError::from_body("", Box::new(std::io::Error::other(too_long.clone())));
    assert_eq!(error.source().map(ToString::to_string), Some(too_long));

    let cause = serde::de::Error::custom("kept\nescaped\u{1b}");
    let error = decode(ParseJsonError::new("the response", cause, "", None));
    assert_eq!(
        error.to_string(),
        "could not parse the response: kept\nescaped\\u{1b}"
    );
    assert!(error.source().is_none());
}

#[test]
fn a_decode_error_is_bounded_and_keeps_everything() {
    // serde quotes a mismatched string whole; Display bounds it like the
    // other response-derived text and points at source() for the rest.
    let body = format!("\"{}\"", "q".repeat(3 * EXCERPT_CHARS));
    let source = serde_json::from_str::<u32>(&body).unwrap_err();
    let error = decode(ParseJsonError::new("the response", source, &body, None));
    let shown = error.to_string();
    assert!(
        shown.starts_with(r#"could not parse the response: invalid type: string "qqq"#),
        "{shown}"
    );
    assert!(shown.ends_with(" more chars in source()]"), "{shown}");
    assert!(
        shown.chars().count() < EXCERPT_CHARS + 100,
        "{}",
        shown.len()
    );
    assert!(
        error
            .source()
            .is_some_and(|s| s.to_string().chars().count() > 3 * EXCERPT_CHARS)
    );
    assert_eq!(error.raw_body(), body);

    let (head, ()) = ::http::Response::new(()).into_parts();
    let error = CallError::from(DecodeError::too_large(Head::of(&head)));
    assert_eq!(
        error.to_string(),
        "a server-sent event or a line of the response is larger than the limit (see ClientBuilder::max_event_bytes)"
    );
    assert!(error.source().is_none() && !error.is_retryable());
}

#[test]
fn refusals_name_what_is_wrong() {
    for (error, kind, mentions) in [
        (
            RequestError::missing_credentials(),
            "MissingCredentials",
            "no credential",
        ),
        (
            RequestError::streaming_required("use the streaming form"),
            "StreamingRequired",
            "the streaming form",
        ),
        (
            RequestError::invalid_header_value("x-bad"),
            "InvalidHeaderValue",
            "`x-bad`",
        ),
        (
            RequestError::invalid_path_param("thing_id", ".."),
            "InvalidPathParam",
            "`thing_id`",
        ),
        (
            RequestError::invalid_path_param("thing_id", ""),
            "InvalidPathParam",
            "empty path parameter `thing_id`",
        ),
        (
            InvalidHeader::not_utf8("x-bad").into(),
            "InvalidHeaderValue",
            "`x-bad`",
        ),
        (
            RequestError::invalid_url("ftp://h.test/x", "the scheme must be http or https"),
            "InvalidUrl",
            "invalid URL `ftp://h.test/x`: the scheme must be http or https",
        ),
        (
            RequestError::invalid_media_type("a.txt"),
            "InvalidMediaType",
            "\"a.txt\"",
        ),
        (
            RequestError::too_many_redirects(10, "http://h.test/x"),
            "TooManyRedirects",
            "to http://h.test/x",
        ),
        (
            RequestError::insecure_redirect("http://h.test/x"),
            "InsecureRedirect",
            "insecure http://h.test/x",
        ),
    ] {
        assert_eq!(error.variant(), kind);
        assert!(error.to_string().contains(mentions), "{error}");
        let error = CallError::from(error);
        assert!(
            error.source().is_none() && !error.is_retryable(),
            "{error:?}"
        );
    }
    let unwritable =
        serde_json::to_vec(&std::collections::BTreeMap::from([((1, 2), 3)])).unwrap_err();
    let error = RequestError::invalid_body(unwritable);
    assert!(
        error
            .to_string()
            .starts_with("could not serialize the request body: "),
        "{error}"
    );
    let unwritable =
        serde_json::to_vec(&std::collections::BTreeMap::from([((1, 2), 3)])).unwrap_err();
    let error = CallError::from(RequestError::invalid_body(unwritable));
    assert!(error.downcast_ref::<serde_json::Error>().is_some());
    assert!(error.downcast_ref::<std::io::Error>().is_none());

    for (error, kind, mentions) in [
        (
            ConfigError::conflicting_credentials(&["a", "b"]),
            "ConflictingCredentials",
            "(by ClientBuilder::a and ClientBuilder::b); set only one",
        ),
        (
            ConfigError::credentials("no token file".to_owned(), "gone"),
            "Credentials",
            "no token file",
        ),
        (
            InvalidHeader::value("x-bad").into(),
            "InvalidHeaderValue",
            "`x-bad`",
        ),
        (
            ConfigError::invalid_url("h.test", "no scheme"),
            "InvalidUrl",
            "`h.test`: no scheme",
        ),
    ] {
        assert_eq!(error.variant(), kind);
        assert!(error.to_string().contains(mentions), "{error}");
        // What ? makes of it.
        assert!(matches!(Error::from(error), Error::Config(_)));
    }
    #[cfg(feature = "reqwest")]
    {
        let error = ConfigError::transport(Box::new(outer("no certificates in the root store")));
        assert!(error.downcast_ref::<Outer>().is_some());
        assert_eq!(
            error.to_string(),
            "could not create the HTTP client: no certificates in the root store"
        );
        assert!(error.source().is_some());
    }
}

#[test]
fn retry_after_reads_the_hint_the_way_the_retry_loop_does() {
    type Headers<'a> = &'a [(&'a str, &'a str)];
    let cases: [(Headers<'_>, Option<Duration>); 4] = [
        (&[("Retry-After", "7")], Some(Duration::from_secs(7))),
        (
            &[("retry-after-ms", "1500"), ("retry-after", "9")],
            Some(Duration::from_millis(1500)),
        ),
        (&[("retry-after", "soon")], None),
        (&[], None),
    ];
    for (headers, expected) in cases {
        let hint = api(Some(429), headers, "").retry_after();
        assert_eq!(hint, expected, "{headers:?}");
    }
}

#[test]
fn an_io_error_round_trips_the_error_that_it_wraps() {
    let missing = CallError::from(std::io::Error::from(std::io::ErrorKind::NotFound));
    assert!(matches!(missing, CallError::Other(_)) && missing.is::<std::io::Error>());
    assert!(!missing.is::<std::fmt::Error>());
    let back = std::io::Error::from(missing.in_body());
    assert_eq!(back.kind(), std::io::ErrorKind::NotFound);

    let broken = CallError::from(TransportError::io("reset"));
    let unwrapped = CallError::from(std::io::Error::other(broken));
    assert!(matches!(unwrapped, CallError::Connection(_)) && !unwrapped.is_connect());
}

#[test]
fn a_connect_timeout_is_a_timeout_and_no_connection_error() {
    let refused = CallError::from(TransportError::connect("refused"));
    assert!(matches!(refused, CallError::Connection(_)) && refused.is_connect());
    let late = CallError::from(TransportError::connect_timeout("slow"));
    assert!(matches!(late, CallError::Timeout(_)) && late.is_connect() && late.is_timeout());
}

#[test]
fn other_converts_the_errors_that_have_a_variant() {
    let CallError::Timeout(timeout) = CallError::from(TransportError::timeout("slow")) else {
        panic!("not a timeout");
    };
    assert!(CallError::other(timeout).is_timeout());
    let request = CallError::other(RequestError::invalid_use("no"));
    assert!(matches!(request, CallError::Request(_)));
    let config = CallError::other(ConfigError::invalid_setting("no"));
    assert!(matches!(config, CallError::Other(_)) && config.is::<ConfigError>());
    let config = Error::other(ConfigError::invalid_setting("no"));
    assert!(matches!(config, Error::Config(_)));
    let source = serde::de::Error::custom("no");
    let part = ParseJsonError::new("a part", source, "", Some("req_1"));
    assert_eq!(Error::other(part.clone()).request_id(), Some("req_1"));
    assert_eq!(CallError::other(decode(part)).request_id(), Some("req_1"));
    let CallError::Other(custom) = CallError::retryable(outer("busy")) else {
        panic!("not a custom error");
    };
    let custom = CallError::other(custom);
    assert!(custom.is::<Outer>() && custom.is_retryable());
}

fn misuse(
    message: impl Into<String>,
    cause: impl std::error::Error + Send + Sync + 'static,
) -> RequestError {
    let detail = Detail::new(message.into()).caused_by(std::sync::Arc::new(cause));
    RequestError::InvalidUse { detail }
}

#[test]
fn downcast_ref_looks_into_a_wrapped_error_of_the_sdk() {
    let wrapped = CallError::retryable(RequestError::invalid_use("no"));
    assert!(wrapped.is::<RequestError>() && wrapped.is::<CallError>());

    let denied = || std::io::Error::from(std::io::ErrorKind::PermissionDenied);
    for inner in [
        CallError::from(denied()),
        TransportError::io(denied()).into(),
    ] {
        let error = misuse(inner.to_string(), inner);
        let error = CallError::from(error);
        assert!(error.source().is_none() && error.is::<std::io::Error>());
        assert_eq!(
            std::io::Error::from(error.in_body()).kind(),
            denied().kind()
        );
    }
}

#[test]
fn downcast_ref_looks_into_a_webhook_error() {
    let no_key = Error::from(WebhookKeyError::Missing);
    assert!(no_key.is::<WebhookError>() && no_key.is::<SignatureError>());
    assert_eq!(no_key.downcast_ref(), Some(&WebhookKeyError::Missing));

    let forged = Error::from(SignatureError::NoMatchingSignature);
    assert!(forged.is::<SignatureError>() && !forged.is::<WebhookKeyError>());

    let json = serde_json::from_str::<u8>("x").unwrap_err();
    let payload = WebhookError::Payload(ParseJsonError::new("it", json, "x", None));
    let payload = Error::from(payload);
    assert!(payload.is::<ParseJsonError>() && payload.is::<serde_json::Error>());
}

#[test]
fn an_io_error_takes_the_kind_of_the_root_cause() {
    let reset = std::io::Error::from(std::io::ErrorKind::ConnectionReset);
    let source = std::io::Error::other(Outer(reset));
    let error = CallError::from(TransportError::io(source));
    let kind = std::io::Error::from(error.in_body()).kind();
    assert_eq!(kind, std::io::ErrorKind::ConnectionReset);

    let cut = CallError::from_body("api.example.test", std::io::Error::other("cut").into());
    let kind = std::io::Error::from(cut.in_body()).kind();
    assert_eq!(kind, std::io::ErrorKind::UnexpectedEof);
}

#[test]
fn a_transient_refusal_can_be_made_final() {
    let refusal = RequestError::no_token_within(std::time::Duration::from_secs(1));
    let error = CallError::from(refusal);
    assert!(error.is_retryable() && !error.with_retryable(false).is_retryable());
}

#[test]
fn an_error_of_the_credentials_counts_outside_its_variant_too() {
    let late = RequestError::no_token_within(std::time::Duration::from_secs(1));
    let RequestError::Credentials(late) = late else {
        panic!("{late:?}");
    };
    let part = Part::of(&late).expect("an error of the SDK");
    assert!(part.is_timeout() && part.is_retryable());
    let logged = crate::telemetry::log::Reason(part).to_string();
    assert_eq!(logged, "request not sent: Credentials");
    let error = CallError::other(late);
    assert!(matches!(error, CallError::Request(_)) && error.is_timeout());
    assert!(error.is::<RequestError>() && error.is::<CredentialsError>());
}

#[test]
fn debug_shows_the_kind_and_the_message() {
    let error = CallError::from(RequestError::invalid_use("no"));
    assert_eq!(
        format!("{error:?}"),
        r#"Request(InvalidUse { message: "no", .. })"#
    );
    assert_eq!(
        format!("{:?}", api(Some(503), &[], "")),
        r#"ApiError { message: "503 status code (no body) (request_id: req_unit)", method: GET, url: "", .. }"#
    );
}

#[test]
fn no_error_of_a_chain_repeats_the_one_above() {
    let json = || serde_json::from_str::<u32>("x").unwrap_err();
    let errors: Vec<Error> = vec![
        RequestError::invalid_body(json()).into(),
        decode(ParseJsonError::new("the response", json(), "x", None)).into(),
        TransportError::connect("refused").into(),
        TransportError::connect(outer("refused")).into(),
        TransportError::timeout("timed out").into(),
        CallError::from_body("", "not all of it arrived".into()).into(),
        Error::other(outer("disk full")),
        ConfigError::credentials("no file".to_owned(), "no file").into(),
        RequestError::no_token(std::sync::Arc::new(outer("no file"))).into(),
        RequestError::no_host_token("no token", std::sync::Arc::new(outer("no file"))).into(),
        WebhookError::Payload(ParseJsonError::new("it", json(), "x", None)).into(),
    ];
    for error in &errors {
        let texts: Vec<_> = chain(error).map(ToString::to_string).collect();
        for pair in texts.windows(2) {
            assert!(!pair[0].contains(&pair[1]), "{texts:?}");
        }
    }
    assert!(errors[0].is::<serde_json::Error>() && errors[1].is::<serde_json::Error>());
}

#[test]
fn the_lines_of_a_host_token_failure_are_joined() {
    let cause = std::io::Error::other("tried:\n  one: no\n\n  two: no\n");
    let cause = misuse("failed\n", cause);
    let error = RequestError::no_host_token("no token", std::sync::Arc::new(cause));
    assert_eq!(
        error.to_string(),
        "no token: failed: tried: one: no; two: no"
    );
    assert!(std::error::Error::source(&error).is_none());
}

#[test]
fn debug_shows_the_causes_of_a_token_failure_as_text() {
    #[derive(Debug, thiserror::Error)]
    #[error("refused")]
    struct Refused(&'static str);
    let last = misuse("e", Refused("hunter2"));
    let causes = ["d", "c", "b", "first"].into_iter();
    let cause = causes.fold(last, |cause, text| misuse(text, cause));
    let error = RequestError::no_host_token("no token", std::sync::Arc::new(cause));
    let RequestError::Credentials(inner) = &error else {
        panic!("{error:?}")
    };
    let config = ConfigError::credentials("no token".into(), misuse("first", Refused("hunter2")));
    for text in [
        format!("{error:?}"),
        format!("{inner:?}"),
        format!("{config:?}"),
    ] {
        assert!(text.contains(r#"causes: ["first""#), "{text}");
        assert!(!text.contains("hunter2"), "{text}");
    }
}

#[test]
fn downcast_ref_prefers_the_outermost_error() {
    let inner = RequestError::invalid_use("inner");
    let error = CallError::from(misuse("outer", inner));
    let found = error.downcast_ref::<RequestError>().unwrap();
    assert_eq!(found.to_string(), "outer");

    let inner = CallError::other("inner");
    let error = CallError::retryable(misuse("outer", inner));
    let found = error.downcast_ref::<CallError>();
    assert!(matches!(found, Some(CallError::Request(_))));
}

#[test]
fn a_refused_header_name_is_named_and_keeps_its_cause() {
    let cause = ::http::HeaderName::from_bytes(b"x bad").unwrap_err();
    let error = RequestError::from(InvalidHeader::name(Some("x bad"), cause.into()));
    assert!(error.to_string().contains("`x bad`"), "{error}");
    assert!(CallError::from(error).is::<::http::Error>());
}
