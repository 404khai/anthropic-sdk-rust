// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Signatures: what they cover, and that they stay out of logs.

use anthropic::{
    ConfigError, Upload,
    credentials::AccessToken,
    error::RequestError,
    platforms::aws::{self, Auth},
    transport::http,
    types::files::FileListParams,
};
use tracing::{Level, instrument::WithSubscriber};

use crate::common::{
    aws::*,
    logs::{Lines, ask_every_subscriber, logged},
    platforms::*,
};

#[tokio::test]
async fn a_request_is_signed_for_the_region_and_the_service() {
    let url = "https://aws-external-anthropic.us-west-2.api.aws/v1/messages";
    assert_host(any(aws()), url, "aws-external-anthropic", "AnthropicAws").await;
    let (client, _) = mocked(aws().base_url("https://gateway.test"));
    let moved = sent(client.to_builder().region("eu-west-1"), hello(MODEL)).await;
    assert_eq!(moved.uri.host(), Some("gateway.test"));
    assert_eq!(verify(&moved, SECRET_KEY).region, "eu-west-1");
}

#[test]
fn a_signature_needs_a_region() {
    let builder = aws::Client::builder().workspace_id("w").auth(test_key());

    let error = build_error(builder.base_url("https://gateway.test"));

    assert!(
        matches!(error, ConfigError::MissingSetting { .. }),
        "{error:?}"
    );
    assert_says(&error, &["no AWS region was found to sign"]);
}

#[tokio::test]
async fn the_last_credential_wins() {
    for first in [
        key("old", "old").into(),
        Auth::ApiKey("first".into()),
        Auth::ApiKey("".into()),
        Auth::api_key_provider(AccessToken::new("first")),
        Auth::None,
    ] {
        let after = |last: Auth| sent(aws_platform().auth(first.clone()).auth(last), hello(MODEL));
        verify(&after(test_key().into()).await, SECRET_KEY);
        let provider = Auth::api_key_provider(AccessToken::new("last"));
        for last in [Auth::ApiKey("last".into()), provider] {
            let request = after(last).await;
            assert_eq!(request.header("authorization"), Some("Bearer last"));
        }
        assert_eq!(after(Auth::None).await.header("authorization"), None);
    }
}

#[tokio::test]
async fn a_redirect_to_another_host_drops_the_credentials() {
    for builder in each_platform!(|p| p.auth(temporary_key(ACCESS_KEY, SECRET_KEY, "session"))) {
        let (client, mock) = build(builder);
        let redirect = http::Response::builder()
            .status(307)
            .header("location", "https://other.test/x");
        mock.push_response(redirect.body("").unwrap())
            .push_json(200, MESSAGE);
        create(&client).await.unwrap();
        let request = mock.last_request();
        assert_eq!(request.uri, "https://other.test/x");
        assert_eq!(request.header("authorization"), None);
        assert_eq!(request.header("x-amz-security-token"), None);
    }
}

#[tokio::test]
async fn a_request_that_middleware_moved_keeps_to_itself() {
    for (url, key) in [
        ("https://api.anthropic.com/v1/messages", Some("own-key")),
        ("http://cache.test/v1/messages", None),
    ] {
        for builder in each_platform!(|p| p.auth(temporary_key(ACCESS_KEY, SECRET_KEY, "session")))
        {
            let request = sent(
                builder.middleware(crate::common::platforms::move_to(url, key)),
                hello(MODEL),
            )
            .await;
            assert_eq!(request.header("authorization"), None);
            assert_eq!(request.header("x-amz-security-token"), None);
            assert!(key.is_none() || request.uri == url, "{}", request.uri);
        }
    }
}

