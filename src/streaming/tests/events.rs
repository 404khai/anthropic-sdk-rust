// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;
use crate::{CallError, dispatch::Target};

const ERROR_EVENT: &str = "error";

#[tokio::test]
async fn events_split_across_network_chunks_decode_whole() {
    let items = collect_probe(chunked_response(vec![
        b"eve",
        "nt: known\ndata: {\"type\": \"known\", ".as_bytes(),
        b"\"value\": 1}\n",
        b"\n",
        "event: known\ndata: {\"type\": \"known\", \"value\": 2}\n\nevent: known\ndata: {\"type\":"
            .as_bytes(),
        b" \"known\", \"value\": 3}\r\n\r\n",
    ]))
    .await;
    let values: Vec<ProbeEvent> = items.into_iter().map(|i| i.expect("ok")).collect();
    assert_eq!(
        values,
        [
            ProbeEvent::Known { value: 1 },
            ProbeEvent::Known { value: 2 },
            ProbeEvent::Known { value: 3 }
        ]
    );
}

#[tokio::test]
async fn a_body_that_ends_mid_frame_is_a_truncated_stream_error_after_the_good_events() {
    let items = collect_probe(chunked_response(vec![
        "event: known\ndata: {\"type\": \"known\", \"value\": 1}\n\n".as_bytes(),
        "event: known\ndata: {\"type\": \"kno".as_bytes(),
    ]))
    .await;
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].as_ref().unwrap(), &ProbeEvent::Known { value: 1 });
    assert!(
        items[1]
            .as_ref()
            .is_err_and(|e| matches!(e, StreamError::Connection(e) if e.is_incomplete_body())),
        "{:?}",
        items[1]
    );
}

#[tokio::test]
async fn an_empty_body_is_an_empty_stream() {
    assert!(collect_probe(response_from("")).await.is_empty());
}

