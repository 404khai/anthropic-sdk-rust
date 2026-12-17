// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use futures_util::StreamExt;

use self::replies::Required;
use super::*;
use crate::{
    ClientBuilder, StreamError,
    error::{InvalidField, RequestError},
    transport::mock::{InstantSleep, MockHttpClient},
};

fn mocked() -> (Client, MockHttpClient) {
    let mock = MockHttpClient::new();
    let client = ClientBuilder::for_tests()
        .http_client(mock.clone())
        .async_sleep(InstantSleep::new())
        .build();
    (client.expect("a client"), mock)
}

#[allow(
    dead_code,
    unreachable_pub,
    reason = "the macro writes a public type's methods"
)]
mod replies {
    use crate::wire::{Rest, object};

    #[derive(Clone)]
    pub(super) struct Required {
        n: i64,
        rest: Rest,
    }

    object! { reply Required { n: required } }

    #[derive(Clone)]
    pub(super) struct Optional {
        n: Option<i64>,
        rest: Rest,
    }

    object! { reply Optional { n: optional } }

    #[derive(Clone)]
    pub(super) struct Tagged {
        n: Option<i64>,
        rest: Rest,
    }

    object! { reply Tagged ["type" = "tagged"] { n: optional } }
}

#[tokio::test]
async fn an_error_body_in_place_of_a_declared_reply_is_an_api_error() {
    use replies::{Optional, Tagged};

    let body = r#"{"type":"error","error":{"type":"busy"}}"#;
    let (client, mock) = mocked();
    mock.push_json(200, body)
        .push_json(200, body)
        .push_json(200, body);
    for error in [
        Call::<Required>::new_json(&client, request()).await.err(),
        Call::<Optional>::new_json(&client, request()).await.err(),
        Call::<Tagged>::new_json(&client, request()).await.err(),
    ] {
        match error {
            Some(CallError::Api(error)) => {
                assert_eq!(
                    (error.status(), error.raw_body()),
                    (http::StatusCode::OK, body)
                );
            }
            other => panic!("{other:?}"),
        }
    }
    assert_eq!(mock.requests().len(), 3);

    mock.push_json(200, r#"{"type":"error","error":"busy"}"#);
    let error = Call::<Required>::new_json(&client, request()).await.err();
    assert!(matches!(error, Some(CallError::Decode(_))), "{error:?}");
}

fn request() -> RequestParts {
    RequestParts::new(http::Method::GET, "/x")
}

fn with_request_id(content_type: &str, body: String) -> http::Response<String> {
    let response = http::Response::builder()
        .header("content-type", content_type)
        .header("request-id", "req_1");
    response.body(body).expect("a response")
}

const REQUEST_ID: Option<&str> = Some("req_1");
const VALID: &str = r#"{"n":1}"#;
const INVALID: &str = r#"{"n":"one"}"#;

fn paths(fields: &[InvalidField]) -> Vec<&str> {
    fields.iter().map(InvalidField::path).collect()
}

#[tokio::test]
async fn a_reply_equals_one_read_from_stored_json() {
    let (client, mock) = mocked();
    mock.push_response(with_request_id("application/json", VALID.into()));

    let reply = Call::<Required>::new_json(&client, request()).await;

    let reply = reply.expect("a valid reply");
    let stored: Required = serde_json::from_str(VALID).expect("a valid reply");
    assert_eq!(reply, stored);
    assert_eq!(serde_json::to_string(&reply).expect("JSON"), VALID);
}

#[tokio::test]
async fn an_invalid_reply_fails_the_call_and_can_be_read_from_the_error() {
    let (client, mock) = mocked();
    mock.push_response(with_request_id("application/json", INVALID.into()));

    let reply = Call::<Required>::new_json(&client, request()).await;

    let Err(CallError::Decode(error)) = reply else {
        panic!("{reply:?}");
    };
    assert_eq!(paths(error.invalid_fields()), ["n"]);
    let reply = error.unvalidated::<Required>().expect("JSON");
    assert_eq!(reply.invalid_fields(), error.invalid_fields());
    assert_eq!(
        (reply.as_json_str(), reply.request_id()),
        (INVALID, REQUEST_ID)
    );
}

#[tokio::test]
async fn an_unvalidated_call_accepts_an_invalid_reply() {
    let (client, mock) = mocked();
    mock.push_response(with_request_id("application/json", INVALID.into()));

    let call = Call::<Required>::new_json(&client, request());
    let reply = call.unvalidated().await.expect("JSON");

    assert_eq!(paths(&reply.invalid_fields()), ["n"]);
    assert_eq!(
        (reply.as_json_str(), reply.request_id()),
        (INVALID, REQUEST_ID)
    );
}

#[tokio::test]
async fn an_unvalidated_call_needs_json_unless_the_status_is_204() {
    let (client, mock) = mocked();
    let call = || Call::<Required>::new_json(&client, request()).unvalidated();
    for body in ["one", ""] {
        mock.push_json(200, body);
        let reply = call().await;
        assert!(matches!(reply, Err(CallError::Decode(_))), "{reply:?}");
    }

    mock.push_json(204, "");
    assert_eq!(call().await.expect("no content").as_json_str(), "{}");
}

#[tokio::test]
async fn an_unvalidated_optional_reply_is_none_if_it_is_empty_or_null() {
    let (client, mock) = mocked();
    for (body, read) in [("", None), (" null ", None), (INVALID, Some(INVALID))] {
        mock.push_json(200, body);

        let call = Call::<Option<Required>>::new_json(&client, request());
        let reply = call.unvalidated().await.expect("no error");

        assert_eq!(reply.as_ref().map(Unvalidated::as_json_str), read);
    }
}

/// An invalid item and a valid one, as events and as lines.
fn push_events_and_lines(mock: &MockHttpClient) {
    let event = |data| format!("event: known\ndata: {data}\n\n");
    let events = event(INVALID) + &event(VALID);
    mock.push_response(with_request_id("text/event-stream", events));
    let lines = format!("{INVALID}\n{VALID}\n");
    mock.push_response(with_request_id("application/x-jsonl", lines));
}

#[tokio::test]
async fn an_invalid_item_of_a_stream_is_an_error_and_the_next_follows() {
    let (client, mock) = mocked();
    push_events_and_lines(&mock);

    let events = Call::<EventStream<Required>>::new_sse(&client, request()).await;
    let events: Vec<_> = events.expect("events").collect().await;
    let lines = Call::<JsonlStream<Required>>::new_jsonl(&client, request()).await;
    let lines: Vec<_> = lines.expect("lines").collect().await;

    for items in [events, lines] {
        let [Err(StreamError::Decode(error)), Ok(_)] = &items[..] else {
            panic!("{items:?}");
        };
        assert_eq!(paths(error.invalid_fields()), ["n"]);
        let item = error.unvalidated::<Required>().expect("JSON");
        assert_eq!(item.field("n"), Some("one".into()));
        assert_eq!(item.request_id(), REQUEST_ID);
    }
}

#[tokio::test]
async fn an_unvalidated_stream_yields_invalid_items_too() {
    let (client, mock) = mocked();
    push_events_and_lines(&mock);

    let events = Call::<EventStream<Required>>::new_sse(&client, request());
    let events = events.unvalidated().await.expect("events");
    let events: Vec<_> = events.try_collect().await.expect("no error");
    let lines = Call::<JsonlStream<Required>>::new_jsonl(&client, request());
    let lines = lines.unvalidated().await.expect("lines");
    let lines: Vec<_> = lines.try_collect().await.expect("no error");

    for items in [events, lines] {
        let read = items
            .iter()
            .map(|item| (item.field("n"), item.request_id()));
        assert_eq!(
            read.collect::<Vec<_>>(),
            [
                (Some("one".into()), REQUEST_ID),
                (Some(1.into()), REQUEST_ID)
            ]
        );
    }
}

#[tokio::test]
async fn an_unvalidated_stream_still_fails_on_an_error_event() {
    let (client, mock) = mocked();
    let event = format!(
        "event: {}\ndata: {}\n\n",
        "error",
        r#"{"type":"error","error":{"type":"invalid_request_error","message":"wire test boom"}}"#
    );
    mock.push_response(with_request_id("text/event-stream", event));

    let events = Call::<EventStream<Required>>::new_sse(&client, request());
    let first = events.unvalidated().await.expect("events").try_next().await;

    assert!(matches!(first, Err(StreamError::Event(_))), "{first:?}");
}

#[tokio::test]
async fn a_request_that_could_not_be_built_sends_nothing() {
    let (client, mock) = mocked();
    let call = || {
        let request = Err(RequestError::invalid_header_value("x").into());
        Call::<u32>::new(&client, request).json_body(&1)
    };
    assert!(matches!(
        call().await,
        Err(CallError::Request(RequestError::InvalidHeaderValue { .. }))
    ));
    assert!(call().raw().await.is_err());
    assert!(mock.requests().is_empty());
}

#[tokio::test]
async fn setting_the_helper_header_keeps_appended_entries() {
    let (client, mock) = mocked();
    mock.push_json(200, "1");
    let helper = crate::dispatch::HELPER_HEADER;
    let call = client.get::<u32>("/x").append_header(helper, "a");
    call.header(helper, "b").await.expect("sent");
    assert_eq!(mock.last_request().header(helper), Some("b, a"));
}

#[tokio::test]
async fn entries_of_the_sdk_come_after_the_caller_s_unless_the_header_is_removed() {
    let (client, mock) = mocked();
    mock.push_json(200, "1")
        .push_json(200, "1")
        .push_json(200, "1");
    let call = || client.get::<u32>("/x").add_to_header("x-list", "sdk");
    let mut seen = Vec::new();
    for call in [
        call(),
        call().header("x-list", "mine, sdk"),
        call().remove_header("X-List"),
    ] {
        call.await.expect("sent");
        seen.push(mock.last_request().header("x-list").map(str::to_owned));
    }
    assert!(!mock.requests()[0].headers["x-list"].is_sensitive());
    assert_eq!(
        seen,
        [Some("sdk".to_owned()), Some("mine,sdk".to_owned()), None]
    );
}

#[tokio::test]
async fn entries_of_the_sdk_are_back_when_a_removed_header_is_appended_to() {
    let (client, mock) = mocked();
    mock.push_json(200, "1");
    let name = crate::dispatch::HELPER_HEADER;
    let call = client.get::<u32>("/x").add_to_header(name, "sdk");
    let call = call.remove_header(name).append_header(name, "mine");
    call.await.expect("sent");
    assert_eq!(mock.last_request().header(name), Some("sdk, mine"));
}

#[test]
fn raw_and_with_response_return_futures_that_are_send() {
    fn assert_send(_: impl Send) {}
    let (client, _) = mocked();
    let call = || Call::<u32>::new(&client, RequestParts::new(http::Method::GET, "/x"));
    assert_send(call().raw());
    assert_send(call().with_response());
}
