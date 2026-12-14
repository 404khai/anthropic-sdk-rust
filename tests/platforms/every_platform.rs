// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! What holds on every platform. Each platform adds its cases to the list.

use std::sync::atomic::Ordering;

use anthropic::{
    CallError, ClientBuilder, ConfigError,
    credentials::{AccessToken, Credentials, SharedCredentials},
    error::RequestError,
    middleware,
};
use serde_json::Value;

use crate::common::{
    child::{Child, in_env},
    logs,
    platforms::*,
    profiles::Files,
};

pub const MODEL: &str = "claude-sonnet-4-5";
pub const SECRET: &str = "cloud-secret";

/// A platform whose credential is [`SECRET`].
pub struct Case {
    pub builder: ClientBuilder,
    /// The header and the value that the credential is sent as.
    pub header: &'static str,
    pub credential: &'static str,
    /// The debug output of the platform's own builder and client.
    pub shown: String,
    pub without_auth: ClientBuilder,
    pub with_provider: Option<fn(SharedCredentials) -> ClientBuilder>,
    pub host: &'static str,
    /// The end of the scope of spans, and the provider that they name.
    #[cfg_attr(
        not(feature = "opentelemetry-0_33"),
        allow(dead_code, reason = "only the tests of spans read it")
    )]
    pub span: (&'static str, &'static str),
}

#[allow(clippy::vec_init_then_push)] // each push has its feature
pub fn cases() -> Vec<Case> {
    #[allow(unused_mut)] // without the platforms
    let mut cases = Vec::new();
    // AWS
    #[cfg(all(feature = "aws", feature = "bedrock"))]
    cases.extend(crate::common::aws::cases());

    // Google Cloud
    #[cfg(feature = "google-cloud-no-google-auth")]
    cases.push(crate::platforms::google_cloud::case());
    #[cfg(feature = "vertex-no-google-auth")]
    cases.push(crate::platforms::vertex::case());

    // Microsoft
    #[cfg(feature = "foundry")]
    cases.push(crate::platforms::foundry::case());

    cases
}

pub fn with_provider(provider: &(impl Credentials + Clone)) -> Vec<ClientBuilder> {
    let builders = cases().into_iter().filter_map(|case| case.with_provider);
    let shared = || SharedCredentials::new(provider.clone());
    builders.map(|builder| builder(shared())).collect()
}

#[tokio::test]
async fn the_credential_goes_to_a_plain_http_base_url_that_the_caller_chose() {
    for host in ["localhost:4010", "gateway.test"] {
        for Case {
            builder,
            header,
            credential,
            ..
        } in cases()
        {
            let builder = builder.base_url(format!("http://{host}"));

            let request = sent(builder, hello(MODEL)).await;

            assert_eq!(request.uri.authority().unwrap(), host);
            assert_eq!(request.header(header), Some(credential), "{header}");
        }
    }
}

#[tokio::test]
async fn the_credential_follows_a_request_that_middleware_moved_to_another_https_host() {
    for Case {
        builder,
        header,
        credential,
        ..
    } in cases()
    {
        let moved = move_to("https://gateway.test/anthropic/v1/messages", None);

        let request = sent(builder.middleware(moved), hello(MODEL)).await;

        assert_eq!(request.uri.host(), Some("gateway.test"));
        assert_eq!(request.header(header), Some(credential), "{header}");
    }
}

#[tokio::test]
async fn a_redirect_to_another_host_does_not_carry_the_credential() {
    for Case {
        builder, header, ..
    } in cases()
    {
        let (client, mock) = build(builder);
        let moved = http::Response::builder()
            .status(307)
            .header("location", "https://elsewhere.test/x")
            .body("")
            .unwrap();
        mock.push_response(moved).push_json(200, MESSAGE);

        client.messages().create(hello(MODEL)).await.unwrap();

        let request = mock.last_request();
        assert_eq!(request.uri.host(), Some("elsewhere.test"));
        assert_eq!(request.header(header), None);
    }
}

#[tokio::test]
async fn the_credential_is_handed_out_for_custom_requests() {
    for Case {
        builder,
        header,
        credential,
        ..
    } in cases()
    {
        let headers = handed_out(builder).await;

        assert_eq!(headers.len(), 1);
        assert_eq!(headers[header], credential);
    }
}

#[tokio::test]
async fn logs_show_no_credential() {
    for Case { builder, .. } in cases() {
        logs::record();

        sent(builder, hello(MODEL)).await;

        let logged = logs::all();
        assert!(!logged.is_empty());
        assert!(!logged.contains(SECRET), "{logged}");
    }
}