#[test]
fn debug_output_has_no_secrets() {
    for shown in each!(|p| {
        let builder = p.auth(temporary_key("key-id", "secret-key", "session-token"));
        let (client, _) = mocked(builder.clone());
        let keyed = client.to_builder().auth(Auth::ApiKey("cloud-key".into()));
        format!(
            "{builder:?} {client:?} {keyed:?} {:?}",
            mocked(keyed.clone()).0
        )
    }) {
        assert!(shown.contains("us-west-2"), "{shown}");
        for secret in ["key-id", "secret-key", "session-token", "cloud-key"] {
            assert!(!shown.contains(secret), "{shown}");
        }
    }
}

#[tokio::test]
async fn a_session_token_is_sent_and_signed() {
    for builder in each_platform!(|p| p.auth(temporary_key(ACCESS_KEY, SECRET_KEY, "session"))) {
        let request = sent(builder, hello(MODEL)).await;
        assert_eq!(request.header("x-amz-security-token"), Some("session"));
        assert!(request.headers["x-amz-security-token"].is_sensitive());
        assert!(request.headers["authorization"].is_sensitive());
        let signed = verify(&request, SECRET_KEY);
        assert!(signed.headers.contains(&"x-amz-security-token".to_owned()));
    }
}

#[tokio::test]
async fn the_signature_replaces_another_authorization() {
    for builder in each_platform!(|platform| platform.auth(test_key())) {
        let request = sent(
            builder.default_header("authorization", "Bearer other"),
            hello(MODEL),
        )
        .await;
        verify(&request, SECRET_KEY);
    }
}

#[tokio::test]
async fn headers_that_change_on_the_way_are_sent_unsigned() {
    let unsigned = [
        "connection",
        "traceparent",
        "tracestate",
        "baggage",
        "user-agent",
    ];
    let builder = unsigned
        .into_iter()
        .fold(aws(), |b, name| b.default_header(name, "value"));
    let builder = builder.default_header("x-name", "José");
    let request = sent(builder.default_header("x-custom", "a  value"), hello(MODEL)).await;
    let signed = verify(&request, SECRET_KEY).headers;
    let is_signed = |name: &str| signed.iter().any(|signed| signed == name);
    for name in unsigned {
        assert_eq!(request.header(name), Some("value"));
        assert!(!is_signed(name), "{signed:?}");
    }
    assert!(is_signed("x-custom") && is_signed("anthropic-workspace-id"));
    assert!(request.headers.contains_key("x-name") && !is_signed("x-name"));
}

#[tokio::test]
async fn only_a_removed_authorization_leaves_a_request_unsigned() {
    verify(
        &sent(aws().remove_default_header("x-api-key"), hello(MODEL)).await,
        SECRET_KEY,
    );
    let unsigned = sent(aws().remove_default_header("authorization"), hello(MODEL)).await;
    assert_eq!(unsigned.header("authorization"), None);
}

