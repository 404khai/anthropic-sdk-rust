// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

#[test]
fn header_reads_the_first_value_case_insensitively_as_utf8() {
    let mut headers = ::http::HeaderMap::new();
    headers.append(
        "x-note",
        ::http::HeaderValue::from_bytes("café".as_bytes()).unwrap(),
    );
    headers.append("x-note", ::http::HeaderValue::from_static("second"));
    headers.append(
        "x-raw",
        ::http::HeaderValue::from_bytes(&[0xff, 0xfe]).unwrap(),
    );
    let error = made(
        Sent::default(),
        Some(::http::StatusCode::TOO_MANY_REQUESTS),
        None,
        headers,
        String::new(),
    );
    // Valid UTF-8 beyond ASCII is text (HeaderValue::to_str would refuse it).
    assert_eq!(error.header("X-Note"), Some("café"));
    // The re-exported name constants work as well as strings.
    assert_eq!(
        error.header(crate::header::HeaderName::from_static("x-note")),
        Some("café")
    );
    assert_eq!(error.header(crate::header::RETRY_AFTER), None);
    // Bytes that are not UTF-8 are not text; headers() still has them.
    assert_eq!(error.header("x-raw"), None);
    assert_eq!(
        error
            .headers()
            .get("x-raw")
            .map(::http::HeaderValue::as_bytes),
        Some(&[0xff_u8, 0xfe][..])
    );
    assert_eq!(error.headers().get_all("x-note").iter().count(), 2);
}

#[test]
fn the_status_decides_the_kind() {
    use ApiErrorKind::{BadRequest, Conflict, InternalServerError, Other, RateLimit};
    for (status, error_type, kind) in [
        (Some(400), "invalid_request_error", BadRequest),
        (Some(409), "invalid_request_error", Conflict),
        (Some(429), "overloaded_error", RateLimit),
        (Some(500), "rate_limit_error", InternalServerError),
        (Some(599), "api_error", Other),
        (None, "quantum_decoherence_error", Other),
    ] {
        let error = api(status, &[], &typed_body(error_type));
        assert_eq!(error.kind(), kind, "{status:?} {error_type}");
    }
}

#[test]
fn a_caller_can_make_an_api_error() {
    let made = ApiError::new(
        ::http::Method::POST,
        &::http::Uri::from_static("https://h.test/x?y"),
        ::http::StatusCode::TOO_MANY_REQUESTS,
        ::http::HeaderMap::new(),
        typed_body("rate_limit_error"),
    );
    assert_eq!(made.kind(), ApiErrorKind::RateLimit);
    assert_eq!(made.method(), ::http::Method::POST);
    assert_eq!((made.url(), made.path()), ("https://h.test/x?y", "/x"));
    let error = CallError::from(made);
    assert!(error.is_retryable());
    assert_eq!(error.status(), Some(::http::StatusCode::TOO_MANY_REQUESTS));
    assert!(matches!(error, CallError::Api(e) if e.message() == Some("it broke")));
    let timeout = CallError::attempt_timeout("", std::time::Duration::ZERO);
    assert_eq!(timeout.status(), None);
}

#[test]
fn one_check_covers_every_failure_of_the_server() {
    for status in [500, 501, 502, 503, 504, 529] {
        assert!(api(Some(status), &[], "").is_server_error(), "{status}");
    }
    assert!(!api(Some(429), &[], "").is_server_error());
    assert!(api(Some(418), &[], "").is_client_error());
    assert!(!api(Some(500), &[], "").is_client_error());
}

fn with_code(code: serde_json::Value) -> ApiError {
    let mut json = serde_json::json!({});
    json["error"]["message"] = "m".into();
    let mut at = &mut json;
    for name in ["error", "details", "error_code"] {
        at = &mut at[name];
    }
    *at = code;
    api(Some(400), &[], &json.to_string())
}

