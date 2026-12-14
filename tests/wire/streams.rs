// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Methods that stream on request.

use anthropic::error::ApiErrorKind;
use std::time::Duration;

use futures_util::StreamExt;

use super::*;

#[tokio::test]
async fn stream_exposes_the_envelope_before_any_event() {
    let (base_url, handle) = serve(vec![Exchange::new(200, "").headers(&[
        ("content-type", "text/event-stream"),
        (REQUEST_ID_HEADER, "req_wire_stream"),
        ("x-wire-stream", "envelope"),
    ])]);
    let client = wire_client(&base_url, 0);
    let stream = open_stream(&client)
        .await
        .expect("scripted 200 SSE exchange");
    assert_eq!(stream.status(), 200);
    assert_eq!(stream.request_id(), Some("req_wire_stream"));
    assert_eq!(stream.header("X-Wire-Stream"), Some("envelope"));
    assert!(
        stream
            .headers()
            .iter()
            .any(|(n, v)| n == "content-type" && v == "text/event-stream")
    );
    drop(stream);
    assert_eq!(finish(handle).await.len(), 1);
}

#[tokio::test]
async fn a_streaming_request_asks_for_an_event_stream_and_maps_errors_the_same_way() {
    let (base_url, handle) = serve(vec![
        Exchange::new(
            401,
            r#"{"type":"error","error":{"type":"authentication_error","message":"bad key"}}"#,
        )
        .header(REQUEST_ID_HEADER, "req_stream_401"),
    ]);
    let client = wire_client(&base_url, 0);
    let err = open_stream(&client).await.expect_err("scripted 401");
    let api = api_error(&err);
    assert_eq!(api.status(), 401);
    assert_eq!(api.kind(), ApiErrorKind::Authentication);
    assert_eq!(api.request_id(), Some("req_stream_401"));
    let recorded = finish(handle).await;
    assert_eq!(recorded[0].header("accept"), Some("text/event-stream"));
}

#[tokio::test]
async fn an_error_event_is_an_api_error_with_the_request_id() {
    let (base_url, handle) = serve(vec![
        Exchange::new(
            200,
            format!("{QUIET_FRAME}event: {ERROR_EVENT}\ndata: {ERROR_BODY}\n\n"),
        )
        .headers(&[
            ("content-type", "text/event-stream"),
            (REQUEST_ID_HEADER, "req_mid"),
            ("x-envelope", "kept"),
        ]),
    ]);
    let client = wire_client(&base_url, 0);
    let mut stream = open_stream(&client)
        .await
        .expect("scripted 200 SSE exchange");
    let first = stream.next().await.expect("the error event is an item");
    let err = first.expect_err("an SSE error event");
    let anthropic::StreamError::Event(api) = &err else {
        panic!("{err:?}");
    };
    assert_eq!(api.message(), Some("wire test boom"));
    assert_eq!(api.request_id(), Some("req_mid"));
    assert_eq!(stream.header("x-envelope"), Some("kept"));
    assert!(
        stream.next().await.is_none(),
        "the stream ends after an error event"
    );
    drop(stream);
    assert_eq!(finish(handle).await.len(), 1);
}

#[tokio::test]
async fn a_stream_that_stops_arriving_times_out_instead_of_hanging() {
    let (base_url, handle) = serve_steps(vec![Step::Partial {
        status: 200,
        headers: &[("content-type", "text/event-stream")],
        first: QUIET_FRAME,
        stall: Duration::from_secs(5),
    }]);
    let client = builder_with_key("wire-test-key")
        .base_url(&base_url)
        .read_timeout(Duration::from_millis(300))
        .max_retries(0)
        .build()
        .expect("client");
    let mut stream = open_stream(&client)
        .await
        .expect("headers arrive before the stall");
    let first = stream
        .next()
        .await
        .expect("the stall must surface, not end the stream silently");
    let err = first.expect_err("a stalled stream");
    assert!(err.is_timeout(), "got {err:?}");
    drop(stream);
    drop(client);
    assert_eq!(finish(handle).await.len(), 1);
}
