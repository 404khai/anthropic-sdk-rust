// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;
use anthropic::StreamError;

#[test]
fn server_sent_events_are_the_stream_as_it_came() {
    let frames = [
        ": hello\n\n",
        "event: a\r\nid: 7\r\ndata: 1\r\ndata: 2\r\n\r\n",
        "data: 3\r\r",
    ];
    let bytes = frames
        .concat()
        .into_bytes()
        .into_iter()
        .map(|byte| Ok::<_, std::io::Error>(vec![byte]));
    let events = ServerSentEvents::from_body(Body::from_stream(futures_util::stream::iter(bytes)));
    let events: Vec<ServerSentEvent> =
        block_on(events.map(|event| event.expect("an event")).collect());
    let read: Vec<_> = events
        .iter()
        .map(|event| (event.event(), event.data(), event.as_bytes()))
        .collect();
    let bytes = frames.map(Bytes::from);
    assert_eq!(
        read,
        [
            ("", "", &bytes[0][..]),
            ("a", "1\n2", &bytes[1][..]),
            ("", "3", &bytes[2][..])
        ]
    );

    let written = ServerSentEvent::new("a\n", "1\r\n2");
    assert_eq!(written.as_bytes(), b"event: a\ndata: 1\ndata: 2\n\n");
    assert_eq!(Bytes::from(ServerSentEvent::new("", "")), "data: \n\n");

    let mut cut = ServerSentEvents::from_body(Body::from("data: 1\n\ndata: 2"));
    assert!(block_on(cut.try_next()).expect("whole").is_some());
    assert!(
        matches!(&block_on(cut.try_next()).expect_err("cut off"), StreamError::Connection(e) if e.is_incomplete_body())
    );
    assert!(block_on(cut.next()).is_none());
}

#[test]
fn an_error_in_a_rewritten_stream_reaches_the_reader_as_it_is() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_response(http::Response::new("data: 1"));
    let client = layered(
        &mock,
        &sleep,
        from_fn(|request, next| async move {
            Ok(next
                .run(request)
                .await?
                .map(|body| Body::from_stream(ServerSentEvents::from_body(body))))
        }),
    );
    let mut stream =
        block_on(client.get::<anthropic::streaming::ByteStream>("/v1/items")).expect("a stream");
    let err = block_on(stream.try_next()).expect_err("cut off");
    assert_eq!(
        err.to_string(),
        "connection to api.test failed: the stream ended in the middle of an event"
    );
}

#[test]
fn an_event_too_large_for_a_rewritten_stream_has_the_request_id() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let id = [(REQUEST_ID_HEADER, "req_1")];
    mock.push_response(response(200, &id, "data: 12345\n\n"));
    let client = layered(
        &mock,
        &sleep,
        from_fn(|request, next| async move {
            let rewrite = |body| ServerSentEvents::from_body(body).max_event_bytes(1);
            let response = next.run(request).await?;
            Ok(response.map(|body| Body::from_stream(rewrite(body))))
        }),
    );
    let mut stream =
        block_on(client.get::<anthropic::streaming::ByteStream>("/v1/items")).expect("a stream");
    let err = block_on(stream.try_next()).expect_err("too large");
    assert_eq!(err.request_id(), Some("req_1"));
}

#[test]
fn a_body_that_middleware_reads_is_still_there() {
    let (mock, sleep, log) = (MockHttpClient::new(), InstantSleep::new(), Log::default());
    let reader = |name: &'static str| {
        let log = log.clone();
        from_fn(move |request, next| async move {
            let mut response = next.run(request).await?;
            let body: serde_json::Value = response.body_mut().json().await?;
            log.push(format!("{name} {body}"));
            Ok(response)
        })
    };
    let client = with_middleware(&mock, &sleep)
        .middleware(reader("outer"))
        .middleware(reader("inner"))
        .http_client(mock.clone())
        .async_sleep(sleep.clone())
        .build()
        .expect("client");
    let chunks = ["{\"a\"", ":1}"].map(Ok::<_, std::io::Error>);
    mock.push_response(http::Response::new(Body::from_stream(
        futures_util::stream::iter(chunks),
    )));
    let value: serde_json::Value =
        block_on(client.get("/v1/items")).expect("read by the client too");
    assert_eq!(value["a"], 1);
    assert_eq!(log.lines(), ["inner {\"a\":1}", "outer {\"a\":1}"]);

    mock.push_json(400, ERROR_BODY);
    let err = block_on(answered(call(&client))).expect_err("refused");
    assert_eq!(api_error(&err).raw_body(), ERROR_BODY);
    assert_eq!(log.lines().len(), 4);

    // Not JSON: the middleware's error is the caller's, and nothing is sent again.
    mock.push_json(200, "plain");
    let err = block_on(call(&client)).expect_err("unreadable");
    assert!(
        matches!(&err, CallError::Other(_))
            && err
                .downcast_ref()
                .map(anthropic::error::ParseJsonError::raw_text)
                == Some("plain"),
        "{err:?}"
    );
    assert_eq!(mock.requests().len(), 3);
}

