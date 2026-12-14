// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;
use crate::error::excerpt::EXCERPT_CHARS;

/// What `Display` prints for each shape of body.
#[test]
fn display_shows_status_message_code_request_id_and_path() {
    type Headers<'a> = &'a [(&'a str, &'a str)];
    let examples: &[(&str, Headers<'_>, &str, &str)] = &[
        (
            "message",
            &[("request-id", "example_request_id_in_header")],
            "{\"error\":{\"message\":\"Something went wrong.\",\"details\":{\"error_code\":\"example_error_code_in_body\"}},\"request_id\":\"example_request_id_in_body\"}",
            "400 Something went wrong. (error_code: example_error_code_in_body, request_id: example_request_id_in_header, path: /x)",
        ),
        (
            "message alone",
            &[],
            "{\"error\":{\"message\":\"Something went wrong.\"}}",
            "400 Something went wrong. (path: /x)",
        ),
        (
            "message with values only in the body",
            &[],
            "{\"error\":{\"message\":\"Something went wrong.\",\"details\":{\"error_code\":\"example_error_code_in_body\"}},\"request_id\":\"example_request_id_in_body\"}",
            "400 Something went wrong. (error_code: example_error_code_in_body, request_id: example_request_id_in_body, path: /x)",
        ),
        (
            "message with values only in headers",
            &[("request-id", "example_request_id_in_header")],
            "{\"error\":{\"message\":\"Something went wrong.\"}}",
            "400 Something went wrong. (request_id: example_request_id_in_header, path: /x)",
        ),
        (
            "message with values that are numbers",
            &[],
            "{\"error\":{\"message\":\"Something went wrong.\",\"details\":{\"error_code\":5}},\"request_id\":5}",
            "400 Something went wrong. (path: /x)",
        ),
        (
            "message with empty values",
            &[],
            "{\"error\":{\"message\":\"Something went wrong.\",\"details\":{\"error_code\":\"\"}},\"request_id\":\"\"}",
            "400 Something went wrong. (path: /x)",
        ),
        (
            "message that is a number",
            &[("request-id", "example_request_id_in_header")],
            "{\"error\":{\"message\":5,\"details\":{\"error_code\":\"example_error_code_in_body\"}},\"request_id\":\"example_request_id_in_body\"}",
            "400 {\"error\":{\"message\":5,\"details\":{\"error_code\":\"example_error_code_in_body\"}},\"request_id\":\"example_request_id_in_body\"} (error_code: example_error_code_in_body, request_id: example_request_id_in_header, path: /x)",
        ),
        (
            "empty message",
            &[("request-id", "example_request_id_in_header")],
            "{\"error\":{\"message\":\"\",\"details\":{\"error_code\":\"example_error_code_in_body\"}},\"request_id\":\"example_request_id_in_body\"}",
            "400 {\"error\":{\"message\":\"\",\"details\":{\"error_code\":\"example_error_code_in_body\"}},\"request_id\":\"example_request_id_in_body\"} (error_code: example_error_code_in_body, request_id: example_request_id_in_header, path: /x)",
        ),
        (
            "array of errors",
            &[("request-id", "example_request_id_in_header")],
            "[{\"error\":{\"message\":\"Something went wrong.\"}}]",
            "400 [{\"error\":{\"message\":\"Something went wrong.\"}}] (request_id: example_request_id_in_header, path: /x)",
        ),
        (
            "top-level message",
            &[("request-id", "example_request_id_in_header")],
            "{\"message\":\"Something went wrong.\"}",
            "400 {\"message\":\"Something went wrong.\"} (request_id: example_request_id_in_header, path: /x)",
        ),
        (
            "capitalized Message",
            &[("request-id", "example_request_id_in_header")],
            "{\"Message\":\"Something went wrong.\"}",
            "400 {\"Message\":\"Something went wrong.\"} (request_id: example_request_id_in_header, path: /x)",
        ),
        (
            "plain text",
            &[("request-id", "example_request_id_in_header")],
            "Something went wrong.",
            "400 Something went wrong. (request_id: example_request_id_in_header, path: /x)",
        ),
        (
            "JSON null",
            &[("request-id", "example_request_id_in_header")],
            "null",
            "400 null (request_id: example_request_id_in_header, path: /x)",
        ),
        (
            "empty body",
            &[("request-id", "example_request_id_in_header")],
            "",
            "400 status code (no body) (request_id: example_request_id_in_header, path: /x)",
        ),
    ];
    for (name, headers, body, printed) in examples {
        let headers: ::http::HeaderMap = headers
            .iter()
            .map(|(name, value)| {
                (
                    ::http::HeaderName::from_static(name),
                    ::http::HeaderValue::from_static(value),
                )
            })
            .collect();
        let error = made(
            Sent {
                target: Some(crate::dispatch::Target::get(
                    "h.test",
                    "https://user:pass@h.test/x?token=hunter2#part",
                )),
                ..Sent::default()
            },
            Some(::http::StatusCode::BAD_REQUEST),
            crate::dispatch::request_id(&headers).map(str::to_owned),
            headers,
            (*body).to_string(),
        );
        assert_eq!(error.to_string(), *printed, "{name}");
    }
}

#[test]
fn the_target_of_a_refused_redirect_is_cut() {
    let target = format!("http://h.test/{}", "x".repeat(5_000));
    for error in [
        RequestError::too_many_redirects(0, &target),
        RequestError::too_many_redirects(10, &target),
        RequestError::insecure_redirect(&target),
    ] {
        let text = error.to_string();
        assert!(
            text.contains("http://h.test/xxx") && text.contains('…') && text.len() < 400,
            "{text}"
        );
    }
}

#[test]
fn debug_masks_sensitive_response_headers() {
    let err = api(
        Some(400),
        &[
            ("set-cookie", "session=s3cret"),
            ("x-api-key", "sk-echoed"),
            ("content-type", "text/plain"),
        ],
        "",
    );
    let shown = format!("{err:#?}");
    assert!(
        !shown.contains("s3cret") && !shown.contains("sk-echoed"),
        "{shown}"
    );
    assert!(
        shown.contains("set-cookie") && shown.contains("REDACTED"),
        "{shown}"
    );
    assert!(shown.contains("text/plain"), "{shown}");
    let mut headers = ::http::HeaderMap::new();
    let mut flagged = ::http::HeaderValue::from_static("tok3n");
    flagged.set_sensitive(true);
    headers.insert("x-trace", flagged);
    headers.insert(
        "x-note",
        ::http::HeaderValue::from_bytes(b"caf\xc3\xa9").unwrap(),
    );
    let shown = format!("{:?}", crate::dispatch::headers_redacted(&headers));
    assert!(
        !shown.contains("tok3n") && shown.contains("<non-ascii>"),
        "{shown}"
    );
}

#[test]
fn a_body_that_is_not_the_json_error_envelope_is_echoed_by_display() {
    let plain = api(Some(413), &[], "length limit exceeded");
    assert_eq!(plain.message(), None);
    assert_eq!(
        plain.to_string(),
        "413 length limit exceeded (request_id: req_unit)"
    );
    let blank_message: &str = &body_with_message("e", " ");
    assert_eq!(api(Some(400), &[], blank_message).message(), Some(" "));
    for (body, shown) in [
        ("  too large\n", "too large"),
        (" \n\t ", "status code (no body)"),
        ("<html>bad gateway</html>", "<html>bad gateway</html>"),
        (r#"{"detail":"gone"}"#, r#"{"detail":"gone"}"#),
        (
            r#"{"type":"error","error":{"type":"e"}}"#,
            r#"{"type":"error","error":{"type":"e"}}"#,
        ),
        (blank_message, blank_message),
        // Line breaks and tabs stay.
        (
            "<p>bad\tgateway</p>\r\nnginx\n",
            "<p>bad\tgateway</p>\r\nnginx",
        ),
        // What else controls a terminal or the direction of text is spelled out.
        (
            "over\rwrite \u{1b}[2Jesc nul\u{0} del\u{7f} csi\u{9b} ls\u{2028}ps\u{2029} rlo\u{202e}fsi\u{2068}pdi\u{2069}!",
            r"over\u{d}write \u{1b}[2Jesc nul\u{0} del\u{7f} csi\u{9b} ls\u{2028}ps\u{2029} rlo\u{202e}fsi\u{2068}pdi\u{2069}!",
        ),
    ] {
        assert_eq!(printed(502, body), format!("502 {shown}"));
    }
}

#[test]
fn a_long_body_is_cut_and_says_how_much_is_left() {
    let ends = |body: String, end: &str| {
        let shown = printed(502, &body);
        assert!(shown.ends_with(end), "{shown}");
        shown
    };
    // Characters are counted, and what was trimmed is among the rest.
    let shown = ends(
        "é".repeat(EXCERPT_CHARS + 5),
        "é… [5 more chars in raw_body()]",
    );
    assert_eq!(shown.matches('é').count(), EXCERPT_CHARS);
    let padded = format!("  {}\n", "b".repeat(EXCERPT_CHARS + 1));
    ends(padded, "b… [4 more chars in raw_body()]");
    ends(
        "c".repeat(EXCERPT_CHARS + 1),
        "c… [1 more char in raw_body()]",
    );
    // Half of a line break is no line break.
    let straddle = format!("{}\r\nx", "a".repeat(EXCERPT_CHARS - 1));
    ends(straddle, r"a\u{d}… [2 more chars in raw_body()]");
}

#[test]
fn the_envelope_fields_and_the_request_id_are_escaped_and_cut_like_a_body_excerpt() {
    let with_id = |id: &str, body: &str| {
        made(
            Sent::default(),
            Some(::http::StatusCode::BAD_GATEWAY),
            Some(id.to_owned()),
            ::http::HeaderMap::new(),
            body.to_owned(),
        )
    };
    let err = with_id(
        "req_\u{9b}1\u{202e}",
        &body_with_message(
            "up\u{1b}[2K",
            "line\ttwo\r\nesc \u{1b}]0;x\u{7} iso \u{2066}i\u{2069}.",
        ),
    );
    assert_eq!(
        err.to_string(),
        "502 line\ttwo\r\nesc \\u{1b}]0;x\\u{7} iso \\u{2066}i\\u{2069}. (request_id: req_\\u{9b}1\\u{202e})"
    );
    // The accessors give each as it came.
    assert!(err.error_type().is_some_and(|t| t == "up\u{1b}[2K"));
    assert_eq!(err.request_id(), Some("req_\u{9b}1\u{202e}"));
    assert!(
        err.message()
            .is_some_and(|m| m.starts_with("line\ttwo\r\nesc \u{1b}]0;x\u{7} "))
    );
    // A message is not trimmed.
    let long_message = body_with_message("e", format!(" {} ", "m".repeat(EXCERPT_CHARS)));
    assert!(printed(502, &long_message).ends_with("m… [2 more chars in message()]"));
    let long_id = with_id(&"i".repeat(EXCERPT_CHARS + 1), "x").to_string();
    assert!(long_id.ends_with("i… [1 more char in request_id()])"));
}
