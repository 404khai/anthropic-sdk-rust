// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Streaming calls.

use anthropic::{
    streaming::JsonlStream,
    transport::{TransportError, sleep_fn},
};

use super::*;

const DEFAULT_READ_TIMEOUT: Duration = std::time::Duration::from_secs(300);

fn sse(body: impl Into<Body>) -> http::Response<Body> {
    response(
        200,
        &[
            ("content-type", "text/event-stream"),
            (REQUEST_ID_HEADER, "req_stream"),
        ],
        body,
    )
}

#[test]
fn a_streaming_call_carries_a_read_timeout_and_no_total_deadline() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_response(sse(""));
    let client = client_on(&mock, &sleep, 2);
    let mut stream = block_on(open_stream(&client)).expect("opens");
    assert!(block_on(stream.next()).is_none(), "empty body, clean end");

    let request = mock.last_request();
    assert_eq!(request.header("accept"), Some("text/event-stream"));
    assert!(!request.headers["accept"].is_sensitive());
    assert_eq!(request.json()[STREAM_PARAM], true);
    assert_eq!(
        request.options.timeout, None,
        "a transport must never put a total deadline on a stream"
    );
    assert_eq!(request.options.read_timeout, Some(DEFAULT_READ_TIMEOUT));
    assert!(request.options.expect_stream);

    mock.push_response(sse(""));
    drop(block_on(client.get::<JsonlStream<u32>>("/x")).expect("opens"));
    let options = mock.last_request().options;
    assert_eq!(options.read_timeout, Some(DEFAULT_READ_TIMEOUT));

    // A longer timeout that the caller sets is the read timeout too.
    let limit = DEFAULT_READ_TIMEOUT * 3;
    mock.push_response(sse(""));
    drop(block_on(open_stream(&client).timeout(limit)).expect("opens"));
    assert_eq!(mock.last_request().options.read_timeout, Some(limit));
}

