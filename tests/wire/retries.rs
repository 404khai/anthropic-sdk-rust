// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Retries.

use std::time::{Duration, Instant};

use anthropic::{CallError, Client, RequestOptions};

use super::*;

#[tokio::test]
async fn every_attempt_sends_the_same_request_but_for_its_count() {
    let (base_url, handle) = serve(vec![busy(500), busy(500), busy(500)]);
    let client = wire_client(&base_url, 2);
    let err = call(&client).await.expect_err("scripted 500s");
    assert_eq!(status_of(&err), Some(500), "the last scripted answer");
    assert_eq!(api_error(&err).raw_body(), ERROR_BODY);
    let recorded = finish(handle).await;
    let counts: Vec<_> = recorded
        .iter()
        .map(|r| r.header("x-stainless-retry-count"))
        .collect();
    assert_eq!(counts, ["0", "1", "2"].map(Some));
    let but_the_count = |r: &Recorded| -> Vec<(String, String)> {
        r.headers
            .iter()
            .filter(|(n, _)| n != "x-stainless-retry-count")
            .cloned()
            .collect()
    };
    for replay in &recorded[1..] {
        assert_eq!(replay.method, recorded[0].method);
        assert_eq!(replay.target, recorded[0].target);
        assert_eq!(but_the_count(replay), but_the_count(&recorded[0]));
        assert_eq!(replay.body, recorded[0].body);
    }
}

#[tokio::test]
async fn a_user_supplied_retry_count_header_is_sent_verbatim_on_every_attempt() {
    let (base_url, handle) = serve(vec![busy(500), busy(500)]);
    let client = wire_client(&base_url, 1);
    let options = RequestOptions::new().header("x-stainless-retry-count", "42");
    let _ = call(&client)
        .options(options)
        .await
        .expect_err("scripted 500s");
    let recorded = finish(handle).await;
    assert_eq!(recorded.len(), 2);
    for request in &recorded {
        assert_eq!(request.header_values("x-stainless-retry-count"), ["42"]);
    }
}

#[tokio::test]
async fn a_retryable_error_body_is_not_awaited_before_retrying() {
    let (base_url, handle) = serve_steps(vec![
        Step::Partial {
            status: 503,
            headers: &[("retry-after-ms", "1")],
            first: "",
            stall: Duration::from_secs(5),
        },
        Step::Respond(ok()),
    ]);
    let client = wire_client(&base_url, 1);
    let started = Instant::now();
    let result = answered(call(&client)).await;
    assert!(result.is_ok(), "the retry should succeed: {result:?}");
    assert!(
        started.elapsed() < Duration::from_secs(3),
        "the stalled error body was awaited: {:?}",
        started.elapsed()
    );
    assert_eq!(finish(handle).await.len(), 2);
}

#[tokio::test]
async fn a_dropped_connection_is_retried() {
    let (base_url, handle) = serve_steps(vec![Step::HangUp, Step::Respond(ok())]);
    let client = wire_client(&base_url, 1);
    answered(call(&client))
        .await
        .expect("the retry after a dropped connection must succeed");
    let recorded = finish(handle).await;
    assert_eq!(recorded.len(), 2);
    assert_eq!(recorded[1].header("x-stainless-retry-count"), Some("1"));
}

#[tokio::test]
async fn a_dropped_connection_exhausts_into_a_connection_error() {
    let (base_url, handle) = serve_steps(vec![Step::HangUp]);
    let client = wire_client(&base_url, 0);
    let err = call(&client).await.expect_err("a dropped connection");
    // The TCP connect succeeded; the failure came after.
    assert!(is_broken(&err), "got {err:?}");
    let CallError::Connection(error) = &err else {
        unreachable!()
    };
    let host = error.host().expect("a host");
    assert!(base_url.ends_with(host), "{base_url} names {host}");
    assert!(
        err.to_string()
            .starts_with(&format!("connection to {host} failed: ")),
        "{err}"
    );
    assert_eq!(finish(handle).await.len(), 1);
}

#[tokio::test]
async fn nothing_listening_is_a_connect_error_after_retries() {
    // Nothing listens on port 1, and no test server can be given it.
    let client = wire_client("http://127.0.0.1:1", 1);
    let started = Instant::now();
    let err = call(&client).await.expect_err("nothing listening");
    assert!(matches!(err, CallError::Connection(_)), "got {err:?}");
    assert!(err.is_connect(), "got {err:?}");
    // One backoff, less its jitter.
    assert!(started.elapsed() >= Client::DEFAULT_INITIAL_RETRY_DELAY.mul_f64(0.7));
}
