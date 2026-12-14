// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Limits of the time that a call may take.

use super::*;
use anthropic::error::{ApiErrorKind, BodyError};

#[tokio::test(start_paused = true)]
async fn total_timeout_ends_a_call_that_each_attempt_has_time_for() {
    let limit = Duration::from_millis(50);
    for on_client in [false, true] {
        let (client, mock) = on_the_clock(if on_client {
            builder().total_timeout(limit)
        } else {
            builder()
        });
        mock.push_stall();
        let call = client.get::<()>("/x");
        let error = if on_client {
            call
        } else {
            call.total_timeout(limit)
        }
        .await
        .expect_err("out of time");
        assert!(error.is_timeout(), "{error:?}");
        assert!(
            error.to_string().ends_with("after 50ms in total"),
            "{error}"
        );
        assert!(
            matches!(&error, CallError::Timeout(error) if error.host() == Some("api.test")),
            "{error:?}"
        );
        assert_eq!(mock.requests().len(), 1);
    }
}

#[tokio::test]
async fn a_total_timeout_of_a_one_shot_body_is_not_retryable() {
    let (client, mock) = on_the_clock(builder());
    for (body, retryable) in [
        (Body::from("a"), true),
        (
            Body::from_stream(stream::iter([Ok::<_, std::io::Error>("a")])),
            false,
        ),
    ] {
        mock.push_stall();
        let call = client.post::<()>("/x").body("text/plain", body);
        let error = call
            .total_timeout(Duration::from_millis(20))
            .await
            .expect_err("out of time");
        assert_eq!(error.is_retryable(), retryable, "{error:?}");
    }
}

#[test]
fn a_disabled_timeout_prints_as_unlimited() {
    let shown = format!("{:?}", RequestOptions::new().timeout(None));
    assert!(shown.contains("timeout: Some(unlimited)"), "{shown}");
}

