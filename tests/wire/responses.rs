// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Successful responses.

use std::time::Duration;

use anthropic::{CallError, StreamError};

use super::*;

#[tokio::test]
async fn raw_gives_the_head_and_then_the_body_in_any_form() {
    const BODY: &str = r#"{"wire": "raw", "unmodeled_field": 7}"#;
    let exchange = || {
        Exchange::new(200, BODY).headers(&[
            (REQUEST_ID_HEADER, "req_wire_success"),
            ("x-wire-envelope", "landed"),
            ("x-wire-remaining", "41"),
        ])
    };
    let (base_url, handle) = serve((0..5).map(|_| exchange()).collect());
    let client = wire_client(&base_url, 0);
    let open = || call(&client).raw();
    let envelope = open().await.expect("scripted 200 must succeed");
    assert_eq!(envelope.status(), 200);
    assert_eq!(envelope.request_id(), Some("req_wire_success"));
    // header() lookups are case-insensitive.
    assert_eq!(envelope.header("X-Wire-Envelope"), Some("landed"));
    assert_eq!(envelope.header("x-wire-remaining"), Some("41"));
    assert_eq!(envelope.retries_taken(), 0);
    assert_eq!(envelope.text().await.expect("text"), BODY);
    // JSON reaches fields this SDK has no model for.
    let json: serde_json::Value = open()
        .await
        .expect("200")
        .json()
        .await
        .expect("body is JSON");
    assert_eq!(json["unmodeled_field"], serde_json::Value::from(7));
    assert_eq!(
        open().await.expect("200").bytes().await.expect("bytes"),
        BODY
    );
    let own: std::collections::BTreeMap<String, serde_json::Value> = open()
        .await
        .expect("200")
        .json()
        .await
        .expect("a type of our own");
    assert_eq!(own.len(), 2);
    let mut stream = open().await.expect("200").into_stream();
    let mut streamed = Vec::new();
    while let Some(chunk) = stream.try_next().await.expect("a chunk") {
        streamed.extend_from_slice(&chunk);
    }
    assert_eq!(streamed, BODY.as_bytes());
    let recorded = finish(handle).await;
    assert_eq!(recorded.len(), 5);
    // Announced like the plain method's call.
    assert_eq!(recorded[0].header("accept"), Some(ACCEPT));
}

#[tokio::test]
async fn a_body_that_the_server_cuts_off_is_incomplete() {
    use anthropic::{
        Error,
        streaming::{ByteStream, EventStream, JsonlStream},
    };
    use serde_json::Value;

    fn short_of_its_length(body: &'static str) -> Step {
        let length = leak((body.len() + 1).to_string());
        Step::Partial {
            status: 200,
            headers: vec![("content-length", length)].leak(),
            first: body,
            stall: Duration::ZERO,
        }
    }
    fn without_the_last_chunk(body: &'static str) -> Step {
        Step::Chunked {
            status: 200,
            headers: &[],
            chunks: vec![body].leak(),
            gap: Duration::ZERO,
            complete: false,
        }
    }

    // Each body is whole in its own format, so that only the connection shows the cut.
    let bodies = ["1", leak(event("tick", "1")), "1\n", "bytes"];
    for cut_off in [short_of_its_length, without_the_last_chunk] {
        let (base_url, handle) = serve_steps(bodies.map(cut_off).into());
        let client = wire_client(&base_url, 0);

        let json = client.get::<Value>("/x").await;
        let events = client
            .get::<EventStream<Value>>("/x")
            .await
            .expect("a head");
        let events = events.try_collect::<Vec<_>>().await;
        let lines = client
            .get::<JsonlStream<Value>>("/x")
            .await
            .expect("a head");
        let lines = lines.try_collect::<Vec<_>>().await;
        let bytes = client.get::<ByteStream>("/x").await.expect("a head");
        let bytes = bytes.bytes().await;

        let errors: [Error; 4] = [
            json.expect_err("JSON").into(),
            events.expect_err("events").into(),
            lines.expect_err("lines").into(),
            bytes.expect_err("bytes").into(),
        ];
        for error in errors {
            assert!(
                matches!(&error, Error::Connection(e) if e.is_incomplete_body()),
                "{error:?}"
            );
        }
        assert_eq!(finish(handle).await.len(), 4);
    }
}

#[tokio::test]
async fn a_reply_keeps_the_headers_that_have_accessors() {
    let headers = RESPONSE_HEADERS.map(|name| (name, name));
    let answer = ok().header(REQUEST_ID_HEADER, "req_kept").headers(&headers);
    let (base_url, handle) = serve(vec![answer]);

    let kept = headers_of_reply(&wire_client(&base_url, 0)).await;

    assert_eq!(kept[0].as_deref(), Some("req_kept"));
    assert_eq!(
        kept[1..],
        RESPONSE_HEADERS.map(|name| Some(name.to_owned()))
    );
    assert_eq!(finish(handle).await.len(), 1);
}

