// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The environment variables of the Foundry client.

use anthropic::{
    ConfigError,
    platforms::{foundry, foundry::Auth},
};

use crate::{
    common::{child::in_env, platforms::*},
    platforms::every_platform::SECRET,
};

const MODEL: &str = "my-deployment";

fn builder() -> foundry::ClientBuilder {
    foundry::ClientBuilder::from_env()
        .resource("my-resource")
        .auth(Auth::ApiKey("foundry-key".into()))
}

#[test]
fn credentials_in_custom_headers_give_way_to_a_credential_in_code_only() {
    let variables = [
        (
            "ANTHROPIC_CUSTOM_HEADERS",
            "x-api-key: custom\nAuthorization: Bearer custom",
        ),
        ("ANTHROPIC_FOUNDRY_API_KEY", "env-key"),
    ];
    in_env(&variables, async || {
        let platform = || foundry::ClientBuilder::from_env().resource("r");
        let provider = counting_provider().0;
        for (builder, key, bearer) in [
            (platform(), Some("custom"), Some("Bearer custom")),
            (
                platform().auth(Auth::ApiKey("mine".into())),
                Some("mine"),
                None,
            ),
            (
                platform().auth(Auth::token_provider(provider)),
                None,
                Some("Bearer token-1"),
            ),
        ] {
            let request = sent(builder, hello(MODEL)).await;
            assert_eq!(request.header("x-api-key"), key);
            assert_eq!(request.header("authorization"), bearer);
        }
    });
}

#[test]
fn a_copy_keeps_what_the_variables_set() {
    let variables = [
        ("ANTHROPIC_FOUNDRY_RESOURCE", "from-env"),
        ("ANTHROPIC_FOUNDRY_API_KEY", "env-key"),
    ];
    in_env(&variables, async || {
        let (client, _) = mocked(foundry::ClientBuilder::from_env());
        assert_eq!(client.resource(), Some("from-env"));

        let (copy, _) = mocked(client.to_builder().default_header("x-copy", "1"));
        let request = sent(copy.to_builder(), hello(MODEL)).await;
        assert_eq!(request.uri.host(), Some("from-env.services.ai.azure.com"));
        assert_eq!(request.header("x-api-key"), Some("env-key"));
        let other = client.to_builder().resource("other");
        let request = sent(other, hello(MODEL)).await;
        assert_eq!(request.uri.host(), Some("other.services.ai.azure.com"));
    });
}

#[test]
fn a_blank_key_does_not_fall_back_to_the_variable() {
    in_env(&[("ANTHROPIC_FOUNDRY_API_KEY", "env-key")], async || {
        let from_env = || foundry::ClientBuilder::from_env().resource("r");
        let provider = counting_provider().0;
        for builder in [
            from_env(),
            mocked(from_env()).0.to_builder(),
            mocked(from_env().auth(Auth::ApiKey("key".into())))
                .0
                .to_builder(),
            mocked(from_env().auth(Auth::token_provider(provider)))
                .0
                .to_builder(),
        ] {
            let error = build_error(builder.auth(Auth::ApiKey(" ".into())));
            assert!(
                matches!(error, ConfigError::InvalidSetting { .. }),
                "{error:?}"
            );
        }
    });
}

