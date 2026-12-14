// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Microsoft Foundry.

use std::sync::atomic::Ordering;

use anthropic::{
    CallError, Client, ConfigError, Error, ErrorType,
    error::RequestError,
    middleware,
    platforms::{foundry, foundry::Auth},
    transport::{Body, client_fn, http, mock::InstantSleep},
    types::messages::{Message, MessageCountTokensParams, MessageParam},
};

use crate::{
    common::platforms::*,
    platforms::every_platform::{Case, SECRET},
};

const MODEL: &str = "my-deployment";
const BASE_URL: &str = "https://my-resource.services.ai.azure.com/anthropic";

pub fn builder() -> foundry::ClientBuilder {
    foundry::Client::builder()
        .resource("my-resource")
        .auth(Auth::ApiKey("foundry-key".into()))
}

pub fn case() -> Case {
    let settings = || foundry::Client::builder().resource("r");
    let builder = || settings().auth(Auth::ApiKey(SECRET.into()));
    Case {
        builder: any(builder()),
        header: "x-api-key",
        credential: SECRET,
        shown: format!(
            "{:?} {:?} {:?}",
            Auth::ApiKey(SECRET.into()),
            builder(),
            mocked(builder()).0
        ),
        without_auth: any(settings().auth(Auth::None)),
        with_provider: Some(|provider| {
            let builder = foundry::Client::builder().resource("r");
            any(builder.auth(Auth::TokenProvider(provider)))
        }),
        host: "r.services.ai.azure.com",
        span: ("foundry", "anthropic"),
    }
}

#[tokio::test]
async fn a_message_is_sent_as_to_anthropic_with_the_key_in_x_api_key() {
    let request = sent(builder(), hello(MODEL)).await;
    let first_party = sent(Client::builder().api_key("key"), hello(MODEL)).await;

    assert_eq!(request.uri.to_string(), format!("{BASE_URL}/v1/messages"));
    assert_eq!(request.body, first_party.body);
    assert_eq!(request.header("x-api-key"), Some("foundry-key"));
    assert_eq!(request.header("authorization"), None);
    assert_eq!(
        request.header("anthropic-version"),
        first_party.header("anthropic-version")
    );
    for name in request.headers.keys().filter(|name| *name != "x-api-key") {
        assert!(first_party.headers.contains_key(name), "{name}");
    }
    let version = env!("CARGO_PKG_VERSION");
    assert_eq!(
        request.header("user-agent"),
        Some(format!("AnthropicFoundry/Rust {version}").as_str())
    );
}

