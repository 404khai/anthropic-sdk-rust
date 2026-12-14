// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Claude Models on Google Cloud.

use std::sync::atomic::Ordering;

use anthropic::{
    CallError, Client, ConfigError,
    credentials::AccessToken,
    error::RequestError,
    middleware,
    platforms::{Builder, Platform, google_cloud, google_cloud::Auth},
};
use serde_json::Value;

use crate::{
    common::platforms::*,
    platforms::every_platform::{Case, SECRET},
};

pub const MODEL: &str = "claude-sonnet-4-5";
const LOCATION: &str = "https://claude.googleapis.com/v1/projects/my-project/locations/global";

/// Returns a builder without credentials.
pub fn settings() -> google_cloud::ClientBuilder {
    google_cloud::ClientBuilder::from_env()
        .workspace_id("wrkspc_1")
        .project("my-project")
}

pub fn builder() -> google_cloud::ClientBuilder {
    settings().auth(Auth::AccessToken("google-token".into()))
}

pub fn case() -> Case {
    let builder = || settings().auth(Auth::AccessToken(SECRET.into()));
    Case {
        builder: any(builder()),
        header: "authorization",
        credential: "Bearer cloud-secret",
        shown: format!(
            "{:?} {:?} {:?}",
            Auth::AccessToken(SECRET.into()),
            builder(),
            mocked(builder()).0
        ),
        without_auth: any(settings().auth(Auth::None)),
        with_provider: Some(|provider| any(settings().auth(Auth::TokenProvider(provider)))),
        host: "claude.googleapis.com",
        span: ("google_cloud", "anthropic"),
    }
}

/// Returns the URL that a GET of the path is sent to.
async fn url_of<P: Platform>(builder: Builder<P>, path: &str) -> String {
    let (client, mock) = build(builder);
    mock.push_json(200, "{}");
    client.get::<Value>(path).await.unwrap();
    mock.last_request().uri.to_string()
}

#[tokio::test]
async fn a_message_is_sent_as_to_anthropic_with_googles_token() {
    let request = sent(builder(), hello(MODEL)).await;
    let first_party = sent(Client::builder().api_key("key"), hello(MODEL)).await;

    assert_eq!(
        request.uri.to_string(),
        format!("{LOCATION}/workspaces/wrkspc_1/invoke/v1/messages")
    );
    assert_eq!(request.body, first_party.body);
    assert_eq!(request.header("authorization"), Some("Bearer google-token"));
    assert_eq!(
        request.header("anthropic-version"),
        first_party.header("anthropic-version")
    );
    let names = |headers: &http::HeaderMap| {
        let mut names: Vec<_> = headers.keys().map(ToString::to_string).collect();
        names.sort();
        names
    };
    assert_eq!(names(&request.headers), names(&first_party.headers));
    let version = env!("CARGO_PKG_VERSION");
    assert_eq!(
        request.header("user-agent"),
        Some(format!("AnthropicGoogleCloud/Rust {version}").as_str())
    );
}

#[test]
fn the_base_url_is_made_of_project_location_and_workspace() {
    let (client, _) = mocked(builder());
    assert_eq!(
        client.base_url(),
        format!("{LOCATION}/workspaces/wrkspc_1/invoke")
    );

    let elsewhere = client
        .to_builder()
        .project("a/b")
        .location("us-central1")
        .workspace_id("c?d");
    let (copy, _) = mocked(elsewhere);
    assert_eq!(copy.workspace_id(), Some("c?d"));
    assert_eq!(copy.location(), "us-central1");
    assert_eq!(
        copy.base_url(),
        "https://claude.googleapis.com/v1/projects/a%2Fb/locations/us-central1/workspaces/c%3Fd/invoke"
    );
}

#[test]
fn project_location_and_workspace_are_trimmed() {
    let padded = builder()
        .project("my-project\n")
        .location(" global")
        .workspace_id("wrkspc_1\n");
    let (client, _) = mocked(padded);
    assert_eq!(
        client.base_url(),
        format!("{LOCATION}/workspaces/wrkspc_1/invoke")
    );
}

#[test]
fn a_value_that_would_change_the_route_is_refused() {
    for value in ["", " ", ".", "..", ";x", "..;x"] {
        for (name, builder) in [
            ("project", builder().project(value)),
            ("location", builder().location(value)),
            ("workspace_id", builder().workspace_id(value)),
        ] {
            let error = build_error(builder.clone());
            assert!(
                matches!(error, ConfigError::InvalidSetting { .. }),
                "{error:?}"
            );
            assert_says(&error, &[name]);
            build(builder.base_url("https://proxy.test"));
        }
    }
}

