// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Claude Platform on AWS, and the settings that all AWS platforms share.

use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

use anthropic::{
    CallError, Client, ConfigError,
    error::RequestError,
    middleware,
    platforms::aws::{self, Auth},
};

use crate::common::{aws::*, platforms::*};

#[tokio::test]
async fn a_message_is_the_request_of_the_claude_api() {
    let first_party = sent(Client::builder().api_key("key"), hello(MODEL)).await;
    let request = sent(
        keyed().default_header("anthropic-beta", "one"),
        hello(MODEL),
    )
    .await;
    assert_eq!(
        request.uri,
        "https://aws-external-anthropic.us-west-2.api.aws/v1/messages"
    );
    let user_agent = format!("AnthropicAws/Rust {}", anthropic::VERSION);
    assert_eq!(request.header("user-agent"), Some(&*user_agent));
    assert_eq!(request.body, first_party.body);
    assert_eq!(
        request.header("anthropic-version"),
        Some(Client::API_VERSION)
    );
    assert_eq!(request.header("anthropic-beta"), Some("one"));
}

#[test]
fn a_missing_setting_is_named() {
    let builder = aws::Client::builder;
    let key = || Auth::ApiKey("key".into());
    for (builder, missing) in [
        (
            builder().auth(key()).workspace_id("w"),
            ["region", "ANTHROPIC_AWS_BASE_URL"],
        ),
        (
            builder().region("r").workspace_id("w"),
            ["credentials", "ANTHROPIC_AWS_API_KEY"],
        ),
        (
            builder().region("r").auth(key()),
            ["workspace", "ANTHROPIC_AWS_WORKSPACE_ID"],
        ),
    ] {
        let error = build_error(builder);
        assert!(
            matches!(error, ConfigError::MissingSetting { .. }),
            "{error:?}"
        );
        assert_says(&error, &missing);
    }
}

#[test]
fn a_base_url_stands_in_for_the_region() {
    let builder = aws::Client::builder().workspace_id("w").auth(Auth::None);

    let (client, _) = build(builder.base_url("https://gateway.test"));

    assert_eq!(client.base_url(), "https://gateway.test");
}

#[test]
fn a_blank_credential_fails_the_build() {
    let (original, _) = mocked(keyed());
    let errors = each!(|p| build_error(
        p.auth(Auth::ApiKey("key".into()))
            .auth(Auth::ApiKey(" ".into()))
    ));
    let on_a_copy = build_error(original.to_builder().auth(Auth::ApiKey("".into())));
    for error in errors.into_iter().chain([on_a_copy]) {
        assert!(
            matches!(error, ConfigError::InvalidSetting { .. }),
            "{error:?}"
        );
        assert_says(&error, &["`auth`", "blank"]);
    }
    build(
        aws_platform()
            .auth(Auth::ApiKey("".into()))
            .auth(Auth::None),
    );
}

#[test]
fn a_blank_region_or_workspace_fails_the_build() {
    let (original, _) = mocked(keyed());
    for (builder, setter) in [
        (keyed().region(" "), "region"),
        (original.to_builder().region(""), "region"),
        (keyed().workspace_id(" "), "workspace_id"),
    ] {
        let error = build_error(builder);
        assert!(
            matches!(error, ConfigError::InvalidSetting { .. }),
            "{error:?}"
        );
        assert_says(&error, &[setter]);
    }
}

#[tokio::test]
async fn an_api_key_is_sent_as_a_bearer_token_without_a_signature() {
    for builder in each_platform!(|platform| platform.auth(Auth::ApiKey("cloud-key".into()))) {
        let seen = Arc::new(AtomicUsize::new(0));
        let count = Arc::clone(&seen);
        let builder = builder.middleware(middleware::from_fn(
            move |request: middleware::Request, next: middleware::Next| {
                if request.headers().contains_key("authorization") {
                    count.fetch_add(1, Ordering::SeqCst);
                }
                async move { next.run(request).await }
            },
        ));
        let request = sent(builder, hello(MODEL)).await;
        assert_eq!(request.header("authorization"), Some("Bearer cloud-key"));
        assert_eq!(request.header("x-api-key"), None);
        assert_eq!(request.header("x-amz-date"), None);
        assert_eq!(seen.load(Ordering::SeqCst), 1);
    }
}