#[test]
fn the_error_of_a_stream_and_an_inner_answer_can_be_read_too() {
    let (mock, sleep, log) = (MockHttpClient::new(), InstantSleep::new(), Log::default());
    let seen = log.clone();
    let client = layered(
        &mock,
        &sleep,
        from_fn(move |request, next| async move {
            let mut response = next.run(request).await?;
            let body = response.body_mut().buffer().await?;
            seen.push(String::from_utf8_lossy(body).into_owned());
            Ok(response)
        }),
    );
    mock.push_json(400, ERROR_BODY);
    let err = block_on(call(&client).raw()).expect_err("refused");
    assert_eq!(api_error(&err).raw_body(), ERROR_BODY);

    let canned = from_fn(|_, _| async { Ok(http::Response::new(Body::from(OK))) });
    block_on(answered(call(&client).middleware(canned))).expect("answered");
    assert_eq!(log.lines(), [ERROR_BODY, OK]);
    assert_eq!(mock.requests().len(), 1);
}

#[test]
fn a_body_that_breaks_off_in_middleware_fails_for_every_reader() {
    let broken = || {
        let chunks = [Ok("{"), Err(std::io::Error::other("reset"))];
        http::Response::new(Body::from_stream(futures_util::stream::iter(chunks)))
    };
    for passes_it_on in [true, false] {
        let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
        mock.push_response(broken()).push_response(broken());
        let client = layered(
            &mock,
            &sleep,
            from_fn(move |request, next| async move {
                let mut response = next.run(request).await?;
                match response.body_mut().buffer().await {
                    Err(error) if passes_it_on => Err(error.into()),
                    _ => Ok(response),
                }
            }),
        );
        let err = block_on(answered(call(&client))).expect_err("broken");
        assert!(
            matches!(&err, CallError::Connection(e) if e.is_incomplete_body()),
            "{err:?}"
        );
        assert!(
            err.to_string().starts_with("connection to api.test failed"),
            "{err}"
        );
        assert_eq!(mock.requests().len(), 2, "one retry");
    }
}

#[test]
fn a_body_that_middleware_reads_has_the_limits_and_the_errors_of_its_request() {
    let reads = from_fn(|request, next| async move {
        let mut response = next.run(request).await?;
        response.body_mut().buffer().await?;
        Ok(response)
    });
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let client = layered(&mock, &sleep, reads);
    mock.push_response(http::Response::new(then_silence("{")))
        .push_response(http::Response::new(then_silence("{")));
    let err = block_on(call(&client).raw()).expect_err("silence");
    assert!(err.is_timeout(), "{err:?}");

    for raw in [false, true] {
        let chunks = [Ok("{"), Err(std::io::Error::other("reset"))];
        let body = Body::from_stream(futures_util::stream::iter(chunks));
        mock.push_response(response(200, &[("x-should-retry", "false")], body));
        let err = if raw {
            block_on(call(&client).raw()).expect_err("broken")
        } else {
            block_on(call(&client)).expect_err("broken")
        };
        assert!(
            matches!(&err, CallError::Connection(e) if e.is_incomplete_body())
                && !err.is_retryable(),
            "{err:?}"
        );
    }
    assert_eq!(mock.requests().len(), 4);

    // A stream of a middleware's own has the read timeout too.
    let own = with_middleware(&mock, &sleep)
        .middleware(from_fn(|request, next| async move {
            let mut events = ServerSentEvents::from_body(next.run(request).await?.into_body());
            events.try_next().await.map_err(CallError::other)?;
            Err(CallError::other("unreachable"))
        }))
        .middleware(from_fn(|_request, _next| async move {
            Ok(http::Response::new(then_silence("data")))
        }))
        .http_client(mock.clone())
        .async_sleep(sleep.clone())
        .build()
        .expect("client");
    let err = block_on(call(&own).raw()).expect_err("silence");
    assert!(err.is_timeout() && err.is_retryable(), "{err:?}");
}

#[test]
fn middleware_sees_the_events_of_a_stream_as_they_are_read() {
    let (mock, sleep, log) = (MockHttpClient::new(), InstantSleep::new(), Log::default());
    let seen = log.clone();
    let client = layered(
        &mock,
        &sleep,
        from_fn(move |request, next| async move {
            let response = next.run(request).await?;
            Ok(middleware::inspect_events(
                response,
                move |event: serde_json::Value| {
                    seen.push(event.to_string());
                },
            ))
        }),
    );
    let events = [
        event("known", "1"),
        event("known", "2"),
        event("known", "{"),
    ]
    .concat();
    let (first, rest) = leak(events).split_at(event("known", "1").len() + 2);
    let chunks = [first, rest];
    let body = Body::from_stream(futures_util::stream::iter(
        chunks.map(Ok::<_, std::io::Error>),
    ));
    let response =
        http::Response::builder().header("content-type", "text/event-stream; charset=utf-8");
    mock.push_response(response.body(body).expect("a response"));
    let mut stream =
        block_on(client.get::<anthropic::streaming::ByteStream>("/v1/items")).expect("a stream");
    assert!(log.lines().is_empty());
    for (chunk, seen) in chunks.into_iter().zip([1, 2]) {
        assert_eq!(
            block_on(stream.try_next())
                .expect("a chunk")
                .expect("as it came"),
            chunk
        );
        assert_eq!(log.lines().len(), seen);
    }
    assert_eq!(log.lines(), ["1", "2"]);

    mock.push_json(200, OK);
    block_on(answered(call(&client))).expect("not a stream");
    assert_eq!(log.lines().len(), 2);
}