#[test]
fn a_custom_json_body_asks_for_the_stream_and_is_otherwise_unchanged() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let client = client_on(&mock, &sleep, 0);
    let on = format!(r#""{STREAM_PARAM}":true"#);
    let off = format!(r#"{{"{STREAM_PARAM}":false}}"#);
    let already_on = format!(r#"{{{on}, "n": 123456789012345678901234567890}}"#);
    for (content_type, given, sent) in [
        ("application/json", "{}", format!("{{{on}}}")),
        ("application/json", "{ }\n", format!("{{ {on}}}")),
        (
            "application/json",
            r#"{"b": 1.50, "a": {}}"#,
            format!(r#"{{"b": 1.50, "a": {{}},{on}}}"#),
        ),
        ("application/json", &off, format!("{{{on}}}")),
        ("application/json", &already_on, already_on.clone()),
        ("Application/JSON; charset=utf-8", "{}", format!("{{{on}}}")),
        ("text/plain", "{}", "{}".to_owned()),
    ] {
        mock.push_response(sse(""));
        let call = open_stream(&client).body(content_type, given.to_owned());
        drop(block_on(call).expect("opens"));
        let request = mock.last_request();
        assert_eq!(request.header("content-type"), Some(content_type));
        assert_eq!(request.body, sent, "{given}");
    }
}

#[test]
fn client_timeouts_reach_every_attempt() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let client = builder_with_key("transport-test-key")
        .timeout(Duration::from_millis(4321))
        .read_timeout(Duration::from_millis(1234))
        .max_retries(0)
        .http_client(mock.clone())
        .async_sleep(sleep.clone())
        .build()
        .expect("client");
    mock.push_response(sse(""));
    drop(block_on(open_stream(&client)).expect("opens"));
    assert_eq!(
        mock.last_request().options.read_timeout,
        Some(Duration::from_millis(1234))
    );
    mock.push_json(200, OK);
    block_on(answered(call(&client))).expect("call succeeds");
    let request = mock.last_request();
    assert_eq!(request.options.timeout, Some(Duration::from_millis(4321)));
    assert_eq!(request.header("x-stainless-timeout"), Some("4"));
}

#[test]
fn one_read_timer_serves_the_waits_between_chunks() {
    let script = vec![None, Some(QUIET_FRAME), None, Some(QUIET_FRAME)];
    let body = Body::from_stream(futures_util::stream::unfold(
        script.into_iter(),
        |mut script| async move {
            loop {
                match script.next()? {
                    Some(chunk) => return Some((Ok::<_, std::io::Error>(chunk), script)),
                    None => yield_times(1).await,
                }
            }
        },
    ));
    let armed = Arc::new(AtomicUsize::new(0));
    let never_fires = {
        let armed = armed.clone();
        sleep_fn(move |duration| {
            assert_eq!(duration, DEFAULT_READ_TIMEOUT);
            armed.fetch_add(1, Ordering::SeqCst);
            std::future::pending::<()>()
        })
    };
    let mock = MockHttpClient::new();
    mock.push_response(sse(body));
    let client = builder_with_key("transport-test-key")
        .max_retries(0)
        .http_client(mock.clone())
        .async_sleep(never_fires)
        .build()
        .expect("client");
    let mut stream = block_on(open_stream(&client)).expect("opens");
    assert!(
        block_on(stream.next()).is_none(),
        "no event, and a clean end"
    );
    assert_eq!(armed.load(Ordering::SeqCst), 1, "the timer is left running");
}

#[test]
fn a_stream_that_goes_quiet_times_out_between_chunks() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_response(sse(then_silence(QUIET_FRAME)));
    let client = client_on(&mock, &sleep, 2);
    let mut stream = block_on(open_stream(&client)).expect("opens");
    let first = block_on(stream.next()).expect("the silence surfaces as an item");
    let err = first.expect_err("a quiet stream");
    assert!(err.is_timeout(), "got {err:?}");
    assert!(
        block_on(stream.next()).is_none(),
        "and then the stream is over"
    );
    assert_eq!(
        mock.requests().len(),
        1,
        "an established stream is never retried"
    );
}

#[test]
fn a_stream_whose_head_never_arrives_times_out_and_is_retried() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_stall().push_response(sse(""));
    let client = client_on(&mock, &sleep, 1);
    let stream = block_on(open_stream(&client)).expect("second attempt opens");
    drop(stream);
    assert_eq!(mock.requests().len(), 2);
    let sleeps = sleep.sleeps();
    assert_eq!(sleeps.len(), 2, "{sleeps:?}");
    assert_eq!(sleeps[0], Client::DEFAULT_TIMEOUT);
    assert!(sleeps[1] <= Client::DEFAULT_MAX_RETRY_DELAY);
}

#[test]
fn mid_stream_failures_keep_the_transport_classification() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_response(sse(Body::from_stream(futures_util::stream::iter([
        Ok(QUIET_FRAME),
        Ok("event: pi"),
        Err(TransportError::timeout("transport's own read timeout")),
    ]))));
    let client = client_on(&mock, &sleep, 2);
    let mut stream = block_on(open_stream(&client)).expect("opens");
    let err = block_on(stream.next())
        .expect("the failure is an item")
        .expect_err("a broken stream");
    assert!(
        err.is_timeout(),
        "a transport-classified timeout stays one, got {err:?}"
    );
    assert!(block_on(stream.next()).is_none());

    mock.push_response(sse(Body::from_stream(futures_util::stream::iter([
        Ok(QUIET_FRAME),
        Err(std::io::Error::other("unclassified failure")),
    ]))));
    let mut stream = block_on(open_stream(&client)).expect("opens");
    let err = block_on(stream.next())
        .expect("the failure is an item")
        .expect_err("a broken stream");
    let err = anthropic::CallError::other(err);
    assert!(is_broken(&err), "got {err:?}");
}
