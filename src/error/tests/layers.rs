// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use std::time::Duration;

use super::*;

fn timeout() -> CallError {
    CallError::read_timeout("h.test", Duration::from_secs(1))
}

#[test]
fn a_stream_error_keeps_its_variant_on_the_way_up() {
    let error = timeout().in_stream();
    assert!(matches!(error, StreamError::Timeout(_)) && error.is_retryable());
    let error = error.into_call();
    assert!(matches!(error, CallError::Timeout(_)) && error.is_retryable());
    assert!(matches!(Error::from(error), Error::Timeout(_)));
    let error = StreamError::from(event(""));
    assert!(matches!(Error::from(error), Error::Event(_)));
    let error = CallError::other(StreamError::from(event("")));
    assert!(matches!(error, CallError::Other(_)) && error.is::<ErrorEvent>());
    assert!(matches!(error.in_stream(), StreamError::Event(_)));
    let error = CallError::other(event("")).in_body();
    assert!(matches!(Error::from(error), Error::Event(_)));
    let error = CallError::Api(api(Some(400), &[], "")).in_stream();
    assert!(matches!(error, StreamError::Other(_)) && error.is::<ApiError>());
    assert!(matches!(Error::from(error), Error::Api(_)));
}

#[test]
fn the_enums_give_the_same_answers() {
    macro_rules! answers {
        ($error:expr) => {{
            let e = $error;
            let checks = [
                e.is_timeout(),
                e.is_connect(),
                e.is_retryable(),
                e.is::<ApiError>(),
            ];
            (checks, e.request_id().map(str::to_owned))
        }};
    }
    let errors: [fn() -> CallError; 8] = [
        timeout,
        || TransportError::connect("refused").into(),
        || TransportError::connect_timeout("slow").into(),
        || CallError::truncated_event("h.test"),
        || api(Some(429), &[], "").into(),
        || api(Some(400), &[], "").into(),
        || RequestError::invalid_use("no").into(),
        || {
            let json = serde_json::from_str::<u8>("x").unwrap_err();
            decode(ParseJsonError::new("it", json, "x", Some("req_1"))).into()
        },
    ];
    for error in errors {
        assert_eq!(answers!(error().in_stream()), answers!(error()));
        assert_eq!(answers!(Error::from(error())), answers!(error()));
    }
}

#[test]
fn a_refusal_in_a_stream_is_other_and_can_be_found() {
    let error = CallError::from(RequestError::invalid_use("no")).in_stream();
    assert!(matches!(error, StreamError::Other(_)));
    assert!(error.is::<RequestError>() && !error.is_retryable());
    assert_eq!(error.to_string(), "no");
    let late = RequestError::no_token_within(Duration::from_secs(1));
    assert!(CallError::from(late).in_stream().is_retryable());
}

#[test]
fn what_a_body_has_no_variant_for_comes_back_on_the_way_up() {
    let error = timeout().in_body();
    assert!(matches!(error, BodyError::Timeout(_)));
    assert!(matches!(StreamError::from(error), StreamError::Timeout(_)));
    let error = CallError::from(api(None, &[], "")).in_body();
    assert!(matches!(error, BodyError::Other(_)));
    assert!(matches!(CallError::from(error), CallError::Api(_)));
}

#[test]
fn a_hidden_error_names_no_hidden_variant() {
    let mut error = CallError::Api(api(Some(418), &[], "secret"));
    error.hide_text();
    assert_eq!(
        error.to_string(),
        "418 error, body of a token response not shown"
    );
    let mut error = CallError::other(event("secret"));
    error.hide_text();
    assert!(!format!("{error} {error:#?}").contains("secret"));
}

#[test]
fn a_late_token_inside_other_is_still_a_timeout() {
    let late = || CallError::from(RequestError::no_token_within(Duration::from_secs(1)));
    assert!(late().in_stream().is_timeout() && late().in_body().is_timeout());
    let back = late().in_stream().into_call();
    assert!(matches!(back, CallError::Request(_)));
}

#[test]
fn an_error_inside_other_keeps_its_facts() {
    let refused = CallError::from(api(Some(429), &[], "")).in_body();
    assert_eq!(refused.request_id(), Some("req_unit"));
    let wrapped = io::Error::other(timeout().in_stream());
    assert!(matches!(CallError::from(wrapped), CallError::Timeout(_)));
}

#[test]
fn each_enum_survives_a_box_and_an_io_error() {
    let boxed: [crate::BoxError; 4] = [
        timeout().in_body().into(),
        timeout().into(),
        timeout().in_stream().into(),
        Error::from(timeout()).into(),
    ];
    for error in boxed {
        assert!(matches!(CallError::other(error), CallError::Timeout(_)));
    }
    let wrapped = io::Error::from(timeout().in_body());
    assert_eq!(wrapped.kind(), io::ErrorKind::TimedOut);
    assert!(matches!(Error::from(wrapped), Error::Timeout(_)));
    let plain = || io::Error::other("disk full");
    assert!(matches!(CallError::from(plain()), CallError::Other(_)));
    assert!(Error::from(plain()).is::<io::Error>());
}

#[test]
fn the_errors_of_other_functions_have_a_variant_of_their_own() {
    let word = || ParseEnumError::new("x", &["a"]);
    assert!(matches!(Error::from(word()), Error::ParseEnum(_)));
    assert!(matches!(Error::other(word()), Error::ParseEnum(_)));
    assert_eq!(Error::from(word()).to_string(), word().to_string());
    assert!(Error::from(word()).is::<ParseEnumError>());
    let time = "noon".parse::<crate::Timestamp>().unwrap_err();
    assert!(matches!(Error::from(time), Error::ParseTimestamp(_)));
    let text = || crate::unvalidated::JsonSlice::new("{}".to_owned(), None);
    let json = || ParseJsonError::invalid("a::B", vec![InvalidField::missing()], text());
    assert!(matches!(Error::from(json()), Error::ParseJson(_)));
    assert!(matches!(Error::other(json()), Error::ParseJson(_)));
    assert_eq!(Error::from(json()).to_string(), "not a valid B: missing");
    assert!(Error::from(json()).is::<ParseJsonError>());
    assert!(matches!(CallError::other(json()), CallError::Other(_)));
    assert!(CallError::from(decode(json())).is::<ParseJsonError>());
    let body = || BodyJsonError::from(json());
    assert!(matches!(Error::from(body()), Error::ParseJson(_)));
    assert!(matches!(Error::other(body()), Error::ParseJson(_)));
    let call = CallError::from(body());
    assert!(matches!(call, CallError::Other(_)) && call.is::<ParseJsonError>());
    let sent = CallError::from(TransportError::other(body()));
    assert!(matches!(sent, CallError::Other(_)) && !sent.is_retryable());
    let cut = || BodyJsonError::from(timeout().in_body());
    assert!(matches!(CallError::from(cut()), CallError::Timeout(_)));
    assert!(matches!(CallError::other(cut()), CallError::Timeout(_)));
    assert!(matches!(CallError::other(word()), CallError::Other(_)));
}
