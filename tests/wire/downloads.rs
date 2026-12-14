// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Methods that return bytes.

use std::time::Duration;

use futures_util::StreamExt;

use super::*;
use anthropic::error::BodyError;

#[tokio::test]
async fn a_download_yields_the_body_undecoded_as_it_arrives() {
    let (base_url, handle) = serve_steps(vec![Step::Chunked {
        status: 200,
        headers: &[
            ("content-type", "application/pdf"),
            (REQUEST_ID_HEADER, "req_download"),
        ],
        chunks: &["%PDF-1.7 ", "not really", " a pdf"],
        gap: Duration::from_millis(20),
        complete: true,
    }]);
    let client = wire_client(&base_url, 0);
    let mut stream = open_download(&client).await.expect("scripted 200 exchange");
    assert_eq!(stream.status(), 200);
    assert_eq!(stream.request_id(), Some("req_download"));
    assert_eq!(stream.content_type(), Some("application/pdf"));
    assert_eq!(
        stream.content_length(),
        None,
        "a chunked body declares no length"
    );
    let mut body = Vec::new();
    while let Some(chunk) = stream.next().await {
        body.extend_from_slice(&chunk.expect("each chunk arrives"));
    }
    assert_eq!(body, b"%PDF-1.7 not really a pdf");
    assert!(stream.next().await.is_none(), "fused after the end");
    drop(stream);
    let recorded = finish(handle).await;
    assert_eq!(recorded.len(), 1);
    DOWNLOAD.assert_sent(&recorded[0]);
    assert_eq!(recorded[0].header_values("accept"), [DOWNLOAD_ACCEPT]);
}

#[tokio::test]
async fn a_download_collects_whole_and_reports_a_declared_length() {
    let (base_url, handle) = serve(vec![
        Exchange::new(200, "0123456789").header("content-type", "application/octet-stream"),
    ]);
    let client = wire_client(&base_url, 0);
    let stream = open_download(&client)
        .header("accept", "application/x-tar")
        .await
        .expect("scripted 200");
    assert_eq!(stream.content_length(), Some(10));
    let bytes = stream.bytes().await.expect("the body downloads whole");
    assert_eq!(&bytes[..], b"0123456789");
    let recorded = finish(handle).await;
    assert_eq!(recorded.len(), 1);
    // A caller's Accept outranks the binary default, as for any header.
    assert_eq!(recorded[0].header_values("accept"), ["application/x-tar"]);
}

#[tokio::test]
async fn a_download_error_status_is_the_decoded_api_error_not_a_stream() {
    let (base_url, handle) = serve(vec![
        Exchange::new(404, ERROR_BODY).header(REQUEST_ID_HEADER, "req_missing"),
    ]);
    let client = wire_client(&base_url, 0);
    let err = open_download(&client)
        .await
        .expect_err("a 404 opens no stream");
    assert_eq!(status_of(&err), Some(404));
    assert!(
        format!("{err}").contains("wire test boom"),
        "the error body is decoded: {err}"
    );
    assert_eq!(finish(handle).await.len(), 1);
}

#[tokio::test]
async fn a_download_broken_mid_body_is_a_connection_error_on_the_stream() {
    let (base_url, handle) = serve_steps(vec![Step::Chunked {
        status: 200,
        headers: &[("content-type", "application/octet-stream")],
        chunks: &["the first part"],
        gap: Duration::ZERO,
        // No terminating chunk: the close lands mid-body.
        complete: false,
    }]);
    let client = wire_client(&base_url, 0);
    let mut stream = open_download(&client).await.expect("headers arrive");
    let mut received = Vec::new();
    let mut broken = false;
    while let Some(item) = stream.next().await {
        match item {
            Ok(chunk) => received.extend_from_slice(&chunk),
            Err(err) => broken = matches!(err, BodyError::Connection(e) if e.is_incomplete_body()),
        }
    }
    assert!(
        broken,
        "the broken transfer must surface, not pass for the end"
    );
    assert_eq!(
        received, b"the first part",
        "what did arrive is still yielded"
    );
    drop(stream);
    drop(client);
    assert_eq!(finish(handle).await.len(), 1);
}

#[tokio::test]
async fn a_download_is_retried_before_its_head_and_outlives_the_timeout() {
    let (base_url, handle) = serve_steps(vec![
        Step::Respond(busy(503)),
        Step::Chunked {
            status: 200,
            headers: &[("content-type", "application/octet-stream")],
            chunks: &["early ", "late"],
            gap: Duration::from_millis(800),
            complete: true,
        },
    ]);
    let patient = wire_client(&base_url, 1)
        .to_builder()
        .read_timeout(Duration::from_secs(5));
    let client = patient.build().expect("client");
    let mut stream = open_download(&client)
        .timeout(Duration::from_millis(400))
        .await
        .expect("the retry lands the 200");
    let mut body = Vec::new();
    while let Some(chunk) = stream.next().await {
        body.extend_from_slice(&chunk.expect("the late chunk survives the total timeout"));
    }
    assert_eq!(body, b"early late");
    drop(stream);
    drop(client);
    let recorded = finish(handle).await;
    assert_eq!(recorded.len(), 2, "one retry");
    assert!(
        recorded
            .iter()
            .all(|r| r.header("accept") == Some(DOWNLOAD_ACCEPT))
    );
}