#[tokio::test]
async fn api_key_provider_is_called_for_each_request() {
    let keys = || {
        let asked = Arc::new(AtomicUsize::new(0));
        move || async move {
            Ok::<_, std::io::Error>(format!("key-{}", asked.fetch_add(1, Ordering::SeqCst)))
        }
    };
    for (client, mock) in each!(|platform| build(platform.auth(Auth::api_key_provider(keys())))) {
        mock.push_json(200, MESSAGE);
        create(&client).await.unwrap();
        for (request, key) in [
            (mock.last_request(), "Bearer key-0"),
            (
                sent(client.to_builder(), hello(MODEL)).await,
                "Bearer key-1",
            ),
        ] {
            assert_eq!(request.header("authorization"), Some(key));
            assert_eq!(request.header("x-amz-date"), None);
            assert_eq!(request.header("anthropic-beta"), None);
            assert_eq!(request.json().get("anthropic_beta"), None);
        }
    }
}

#[test]
fn a_region_cannot_name_another_host() {
    for region in ["evil.test/", "us-east-1.evil.test#", "a@b", "us east"] {
        let error = build_error(keyed().region(region));
        assert!(
            matches!(error, ConfigError::InvalidSetting { .. }),
            "{region}"
        );
    }
}

#[tokio::test]
async fn a_client_returns_its_settings_and_a_copy_changes_them() {
    let (client, _) = mocked(keyed());
    assert_eq!(client.region(), Some("us-west-2"));
    assert_eq!(client.workspace_id(), Some("wrkspc_test"));

    let copy = client.to_builder().region("eu-west-1");
    let moved = sent(copy.workspace_id("wrkspc_new"), hello(MODEL)).await;
    assert_eq!(
        moved.uri.host(),
        Some("aws-external-anthropic.eu-west-1.api.aws")
    );
    assert_eq!(moved.header("anthropic-workspace-id"), Some("wrkspc_new"));
    assert_eq!(moved.header("authorization"), Some("Bearer cloud-key"));
}

#[tokio::test]
async fn the_workspace_of_a_call_wins_and_a_default_header_does_not() {
    let (client, mock) = build(keyed().default_header("anthropic-workspace-id", "wrkspc_default"));
    mock.push_json(200, MESSAGE).push_json(200, MESSAGE);
    create(&client).await.unwrap();
    assert_eq!(
        mock.last_request().header("anthropic-workspace-id"),
        Some("wrkspc_test")
    );
    client
        .messages()
        .create(hello(MODEL).workspace_id("wrkspc_call"))
        .await
        .unwrap();
    assert_eq!(
        mock.last_request().header("anthropic-workspace-id"),
        Some("wrkspc_call")
    );
}

#[tokio::test]
async fn a_default_header_can_hold_the_workspace_or_the_credential() {
    let builder = aws::Client::builder().region("r");
    let workspace = builder
        .clone()
        .auth(Auth::ApiKey("key".into()))
        .default_header("Anthropic-Workspace-Id", "wrkspc_header");
    let request = sent(workspace, hello(MODEL)).await;
    assert_eq!(
        request.header("anthropic-workspace-id"),
        Some("wrkspc_header")
    );

    let credential = builder
        .workspace_id("w")
        .default_header("authorization", "Bearer mine");
    let request = sent(credential, hello(MODEL)).await;
    assert_eq!(request.header("authorization"), Some("Bearer mine"));
}

#[tokio::test]
async fn without_auth_a_workspace_is_still_sent() {
    let request = sent(keyed().auth(Auth::None), hello(MODEL)).await;
    assert_eq!(
        request.header("anthropic-workspace-id"),
        Some("wrkspc_test")
    );
}

#[tokio::test]
async fn a_method_that_the_platform_lacks_is_refused() {
    use anthropic::types::user_profiles::action_urls::{ActionUrlCreateParams, UserProfileAction};

    let (client, mock) = build(keyed());
    let action = ActionUrlCreateParams::builder()
        .user_profile_id("uprof_1")
        .action(UserProfileAction::enroll_end_user())
        .build();

    let action_url = client.user_profiles().action_urls().create(action);
    let error = action_url.await.unwrap_err();

    assert!(
        matches!(error, CallError::Request(RequestError::Unsupported { .. })),
        "{error:?}"
    );
    assert_says(&error, &["Claude Platform on AWS"]);
    assert!(mock.requests().is_empty());
}