#[test]
fn the_code_is_read_leniently() {
    let newer = with_code("code_added_later".into());
    assert!(
        newer
            .error_code()
            .is_some_and(|code| code == "code_added_later")
    );
    assert_eq!(newer.message(), Some("m"));
    assert_eq!(with_code(7.into()).error_code(), None);
    let bare = api(Some(400), &[], "{}");
    assert_eq!(bare.error_code(), None);
}

#[test]
fn the_details_are_read_leniently() {
    let newer = with_code("code_added_later".into());
    let details = serde_json::to_string(&newer.details()).expect("JSON");
    assert!(details.contains("code_added_later"), "{details}");
    let bare = api(Some(400), &[], "{}");
    assert!(bare.details().is_none());
}

#[test]
fn details_with_a_known_code_have_their_variant() {
    let known = api(
        Some(400),
        &[],
        "{\"error\":{\"details\":{\"error_code\":\"image_dimensions_too_large\",\"max_side_length_pixels\":1,\"paths\":[]}}}",
    );
    assert!(
        known
            .error_code()
            .is_some_and(|code| code == "image_dimensions_too_large")
    );
    assert!(
        matches!(
            known.details(),
            Some(crate::types::shared::ErrorDetails::ImageDimensionsTooLarge(
                _
            ))
        ),
        "{:?}",
        known.details()
    );
}

#[test]
fn fields_are_extracted_from_partial_or_foreign_bodies_without_failing() {
    let only_type = api(
        Some(400),
        &[],
        r#"{"error":{"type":"invalid_request_error"}}"#,
    );
    assert!(
        only_type
            .error_type()
            .is_some_and(|t| t == "invalid_request_error")
    );
    assert_eq!(only_type.message(), None);

    let wrong_types = api(Some(400), &[], r#"{"error":{"type":7,"message":["no"]}}"#);
    assert_eq!(wrong_types.error_type(), None);
    assert_eq!(wrong_types.message(), None);
    assert_eq!(
        wrong_types.kind(),
        ApiErrorKind::BadRequest,
        "falls back to status"
    );

    let foreign = api(Some(502), &[], r#"{"detail":"bad gateway"}"#);
    assert_eq!(foreign.error_type(), None);
    assert_eq!(foreign.raw_body(), r#"{"detail":"bad gateway"}"#);

    let empty = api(Some(503), &[], "");
    assert_eq!(empty.raw_body(), "");
    assert_eq!(empty.status(), 503);
    assert_eq!(empty.request_id(), Some("req_unit"));
}

#[test]
fn display_omits_a_missing_status_body_or_request_id() {
    assert_eq!(
        api(Some(400), &[], &typed_body("invalid_request_error")).to_string(),
        "400 it broke (request_id: req_unit, type: invalid_request_error)"
    );
    assert_eq!(
        api(Some(500), &[], "").to_string(),
        "500 status code (no body) (request_id: req_unit)"
    );
    let in_stream = event(&typed_body("overloaded_error"));
    assert_eq!(in_stream.to_string(), "it broke (type: overloaded_error)");
    // A success status is not printed.
    let in_stream = api(None, &[], &typed_body("overloaded_error"));
    assert_eq!(
        in_stream.to_string(),
        "it broke (request_id: req_unit, type: overloaded_error)"
    );
    let no_id = made(
        Sent::default(),
        Some(::http::StatusCode::NOT_FOUND),
        None,
        ::http::HeaderMap::new(),
        String::new(),
    );
    assert_eq!(no_id.to_string(), "404 status code (no body)");
}

#[test]
fn a_body_behind_a_byte_order_mark_is_parsed() {
    let body = format!("\u{feff}{}", typed_body("overloaded_error"));
    let error = api(Some(529), &[], &body);
    assert!(error.error_type().is_some());
    assert_eq!(error.raw_body(), body);
}

#[test]
fn a_body_without_the_fields_of_an_error_is_not_typed() {
    let error = api(Some(400), &[], r#"{"fault": {}}"#);
    assert!(error.body().is_none());
    assert_eq!(error.raw_body(), r#"{"fault": {}}"#);
}
