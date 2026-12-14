// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The forms of a result.

use std::sync::atomic::AtomicU32;

use anthropic::{StreamError, error::BodyError, middleware};

use super::*;

#[tokio::test]
async fn raw_exposes_the_head_and_leaves_the_body_unread() {
    let (client, mock, _) = mocked(builder());
    mock.push_json(500, "{}")
        .push_response(response(307, &[("location", "/y?secret=1")], ""));
    mock.push_response(response(201, &[("x-a", "1")], chunks(&["[1,", "2]"])));
    let raw = client.post::<Vec<u32>>("/x").raw().await.expect("a head");
    assert_eq!(
        (
            raw.status().as_u16(),
            raw.header("x-a"),
            raw.retries_taken()
        ),
        (201, Some("1"), 1)
    );
    assert_eq!(
        (raw.method().as_str(), raw.url(), raw.version()),
        (
            "POST",
            "https://api.test/y?secret=1",
            http::Version::HTTP_11
        )
    );
    assert_eq!(raw.parse().await.expect("the body"), [1, 2]);

    mock.push_response(response(200, &[("x-a", "1")], chunks(&["a", "b"])));
    let native = http::Response::<Body>::from(client.get::<()>("/x").raw().await.expect("a head"));
    assert_eq!(native.headers()["x-a"], "1");
    assert_eq!(native.into_body().bytes().await.expect("the body"), "ab");
}

#[tokio::test]
async fn text_is_a_string_for_a_type_that_takes_one() {
    let (client, mock, _) = mocked(builder());
    for _ in 0..4 {
        mock.push_response(response(
            200,
            &[("content-type", "text/plain; charset=utf-8")],
            "[1]",
        ));
    }
    assert_eq!(client.get::<String>("/x").await.expect("text"), "[1]");
    assert_eq!(client.get::<Value>("/x").await.expect("text"), "[1]");
    assert_eq!(client.get::<Vec<u32>>("/x").await.expect("JSON"), [1]);
    let raw = client.get::<()>("/x").raw().await.expect("a head");
    assert_eq!(raw.json::<Value>().await.expect("JSON"), json!([1]));

    mock.push_response(response(
        200,
        &[("content-type", "application/binary")],
        "[1]",
    ));
    assert_eq!(client.get::<Value>("/x").await.expect("JSON"), json!([1]));
}

#[tokio::test]
async fn text_can_name_a_variant_of_an_enum() {
    #[derive(Debug, PartialEq, serde::Deserialize)]
    enum Health {
        Up,
        Down,
    }
    let (client, mock, _) = mocked(builder());
    mock.push_response(response(200, &[("content-type", "text/plain")], "Down"));
    assert_eq!(
        client.get::<Health>("/x").await.expect("text"),
        Health::Down
    );
}

#[tokio::test]
async fn text_can_name_the_only_variant_of_an_enum() {
    #[derive(Debug, PartialEq, serde::Deserialize)]
    enum Health {
        Up,
    }
    let (client, mock, _) = mocked(builder());
    mock.push_response(response(200, &[("content-type", "text/plain")], "Up"));
    assert_eq!(client.get::<Health>("/x").await.expect("text"), Health::Up);
}

#[tokio::test]
async fn no_content_is_null_whatever_its_content_type() {
    let (client, mock, _) = mocked(builder());
    for _ in 0..3 {
        mock.push_response(response(204, &[("content-type", "text/html")], ""));
    }
    let nothing = client.delete::<Value>("/x").await;
    assert_eq!(nothing.expect("null"), Value::Null);
    let nothing = client.delete::<Option<String>>("/x").await;
    assert_eq!(nothing.expect("none"), None);
    assert_eq!(client.delete::<String>("/x").await.expect("text"), "");
}

