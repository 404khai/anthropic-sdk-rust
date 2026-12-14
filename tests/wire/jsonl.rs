// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Methods that return JSON lines.

use std::time::Duration;

use anthropic::StreamError;
use futures_util::StreamExt;

use super::*;

#[tokio::test]
async fn jsonl_decodes_line_by_line_and_survives_a_bad_line() {
    let (head, tail) = JSONL_LINE.split_at(1);
    let (base_url, handle) = serve_steps(vec![Step::Chunked {
        status: 200,
        headers: &[
            ("content-type", "application/x-jsonl"),
            (REQUEST_ID_HEADER, "req_jsonl"),
        ],
        // The last line has no line break.
        chunks: vec![head, leak(format!("{tail}\nnot json\r\n")), JSONL_LINE].leak(),
        gap: Duration::from_millis(30),
        complete: true,
    }]);
    let client = wire_client(&base_url, 0);
    let mut stream = open_jsonl(&client)
        .await
        .expect("scripted 200 JSONL exchange");
    assert_eq!(stream.status(), 200);
    assert_eq!(stream.request_id(), Some("req_jsonl"));
    assert_eq!(stream.header("content-type"), Some("application/x-jsonl"));
    let first = stream.next().await.expect("line 1");
    assert!(first.is_ok(), "the split line decodes whole: {first:?}");
    match stream.next().await.expect("line 2") {
        Err(StreamError::Decode(error)) => {
            assert_eq!(error.raw_body(), "not json");
            assert_eq!(error.request_id(), Some("req_jsonl"));
        }
        other => panic!("expected the bad line as a StreamError::Decode item, got {other:?}"),
    }
    let third = stream
        .next()
        .await
        .expect("the unterminated final line is a line");
    assert!(third.is_ok(), "{third:?}");
    assert!(stream.next().await.is_none(), "then a clean end");
    drop(stream);
    let recorded = finish(handle).await;
    assert_eq!(recorded.len(), 1);
    JSONL.assert_sent(&recorded[0]);
    assert_eq!(recorded[0].header("accept"), Some(JSONL_ACCEPT));
}

#[tokio::test]
async fn jsonl_broken_mid_line_is_a_connection_error() {
    let (base_url, handle) = serve_steps(vec![Step::Chunked {
        status: 200,
        headers: &[("content-type", "application/x-jsonl")],
        chunks: vec![leak(format!("{JSONL_LINE}\n{}", &JSONL_LINE[..1]))].leak(),
        gap: Duration::ZERO,
        // No terminating chunk: the close lands inside line two.
        complete: false,
    }]);
    let client = wire_client(&base_url, 0);
    let mut stream = open_jsonl(&client).await.expect("headers arrive");
    let first = stream.next().await.expect("line 1");
    assert!(first.is_ok(), "{first:?}");
    match stream.next().await {
        Some(Err(err)) => assert!(
            matches!(&err, StreamError::Connection(e) if e.is_incomplete_body()),
            "{err:?}"
        ),
        other => panic!("expected the broken transfer as an error, got {other:?}"),
    }
    assert!(stream.next().await.is_none(), "the error ends the stream");
    drop(stream);
    drop(client);
    assert_eq!(finish(handle).await.len(), 1);
}