#[tokio::test]
async fn streams_token_counts_and_skills_are_served() {
    let (client, mock) = build(builder());
    mock.push_message_stream(Message::mock("Hello"))
        .push_json(200, r#"{"input_tokens":3}"#)
        .push_json(200, r#"{"data":[],"next_page":null,"has_more":false}"#);

    let mut events = client.messages().create_stream(hello(MODEL)).await.unwrap();
    let mut text = String::new();
    while let Some(event) = events.try_next().await.unwrap() {
        text.extend(event.text_delta());
    }
    assert_eq!(text, "Hello");
    let params = MessageCountTokensParams::builder()
        .messages([MessageParam::user("Hello")])
        .model(MODEL)
        .build();
    client.messages().count_tokens(params).await.unwrap();
    client
        .skills()
        .list(anthropic::types::skills::SkillListParams::new())
        .await
        .unwrap();

    let requests = mock.requests();
    let paths: Vec<_> = requests.iter().map(|request| request.uri.path()).collect();
    assert_eq!(
        paths,
        [
            "/anthropic/v1/messages",
            "/anthropic/v1/messages/count_tokens",
            "/anthropic/v1/skills",
        ]
    );
    for request in &requests {
        assert_eq!(request.header("x-api-key"), Some("foundry-key"));
    }
}

#[tokio::test]
async fn models_and_batches_are_refused() {
    let (client, mock) = build(builder());
    let batches = client.messages().batches();

    let refusals = [
        (
            "models",
            client
                .models()
                .list(anthropic::types::models::ModelListParams::new())
                .await
                .err()
                .map(<Error>::from),
        ),
        (
            "models",
            client
                .beta()
                .models()
                .retrieve("m")
                .await
                .err()
                .map(<Error>::from),
        ),
        (
            "batches",
            batches
                .list(anthropic::types::messages::batches::BatchListParams::new())
                .await
                .err()
                .map(<Error>::from),
        ),
        (
            "batches",
            client
                .beta()
                .messages()
                .batches()
                .retrieve("b")
                .await
                .err()
                .map(<Error>::from),
        ),
    ];
    for (api, error) in refusals {
        let Some(Error::Request(error)) = error else {
            panic!("{api} was not refused");
        };
        assert!(matches!(error, RequestError::Unsupported { .. }), "{error}");
        assert_says(&error, &["Microsoft Foundry", api]);
    }
    assert!(mock.requests().is_empty());

    mock.push_json(200, "{}");
    client.get::<serde_json::Value>("/v1/models").await.unwrap();
}

#[tokio::test]
async fn the_provider_is_asked_for_every_attempt() {
    let (provider, _) = counting_provider();
    let foundry = foundry::Client::builder()
        .resource("my-resource")
        .auth(Auth::token_provider(provider));
    let (client, mock) = build(foundry);
    mock.push_api_error(529, ErrorType::Overloaded, "Overloaded")
        .push_json(200, MESSAGE)
        .push_json(200, MESSAGE);

    client.messages().create(hello(MODEL)).await.unwrap();
    let copy = build_on(client.to_builder(), &mock);
    copy.messages().create(hello(MODEL)).await.unwrap();

    for (number, request) in (1..).zip(mock.requests()) {
        let bearer = format!("Bearer token-{number}");
        assert_eq!(request.header("authorization"), Some(bearer.as_str()));
        assert_eq!(request.header("x-api-key"), None);
    }
}

#[tokio::test]
async fn a_failing_provider_is_named_in_the_error() {
    let failing = || async { Err::<String, _>(std::io::Error::other("not signed in")) };
    let foundry = foundry::Client::builder()
        .resource("my-resource")
        .auth(Auth::token_provider(failing));
    let (client, mock) = build(foundry);

    let Err(CallError::Request(error)) = client.messages().create(hello(MODEL)).await else {
        panic!("no token, no message");
    };

    assert!(matches!(error, RequestError::Credentials(_)), "{error:?}");
    let said = error.to_string();
    assert!(said.contains("the token provider: not signed in"), "{said}");
    assert!(mock.requests().is_empty());
}

#[tokio::test]
async fn a_credential_header_of_the_caller_wins_over_the_one_of_that_name() {
    let (provider, asked) = counting_provider();
    let with_provider = || {
        foundry::Client::builder()
            .resource("r")
            .auth(Auth::token_provider(provider.clone()))
    };

    for (builder, name, key, bearer) in [
        (any(builder()), "X-Api-Key", Some("mine"), None),
        (
            any(builder()),
            "Authorization",
            Some("foundry-key"),
            Some("mine"),
        ),
        (any(with_provider()), "Authorization", None, Some("mine")),
        (
            any(with_provider()),
            "X-Api-Key",
            Some("mine"),
            Some("Bearer token-1"),
        ),
    ] {
        let request = sent(builder.default_header(name, "mine"), hello(MODEL)).await;
        assert_eq!(request.header("x-api-key"), key);
        assert_eq!(request.header("authorization"), bearer);
    }
    assert_eq!(asked.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn middleware_does_not_see_the_key() {
    let no_key = middleware::from_fn(|request: middleware::Request, next: middleware::Next| {
        assert!(!request.headers().contains_key("x-api-key"));
        assert!(!request.headers().contains_key("authorization"));
        next.run(request)
    });

    let request = sent(builder().middleware(no_key), hello(MODEL)).await;

    assert_eq!(request.header("x-api-key"), Some("foundry-key"));
}

#[cfg(feature = "reqwest")]
#[tokio::test]
async fn an_upload_of_unknown_size_has_a_content_length() {
    let (base_url, server) = crate::support::serve(vec![
        crate::support::Exchange::new(200, r#"{"id":"file_1"}"#)
            .header("content-type", "application/json"),
    ]);
    let client = foundry::Client::builder().auth(Auth::None).no_proxy();
    let client = client.base_url(base_url).build().unwrap();
    let chunks = ["first ", "second"].map(std::io::Result::Ok);

    let upload = anthropic::Upload::from_stream(futures_util::stream::iter(chunks), "a.txt");
    client.files().upload(upload).unvalidated().await.unwrap();

    let request = crate::support::finish(server).await.remove(0);
    let length = request.body.len().to_string();
    assert_eq!(request.header("content-length"), Some(length.as_str()));
    assert_eq!(request.header("transfer-encoding"), None);
    assert!(request.body.contains("first second"));
}

#[tokio::test]
async fn an_empty_upload_of_unknown_size_has_a_content_length() {
    let (client, mock) = build(builder());
    mock.push_json(200, "{}");
    let nothing = Body::from_stream(futures_util::stream::empty::<std::io::Result<&str>>());

    let call = client.post::<serde_json::Value>("/v1/other");
    call.body("text/plain", nothing).await.unwrap();

    assert_eq!(mock.last_request().header("content-length"), Some("0"));
}

#[tokio::test]
async fn only_a_body_of_unknown_size_is_buffered() {
    let http = client_fn(|request: http::Request<Body>, _| async move {
        let is_streaming = request.body().is_streaming().to_string();
        Ok(http::Response::new(Body::from(is_streaming)))
    });
    let client = builder().http_client(http).async_sleep(InstantSleep::new());
    let client = client.build().unwrap();
    let post = || {
        let chunks = futures_util::stream::iter(["a", "b"].map(std::io::Result::Ok));
        let call = client.post::<bool>("/v1/other");
        call.body("text/plain", Body::from_stream(chunks))
    };

    assert!(post().header("content-length", "2").await.unwrap());
    assert!(!post().await.unwrap());
    assert!(!post().remove_header("content-type").await.unwrap());
}

#[tokio::test]
async fn a_copy_keeps_the_resource_and_key_and_can_replace_them() {
    let (client, _) = mocked(builder());
    let proxy = "https://proxy.test/anthropic";
    let resource_b = "https://b.services.ai.azure.com/anthropic";
    for (copy, base_url, key) in [
        (client.to_builder(), BASE_URL, "foundry-key"),
        (
            client.to_builder().auth(Auth::ApiKey("other".into())),
            BASE_URL,
            "other",
        ),
        (client.to_builder().base_url(proxy), proxy, "foundry-key"),
        (
            client.to_builder().resource(" b "),
            resource_b,
            "foundry-key",
        ),
    ] {
        let request = sent(copy, hello(MODEL)).await;
        assert_eq!(request.uri.to_string(), format!("{base_url}/v1/messages"));
        assert_eq!(request.header("x-api-key"), Some(key));
    }
}

#[tokio::test]
async fn a_new_resource_replaces_a_copied_base_url() {
    let a = "https://a.services.ai.azure.com/anthropic";
    let (client, _) = mocked(foundry::Client::builder().auth(Auth::None).base_url(a));
    assert_eq!(client.resource(), None);

    let request = sent(
        client.to_builder().auth(Auth::ApiKey("key-a".into())),
        hello(MODEL),
    )
    .await;
    assert_eq!(request.uri.to_string(), format!("{a}/v1/messages"));

    let other = client
        .to_builder()
        .resource("b")
        .auth(Auth::ApiKey("key-b".into()));
    let request = sent(other, hello(MODEL)).await;
    assert_eq!(request.uri.host(), Some("b.services.ai.azure.com"));
    assert_eq!(request.header("x-api-key"), Some("key-b"));
}

#[tokio::test]
async fn removing_authorization_leaves_the_key_and_removing_the_key_sends_none() {
    for (removed, key) in [("authorization", Some("foundry-key")), ("x-api-key", None)] {
        let request = sent(builder().remove_default_header(removed), hello(MODEL)).await;
        assert_eq!(request.header("x-api-key"), key);
    }
}

#[tokio::test]
async fn a_request_that_middleware_sent_to_anthropic_is_left_alone() {
    let foundry = foundry::Client::builder()
        .resource("r")
        .auth(Auth::token_provider(counting_provider().0));
    let to_anthropic = move_to("https://api.anthropic.com/v1/models", Some("own-key"));
    let (client, mock) = build(foundry.middleware(to_anthropic));
    mock.push_json(
        200,
        r#"{"data":[],"has_more":false,"first_id":null,"last_id":null}"#,
    );

    // Foundry itself does not support this method.
    let models = anthropic::types::models::ModelListParams::new();
    client.models().list(models).await.unwrap();

    assert_eq!(mock.last_request().header("authorization"), None);
}

#[tokio::test]
async fn the_key_follows_a_request_over_plain_http_only_to_this_machine() {
    for (url, key) in [
        ("http://127.0.0.1:8080/v1/messages", Some("foundry-key")),
        ("http://cache.test/lookup", None),
    ] {
        let request = sent(builder().middleware(move_to(url, None)), hello(MODEL)).await;
        assert_eq!(request.header("x-api-key"), key, "{url}");
    }
}

#[test]
fn a_resource_that_is_not_a_name_is_refused() {
    for resource in ["", "evil.test/", "a.b", "https://x.services.ai.azure.com"] {
        let builder = foundry::Client::builder()
            .resource(resource)
            .auth(Auth::ApiKey("key".into()));
        let error = build_error(builder);
        assert!(
            matches!(error, ConfigError::InvalidSetting { .. }),
            "{error:?}"
        );
        assert_says(&error, &["resource", "base_url"]);
    }
}

#[test]
fn a_resource_and_a_base_url_are_refused_together() {
    let copied = mocked(builder()).0.to_builder().resource("b");
    for builder in [builder(), copied] {
        let error = build_error(builder.base_url("https://proxy.test"));
        assert!(
            matches!(error, ConfigError::ConflictingSettings { .. }),
            "{error:?}"
        );
        assert_says(&error, &["`resource`", "`base_url`"]);
    }
}

#[tokio::test]
async fn the_last_credential_wins() {
    let tokens = || Auth::token_provider(counting_provider().0);
    for first in [
        Auth::ApiKey("first".into()),
        Auth::ApiKey("".into()),
        tokens(),
        Auth::None,
    ] {
        for (last, key, token) in [
            (Auth::ApiKey("last".into()), Some("last"), None),
            (tokens(), None, Some("Bearer token-1")),
            (Auth::None, None, None),
        ] {
            let request = sent(builder().auth(first.clone()).auth(last), hello(MODEL)).await;
            assert_eq!(request.header("x-api-key"), key);
            assert_eq!(request.header("authorization"), token);
        }
    }
}

#[test]
fn a_key_that_cannot_be_sent_fails_the_build() {
    let error = build_error(builder().auth(Auth::ApiKey("a\nb".into())));
    assert!(
        matches!(error, ConfigError::InvalidHeaderValue { .. }),
        "{error:?}"
    );
}

#[test]
fn a_blank_key_fails_the_build() {
    let error = build_error(builder().auth(Auth::ApiKey(" ".into())));
    assert!(
        matches!(error, ConfigError::InvalidSetting { .. }),
        "{error:?}"
    );
    assert_says(&error, &["`auth`", "blank"]);
}

#[test]
fn a_missing_setting_is_named() {
    let foundry = foundry::Client::builder;
    for (builder, says) in [
        (
            foundry().auth(Auth::ApiKey("key".into())),
            ["`resource`", "ANTHROPIC_FOUNDRY_RESOURCE"],
        ),
        (
            foundry().resource("r"),
            ["`auth`", "ANTHROPIC_FOUNDRY_API_KEY"],
        ),
    ] {
        let error = build_error(builder);
        assert!(
            matches!(error, ConfigError::MissingSetting { .. }),
            "{error:?}"
        );
        assert_says(&error, &says);
    }
}