#[tokio::test]
async fn an_error_body_under_a_success_status_is_an_api_error() {
    let body = r#"{"type":"error","error":{"type":"busy"}}"#;
    let (client, mock, _) = mocked(builder());
    mock.push_json(200, body).push_json(200, body);
    match client.get::<u32>("/x").await {
        Err(CallError::Api(error)) => {
            assert_eq!((error.status().as_u16(), error.raw_body()), (200, body));
        }
        other => panic!("{other:?}"),
    }
    let value = client.get::<Value>("/x").await.expect("any JSON");
    assert_eq!(value["type"], "error");

    mock.push_json(200, r#"{"type":"error","error":"busy"}"#);
    let error = client.get::<u32>("/x").await.expect_err("no number");
    assert!(matches!(error, CallError::Decode(_)), "{error:?}");
}

#[tokio::test]
async fn unit_accepts_any_body_and_a_bom_is_skipped() {
    let (client, mock, _) = mocked(builder());
    mock.push_json(200, r#"{"id":"a"}"#).push_json(200, "ok");
    client.delete::<()>("/x").await.expect("an object");
    client.delete::<()>("/x").await.expect("not JSON");

    mock.push_json(200, "\u{feff}1");
    assert_eq!(client.get::<u32>("/x").await.expect("a number"), 1);
    let lines = JsonlStream::<u32>::from_jsonl("\u{feff}1\n2");
    assert_eq!(lines.try_collect::<Vec<_>>().await.expect("lines"), [1, 2]);
}

/// Whether the JSON can be read as a response, a body, an event and a line.
async fn is_read(json: &str) -> [bool; 4] {
    let (client, mock, _) = mocked(builder());
    mock.push_json(200, json.to_owned());
    let mut body = Body::from(json.to_owned());
    let mut events = EventStream::<Value>::from_sse(support::event("known", json));
    let mut lines = JsonlStream::<Value>::from_jsonl(json.to_owned());
    [
        client.get::<Value>("/x").await.is_ok(),
        body.json::<Value>().await.is_ok(),
        events.try_next().await.is_ok(),
        lines.try_next().await.is_ok(),
    ]
}

/// JSON that is too deep, or has a key that serde_json reserves.
fn odd_json() -> [String; 3] {
    [
        format!("{}{}", "[".repeat(100_000), "]".repeat(100_000)),
        format!("{}1{}", r#"{"a":"#.repeat(100_000), "}".repeat(100_000)),
        r#"{"a":[{"$serde_json::private::RawValue":"1"}]}"#.to_owned(),
    ]
}

#[tokio::test]
async fn odd_json_is_refused_for_a_type_of_the_caller() {
    assert_eq!(is_read("[1]").await, [true; 4]);
    for odd in odd_json() {
        assert_eq!(is_read(&odd).await, [false; 4], "{odd:.40}");
    }
}

#[tokio::test]
async fn an_error_body_of_odd_json_is_an_api_error_that_can_be_shown() {
    for odd in odd_json() {
        let (client, mock, _) = mocked(builder());
        mock.push_json(400, format!(r#"{{"error":{odd}}}"#));

        let error = client.get::<Value>("/x").await.expect_err("an error");

        assert_eq!(status_of(&error), Some(400), "{odd:.40}");
        assert!(format!("{error} {error:?} {error:#?}").contains("400"));
    }
}

#[tokio::test]
async fn the_client_limits_the_length_of_a_line() {
    let (client, mock, _) = mocked(builder().max_event_bytes(2));
    mock.push_response(response(200, &[], chunks(&["12", "\n123", "\n"])));
    let mut lines: JsonlStream<u32> = client.get("/x").await.expect("a stream");
    assert_eq!(lines.try_next().await.expect("short enough"), Some(12));
    assert!(matches!(
        lines.try_next().await,
        Err(StreamError::Decode(_))
    ));
}

#[tokio::test]
async fn a_response_at_the_size_limit_is_read() {
    let (client, mock, _) = mocked(builder().max_response_bytes(4));
    mock.push_response(response(200, &[], chunks(&["12", "34"])));
    assert_eq!(client.get::<u32>("/x").await.expect("it fits"), 1234);
}

#[tokio::test]
async fn a_response_above_the_size_limit_fails_without_a_retry() {
    let (client, mock, _) = mocked(builder().max_response_bytes(3));
    mock.push_response(response(200, &[], chunks(&["12", "34"])));
    let Err(CallError::Decode(error)) = client.get::<u32>("/x").await else {
        panic!("not a decode error");
    };
    assert!(error.to_string().contains("limit of 3 bytes"));
    assert!(error.is_too_large());
    assert_eq!(mock.requests().len(), 1);
}

#[tokio::test]
async fn the_size_limit_applies_to_parsing_a_raw_response() {
    let (client, mock, _) = mocked(builder().max_response_bytes(3));
    mock.push_response(response(200, &[], chunks(&["12", "34"])));
    let raw = client.get::<u32>("/x").raw().await.expect("a response");
    let Err(StreamError::Decode(error)) = raw.parse().await else {
        panic!("not a decode error");
    };
    assert!(error.is_too_large());
}

#[tokio::test]
async fn an_error_body_is_read_up_to_one_mebibyte() {
    let (client, mock, _) = mocked(builder());
    let long = stream::repeat("x".repeat(1000)).take(2_000);
    let body = Body::from_stream(long.map(Ok::<_, std::io::Error>));
    mock.push_response(response(400, &[], body));
    let Err(CallError::Api(error)) = client.get::<u32>("/x").await else {
        panic!("not an API error");
    };
    assert_eq!(error.raw_body().len(), 1 << 20);
}

#[tokio::test]
async fn a_byte_order_mark_before_lines_can_come_in_pieces() {
    let pieces: [&[u8]; 3] = [b"\xef\xbb", b"\xbf", b"1\n2\n"];
    let body = Body::from_stream(stream::iter(pieces).map(Ok::<_, std::io::Error>));
    let lines = JsonlStream::<u32>::from_jsonl(body);
    assert_eq!(lines.try_collect::<Vec<_>>().await.expect("lines"), [1, 2]);
}

#[tokio::test]
async fn the_client_limits_the_size_of_an_unfinished_event() {
    let whole = support::event("known", "1");
    let unfinished = leak(whole.trim_end().to_owned());
    for (limit, fits) in [(unfinished.len(), true), (unfinished.len() - 1, false)] {
        let (client, mock, _) = mocked(builder().max_event_bytes(limit));
        mock.push_response(response(200, &[], chunks(&[unfinished, "\n\n"])));
        let mut events: EventStream<u32> = client.get("/x").await.expect("a stream");
        assert_eq!(events.try_next().await.ok(), fits.then_some(Some(1)));
    }
}

#[tokio::test]
async fn an_event_over_the_limit_has_the_head_of_its_response() {
    let (client, mock, _) = mocked(builder().max_event_bytes(1));
    mock.push_response(response(201, &[("x-trace", "t")], "data: 12345"));
    let mut events: EventStream<u32> = client.get("/x").await.expect("a stream");
    let Err(StreamError::Decode(error)) = events.try_next().await else {
        panic!("not a decode error");
    };
    assert_eq!(error.status(), 201);
    assert_eq!(error.header("x-trace"), Some("t"));
}

#[tokio::test]
async fn a_middleware_inspects_events_up_to_the_clients_limit() {
    let whole = support::event("known", "1");
    let unfinished = leak(whole.trim_end().to_owned());
    let (size, whole) = (unfinished.len(), leak(whole));
    for (limit, pieces, expected) in [
        (size, [unfinished, "\n\n"], 1),
        (size - 1, [unfinished, "\n\n"], 0),
        (size, [whole, ""], 1),
        (size - 1, [whole, ""], 0),
    ] {
        let seen = Arc::new(AtomicU32::new(0));
        let sum = seen.clone();
        let inspecting = from_fn(move |request, next| async move {
            let response = next.run(request).await?;
            Ok(middleware::inspect_events(response, move |event: u32| {
                sum.fetch_add(event, Ordering::Relaxed);
            }))
        });
        let (client, mock, _) = mocked(builder().max_event_bytes(limit).middleware(inspecting));
        let headers = [("content-type", "text/event-stream")];
        mock.push_response(response(200, &headers, chunks(&pieces)));
        let bytes: ByteStream = client.get("/x").await.expect("a stream");
        bytes.bytes().await.expect("the body");
        assert_eq!(seen.load(Ordering::Relaxed), expected);
    }
}

#[tokio::test]
async fn a_forwarded_response_has_the_limit_of_the_outer_client() {
    let (inner, inner_mock, _) = mocked(builder().max_event_bytes(2));
    inner_mock.push_json(200, "null").push_json(200, "null");
    for raw in [true, false] {
        let inner = inner.clone();
        let forward = from_fn(move |_, _| async move {
            let call = inner.get::<()>("/x");
            let response = if raw {
                call.raw().await?.into()
            } else {
                call.with_response().await?.map(Body::from)
            };
            Ok(response.map(|_| chunks(&["123", "\n"])))
        });
        let (client, ..) = mocked(builder().middleware(forward));
        let mut lines: JsonlStream<u32> = client.get("/x").await.expect("a stream");
        assert_eq!(lines.try_next().await.expect("a short line"), Some(123));
    }
}

#[tokio::test]
async fn a_copy_can_lift_the_limit_on_a_line() {
    let (client, mock, _) = mocked(builder().max_event_bytes(2));
    let copy = client.to_builder().max_event_bytes(None).build();
    mock.push_response(response(200, &[], chunks(&["123", "\n"])));
    let mut lines: JsonlStream<u32> = copy.expect("a client").get("/x").await.expect("a stream");
    assert_eq!(lines.try_next().await.expect("no limit"), Some(123));
}

#[tokio::test]
async fn a_page_in_place_of_events_is_an_error_unless_it_has_events() {
    let (client, mock, _) = mocked(builder());
    for (body, expected) in [
        ("<html>\n\n".to_owned(), None),
        (support::event("known", "1"), Some(vec![1])),
    ] {
        mock.push_response(response(200, &[("content-type", "text/html")], body));
        let events: EventStream<u32> = client.get("/x").await.expect("a stream");
        assert_eq!(events.try_collect::<Vec<_>>().await.ok(), expected);
    }
}

#[tokio::test]
async fn dropping_a_raw_response_drops_its_body() {
    let (client, mock, _) = mocked(builder());
    let held = Arc::new(());
    let in_body = held.clone();
    let body = stream::pending().map(move |()| Ok::<_, std::io::Error>(format!("{in_body:?}")));
    mock.push_response(response(200, &[], Body::from_stream(body)));
    let raw = client.get::<()>("/x").raw().await.expect("a head");
    assert_eq!(Arc::strong_count(&held), 2);
    drop(raw);
    assert_eq!(Arc::strong_count(&held), 1);
}

#[tokio::test]
async fn raw_yields_unparsed_events() {
    let (client, mock, _) = mocked(builder());
    let body = ": hello\nevent: ping\ndata: {}\n\ndata: 1\n\n";
    mock.push_response(response(
        200,
        &[("content-type", "text/event-stream")],
        body,
    ));
    let raw = client
        .get::<EventStream<u32>>("/x")
        .raw()
        .await
        .expect("a head");
    let events: Vec<_> = raw.into_events().try_collect().await.expect("events");
    let bytes: Vec<u8> = events
        .iter()
        .flat_map(|event| event.as_bytes().to_vec())
        .collect();
    assert_eq!(bytes, body.as_bytes());
}

#[tokio::test]
async fn a_scripted_stream_can_break_off_after_its_events() {
    let (client, mock, _) = mocked(builder());
    let name = "known";
    mock.push_events_then_error([(name, 1)], TransportError::io("reset"));
    let mut events = client.get::<EventStream<u32>>("/x").await.expect("a head");
    assert_eq!(events.try_next().await.expect("an event"), Some(1));
    let error = events.try_next().await.expect_err("the break");
    assert!(
        matches!(&error, StreamError::Connection(e) if e.is_incomplete_body()),
        "{error:?}"
    );
}

#[tokio::test]
async fn raw_works_on_calls_that_stream() {
    let (client, mock, _) = mocked(builder());
    let name = "known";
    mock.push_events([(name, 1), (name, 2)])
        .push_events([("a", 1)]);
    let raw = client
        .get::<EventStream<u32>>("/x")
        .raw()
        .await
        .expect("a head");
    assert_eq!(
        mock.last_request().header("accept"),
        Some("text/event-stream")
    );
    let events: Vec<u32> = raw
        .parse()
        .await
        .expect("a stream")
        .try_collect()
        .await
        .expect("events");
    assert_eq!(events, [1, 2]);
    let raw = client
        .get::<EventStream<u32>>("/x")
        .raw()
        .await
        .expect("a head");
    assert_eq!(raw.text().await.expect("text"), "event: a\ndata: 1\n\n");

    mock.push_response(response(200, &[], "1\n2\n"));
    let lines = client
        .get::<JsonlStream<u32>>("/x")
        .raw()
        .await
        .expect("a head")
        .parse()
        .await
        .expect("a stream");
    assert_eq!(lines.try_collect::<Vec<_>>().await.expect("lines"), [1, 2]);
}

#[tokio::test]
async fn with_response_retries_a_broken_body_and_raw_does_not() {
    let (client, mock, _) = mocked(builder());
    mock.push_response(response(200, &[], broken_after("[1")))
        .push_response(response(201, &[("x-a", "1")], "[1]"));
    let both = client
        .get::<Vec<u32>>("/x")
        .with_response()
        .await
        .expect("retried");
    assert_eq!(
        (both.status().as_u16(), &both.headers()["x-a"], both.body()),
        (201, &"1".parse().expect("a value"), &vec![1])
    );

    mock.push_response(response(200, &[], broken_after("[1")));
    let raw = client.get::<Vec<u32>>("/x").raw().await.expect("a head");
    assert!(matches!(raw.parse().await, Err(StreamError::Connection(_))));
    assert_eq!(mock.requests().len(), 3);
}

#[tokio::test]
async fn a_broken_stream_after_a_one_shot_body_is_not_retryable() {
    let (client, mock, _) = mocked(builder());
    for (body, retryable) in [(Body::from("a"), true), (chunks(&["a"]), false)] {
        mock.push_response(response(200, &[], broken_after("[1")));
        let call = client.post::<ByteStream>("/x").body("text/plain", body);
        let error = call.await.expect("a head").bytes().await;
        assert_eq!(error.expect_err("broken").is_retryable(), retryable);
    }
}

#[tokio::test]
async fn with_response_keeps_the_version_and_the_extensions() {
    let (client, mock, _) = mocked(builder());
    let mut over_http_2 = response(200, &[], "1");
    *over_http_2.version_mut() = http::Version::HTTP_2;
    over_http_2.extensions_mut().insert(7_u8);
    mock.push_response(over_http_2);
    let both = client.get::<u32>("/x").with_response().await;
    let both = both.expect("an answer");
    assert_eq!(both.version(), http::Version::HTTP_2);
    assert_eq!(both.extensions().get(), Some(&7_u8));
}

#[tokio::test]
async fn an_empty_body_reads_as_null() {
    let (client, mock, _) = mocked(builder());
    for body in ["", " \r\n", "", "", "{}"] {
        mock.push_response(response(
            200,
            &[(support::REQUEST_ID_HEADER, "req_1")],
            body,
        ));
    }
    client.get::<()>("/x").await.expect("nothing");
    assert_eq!(
        client.get::<Option<u32>>("/x").await.expect("nothing"),
        None
    );
    assert_eq!(
        client
            .get::<()>("/x")
            .raw()
            .await
            .expect("a head")
            .json::<Value>()
            .await
            .expect("null"),
        Value::Null
    );
    for expected in ["the response body is empty", "expected a sequence"] {
        let error = client.get::<Vec<u32>>("/x").await.expect_err("no list");
        assert!(error.to_string().contains(expected), "{error}");
        assert_eq!(error.request_id(), Some("req_1"));
    }
}

#[tokio::test]
async fn bytes_that_are_not_utf8_are_replaced() {
    let (client, mock, _) = mocked(builder());
    mock.push_response(response(200, &[], &b"\"a\xff\""[..]))
        .push_response(response(200, &[], &b"a\xff"[..]));
    assert_eq!(
        client.get::<String>("/x").await.expect("a string"),
        "a\u{fffd}"
    );
    assert_eq!(
        client
            .get::<ByteStream>("/x")
            .await
            .expect("a head")
            .text()
            .await
            .expect("text"),
        "a\u{fffd}"
    );
}

#[cfg(feature = "rt-tokio")]
#[tokio::test]
async fn a_download_is_an_async_reader() {
    use tokio::io::{AsyncBufReadExt, AsyncReadExt};

    let (client, mock, _) = mocked(builder());
    mock.push_response(response(200, &[], chunks(&["a", "", "b\nc", "d\n"])))
        .push_response(response(200, &[], broken_after("ab")));
    let mut lines = client
        .get::<ByteStream>("/x")
        .await
        .expect("a head")
        .into_async_read()
        .lines();
    assert_eq!(
        lines.next_line().await.expect("a line").as_deref(),
        Some("ab")
    );
    assert_eq!(
        lines.next_line().await.expect("a line").as_deref(),
        Some("cd")
    );
    assert_eq!(lines.next_line().await.expect("the end"), None);

    let mut reader = client
        .get::<ByteStream>("/x")
        .await
        .expect("a head")
        .into_async_read();
    let mut one = [0];
    reader.read_exact(&mut one).await.expect("a byte");
    let error = reader
        .read_to_end(&mut Vec::new())
        .await
        .expect_err("broken");
    assert!(
        error.get_ref().is_some_and(|inner| inner.is::<BodyError>()),
        "{error:?}"
    );
    assert_eq!(error.kind(), std::io::ErrorKind::UnexpectedEof);
    assert!(reader.read(&mut one).await.is_err(), "not the end");
}

#[cfg(feature = "rt-tokio")]
#[tokio::test]
async fn an_async_reader_consumes_no_more_than_its_buffer() {
    use tokio::io::AsyncBufReadExt;

    let mut reader = ByteStream::from_body(chunks(&["ab", "c"])).into_async_read();
    assert_eq!(reader.fill_buf().await.expect("a chunk"), b"ab");
    reader.consume(3);
    assert_eq!(reader.fill_buf().await.expect("a chunk"), b"c");
}

#[tokio::test]
async fn a_scripted_json_answer_says_that_it_is_json() {
    let (client, mock, _) = mocked(builder());
    mock.push_json(200, "1");
    let raw = client.get::<u32>("/x").raw().await.expect("a head");
    assert_eq!(raw.header("content-type"), Some("application/json"));
}

#[tokio::test]
async fn a_body_that_breaks_under_a_middleware_names_the_host_of_the_call() {
    let (client, mock, _) = mocked(builder().max_retries(0).middleware(from_fn(
        |request, next| async move {
            let mut response = next.run(request).await?;
            response.body_mut().buffer().await?;
            Ok(response)
        },
    )));
    mock.push_response(response(200, &[], broken_after("[1")));
    let error = client.get::<Value>("/x").await.expect_err("broken");
    assert!(
        matches!(&error, CallError::Connection(error) if error.host() == Some("api.test")),
        "{error:?}"
    );

    let error = broken_after("[1").buffer().await.expect_err("broken");
    assert!(
        matches!(&error, BodyError::Connection(error) if error.host().is_none()),
        "{error:?}"
    );
}

/// How many items come, each from a stream that says it is not over.
async fn count_until_terminated(mut items: impl stream::FusedStream + Unpin) -> usize {
    let mut count = 0;
    while !items.is_terminated() && items.next().await.is_some() {
        count += 1;
    }
    assert!(items.is_terminated() && items.next().await.is_none());
    count
}

#[tokio::test]
async fn a_stream_is_terminated_after_its_last_item_and_not_before() {
    let events = || Body::from(support::event("known", "1").repeat(2));
    let lines = || Body::from("1\n2\n");
    let (client, mock, _) = mocked(builder());
    mock.push_response(response(200, &[], lines()));
    let counts = [
        count_until_terminated(EventStream::<u32>::from_sse(events())).await,
        count_until_terminated(EventStream::<u32>::from_jsonl(lines())).await,
        count_until_terminated(anthropic::streaming::ServerSentEvents::from_body(events())).await,
        count_until_terminated(client.get::<JsonlStream<u32>>("/x").await.expect("a head")).await,
    ];
    assert_eq!(counts, [2; 4]);
}

/// `futures::select!` passes over a terminated stream, so it would never see the end.
#[tokio::test]
async fn a_stream_is_not_terminated_before_it_has_returned_its_end() {
    async fn ends_in_the_open(mut items: impl stream::FusedStream + Unpin) -> bool {
        items.next().await.is_some() && !items.is_terminated() && items.next().await.is_none()
    }
    let event = || support::event("known", "1").replace('\n', "\r");
    let events = anthropic::streaming::ServerSentEvents::from_body(event());
    assert!(ends_in_the_open(events).await);
    assert!(ends_in_the_open(EventStream::<u32>::from_sse(event())).await);
    assert!(ends_in_the_open(EventStream::<u32>::from_jsonl("1")).await);
    assert!(ends_in_the_open(JsonlStream::<u32>::from_jsonl("1")).await);
}

#[tokio::test]
async fn a_page_in_place_of_events_that_breaks_has_that_error_alone() {
    let (client, mock, _) = mocked(builder());
    let body = broken_after("<html>");
    mock.push_response(response(200, &[("content-type", "text/html")], body));
    let events: EventStream<u32> = client.get("/x").await.expect("a stream");
    assert_eq!(count_until_terminated(events).await, 1);
}

#[tokio::test]
async fn an_error_event_under_another_media_type_is_the_only_error() {
    let (client, mock, _) = mocked(builder());
    let body = support::event(ERROR_EVENT, ERROR_BODY);
    mock.push_response(response(200, &[("content-type", "text/html")], body));
    let events: EventStream<u32> = client.get("/x").await.expect("a stream");
    assert_eq!(count_until_terminated(events).await, 1);
}

#[tokio::test]
async fn a_body_that_ends_inside_a_byte_order_mark_is_a_line_that_cannot_be_read() {
    let mut lines = JsonlStream::<u32>::from_jsonl(b"\xef\xbb".to_vec());
    assert!(matches!(
        lines.try_next().await,
        Err(StreamError::Decode(_))
    ));
    assert_eq!(count_until_terminated(lines).await, 0);
}

#[tokio::test]
async fn unparsed_events_have_a_limit_that_none_lifts() {
    for (limit, fits) in [(Some(2), false), (None, true)] {
        let body = chunks(&["data: 1", "\n\n"]);
        let events = anthropic::streaming::ServerSentEvents::from_body(body);
        let mut events = events.max_event_bytes(0).max_event_bytes(limit);
        assert_eq!(events.try_next().await.is_ok(), fits);
    }
}

#[tokio::test]
async fn unparsed_events_of_a_body_that_breaks_are_worth_a_retry() {
    let body = broken_after("data: 1\n");
    let mut events = anthropic::streaming::ServerSentEvents::from_body(body);
    let error = events.try_next().await.expect_err("the break");
    assert!(error.is_retryable(), "{error:?}");
}

#[tokio::test]
async fn an_error_without_a_host_gains_none_in_a_stream_built_on_its_stream() {
    let saved = || EventStream::<u32>::from_jsonl(broken_after("1"));
    let mut copy = EventStream::<u32>::from_jsonl(Body::from_stream(saved().into_jsonl()));
    let original = saved().try_next().await.expect_err("the break");
    let passed_on = copy.try_next().await.expect_err("the break");
    assert_eq!(passed_on.to_string(), original.to_string());
}

#[tokio::test]
async fn the_read_timer_is_dropped_when_the_body_ends() {
    let timers = Arc::new(());
    let held = timers.clone();
    let never = sleep_fn(move |_| {
        let held = held.clone();
        async move {
            let _held = held;
            std::future::pending::<()>().await;
        }
    });
    let mock = MockHttpClient::new();
    let client = builder()
        .http_client(mock.clone())
        .async_sleep(never)
        .build()
        .expect("a client");
    let late = stream::once(async {
        tokio::task::yield_now().await;
        Ok::<_, std::io::Error>("x")
    });
    mock.push_response(response(200, &[], Body::from_stream(late)));
    let mut bytes: ByteStream = client.get("/x").await.expect("a head");
    let idle = Arc::strong_count(&timers);
    bytes.try_next().await.expect("a chunk");
    assert_eq!(Arc::strong_count(&timers), idle + 1);
    assert_eq!(bytes.try_next().await.expect("the end"), None);
    assert_eq!(Arc::strong_count(&timers), idle);
}

#[tokio::test]
async fn a_byte_order_mark_alone_is_an_empty_event_stream() {
    let mut events = EventStream::<u32>::from_sse("\u{feff}");
    assert_eq!(events.try_next().await.expect("a clean end"), None);
}

#[tokio::test]
async fn a_line_that_cannot_be_read_is_kept_without_its_line_breaks() {
    let mut lines = EventStream::<u32>::from_jsonl("1\r\nx\r\n");
    assert_eq!(lines.try_next().await.expect("a line"), Some(1));
    let error = lines.try_next().await.expect_err("not JSON");
    assert!(
        matches!(&error, StreamError::Decode(error) if error.raw_body() == "x"),
        "{error:?}"
    );
}

#[cfg(feature = "rt-tokio")]
#[tokio::test(start_paused = true)]
async fn a_timer_that_is_set_again_has_only_the_rest_of_the_read_timeout() {
    let limit = Duration::from_secs(10);
    let timers = Arc::new(Mutex::new(Vec::new()));
    let record = timers.clone();
    let mock = MockHttpClient::new();
    let sleep = sleep_fn(move |duration| {
        record.lock().expect("timers").push(duration);
        tokio::time::sleep(duration)
    });
    let client = builder().read_timeout(limit);
    let client = client
        .http_client(mock.clone())
        .async_sleep(sleep)
        .build()
        .expect("a client");
    let late = stream::once(tokio::time::sleep(limit / 2)).map(|()| Ok::<_, std::io::Error>("a"));
    let body = Body::from_stream(late.chain(stream::pending()));
    mock.push_response(response(200, &[], body));
    let mut bytes = client.get::<ByteStream>("/x").await.expect("a head");
    bytes.try_next().await.expect("in time");
    assert!(matches!(bytes.try_next().await, Err(BodyError::Timeout(_))));
    let timers = timers.lock().expect("timers");
    assert_eq!(timers[..], [limit, limit / 2]);
}