#[test]
fn an_event_stream_is_readable_unless_it_is_compressed() {
    for (encoding, is_readable) in [("identity", true), ("Identity", true), ("gzip", false)] {
        let headers = [
            ("content-type", "text/event-stream"),
            ("content-encoding", encoding),
        ];
        let stream = response(200, &headers, Body::empty());
        assert_eq!(middleware::is_event_stream(&stream), is_readable);
    }
}

#[test]
fn middleware_does_not_see_an_event_that_a_break_left_undecided() {
    let log = Log::default();
    let seen = log.clone();
    // Only what follows a CR tells whether it ends the event.
    let text = leak(event("known", "1").replace('\n', "\r"));
    let stream = response(
        200,
        &[("content-type", "text/event-stream")],
        broken_after(text),
    );
    let stream = middleware::inspect_events(stream, move |event: serde_json::Value| {
        seen.push(event.to_string());
    });
    assert_eq!(block_on(stream.into_body().into_stream().count()), 2);
    assert!(log.lines().is_empty());
}

#[test]
fn a_body_that_stalls_below_middleware_has_timed_out_and_is_retried() {
    let (mock, sleep, log) = (MockHttpClient::new(), InstantSleep::new(), Log::default());
    mock.push_response(http::Response::new(then_silence("{")))
        .push_json(200, OK);
    let client = layered(&mock, &sleep, log.layer("only"));
    block_on(answered(call(&client))).expect("the retry succeeds");
    // The middleware gets a response before its body is there.
    assert_eq!(log.lines(), ["only in", "only 200", "only in", "only 200"]);
    assert_eq!(mock.requests().len(), 2);
}

#[test]
fn a_stream_below_middleware_outlives_the_requests_timeout() {
    let (mock, log) = (MockHttpClient::new(), Log::default());
    let late = futures_util::stream::once(yield_times(1)).map(|()| Ok::<_, std::io::Error>("late"));
    mock.push_response(http::Response::new(Body::from_stream(late)));
    let limit = Duration::from_secs(3);
    let only_the_timeout_fires = anthropic::transport::sleep_fn(move |duration| {
        yield_times(if duration == limit { 0 } else { usize::MAX })
    });
    let client = with_middleware(&mock, &InstantSleep::new())
        .timeout(limit)
        .read_timeout(limit * 2)
        .middleware(log.layer("only"))
        .http_client(mock.clone())
        .async_sleep(only_the_timeout_fires)
        .build()
        .expect("client");
    let response = block_on(call(&client).raw()).expect("a head");
    assert_eq!(block_on(response.text()).expect("all of it"), "late");
}

#[test]
fn a_middleware_that_reads_a_body_gets_the_requests_own_timeout() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let seen = Arc::new(Mutex::new(String::new()));
    let log = seen.clone();
    mock.push_response(http::Response::new(then_silence("{")));
    let client = with_middleware(&mock, &sleep)
        .max_retries(0)
        .timeout(Duration::from_secs(3))
        .middleware(from_fn(move |request, next| {
            let log = log.clone();
            async move {
                let response = next.run(request).await?;
                let error = response.into_body().bytes().await.expect_err("it stalls");
                *log.lock().expect("log") = error.to_string();
                Err(CallError::other("gave up"))
            }
        }))
        .http_client(mock.clone())
        .async_sleep(sleep.clone())
        .build()
        .expect("client");
    block_on(answered(call(&client))).expect_err("gave up");
    assert_eq!(
        *seen.lock().expect("log"),
        "request to api.test timed out after 3s"
    );
}

#[test]
fn a_raw_response_comes_through_middleware_with_its_body_unread() {
    let (mock, sleep, log) = (MockHttpClient::new(), InstantSleep::new(), Log::default());
    mock.push_response(redirect(307, "https://elsewhere.test/x"))
        .push_json(200, OK);
    let client = layered(&mock, &sleep, log.layer("only"));
    let response = block_on(call(&client).raw()).expect("a head");
    assert_eq!(log.lines(), ["only in", "only 200"]);
    assert_eq!(block_on(response.text()).expect("text"), OK);
    // The redirect left the origin.
    let hop = &mock.requests()[1];
    assert_eq!(hop.header(CREDENTIAL_HEADER), None, "below middleware too");
    assert_eq!(hop.options.read_timeout, Some(Client::DEFAULT_TIMEOUT));
}