#[tokio::test]
async fn an_authorization_of_the_caller_wins_and_no_token_is_asked_for() {
    let (provider, asked) = counting_provider();
    for builder in with_provider(&provider) {
        let by_middleware =
            middleware::from_fn(|mut request: middleware::Request, next: middleware::Next| {
                let mine = "Bearer mine".parse().unwrap();
                request.headers_mut().insert("authorization", mine);
                next.run(request)
            });
        for builder in [
            builder
                .clone()
                .default_header("Authorization", "Bearer mine"),
            builder.clone().middleware(by_middleware),
        ] {
            let request = sent(builder, hello(MODEL)).await;
            assert_eq!(request.header("authorization"), Some("Bearer mine"));
        }

        let (client, mock) = build(builder);
        mock.push_json(200, MESSAGE).push_json(200, MESSAGE);
        let create = || client.messages().create(hello(MODEL));
        let with_header = create().header("AUTHORIZATION", "Bearer mine");
        with_header.await.unwrap();
        let request = mock.last_request();
        assert_eq!(request.header("authorization"), Some("Bearer mine"));
        create().remove_header("authorization").await.unwrap();
        assert_eq!(mock.last_request().header("authorization"), None);
    }
    assert_eq!(asked.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn an_empty_token_is_an_error() {
    for builder in with_provider(&AccessToken::new("")) {
        let (client, mock) = build(builder);

        let error = client.messages().create(hello(MODEL)).await.unwrap_err();

        assert!(
            matches!(error, CallError::Request(RequestError::Credentials(_))),
            "{error:?}"
        );
        assert_says(&error, &["empty token"]);
        assert!(mock.requests().is_empty());
    }
}

#[tokio::test]
async fn a_request_to_another_host_gets_no_credential() {
    let builders = cases().into_iter().map(|case| case.builder);
    for builder in builders.chain(with_provider(&counting_provider().0)) {
        let (client, mock) = build(builder);
        mock.push_json(200, "{}");

        let _: Value = client.get("https://elsewhere.test/x").await.unwrap();

        let request = mock.last_request();
        assert_eq!(request.uri, "https://elsewhere.test/x");
        for name in ["authorization", "x-api-key"] {
            assert_eq!(request.header(name), None, "{}", client.base_url());
        }
    }
}

#[test]
fn anthropic_credentials_are_refused() {
    for Case { builder, .. } in cases() {
        for (setter, builder) in [
            ("api_key", builder.clone().api_key("key")),
            ("auth_token", builder.clone().auth_token("token")),
            ("credentials", builder.credentials(AccessToken::new("t"))),
        ] {
            let error = build_error(builder);
            assert!(
                matches!(error, ConfigError::UnsupportedCredentials { .. }),
                "{error:?}"
            );
            assert_says(&error, &[setter, "auth"]);
        }
    }
}

#[test]
fn debug_output_shows_no_credential() {
    for Case { shown, .. } in cases() {
        assert!(!shown.contains(SECRET), "{shown}");
    }
}

#[test]
fn a_saved_login_is_not_used() {
    let files = Files::new();
    files.write(
        "configs/default.json",
        r#"{"base_url":"https://first-party.invalid","workspace_id":"first-party-workspace","authentication":{"type":"user_oauth"}}"#,
    );
    files.write(
        "credentials/default.json",
        r#"{"type":"oauth_token","access_token":"first-party-token"}"#,
    );
    let child = Child::new().env("ANTHROPIC_CONFIG_DIR", files.path());
    child.env("ANTHROPIC_PROFILE", "default").run(async || {
        for Case { builder, .. } in cases() {
            assert_nothing_first_party(&sent(builder, hello(MODEL)).await);
        }
    });
}

#[test]
fn anthropic_settings_in_the_environment_are_not_used() {
    for variables in [&FIRST_PARTY[..], &FIRST_PARTY[1..]] {
        in_env(variables, async || {
            for case in cases() {
                let request = sent(case.builder, hello(MODEL)).await;
                assert_nothing_first_party(&request);
                assert_eq!(request.header(case.header), Some(case.credential));

                let request = sent(case.without_auth, hello(MODEL)).await;
                assert_nothing_first_party(&request);
                assert_eq!(request.uri.host(), Some(case.host));
                assert_eq!(request.header(case.header), None);
            }
            for builder in with_provider(&AccessToken::new("provided")) {
                let request = sent(builder, hello(MODEL)).await;
                assert_nothing_first_party(&request);
                assert_eq!(request.header("authorization"), Some("Bearer provided"));
            }
        });
    }
}