#[tokio::test]
async fn a_retry_that_total_timeout_leaves_no_time_for_is_not_waited_for() {
    for (limit, attempts) in [(30, 1), (90, 2)] {
        let (client, mock, sleep) = mocked(builder());
        mock.push_response(response(429, &[("retry-after", "60")], "{}"))
            .push_json(200, "1");
        let result = client
            .get::<u32>("/x")
            .total_timeout(Duration::from_secs(limit))
            .await;
        assert_eq!(mock.requests().len(), attempts);
        assert_eq!(sleep.sleeps().len(), attempts - 1);
        match result {
            Ok(_) => assert_eq!(attempts, 2),
            Err(error) => assert!(
                matches!(&error, CallError::Api(api) if api.kind() == ApiErrorKind::RateLimit),
                "{error:?}"
            ),
        }
    }
    let (client, mock, sleep) = mocked(builder());
    mock.push_error(TransportError::connect("refused"));
    let error = client
        .get::<u32>("/x")
        .total_timeout(Duration::from_millis(1))
        .await
        .expect_err("no time to retry");
    assert!(error.is_connect() && sleep.sleeps().is_empty(), "{error:?}");

    let (client, mock, _) = mocked(builder().initial_retry_delay(Duration::ZERO));
    mock.push_json(500, "{}");
    let out_of_time = client.get::<u32>("/x").total_timeout(Duration::ZERO).await;
    assert!(
        matches!(out_of_time, Err(CallError::Api(_))),
        "{out_of_time:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn total_timeout_keeps_a_status_whose_body_is_late() {
    let (client, mock) = on_the_clock(builder());
    let silent = stream::pending::<Result<&str, std::io::Error>>();
    mock.push_response(response(400, &[], Body::from_stream(silent)));
    let call = client
        .get::<()>("/x")
        .total_timeout(Duration::from_millis(20));
    let error = call.await.expect_err("a 400");
    assert_eq!(error.status(), Some(http::StatusCode::BAD_REQUEST));
}

#[tokio::test(start_paused = true)]
async fn total_timeout_keeps_the_retry_hint_of_a_success_whose_body_is_late() {
    let silent = || Body::from_stream(stream::pending::<Result<&str, std::io::Error>>());
    let (client, mock) = on_the_clock(builder().total_timeout(Duration::from_secs(9)));
    mock.push_response(response(200, &[("x-should-retry", "false")], silent()));
    let error = client.get::<()>("/x").await.expect_err("out of time");
    assert!(error.is_timeout() && !error.is_retryable(), "{error:?}");
}

#[tokio::test(start_paused = true)]
async fn total_timeout_keeps_the_request_id_of_the_response_being_read() {
    let silent = || Body::from_stream(stream::pending::<Result<&str, std::io::Error>>());
    let (client, mock) = on_the_clock(builder().total_timeout(Duration::from_secs(9)));
    mock.push_response(response(200, &[("request-id", "req_1")], silent()));
    let error = client.get::<()>("/x").await.expect_err("out of time");
    assert_eq!(error.request_id(), Some("req_1"), "{error:?}");

    mock.push_response(response(200, &[("request-id", "req_2")], silent()))
        .push_stall();
    let call = client.get::<()>("/x").timeout(Duration::from_secs(5));
    let error = call.await.expect_err("out of time");
    assert!(error.to_string().ends_with("in total"), "{error}");
    assert_eq!(error.request_id(), None, "that of an earlier attempt");
}

#[tokio::test(start_paused = true)]
async fn total_timeout_ends_when_a_stream_starts() {
    let (client, mock) = on_the_clock(builder());
    let late = stream::once(tokio::time::sleep(Duration::from_millis(60)))
        .map(|()| Ok::<_, std::io::Error>("late"));
    mock.push_response(response(200, &[], Body::from_stream(late)));
    let download: ByteStream = client
        .get("/x")
        .total_timeout(Duration::from_millis(20))
        .await
        .expect("started");
    assert_eq!(download.text().await.expect("all of it"), "late");
}

#[tokio::test]
async fn the_longest_durations_mean_no_limit() {
    let (client, mock) = on_the_clock(builder());
    mock.push_handler(|_, _| async {
        tokio::task::yield_now().await;
        Ok(response(200, &[], "1"))
    });
    let call = client
        .get::<u32>("/x")
        .timeout(Duration::MAX)
        .total_timeout(Duration::MAX)
        .read_timeout(Duration::MAX);
    assert_eq!(call.await.expect("an answer"), 1);
}

#[tokio::test(start_paused = true)]
async fn read_timeout_limits_the_silence_of_one_stream() {
    let (client, mock) = on_the_clock(builder());
    let silent = stream::iter([Ok::<_, std::io::Error>("a")]).chain(stream::pending());
    mock.push_response(response(200, &[], Body::from_stream(silent)));
    let limit = Duration::from_millis(20);
    let download: ByteStream = client.get("/x").read_timeout(limit).await.expect("started");
    assert_eq!(mock.last_request().options.read_timeout, Some(limit));
    assert!(matches!(download.bytes().await, Err(BodyError::Timeout(_))));
}

/// A body that has arrived, and that a connection hands over one chunk a turn.
#[cfg(feature = "rt-tokio")]
fn arrived(chunks: [&'static str; 2]) -> Body {
    Body::from_stream(stream::iter(chunks).then(|chunk| async move {
        tokio::task::yield_now().await;
        Ok::<_, std::io::Error>(chunk)
    }))
}

#[cfg(feature = "rt-tokio")]
#[tokio::test(start_paused = true)]
async fn a_call_that_was_not_polled_in_time_reads_what_has_arrived() {
    use anthropic::middleware::from_fn;

    let (client, mock) = on_the_clock(builder().timeout(Duration::from_secs(30)));
    let plain = client.post::<u32>("/x");
    let passes_on = from_fn(|request, next| next.run(request));
    let layered = client.post::<u32>("/x").middleware(passes_on);
    for call in [plain, layered] {
        mock.push_handler(|_, _| async {
            tokio::time::sleep(Duration::from_secs(1)).await;
            Ok(response(200, &[], arrived(["1", "2"])))
        });
        let mut call = call.max_retries(0).send();
        assert!((&mut call).now_or_never().is_none());
        tokio::time::sleep(Duration::from_secs(40)).await;
        assert_eq!(call.await.expect("the answer"), 12);
    }

    for (total, waits) in [(None, 1), (Some(Duration::from_secs(30)), 0)] {
        let silent = stream::pending::<Result<&str, std::io::Error>>();
        mock.push_response(response(200, &[], Body::from_stream(silent)));
        let call = client.post::<u32>("/x").max_retries(0);
        let mut call = call.total_timeout(total).send();
        assert!((&mut call).now_or_never().is_none());
        tokio::time::sleep(Duration::from_secs(40)).await;
        let waiting = tokio::time::Instant::now();
        assert!(call.await.expect_err("no body").is_timeout());
        assert_eq!(waiting.elapsed(), Duration::from_secs(waits));
    }
}

#[cfg(feature = "rt-tokio")]
#[tokio::test(start_paused = true)]
async fn a_call_without_a_response_gets_no_extra_time() {
    let (client, mock) = on_the_clock(builder().timeout(Duration::from_secs(30)));
    mock.push_stall();
    let mut call = client.post::<u32>("/x").max_retries(0).send();
    assert!((&mut call).now_or_never().is_none());
    tokio::time::sleep(Duration::from_secs(40)).await;
    let failed = call.now_or_never().expect("at once");
    assert!(failed.expect_err("no answer").is_timeout());
}

#[cfg(feature = "rt-tokio")]
#[tokio::test(start_paused = true)]
async fn a_stream_that_was_not_polled_in_time_reads_what_has_arrived() {
    let (client, mock) = on_the_clock(builder().read_timeout(Duration::from_secs(30)));
    let late = stream::once(tokio::time::sleep(Duration::from_secs(1)))
        .flat_map(|()| arrived(["1", "2"]).into_stream());
    mock.push_response(response(200, &[], Body::from_stream(late)));
    let mut download: ByteStream = client.get("/x").await.expect("started");
    assert!(download.try_next().now_or_never().is_none());
    tokio::time::sleep(Duration::from_secs(40)).await;
    assert_eq!(download.text().await.expect("all of it"), "12");
}

#[cfg(feature = "rt-tokio")]
#[tokio::test(start_paused = true)]
async fn a_timer_that_is_always_late_extends_a_timeout_twice_at_most() {
    let mock = MockHttpClient::new();
    let late = |time| tokio::time::sleep(time + Duration::from_secs(2));
    let client = builder()
        .http_client(mock.clone())
        .async_sleep(sleep_fn(late));
    let silent = stream::pending::<Result<&str, std::io::Error>>();
    mock.push_response(response(200, &[], Body::from_stream(silent)));
    let call = client.build().expect("a client").post::<()>("/x");
    let waiting = tokio::time::Instant::now();
    let call = call.timeout(Duration::from_secs(600)).max_retries(0);
    assert!(call.await.expect_err("no body").is_timeout());
    assert_eq!(waiting.elapsed(), Duration::from_secs(602 + 3 + 3));
}