#[tokio::test]
async fn every_value_of_a_query_parameter_is_signed() {
    let (client, mock) = build(
        aws()
            .base_url("http://localhost:4010?x=y+z")
            .default_query("a b", "c+d/é"),
    );
    mock.push_json(200, r#"{"data":[],"next_page":null}"#);
    client
        .files()
        .list(FileListParams::new().ids(["file_2", "file_1"]))
        .await
        .unwrap();
    let request = mock.last_request();
    assert_eq!(request.query_pairs().len(), 4);
    assert!(request.uri.query().unwrap().contains("x=y%20z&a%20b=c%2Bd"));
    assert!(request.body.is_empty());
    verify(&request, SECRET_KEY);
}

#[tokio::test]
async fn uploads_are_signed_byte_for_byte() {
    let png = b"\x89PNG\r\n\x1a\n\xff\xfe\x00".to_vec();
    let pieces = png
        .chunks(3)
        .map(|piece| Ok::<_, std::io::Error>(piece.to_vec()))
        .collect::<Vec<_>>();
    for upload in [
        Upload::from_bytes(png.clone(), "pixel.png"),
        Upload::from_stream_with_length(futures_util::stream::iter(pieces), 11, "pixel.png"),
    ] {
        let (client, mock) = build(aws());
        mock.push_json(200, FILE);
        client.files().upload(upload).await.unwrap();
        let request = mock.last_request();
        assert!(request.body.windows(png.len()).any(|window| window == png));
        verify(&request, SECRET_KEY);
    }
}

#[tokio::test]
async fn a_credential_on_a_copy_replaces_the_copied_one() {
    let (old, _) = mocked(aws_platform().auth(temporary_key("old", "old", "old")));
    let rotated = sent(
        old.to_builder().auth(temporary_key("new", "new", "new")),
        hello(MODEL),
    )
    .await;
    assert_eq!(verify(&rotated, "new").access_key, "new");
    assert_eq!(rotated.header("x-amz-security-token"), Some("new"));

    let (gateway, _) = mocked(aws_platform().auth(Auth::None));
    verify(
        &sent(gateway.to_builder().auth(test_key()), hello(MODEL)).await,
        SECRET_KEY,
    );
}

#[tokio::test]
async fn every_attempt_is_signed_anew() {
    let (client, mock) = build(aws());
    mock.push_json(429, r#"{"message":"Too many requests"}"#)
        .push_json(200, MESSAGE);
    create(&client).await.unwrap();
    let requests = mock.requests();
    assert_eq!(requests[1].header("x-stainless-retry-count"), Some("1"));
    assert_ne!(
        requests[0].header("authorization"),
        requests[1].header("authorization")
    );
    for request in &requests {
        verify(request, SECRET_KEY);
    }
}

#[tokio::test]
async fn a_signing_client_has_no_credential_to_hand_out() {
    let (client, _) = build(aws());

    let error = client.authorization().await.unwrap_err();

    assert!(
        matches!(error, RequestError::Unsupported { .. }),
        "{error:?}"
    );
}

#[tokio::test]
async fn the_url_sent_is_logged_and_the_signature_redacted() {
    let key = temporary_key("my-key-id", "my-secret-key", "my-session-token");
    let (client, mock) = mocked(aws_platform().auth(key));
    mock.push_json(200, "{}");

    let (_, log) = logged(Level::TRACE, async {
        let call = client.messages().create(hello(MODEL));
        call.unvalidated().await.unwrap();
    })
    .await;

    let sent = mock.last_request();
    assert_eq!(
        sent.header("x-amz-security-token"),
        Some("my-session-token")
    );
    assert!(log.contains(&format!("url=\"{}\"", sent.uri)), "{log}");
    assert!(
        log.contains(r#""x-amz-security-token": "REDACTED""#),
        "{log}"
    );
    let signature = sent
        .header("authorization")
        .unwrap()
        .rsplit('=')
        .next()
        .unwrap();
    for secret in ["my-key-id", "my-secret-key", "my-session-token", signature] {
        assert!(!log.contains(secret), "{secret} in {log}");
    }
}

#[tokio::test]
async fn no_log_target_shows_a_credential_header() {
    let key = temporary_key(ACCESS_KEY, SECRET_KEY, "my-session-token");
    let builder = aws_platform().auth(key);
    let (client, mock) = mocked(builder.default_header("x-api-key", "my-gateway-key"));
    mock.push_json(200, "{}");
    ask_every_subscriber();
    let lines = Lines::default();
    let writer = lines.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(Level::TRACE)
        .with_writer(move || writer.clone())
        .finish();

    let call = client.messages().create(hello(MODEL)).unvalidated();
    call.send().with_subscriber(subscriber).await.unwrap();

    let sent = mock.last_request();
    assert_eq!(sent.header("x-api-key"), Some("my-gateway-key"));
    let log = lines.text();
    assert!(log.contains("sending request"), "{log}");
    assert!(log.contains("signing request"), "{log}");
    for secret in ["my-gateway-key", "my-session-token"] {
        assert!(!log.contains(secret), "{log}");
    }
}
