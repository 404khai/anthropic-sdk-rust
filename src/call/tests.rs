// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;
use crate::{
    ClientBuilder,
    error::RequestError,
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
    use replies::{Optional, Required, Tagged};

    let body = r#"{"type":"error","error":{"type":"busy"}}"#;
    let (client, mock) = mocked();
    mock.push_json(200, body)
        .push_json(200, body)
        .push_json(200, body);
    let request = || RequestParts::new(http::Method::GET, "/x");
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