#[tokio::test]
async fn the_route_decides_between_organization_and_workspace() {
    let organization = format!("{LOCATION}/claudeOrganization/invoke");
    let workspace = format!("{LOCATION}/workspaces/wrkspc_1/invoke");
    for (path, base) in [
        ("/v1/organizations/workspaces", &organization),
        ("/v1/organizations/me?x=1", &organization),
        ("/v1/compliance/activities?limit=1", &organization),
        ("/v1/user_profiles", &organization),
        ("/v1/user_profiles?limit=1", &organization),
        ("/v1/user_profiles/uprof_1", &organization),
        ("/v1/user_profiles_other", &workspace),
        ("/v1/organizations", &workspace),
        ("/v1/organizations_other/x", &workspace),
        ("/v1/compliance", &workspace),
        ("/v1/compliance_other/x", &workspace),
        ("/v1/models", &workspace),
        ("/v1/messages/batches", &workspace),
        ("/v1/files/organizations/", &workspace),
    ] {
        assert_eq!(url_of(builder(), path).await, format!("{base}{path}"));
    }
    let relative = url_of(builder(), "v1/user_profiles").await;
    assert_eq!(relative, format!("{organization}/v1/user_profiles"));
}

#[tokio::test]
async fn the_next_page_of_an_organization_list_is_routed_too() {
    let (client, mock) = build(builder());
    mock.push_json(200, r#"{"data":[],"next_page":"page_2"}"#)
        .push_json(200, r#"{"data":[],"next_page":null}"#);

    let mut pages = client
        .user_profiles()
        .list(anthropic::types::user_profiles::UserProfileListParams::new())
        .pages();
    while pages.try_next().await.unwrap().is_some() {}

    assert_eq!(
        mock.last_request().uri.to_string(),
        format!("{LOCATION}/claudeOrganization/invoke/v1/user_profiles?page=page_2")
    );
}

#[tokio::test]
async fn a_base_url_takes_every_route() {
    let proxied = || builder().base_url("https://proxy.test/claude");
    for path in ["/v1/models", "/v1/organizations/me", "/v1/user_profiles"] {
        let url = url_of(proxied(), path).await;
        assert_eq!(url, format!("https://proxy.test/claude{path}"));
    }
}

#[tokio::test]
async fn an_absolute_url_is_not_routed() {
    let base_url = format!("{LOCATION}/workspaces/wrkspc_1/invoke");
    for url in [
        "https://claude.googleapis.com/v1/organizations/elsewhere",
        &base_url,
        &format!("{base_url}x"),
    ] {
        assert_eq!(url_of(builder(), url).await, url);
    }
}

#[tokio::test]
async fn a_host_that_middleware_chose_is_kept_and_the_path_is_routed() {
    let private =
        middleware::from_fn(|mut request: middleware::Request, next: middleware::Next| {
            let url = request
                .uri()
                .to_string()
                .replace("claude.googleapis.com", "private.test/google");
            *request.uri_mut() = url.parse().unwrap();
            next.run(request)
        });

    let url = url_of(builder().middleware(private), "/v1/user_profiles").await;

    let location = LOCATION.replace("claude.googleapis.com", "private.test/google");
    assert_eq!(
        url,
        format!("{location}/claudeOrganization/invoke/v1/user_profiles")
    );
}

#[tokio::test]
async fn the_headers_of_a_token_are_sent() {
    let token = AccessToken::new("t").header("x-goog-user-project", "quota");
    let builder = settings().auth(Auth::token_provider(token));

    let request = sent(builder, hello(MODEL)).await;

    assert_eq!(request.header("x-goog-user-project"), Some("quota"));
}

#[tokio::test]
async fn only_workspace_routes_need_a_workspace() {
    let (provider, asked) = counting_provider();
    let google_cloud = google_cloud::Client::builder().project("my-project");
    let (client, mock) = build(google_cloud.auth(Auth::token_provider(provider)));

    let error = client.messages().create(hello(MODEL)).await.unwrap_err();
    assert!(
        matches!(
            error,
            CallError::Request(RequestError::MissingSetting { .. })
        ),
        "{error:?}"
    );
    let says = ["workspace_id", "ANTHROPIC_GOOGLE_CLOUD_WORKSPACE_ID"];
    assert_says(&error, &says);
    assert!(mock.requests().is_empty());
    assert_eq!(asked.load(Ordering::SeqCst), 0);

    mock.push_json(200, r#"{"data":[],"next_page":null}"#);
    let profiles = client
        .user_profiles()
        .list(anthropic::types::user_profiles::UserProfileListParams::new());
    profiles.await.unwrap();
}

#[test]
fn a_missing_project_is_named() {
    let platform = || google_cloud::Client::builder().workspace_id("w");
    for auth in [Auth::AccessToken("t".into()), Auth::None] {
        let error = build_error(platform().auth(auth));
        assert!(
            matches!(error, ConfigError::MissingSetting { .. }),
            "{error:?}"
        );
        assert_says(&error, &["project", "ANTHROPIC_GOOGLE_CLOUD_PROJECT"]);
    }
}
