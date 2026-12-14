// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Credentials that an error response repeats are not shown.

use anthropic::{
    CallError,
    platforms::aws::{Auth, ClientBuilder},
    transport::{Body, http},
};
use serde_json::json;
use tracing::Level;

use crate::common::{aws::*, logs::logged, platforms::*};

const KEY: &str = "my/cloud+key==";

fn with_key() -> ClientBuilder {
    aws_platform().auth(Auth::ApiKey(KEY.into()))
}

#[tokio::test]
async fn an_error_that_repeats_the_api_key_does_not_show_it() {
    let quoted = |token| format!("expected 'token:{token}' at 20260101T000000Z");
    let escaped = KEY.replace('/', "\\/").replace('=', "\\u003d");
    for body in [
        json!({ "message": quoted(KEY) }).to_string(),
        format!(r#"{{"message": "{}"}}"#, quoted(&escaped)),
        format!("\u{feff}{{\"message\": \"{}\"}}", quoted(&escaped)),
        format!(r#"{{"message": "\ud800 {}"}}"#, quoted(&escaped)),
        format!("<Message>{}</Message>", quoted(KEY)),
    ] {
        let (client, mock) = mocked(with_key());
        mock.push_json(403, body);

        let (result, log) = logged(Level::TRACE, client.messages().create(hello(MODEL))).await;

        let Err(CallError::Api(error)) = result else {
            panic!("{result:?}");
        };
        let hidden = quoted("[redacted]");
        assert!(error.raw_body().contains(&hidden), "{}", error.raw_body());
        assert!(log.contains("token:[redacted]"), "{log}");
        assert!(!log.contains("cloud+key"), "{log}");
    }
}

#[tokio::test]
async fn an_error_that_repeats_the_session_token_does_not_show_it() {
    let key = temporary_key(ACCESS_KEY, SECRET_KEY, "my-session-token");
    let (client, mock) = mocked(aws_platform().auth(key));
    mock.push_json(403, r#"{"message": "signed 'my-session-token'"}"#);

    let (result, log) = logged(Level::TRACE, client.messages().create(hello(MODEL))).await;

    let error = result.unwrap_err().to_string();
    assert!(error.contains("signed '[redacted]'"), "{error}");
    assert!(!log.contains("my-session-token"), "{log}");
}

#[tokio::test]
async fn an_error_keeps_the_values_of_other_headers() {
    let builder = with_key().default_header("x-team", "my-team-name");
    let (client, mock) = mocked(builder);
    let body = r#"{ "message": "my-team-name is unknown" }"#;
    mock.push_json(400, body);

    let result = client.messages().create(hello(MODEL)).await;

    let Err(CallError::Api(error)) = result else {
        panic!("{result:?}");
    };
    assert_eq!(error.raw_body(), body);
}

/// Returns the body of an error that repeats `quoted`.
async fn error_body(builder: ClientBuilder, quoted: &str) -> String {
    let (client, mock) = mocked(builder);
    mock.push_json(403, json!({ "message": quoted }).to_string());
    let result = client.messages().create(hello(MODEL)).await;
    let Err(CallError::Api(error)) = result else {
        panic!("{result:?}");
    };
    error.raw_body().to_owned()
}

#[tokio::test]
async fn every_credential_header_is_hidden() {
    let provider = Auth::api_key_provider(|| async { std::io::Result::Ok(KEY.to_owned()) });
    assert_hidden(aws_platform().auth(provider), KEY).await;
    for (name, credential) in [
        ("x-api-key", "my-gateway-key"),
        ("api-key", "my-gateway-key"),
        ("cookie", r#"session="my\session""#),
        ("proxy-authorization", "Basic my-password"),
    ] {
        let builder = with_key().default_header(name, credential);
        assert_hidden(builder, credential.trim_start_matches("Basic ")).await;
    }
}

async fn assert_hidden(builder: ClientBuilder, credential: &str) {
    let body = error_body(builder, credential).await;
    assert_eq!(body, r#"{"message":"[redacted]"}"#);
}

#[tokio::test]
async fn short_keys_are_not_hidden() {
    for (key, shown) in [("7-bytes", "7-bytes"), ("8--bytes", "[redacted]")] {
        let body = error_body(aws_platform().auth(Auth::ApiKey(key.into())), key).await;
        assert_eq!(body, json!({ "message": shown }).to_string());
    }
}

#[tokio::test]
async fn a_reply_that_repeats_the_key_is_not_changed() {
    let (client, mock) = mocked(with_key());
    mock.push_json(200, MESSAGE.replace("Hello", KEY));

    let message = client.messages().create(hello(MODEL)).await.unwrap();

    assert_eq!(message.text(), KEY);
}

#[tokio::test]
async fn a_key_is_hidden_after_middleware_moved_the_request() {
    let moved = move_to("https://gateway.test/v1/messages", Some("my-gateway-key"));
    assert_hidden(with_key().middleware(moved), KEY).await;
}

#[tokio::test]
async fn an_error_body_above_1_mib_is_dropped() {
    for (length, is_kept) in [(1 << 20, true), ((1 << 20) + 1, false)] {
        let (client, mock) = mocked(with_key());
        let chunks = ["a".repeat(length - 1), "a".to_owned()];
        let chunks = chunks.map(std::io::Result::Ok);
        let response = http::Response::builder().status(403);
        let body = Body::from_stream(futures_util::stream::iter(chunks));
        mock.push_response(response.body(body).unwrap());

        let result = client.messages().create(hello(MODEL)).await;

        let Err(CallError::Api(error)) = result else {
            panic!("{result:?}");
        };
        assert_eq!(error.status(), 403);
        assert_eq!(error.raw_body().len(), if is_kept { length } else { 0 });
    }
}