#[tokio::test]
async fn an_event_without_a_type_takes_its_name() {
    #[derive(Debug, serde::Deserialize)]
    struct Typed {
        r#type: String,
        value: u8,
    }

    let body = "event: known\ndata: {\"value\": 1}\n\nevent: known\ndata: {}\n\n";
    let items: Vec<_> = EventStream::<Typed>::from_sse(body).collect().await;
    let first = items[0].as_ref().unwrap();
    assert_eq!((&*first.r#type, first.value), ("known", 1));
    match &items[1] {
        Err(StreamError::Decode(error)) => assert_eq!(error.raw_body(), "{}"),
        other => panic!("{other:?}"),
    }
}

#[tokio::test]
async fn an_inspected_event_without_a_type_takes_its_name() {
    #[derive(serde::Deserialize)]
    struct Typed {
        r#type: String,
    }

    let (seen, kinds) = std::sync::mpsc::channel();
    let see = move |event: Typed| seen.send(event.r#type).unwrap();
    let body = inspect_events(sse(PROBE_EVENT, "{}").into(), usize::MAX, see);
    body.bytes().await.unwrap();
    assert_eq!(kinds.iter().collect::<Vec<_>>(), [PROBE_EVENT]);
}

#[tokio::test]
async fn an_event_with_an_error_does_not_take_its_name() {
    #[derive(Debug, serde::Deserialize)]
    struct Typed {
        #[serde(rename = "type")]
        _kind: String,
    }

    let body = "event: known\ndata: {\"error\": {\"message\": \"busy\"}}\n\n";
    let items: Vec<_> = EventStream::<Typed>::from_sse(body).collect().await;
    assert!(
        matches!(items[..], [Err(StreamError::Decode(_))]),
        "{items:?}"
    );
}

#[tokio::test]
async fn an_event_that_cannot_be_read_is_an_error_and_the_stream_goes_on() {
    let items = collect_probe(response_from("event: known\ndata: this is not json\n\nevent: known\ndata: {\"type\": \"known\", \"value\": 2}\n\n")).await;
    assert_eq!(items.len(), 2, "a bad event does not end the stream");
    match &items[0] {
        Err(StreamError::Decode(error)) => {
            assert_eq!(error.raw_body(), "this is not json");
            assert_eq!(error.request_id(), Some("req_sse"));
        }
        other => panic!("expected StreamError::Decode, got {other:?}"),
    }
    assert_eq!(items[1].as_ref().unwrap(), &ProbeEvent::Known { value: 2 });
}

const ERROR_BODY: &str =
    r#"{"type":"error","error":{"type":"invalid_request_error","message":"wire test boom"}}"#;

#[tokio::test]
async fn an_error_event_hides_later_events_even_from_the_same_chunk() {
    let items = collect_probe(response_from(
        sse(PROBE_EVENT, r#"{"type": "known", "value": 1}"#)
            + &sse(ERROR_EVENT, ERROR_BODY)
            + &sse(PROBE_EVENT, r#"{"type": "known", "value": 2}"#),
    ))
    .await;
    assert_eq!(items.len(), 2);
    assert!(items[0].is_ok());
    match &items[1] {
        Err(StreamError::Event(api)) => {
            assert_eq!(api.message(), Some("wire test boom"));
            assert!(api.to_string().starts_with("wire test boom"), "{api}");
        }
        other => panic!("expected StreamError::Event, got {other:?}"),
    }
}

#[tokio::test]
async fn an_error_event_with_an_unparseable_body_still_terminates_as_an_api_error() {
    let items = collect_probe(response_from(sse(ERROR_EVENT, "overloaded, no json"))).await;
    assert_eq!(items.len(), 1);
    match &items[0] {
        Err(StreamError::Event(api)) => {
            assert_eq!(api.raw_body(), "overloaded, no json");
        }
        other => panic!("expected StreamError::Event, got {other:?}"),
    }
}

#[tokio::test]
async fn frames_flushed_at_end_of_body_are_routed_like_any_other() {
    let items = collect_probe(chunked_response(vec![
        "event: known\rdata: {\"type\": \"known\", \"value\": 5}\r\r".as_bytes(),
    ]))
    .await;
    assert_eq!(items.len(), 1, "{items:?}");
    assert_eq!(items[0].as_ref().unwrap(), &ProbeEvent::Known { value: 5 });
}

#[tokio::test]
async fn an_error_event_flushed_at_end_of_body_is_an_api_error() {
    let frame = sse(ERROR_EVENT, ERROR_BODY).replace('\n', "\r");
    let items = collect_probe(response_from(frame)).await;
    assert_eq!(items.len(), 1, "{items:?}");
    assert!(
        matches!(&items[0], Err(StreamError::Event(api)) if api.message() == Some("wire test boom")),
        "{:?}",
        items[0]
    );
}

#[tokio::test]
async fn a_transport_error_mid_stream_surfaces_once_after_the_decoded_events() {
    let body = broken_after(
        "event: known\ndata: {\"type\": \"known\", \"value\": 1}\n\nevent: known\ndata: {\"ty"
            .as_bytes(),
    );
    let mut stream =
        EventStream::<ProbeEvent>::from_response(http::Response::new(test_bytes(body)));
    assert_eq!(
        stream.next().await.expect("first event").expect("decodes"),
        ProbeEvent::Known { value: 1 }
    );
    assert!(
        matches!(stream.next().await, Some(Err(error)) if error.is::<std::io::Error>()),
        "the transport's own error, not a stream that ended"
    );
    assert!(stream.next().await.is_none(), "nothing after the error");
    assert!(stream.is_terminated());
    assert!(stream.next().await.is_none());
}

#[tokio::test]
async fn each_kind_of_event_is_yielded_skipped_or_ends_the_stream() {
    let cases: &[(&str, &str, &str)] = &[
        ("ping", "{}", "continue"),
        ("", "{}", "continue"),
        ("error", "{}", "error"),
        ("ping", "", "continue"),
        ("error", "", "error"),
        ("surprise", "{}", "yield"),
        ("surprise", "", "continue"),
    ];
    for &(name, data, handle) in cases {
        let known = sse(PROBE_EVENT, r#"{"type": "known", "value": 1}"#);
        let chunks = [known.clone() + &sse(name, data) + &known, known];
        let read = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let count = read.clone();
        let chunks =
            futures_util::stream::iter(chunks.map(Ok::<_, std::io::Error>)).inspect(move |_| {
                count.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            });
        let items = collect_probe(test_bytes(Body::from_stream(chunks))).await;
        let expected = match handle {
            "yield" => (4, 2),
            "continue" => (3, 2),
            "error" => (2, 1),
            "done" => (1, 2),
            _ => (1, 1),
        };
        let seen = (items.len(), read.load(std::sync::atomic::Ordering::Relaxed));
        assert_eq!(seen, expected, "{name} {data}: {items:?}");
    }
}

#[tokio::test]
async fn a_body_of_another_type_is_not_a_truncated_stream() {
    for (content_type, body) in [
        ("text/html", "<html>login</html>"),
        ("text/html", "<html>login</html>\n\n"),
        ("Text/HTML; charset=utf-8", "<html>login</html>"),
        ("application/json", r#"{"id": 1}"#),
        ("application/problem+json", "{}\n"),
        ("application/xhtml+xml", "<html/>\n"),
        ("text/plain; charset=utf-8", "unavailable\n"),
        ("application/octet-stream", "{}\n"),
    ] {
        let mut response = answering(response_from(body), "req_sse");
        let value = http::HeaderValue::from_static(content_type);
        response.headers_mut().insert("content-type", value);
        let mut stream = EventStream::<ProbeEvent>::from_response(response);
        let error = stream.try_next().await.unwrap_err();
        assert!(
            matches!(&error, StreamError::Decode(error) if error.raw_body() == body),
            "{error:?}"
        );
        assert!(error.to_string().contains(content_type), "{error}");
        assert!(stream.try_next().await.unwrap().is_none());
    }
}

#[tokio::test]
async fn events_under_another_type_are_still_a_stream() {
    for (body, is_cut) in [("event: a\ndata: {", true), (": hello\n\n", false)] {
        let mut response = answering(response_from(body), "req_sse");
        let value = http::HeaderValue::from_static("text/plain");
        response.headers_mut().insert("content-type", value);
        let mut stream = EventStream::<ProbeEvent>::from_response(response);
        match stream.try_next().await {
            Err(error) => assert!(
                is_cut && matches!(&error, StreamError::Connection(e) if e.is_incomplete_body()),
                "{error:?}"
            ),
            Ok(event) => assert!(!is_cut && event.is_none()),
        }
    }
}

#[tokio::test]
async fn an_error_body_in_place_of_the_stream_is_an_api_error() {
    const BODY: &str = r#"{"type": "error", "error": {"type": "busy"}}"#;
    for content_type in ["application/json", "text/plain", "text/event-stream", ""] {
        for body in [BODY.to_owned(), format!("{BODY}\n")] {
            let mut response = answering(response_from(body.clone()), "req_sse");
            if !content_type.is_empty() {
                let value = http::HeaderValue::from_static(content_type);
                response.headers_mut().insert("content-type", value);
            }
            let mut stream = EventStream::<ProbeEvent>::from_response(response);
            match stream.try_next().await {
                Err(StreamError::Event(error)) => {
                    assert_eq!(error.raw_body(), &*body);
                }
                other => panic!("{content_type}: {other:?}"),
            }
            assert!(stream.try_next().await.unwrap().is_none());
        }
    }
}

#[tokio::test]
async fn raw_events_fail_for_a_body_that_is_not_an_event_stream() {
    let raw = |content_type, body: &'static str| {
        let mut response = answering(response_from(body), "req_sse");
        let value = http::HeaderValue::from_static(content_type);
        response.headers_mut().insert("content-type", value);
        ServerSentEvents::from_stream(ByteStream::from_response(response)).collect::<Vec<_>>()
    };
    let error = "{\"type\": \"error\", \"error\": {}}\n";
    let items = raw("application/json", error).await;
    assert!(
        matches!(items[..], [Err(StreamError::Event(_))]),
        "{items:?}"
    );
    let items = raw("text/html", "<p>\n\n</p>\n").await;
    assert!(
        matches!(items[..], [Ok(_), Err(StreamError::Decode(_))]),
        "{items:?}"
    );
    let items = raw("text/plain", "data: 1\n\n").await;
    assert!(matches!(items[..], [Ok(_)]), "{items:?}");
}

#[tokio::test]
async fn an_event_beyond_the_limit_fails_however_it_arrives() {
    let body = sse(PROBE_EVENT, r#"{"type": "known", "value": 1}"#).leak();
    for size in [1, 16, body.len()] {
        let read = |limit| {
            let chunks = chunked_response(body.as_bytes().chunks(size).collect());
            event_stream(chunks, "req", limit).collect::<Vec<_>>()
        };
        let fits = body.trim_end().len();
        let items = read(fits - 1).await;
        assert!(matches!(items[..], [Err(StreamError::Decode(_))]), "{size}");
        assert!(matches!(read(fits).await[..], [Ok(_)]), "{size}");
    }
}

#[tokio::test]
async fn a_frame_is_limited_and_the_default_admits_megabytes() {
    // In small chunks, so that the whole frame is held.
    let big = "x".repeat(3 * 1024 * 1024);
    let body =
        format!("event: {PROBE_EVENT}\ndata: {{\"type\": \"brand_new\", \"blob\": \"{big}\"}}\n\n");
    let body: &'static [u8] = Box::leak(body.into_bytes().into_boxed_slice());
    let chunks = || body.chunks(64 * 1024).collect::<Vec<_>>();
    let items: Vec<Result<ProbeEvent, StreamError>> = event_stream(
        chunked_response(chunks()),
        "req_big",
        DEFAULT_MAX_EVENT_BYTES,
    )
    .collect()
    .await;
    assert_eq!(items.len(), 1);
    assert!(items[0].is_ok(), "{:?}", items[0].as_ref().err());
    let items: Vec<Result<ProbeEvent, StreamError>> =
        event_stream(chunked_response(chunks()), "req_big", body.len() / 2)
            .collect()
            .await;
    assert!(
        matches!(items.as_slice(), [Err(StreamError::Decode(_))]),
        "{items:?}"
    );
}

#[tokio::test]
async fn a_stream_that_is_not_whole_has_an_error_to_say_so() {
    for may_retry in [true, false] {
        let mut response = http::Response::new(response_from(""));
        response.extensions_mut().insert(Sent {
            target: Some(Target::get("api.test", "https://api.test/")),
            may_retry,
            ..Sent::default()
        });
        let stream = EventStream::<ProbeEvent>::from_response(response);
        let error = stream.incomplete("the last item is missing");
        assert!(matches!(&error, CallError::Connection(e) if e.is_incomplete_body()));
        assert_eq!(error.is_retryable(), may_retry);
        assert_eq!(
            error.to_string(),
            "connection to api.test failed: the last item is missing (while reading the response)"
        );
    }
}

#[tokio::test]
async fn events_go_through_json_lines_unchanged() {
    let lines = "{\"n\":1}\n{\"n\":[2,null]}\n";
    let events = EventStream::<serde_json::Value>::from_jsonl(lines);
    assert_eq!(events.status(), 200);
    assert_eq!(events.request_id(), None);
    let written = Body::from_stream(events.into_jsonl())
        .bytes()
        .await
        .expect("the lines");
    assert_eq!(written, lines);
}

#[tokio::test]
async fn json_lines_that_break_off_are_an_error_that_is_not_worth_a_retry() {
    let chunks = [Ok("1\n"), Err(std::io::Error::other("gone"))];
    let body = Body::from_stream(futures_util::stream::iter(chunks));
    let mut events = EventStream::<u8>::from_jsonl(body);
    assert_eq!(events.try_next().await.expect("the first"), Some(1));
    let error = events.try_next().await.expect_err("the break");
    assert!(
        matches!(&error, StreamError::Connection(e) if e.is_incomplete_body())
            && !error.is_retryable()
    );
    assert_eq!(error.to_string(), "gone");
}

#[tokio::test]
async fn an_error_passes_unchanged_through_streams_built_on_a_stream() {
    for may_retry in [true, false] {
        let broken = || {
            let body = broken_after("event: known\ndata: 1\n\n".as_bytes());
            let mut response = http::Response::new(test_bytes(body));
            response.extensions_mut().insert(Sent {
                target: Some(Target::get("api.test", "https://api.test/")),
                may_retry,
                ..Sent::default()
            });
            response
        };
        let lines = EventStream::<u8>::from_response(broken()).into_jsonl();
        for mut events in [
            EventStream::<u8>::from_jsonl(Body::from_stream(lines)),
            EventStream::from_sse(ByteStream::from_response(broken())),
        ] {
            assert_eq!(events.try_next().await.expect("the first"), Some(1));
            let error = events.try_next().await.expect_err("the break");
            assert_eq!(error.is_retryable(), may_retry, "{error:?}");
            assert!(error.to_string().contains("api.test"), "{error}");
            assert!(events.is_terminated());
        }
    }
}

#[tokio::test]
async fn into_jsonl_yields_the_errors_of_the_events() {
    let events = EventStream::<u8>::from_jsonl("1\nx\n2\n");
    let lines: Vec<_> = events.into_jsonl().collect().await;
    assert!(
        matches!(
            lines.as_slice(),
            [Ok(_), Err(StreamError::Decode(_)), Ok(_)]
        ),
        "{lines:?}"
    );
}