#[test]
fn settings_come_from_the_environment() {
    let mut variables = FIRST_PARTY.to_vec();
    variables.extend([
        ("ANTHROPIC_FOUNDRY_RESOURCE", "from-env"),
        ("ANTHROPIC_FOUNDRY_API_KEY", "env-key"),
        ("ANTHROPIC_WEBHOOK_SIGNING_KEY", "env-webhook-key"),
    ]);
    in_env(&variables, async || {
        let from_env = foundry::ClientBuilder::from_env();
        let request = sent(from_env.clone(), hello(MODEL)).await;
        assert_eq!(request.uri.host(), Some("from-env.services.ai.azure.com"));
        assert_eq!(request.header("x-api-key"), Some("env-key"));
        assert_nothing_first_party(&request);
        let anonymous = from_env.clone().auth(Auth::None);
        assert_nothing_first_party(&sent(anonymous, hello(MODEL)).await);
        #[cfg(feature = "reqwest")]
        {
            let client = foundry::Client::from_env().unwrap();
            assert_eq!(client.resource(), Some("from-env"));
            assert_eq!(client.webhook_key(), Some("env-webhook-key"));
        }

        let request = sent(builder(), hello(MODEL)).await;
        assert_eq!(
            request.uri.host(),
            Some("my-resource.services.ai.azure.com")
        );
        assert_eq!(request.header("x-api-key"), Some("foundry-key"));

        let (client, _) = build(from_env.base_url("https://code.test"));
        assert_eq!(client.base_url(), "https://code.test");

        let foundry =
            foundry::ClientBuilder::from_env().auth(Auth::token_provider(counting_provider().0));
        let request = sent(foundry, hello(MODEL)).await;
        assert_eq!(request.header("authorization"), Some("Bearer token-1"));
        assert_eq!(request.header("x-api-key"), None);
    });
    let variables = [("ANTHROPIC_FOUNDRY_BASE_URL", "https://env.test/anthropic")];
    in_env(&variables, async || {
        let (client, _) = build(foundry::ClientBuilder::from_env().auth(Auth::ApiKey("k".into())));
        assert_eq!(client.base_url(), "https://env.test/anthropic");
        let (client, _) = mocked(foundry::ClientBuilder::from_env().auth(Auth::ApiKey("k".into())));
        let request = sent(client.to_builder().resource("b"), hello(MODEL)).await;
        assert_eq!(request.uri.host(), Some("b.services.ai.azure.com"));

        let error = build_error(builder());
        assert!(
            matches!(error, ConfigError::ConflictingSettings { .. }),
            "{error:?}"
        );
        assert_says(&error, &["my-resource", "ANTHROPIC_FOUNDRY_BASE_URL"]);
    });
}

#[test]
fn an_invalid_variable_is_named() {
    for (variable, value) in [
        ("ANTHROPIC_FOUNDRY_RESOURCE", "my_resource"),
        ("ANTHROPIC_FOUNDRY_BASE_URL", "env.test"),
    ] {
        in_env(&[(variable, value)], async || {
            let error = build_error(foundry::ClientBuilder::from_env().auth(Auth::None));
            assert_says(&error, &[variable]);
        });
    }
}

#[test]
fn a_missing_resource_or_credential_is_named() {
    in_env(&[("ANTHROPIC_FOUNDRY_API_KEY", "")], async || {
        let error = build_error(foundry::ClientBuilder::from_env().resource("r"));
        assert_missing(&error, &["`auth`", "ANTHROPIC_FOUNDRY_API_KEY"]);
        let error = build_error(foundry::ClientBuilder::from_env().auth(Auth::ApiKey("k".into())));
        let says = [
            "resource",
            "base_url",
            "ANTHROPIC_FOUNDRY_RESOURCE",
            "ANTHROPIC_FOUNDRY_BASE_URL",
        ];
        assert_missing(&error, &says);
    });
}

#[test]
fn builder_ignores_the_environment() {
    let variables = [
        ("ANTHROPIC_FOUNDRY_RESOURCE", "r"),
        ("ANTHROPIC_FOUNDRY_API_KEY", "key"),
        ("ANTHROPIC_CUSTOM_HEADERS", "x-custom: on"),
    ];
    in_env(&variables, async || {
        assert_missing(&build_error(foundry::Client::builder()), &["credentials"]);
        let without_resource = foundry::ClientBuilder::default().auth(Auth::ApiKey("k".into()));
        assert_missing(&build_error(without_resource.clone()), &["resource"]);
        let request = sent(without_resource.resource("own"), hello(MODEL)).await;
        assert_eq!(request.header("x-custom"), None);
    });
}

#[test]
fn debug_output_shows_no_credential_from_the_environment() {
    let variables = [
        ("ANTHROPIC_FOUNDRY_API_KEY", SECRET),
        (
            "ANTHROPIC_FOUNDRY_BASE_URL",
            "https://proxy.test?key=cloud-secret",
        ),
    ];
    in_env(&variables, async || {
        let (client, _) = mocked(foundry::ClientBuilder::from_env());
        let shown = format!("{client:?} {:?}", client.to_builder());
        assert!(!shown.contains(SECRET), "{shown}");
    });
}

#[track_caller]
fn assert_missing(error: &ConfigError, says: &[&str]) {
    assert!(
        matches!(error, ConfigError::MissingSetting { .. }),
        "{error:?}"
    );
    assert_says(error, says);
}