#[tokio::test]
async fn responses_and_errors_read_the_headers_that_have_accessors() {
    let headers = RESPONSE_HEADERS.map(|name| (name, name));
    let (base_url, handle) = serve(vec![
        ok().headers(&headers),
        bad_request().headers(&headers),
        ok(),
    ]);
    let client = wire_client(&base_url, 0);
    let response = call(&client).raw().await.expect("a 200");
    assert_eq!(response_headers!(response), RESPONSE_HEADERS.map(Some));
    let err = call(&client).await.expect_err("a 400");
    assert_eq!(
        response_headers!(api_error(&err)),
        RESPONSE_HEADERS.map(Some)
    );
    assert_eq!(response_headers!(err), RESPONSE_HEADERS.map(Some));
    let without = call(&client).raw().await.expect("a 200");
    assert_eq!(response_headers!(without), RESPONSE_HEADERS.map(|_| None));
    assert_eq!(finish(handle).await.len(), 3);
}

#[tokio::test]
async fn streams_read_the_headers_that_have_accessors() {
    use anthropic::streaming::{ByteStream, EventStream, JsonlStream};
    use serde_json::Value;

    let headers = RESPONSE_HEADERS.map(|name| (name, name));
    let (base_url, handle) = serve((0..3).map(|_| ok().headers(&headers)).collect());
    let client = wire_client(&base_url, 0);
    let bytes = client.get::<ByteStream>("/x").await.expect("a 200");
    assert_eq!(response_headers!(bytes), RESPONSE_HEADERS.map(Some));
    let lines = client.get::<JsonlStream<Value>>("/x").await.expect("a 200");
    assert_eq!(response_headers!(lines), RESPONSE_HEADERS.map(Some));
    let events = client.get::<EventStream<Value>>("/x").await.expect("a 200");
    assert_eq!(response_headers!(events), RESPONSE_HEADERS.map(Some));
    assert_eq!(finish(handle).await.len(), 3);
}
#[tokio::test]
async fn a_success_body_that_is_not_json_is_a_deserialization_error_with_context() {
    let (base_url, handle) = serve(vec![
        Exchange::new(200, "upstream sent plain text").header(REQUEST_ID_HEADER, "req_garbled"),
    ]);
    let client = wire_client(&base_url, 2);
    let err = call(&client).await.expect_err("unparseable 2xx");
    let CallError::Decode(error) = &err else {
        panic!("expected CallError::Decode, got {err:?}");
    };
    assert_eq!(error.raw_body(), "upstream sent plain text");
    assert_eq!(error.request_id(), Some("req_garbled"));
    assert_eq!(err.request_id(), error.request_id());
    assert!(err.is::<serde_json::Error>());
    assert_eq!(finish(handle).await.len(), 1);
}

#[tokio::test]
async fn a_body_that_is_not_json_is_explained_by_the_header_that_is_unusual() {
    let (html, json) = ("text/html", "application/json; charset=utf-8");
    for (content_type, encoding, named) in [
        (html, "compress", Some("content-encoding is compress")),
        (html, "identity", Some("content-type is text/html")),
        (json, "identity", None),
        ("text/event-stream", "identity", None),
    ] {
        let headers = [
            ("content-type", content_type),
            ("content-encoding", encoding),
        ];
        let (base_url, _) = serve(vec![Exchange::new(200, "<html>").headers(&headers)]);
        let client = wire_client(&base_url, 0);
        let err = client.get::<u32>("/x").await.expect_err("not JSON");
        let text = err.to_string();
        assert_eq!(text.split_once("; its ").map(|(_, header)| header), named);
    }
}

#[tokio::test]
async fn a_success_body_of_the_wrong_json_shape_is_a_decode_error() {
    let (base_url, handle) = serve(vec![Exchange::new(200, "[1, 2, 3]")]);
    let client = wire_client(&base_url, 0);
    let err = call(&client).await.expect_err("mis-shaped 2xx");
    assert!(
        matches!(&err, CallError::Decode(e) if e.raw_body() == "[1, 2, 3]"),
        "got {err:?}"
    );
    assert_eq!(finish(handle).await.len(), 1);
}

#[tokio::test]
async fn raw_leaves_a_parse_failure_to_parse() {
    let (base_url, handle) = serve(vec![
        Exchange::new(200, "[1, 2, 3]").header(REQUEST_ID_HEADER, "req_lazy"),
    ]);
    let client = wire_client(&base_url, 0);
    let envelope = call(&client)
        .raw()
        .await
        .expect("the envelope itself succeeds");
    let err = envelope
        .parse()
        .await
        .expect_err("typed parse of a mis-shaped body");
    assert!(matches!(&err, StreamError::Decode(_)), "got {err:?}");
    assert_eq!(err.request_id(), Some("req_lazy"));
    assert_eq!(finish(handle).await.len(), 1);
}
