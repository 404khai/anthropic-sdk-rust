// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Clients of the platforms over a mock transport, and assertions about what they send and refuse.

use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

use anthropic::{
    Client, ClientBuilder, ConfigError,
    credentials::Credentials,
    middleware::{self, Middleware},
    platforms::{Builder, Platform},
    transport::mock::{InstantSleep, MockHttpClient, RecordedRequest},
    types::{
        beta::messages as beta,
        messages::{MessageCreateParams, MessageParam},
    },
};

pub use crate::common::mocked::mocked;

pub const MESSAGE: &str = r#"{"id":"msg_1","type":"message","role":"assistant","model":"claude-sonnet-4-5","content":[{"type":"text","text":"Hello"}],"stop_reason":"end_turn","stop_sequence":null,"usage":{"input_tokens":1,"output_tokens":1}}"#;

/// Anthropic's own credentials and host, which no platform may use.
pub const FIRST_PARTY: [(&str, &str); 3] = [
    ("ANTHROPIC_API_KEY", "first-party-key"),
    ("ANTHROPIC_AUTH_TOKEN", "first-party-token"),
    ("ANTHROPIC_BASE_URL", "https://first-party.invalid"),
];

pub fn hello(model: &str) -> MessageCreateParams {
    MessageCreateParams::builder()
        .model(model)
        .messages([MessageParam::user("Hello")])
        .max_tokens(1024)
        .build()
}

pub fn beta_hello(model: &str) -> beta::MessageCreateParams {
    beta::MessageCreateParams::builder()
        .model(model)
        .messages([beta::BetaMessageParam::user("Hello")])
        .max_tokens(1024)
        .build()
}

pub fn build<P: Platform>(builder: Builder<P>) -> (Client, MockHttpClient) {
    let (client, mock) = mocked(builder);
    (client.into(), mock)
}

pub fn build_on<P: Platform>(builder: Builder<P>, mock: &MockHttpClient) -> Client {
    let client = builder
        .http_client(mock.clone())
        .async_sleep(InstantSleep::new())
        .build();
    client.expect("the client builds").into()
}

/// Returns a builder of the type that all platforms share.
pub fn any<P: Platform>(builder: Builder<P>) -> ClientBuilder {
    build(builder).0.to_builder()
}

/// Sends one message and returns its request.
pub async fn sent<P: Platform>(
    builder: Builder<P>,
    params: MessageCreateParams,
) -> RecordedRequest {
    let (client, mock) = build(builder);
    mock.push_json(200, MESSAGE);
    client.messages().create(params).await.expect("a message");
    mock.last_request()
}

pub fn build_error<P: Platform>(builder: Builder<P>) -> ConfigError {
    let client = builder
        .http_client(MockHttpClient::new())
        .async_sleep(InstantSleep::new())
        .build();
    client.expect_err("the client is refused")
}

/// Asserts that `said` contains each of `words`, and not only as a part of a longer word.
#[track_caller]
pub fn assert_says(said: &impl std::fmt::Display, words: &[&str]) {
    let said = said.to_string();
    let is_part = |c: char| c.is_alphanumeric() || c == '_';
    for word in words {
        let found = said.match_indices(word).any(|(start, _)| {
            let (before, after) = (&said[..start], &said[start + word.len()..]);
            !before.ends_with(is_part) && !after.starts_with(is_part)
        });
        assert!(found, "{word}: {said}");
    }
}

/// Asserts that neither the error nor a cause shows the secret, also in `Debug` output.
#[track_caller]
pub fn assert_hides(error: &(impl std::error::Error + 'static), secret: &str) {
    let first: &dyn std::error::Error = error;
    for cause in std::iter::successors(Some(first), |cause| cause.source()) {
        let shown = format!("{cause} {cause:?} {cause:#?}");
        assert!(!shown.contains(secret), "{shown}");
    }
}

#[track_caller]
pub fn assert_nothing_first_party(request: &RecordedRequest) {
    let shown = format!("{} {:?}", request.uri, request.body);
    assert!(!shown.contains("first-party"), "{shown}");
    for (name, value) in &request.headers {
        let value = value.to_str().unwrap();
        assert!(!value.contains("first-party"), "{name}: {value}");
    }
}

/// Returns the headers that `Client::authorization` has for a custom request.
pub async fn handed_out<P: Platform>(builder: Builder<P>) -> http::HeaderMap {
    let (client, _) = build(builder);
    let mut headers = http::HeaderMap::new();
    client.authorization().await.unwrap().apply_to(&mut headers);
    headers
}

/// Returns middleware that sends every request to `url`, with this API key if there is one.
pub fn move_to(url: &'static str, key: Option<&'static str>) -> impl Middleware {
    middleware::from_fn(
        move |mut request: middleware::Request, next: middleware::Next| {
            *request.uri_mut() = url.parse().unwrap();
            if let Some(key) = key {
                let headers = request.headers_mut();
                headers.insert("x-api-key", key.parse().unwrap());
            }
            next.run(request)
        },
    )
}

/// Creates a provider of tokens `token-1`, `token-2`, …, and a counter of its calls.
pub fn counting_provider() -> (impl Credentials + Clone, Arc<AtomicUsize>) {
    let asked = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&asked);
    let provider = move || {
        let number = count.fetch_add(1, Ordering::SeqCst) + 1;
        async move { std::io::Result::Ok(format!("token-{number}")) }
    };
    (provider, asked)
}

/// The builders of the platforms read these when a client is built.
#[test]
fn the_environment_sets_nothing_that_these_tests_would_read() {
    for name in [
        "ANTHROPIC_AWS_API_KEY",
        "ANTHROPIC_AWS_BASE_URL",
        "ANTHROPIC_BEDROCK_BASE_URL",
        "ANTHROPIC_BEDROCK_MANTLE_BASE_URL",
        "ANTHROPIC_CUSTOM_HEADERS",
        "ANTHROPIC_FOUNDRY_BASE_URL",
        "ANTHROPIC_GOOGLE_CLOUD_BASE_URL",
        "ANTHROPIC_GOOGLE_CLOUD_LOCATION",
        "ANTHROPIC_VERTEX_BASE_URL",
        "AWS_BEARER_TOKEN_BEDROCK",
    ] {
        let value = std::env::var(name).unwrap_or_default();
        assert!(value.trim().is_empty(), "unset {name} to run these tests");
    }
}
