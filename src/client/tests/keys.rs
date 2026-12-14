// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;
use crate::RequestOptions;

/// The credential headers a client sends by default.
fn credentials_of(client: &Client) -> Vec<(&'static str, String)> {
    client
        .default_headers()
        .into_iter()
        .filter(|(name, _)| *name == "authorization")
        .collect()
}

fn first(value: &str) -> (&'static str, String) {
    ("authorization", ["Bearer ", value].concat())
}

fn second(value: &str) -> (&'static str, String) {
    ("authorization", ["Bearer ", value].concat())
}

#[test]
fn two_credentials_set_in_code_fail_the_build() {
    for builder in [
        Client::builder().api_key("a").auth_token("b"),
        Client::builder().auth_token("b").api_key("a"),
    ] {
        let refused = builder.try_build_offline().expect_err("two credentials");
        assert!(
            matches!(refused, ConfigError::ConflictingCredentials { .. }),
            "{refused:?}"
        );
    }
    // One setter twice is no conflict (the last value counts), and a
    // blank value is no credential.
    let client = Client::builder().api_key("a").api_key("b").build_offline();
    assert_eq!(credentials_of(&client), [first("b")]);
    let client = Client::builder()
        .api_key("a")
        .api_key("")
        .auth_token("b")
        .build_offline();
    assert_eq!(credentials_of(&client), [second("b")]);
}

#[tokio::test]
async fn a_copy_that_is_given_a_blank_key_has_no_credential_to_send() {
    let setters: [fn(ClientBuilder, &'static str) -> ClientBuilder; 2] = [
        |builder, key| builder.api_key(key),
        |builder, key| builder.auth_token(key),
    ];
    for set in setters {
        let unauthenticated = set(Client::builder().without_auth(), " ").build_offline();
        assert!(unauthenticated.inner.config.auth_omitted);
        for signed_in in [
            set(Client::builder().without_auth(), "k"),
            Client::builder().default_header("authorization", "operator"),
        ] {
            let copy = set(signed_in.build_offline().to_builder(), " ").build_offline();
            let refused = copy.get::<()>("/x").await;
            assert!(
                matches!(
                    &refused,
                    Err(crate::CallError::Request(
                        crate::error::RequestError::MissingCredentials { .. }
                    ))
                ),
                "{refused:?}"
            );
        }
    }
}

#[test]
fn a_key_given_to_a_copy_replaces_one_in_a_default_header() {
    let plain = Client::builder()
        .default_header("x-team", "a")
        .build_offline();
    let options = RequestOptions::new;
    let set = Client::builder().default_header("authorization", "operator");
    for operator in [
        set.build_offline(),
        plain.with_options(options().header("authorization", "operator")),
        plain.with_options(options().append_header("authorization", "operator")),
    ] {
        let copy = operator.to_builder().auth_token("tenant").build_offline();
        assert_eq!(credentials_of(&copy), [second("tenant")]);
        let config = &copy.inner.config;
        let is_key = |name: &str| name.eq_ignore_ascii_case("authorization");
        assert!(!config.extra_headers.iter().any(|(name, _)| is_key(name)));
        assert!(config.options.appended.is_empty());
    }
    // What is set on the copy itself stays.
    let copy = plain.to_builder().auth_token("tenant");
    let copy = copy
        .default_header("authorization", "gateway")
        .build_offline();
    let headers = &copy.inner.config.extra_headers;
    assert!(headers.iter().any(|(name, _)| name == "x-team"));
    let gateway = Some("gateway".to_owned());
    assert!(headers.iter().any(|(_, value)| *value == gateway));
}

#[test]
fn every_value_of_a_credential_header_set_in_code_stays() {
    let mut headers = http::HeaderMap::new();
    for value in ["one", "two"] {
        let value = http::HeaderValue::from_static(value);
        headers.append("authorization", value);
    }
    let operator = Client::builder()
        .default_headers(headers.clone())
        .build_offline();
    for builder in [Client::builder(), operator.to_builder()] {
        let client = builder
            .default_headers(headers.clone())
            .auth_token("tenant")
            .build_offline();
        assert_eq!(client.inner.config.options.appended.len(), 1);
    }
    let copy = operator.to_builder().auth_token("tenant");
    let options = &copy.build_offline().inner.config.options;
    assert!(options.appended.is_empty());
}

#[test]
fn a_copy_removes_the_credential_header_only_if_asked_again() {
    let removed = [("authorization".to_lowercase(), None)];
    let client = Client::builder()
        .remove_default_header("authorization")
        .build_offline();
    let copy = client.to_builder().api_key("key");
    let sends = copy.clone().build_offline();
    assert!(sends.inner.config.extra_headers.is_empty());
    let omits = copy.remove_default_header("authorization").build_offline();
    assert_eq!(omits.inner.config.extra_headers, removed);
}

#[test]
fn a_credential_set_in_code_turns_off_those_from_the_environment() {
    #[allow(clippy::needless_update)] // an API may have no other options
    let from_env = ClientBuilder {
        found_keys: Keys {
            api_key: Some("env1".to_owned()),
            auth_token: Some("env2".to_owned()),
            ..Keys::default()
        },
        ..ClientBuilder::default()
    };
    let debug = format!("{from_env:?}");
    assert!(
        !debug.contains("env1") && !debug.contains("env2") && debug.contains("REDACTED"),
        "{debug}"
    );
    // Nothing in code: the first one counts, alone.
    let client = from_env.clone().build_offline();
    assert_eq!(credentials_of(&client), [first("env1")]);
    // One in code counts, whichever it is.
    let client = from_env.clone().api_key("code").build_offline();
    assert_eq!(credentials_of(&client), [first("code")]);
    let client = from_env.clone().auth_token("code").build_offline();
    assert_eq!(credentials_of(&client), [second("code")]);
    // Without auth, none of them is sent and two are no conflict.
    let unauthenticated = from_env.clone().without_auth().build_offline();
    assert!(credentials_of(&unauthenticated).is_empty());
    let unauthenticated = from_env
        .clone()
        .api_key("code")
        .auth_token("code")
        .without_auth()
        .build_offline();
    assert!(credentials_of(&unauthenticated).is_empty());
    // A copy with another credential sends that one alone.
    let copy = from_env.clone().build_offline().to_builder();
    let client = copy.clone().api_key("other").build_offline();
    assert_eq!(credentials_of(&client), [first("other")]);
    let client = copy.clone().auth_token("other").build_offline();
    assert_eq!(credentials_of(&client), [second("other")]);
    assert_eq!(credentials_of(&copy.build_offline()), [first("env1")]);
    // A blank one turns them off too, and a copy's.
    let copy = from_env.clone().build_offline().to_builder();
    for builder in [from_env, copy] {
        assert!(credentials_of(&builder.clone().api_key(" ").build_offline()).is_empty());
        assert!(credentials_of(&builder.clone().auth_token(" ").build_offline()).is_empty());
    }
}
