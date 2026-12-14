// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Amazon Bedrock: its event streams.

use anthropic::{
    Error, StreamError, middleware,
    platforms::bedrock::Auth,
    transport::{Body, http},
};
use aws_smithy_eventstream::frame::write_message_to;
use aws_smithy_types::event_stream::{Header, HeaderValue, Message as Frame};
use base64::{Engine, engine::general_purpose::STANDARD};
use http_body_util::BodyExt;
use serde_json::{Value, json};

use crate::{
    common::{aws::*, platforms::*},
    platforms::bedrock::bedrock,
};

fn frame(headers: &[(&'static str, &'static str)], payload: impl Into<Vec<u8>>) -> Vec<u8> {
    let headers = headers
        .iter()
        .map(|&(name, value)| Header::new(name, HeaderValue::String(value.into())))
        .collect();
    let mut bytes = Vec::new();
    write_message_to(&Frame::new_from_parts(headers, payload.into()), &mut bytes).expect("a frame");
    bytes
}

fn chunk(event: &str) -> Vec<u8> {
    let bytes = STANDARD.encode(event);
    let headers = [
        (":event-type", "chunk"),
        (":content-type", "application/json"),
        (":message-type", "event"),
    ];
    frame(&headers, format!(r#"{{"bytes":"{bytes}","p":"abc"}}"#))
}

const EVENTS: [&str; 7] = [
    r#"{"type":"message_start","message":{"id":"msg_1","type":"message","role":"assistant","model":"claude-sonnet-4-5","content":[],"stop_reason":null,"stop_sequence":null,"usage":{"input_tokens":10,"output_tokens":1}}}"#,
    r#"{"type":"content_block_start","index":0,"content_block":{"type":"text","text":""}}"#,
    r#"{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"Hello"}}"#,
    r#"{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":" world"}}"#,
    r#"{"type":"content_block_stop","index":0}"#,
    r#"{"type":"message_delta","delta":{"stop_reason":"end_turn","stop_sequence":null},"usage":{"output_tokens":2}}"#,
    r#"{"type":"message_stop","amazon-bedrock-invocationMetrics":{"inputTokenCount":10,"outputTokenCount":2}}"#,
];

/// Returns a response whose body yields these pieces one by one.
fn event_stream(pieces: Vec<Vec<u8>>) -> http::Response<Body> {
    let pieces = futures_util::stream::iter(pieces.into_iter().map(Ok::<_, std::io::Error>));
    http::Response::builder()
        .header("content-type", "application/vnd.amazon.eventstream")
        .header("x-amzn-bedrock-content-type", "application/json")
        .header("request-id", "aws-request-id")
        .body(Body::from_stream(pieces))
        .expect("a response")
}

/// Returns the types of the events, and how the stream ended.
async fn read(response: http::Response<Body>) -> (Vec<String>, anthropic::Result<()>) {
    let (client, mock) = build(bedrock());
    mock.push_response(response);
    let mut stream = client.messages().create_stream(hello(MODEL)).await.unwrap();
    let request = mock.last_request();
    assert_eq!(
        request.uri.path(),
        format!("/model/{MODEL}/invoke-with-response-stream")
    );
    assert_eq!(request.json().get("stream"), None);
    let mut events = Vec::new();
    loop {
        match stream.try_next().await {
            Ok(Some(event)) => {
                let event = serde_json::to_value(event).unwrap();
                events.push(event["type"].as_str().unwrap().to_owned());
            }
            Ok(None) => return (events, Ok(())),
            Err(error) => return (events, Err(error.into())),
        }
    }
}

#[tokio::test]
async fn events_arrive_however_the_bytes_are_cut() {
    let bytes = EVENTS.map(chunk).concat();
    for size in [1, 7, 100, bytes.len()] {
        let (events, end) = read(event_stream(
            bytes.chunks(size).map(<[u8]>::to_vec).collect(),
        ))
        .await;
        end.unwrap();
        assert_eq!(events.len(), EVENTS.len(), "{size}");
        assert_eq!(events.last().unwrap(), "message_stop");
    }
}

#[tokio::test]
async fn the_content_type_of_a_stream_is_read_in_any_case() {
    let mut response = event_stream(EVENTS.map(chunk).into());
    let content_type = "Application/vnd.Amazon.EventStream; charset=utf-8";
    let headers = response.headers_mut();
    headers.insert("content-type", content_type.parse().unwrap());
    let (events, end) = read(response).await;
    end.unwrap();
    assert_eq!(events.len(), EVENTS.len());
}

#[tokio::test]
async fn line_breaks_in_an_event_stay_in_it() {
    let events = ["{\r\"type\":\n\"message_stop\"}", r#"{"type":"a\n\nb"}"#];
    let (events, end) = read(event_stream(vec![events.map(chunk).concat()])).await;
    end.unwrap();
    assert_eq!(events, ["message_stop", "a\n\nb"]);
}

#[tokio::test]
async fn a_stream_has_the_response_headers() {
    let (client, mock) = build(bedrock());
    let mut response = event_stream(EVENTS.map(chunk).into());
    response.headers_mut().insert("content-length", 1234.into());
    mock.push_response(response);
    let stream = client.messages().create_stream(hello(MODEL)).await.unwrap();
    assert_eq!(
        stream.header("content-type"),
        Some("text/event-stream; charset=utf-8")
    );
    assert_eq!(stream.header("content-length"), None);
    assert_eq!(
        stream.header("x-amzn-bedrock-content-type"),
        Some("application/json")
    );
}

#[tokio::test]
async fn frames_without_an_event_are_skipped() {
    let (events, end) = read(event_stream(vec![
        frame(
            &[
                (":message-type", "event"),
                (":event-type", "initial-response"),
            ],
            "{}",
        ),
        chunk(EVENTS[0]),
        chunk(r#"{"keep":"alive"}"#),
        chunk("[1]"),
        frame(
            &[(":message-type", "event"), (":event-type", "chunk")],
            "{}",
        ),
        frame(
            &[(":message-type", "event"), (":event-type", "chunk")],
            r#"{"bytes":null}"#,
        ),
        frame(&[(":message-type", "later")], ""),
        chunk("{\n\"type\": \"message_stop\"\n}"),
    ]))
    .await;
    end.unwrap();
    assert_eq!(events, ["message_start", "message_stop"]);
}

#[tokio::test]
async fn an_error_in_a_stream_comes_after_the_events_before_it() {
    let exception = |payload: &str| {
        frame(
            &[
                (":message-type", "exception"),
                (":exception-type", "throttlingException"),
            ],
            payload,
        )
    };
    for (last, error_type, message) in [
        (
            exception(r#"{"message":"Too many"}"#),
            "throttlingException",
            "Too many",
        ),
        (
            exception(r#"{"Message":"Too many"}"#),
            "throttlingException",
            "Too many",
        ),
        (
            exception(r#"{"Message":"Other","message":"Too many"}"#),
            "throttlingException",
            "Too many",
        ),
        (exception(""), "throttlingException", "throttlingException"),
        (
            frame(
                &[
                    (":message-type", "error"),
                    (":error-code", "Broken"),
                    (":error-message", "It broke"),
                ],
                "",
            ),
            "Broken",
            "It broke",
        ),
        (
            frame(&[(":message-type", "error")], ""),
            "UnknownError",
            "UnknownError",
        ),
        (
            chunk(r#"{"type":"error","error":{"type":"overloaded_error","message":"Overloaded"}}"#),
            "overloaded_error",
            "Overloaded",
        ),
    ] {
        let bytes = [chunk(EVENTS[0]), chunk(EVENTS[1]), last, chunk(EVENTS[2])].concat();
        let (events, end) = read(event_stream(vec![bytes])).await;
        assert_eq!(events, ["message_start", "content_block_start"]);
        let Err(Error::Event(error)) = end else {
            panic!("an API error: {end:?}");
        };
        assert_eq!(error.error_type().map(|t| t.as_str()), Some(error_type));
        assert_eq!(error.message(), Some(message));
        let body: Value = serde_json::from_str(error.raw_body()).unwrap();
        let error = json!({ "type": error_type, "message": message });
        assert_eq!(body, json!({ "type": "error", "error": error }));
    }
}

#[tokio::test]
async fn an_error_in_a_stream_does_not_show_the_api_key() {
    const KEY: &str = "my-bedrock-key";
    let event = json!({ "type": "error", "error": { "type": "api_error", "message": KEY } });
    let exception = [
        (":message-type", "exception"),
        (":exception-type", "validationException"),
    ];
    let error = [(":message-type", "error"), (":error-message", KEY)];
    let unreadable = [(":message-type", "event"), (":event-type", "chunk")];
    for last in [
        frame(&exception, json!({ "message": KEY }).to_string()),
        frame(&error, ""),
        chunk(&event.to_string()),
        frame(&unreadable, KEY),
        frame(&unreadable, json!(KEY).to_string()),
        chunk(&format!("not JSON {KEY}")),
    ] {
        let (client, mock) = build(bedrock().auth(Auth::ApiKey(KEY.into())));
        mock.push_response(event_stream(vec![last]));
        let mut stream = client.messages().create_stream(hello(MODEL)).await.unwrap();

        let error = stream.try_next().await.unwrap_err();

        let body = match &error {
            StreamError::Event(error) => error.raw_body(),
            StreamError::Decode(error) => error.raw_body(),
            _ => panic!("{error:?}"),
        };
        assert!(body.contains("[redacted]"), "{body}");
        assert!(!format!("{error} {error:?}").contains(KEY), "{error:?}");
    }
}

#[tokio::test]
async fn a_broken_stream_fails_after_the_events_before_it() {
    let mut bad_checksum = chunk(EVENTS[1]);
    *bad_checksum.last_mut().unwrap() ^= 1;
    let mut bad_prelude = chunk(EVENTS[1]);
    bad_prelude[8] ^= 1;
    for broken in [
        bad_checksum,
        bad_prelude,
        chunk(EVENTS[1])[..20].to_vec(),
        vec![0, 0],
        vec![0; 16],
        vec![0xff; 16],
        frame(&[(":event-type", "chunk")], "{}"),
    ] {
        let (events, end) = read(event_stream(vec![[chunk(EVENTS[0]), broken].concat()])).await;
        assert_eq!(events, ["message_start"]);
        assert!(
            end.as_ref()
                .is_err_and(|e| matches!(e, Error::Connection(e) if e.is_incomplete_body())),
            "{end:?}"
        );
        let host = "bedrock-runtime.us-east-1.amazonaws.com";
        assert!(
            matches!(&end, Err(Error::Connection(error)) if error.host() == Some(host)),
            "{end:?}"
        );
    }
}

#[tokio::test]
async fn an_invalid_event_is_a_decode_error() {
    let event = [(":message-type", "event"), (":event-type", "chunk")];
    for unreadable in [
        frame(&event, "not JSON"),
        frame(&event, r#"{"bytes":"not base64!"}"#),
        chunk("not JSON"),
    ] {
        let (events, end) = read(event_stream(vec![[chunk(EVENTS[0]), unreadable].concat()])).await;
        assert_eq!(events, ["message_start"]);
        assert!(matches!(end, Err(Error::Decode(_))), "{end:?}");
    }
}

#[tokio::test]
async fn the_error_for_an_invalid_event_has_the_request_id_and_the_status() {
    let (_, end) = read(event_stream(vec![chunk("not JSON")])).await;
    let Err(Error::Decode(error)) = end else {
        panic!("{end:?}");
    };
    assert_eq!(error.request_id(), Some("aws-request-id"));
    assert_eq!(error.status(), http::StatusCode::OK);
}

#[tokio::test]
async fn server_sent_events_from_a_gateway_pass_through() {
    let response = http::Response::builder()
        .header("content-type", "text/event-stream")
        .body(format!("event: message_start\ndata: {}\n\n", EVENTS[0]).into());
    let (events, _) = read(response.unwrap()).await;
    assert_eq!(events, ["message_start"]);
}

#[tokio::test]
async fn a_stream_that_middleware_read_to_its_end_stays_ended() {
    let drain = middleware::from_fn(|request, next: middleware::Next| async move {
        let mut response = next.run(request).await?;
        while response.body_mut().frame().await.is_some() {}
        Ok(response)
    });
    let (client, mock) = build(bedrock().read_timeout(None).timeout(None).middleware(drain));
    mock.push_response(event_stream(EVENTS.map(chunk).into()));

    let mut stream = client.messages().create_stream(hello(MODEL)).await.unwrap();

    assert!(!matches!(stream.try_next().await, Ok(Some(_))));
}

#[tokio::test]
async fn a_frame_above_the_size_limit_is_an_error() {
    const LARGEST: usize = 24 * 1024 * 1024 + 128 * 1024 + 16;
    let skipped = |length: usize| {
        let headers = [(":message-type", "later")];
        let empty = frame(&headers, "").len();
        frame(&headers, vec![b' '; length - empty])
    };
    let largest = [chunk(EVENTS[0]), skipped(LARGEST), chunk(EVENTS[6])];
    let (events, end) = read(event_stream(largest.into())).await;
    end.unwrap();
    assert_eq!(events, ["message_start", "message_stop"]);

    let too_large = [chunk(EVENTS[0]), skipped(LARGEST + 1), chunk(EVENTS[6])];
    let (events, end) = read(event_stream(too_large.into())).await;
    assert_eq!(events, ["message_start"]);
    assert!(
        end.as_ref()
            .is_err_and(|e| matches!(e, Error::Connection(e) if e.is_incomplete_body())),
        "{end:?}"
    );
}

#[tokio::test]
async fn a_frame_above_max_event_bytes_is_refused_before_it_is_read() {
    let (client, mock) = build(bedrock().max_event_bytes(EVENTS[0].len() + 32));
    let start_of_a_mebibyte = (1_u32 << 20).to_be_bytes().to_vec();
    mock.push_response(event_stream(vec![chunk(EVENTS[0]), start_of_a_mebibyte]));
    let mut stream = client.messages().create_stream(hello(MODEL)).await.unwrap();

    stream.try_next().await.unwrap();
    let error = stream.try_next().await.unwrap_err();

    assert!(matches!(error, StreamError::Decode(_)), "{error:?}");
    assert_says(&error, &["max_event_bytes"]);
}
