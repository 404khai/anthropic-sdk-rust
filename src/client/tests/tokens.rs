// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

#![allow(clippy::needless_update)] // an API may have one key

use super::*;

fn with(mut builder: ClientBuilder, change: impl FnOnce(&mut TokenSettings)) -> ClientBuilder {
    change(&mut builder.tokens);
    builder
}

#[test]
fn a_base_url_that_came_with_credentials_is_no_default() {
    let found = Client::builder()
        .look_up("stored_credentials", |_| {
            let token = || async { Ok::<_, std::convert::Infallible>("token") };
            Ok(Some(crate::credentials::ResolvedCredentials {
                credentials: crate::credentials::TokenCache::new(token),
                base_url: Some("https://found.test".to_owned()),
            }))
        })
        .build_offline();
    for client in [found.to_builder().build_offline(), found] {
        assert_eq!(client.base_url(), "https://found.test");
        assert!(!client.inner.base_url_default);
    }
}

#[test]
fn the_query_of_a_base_url_that_came_with_credentials_follows_that_url() {
    let found = Client::builder()
        .look_up("stored_credentials", |_| {
            let token = || async { Ok::<_, std::convert::Infallible>("token") };
            Ok(Some(crate::credentials::ResolvedCredentials {
                credentials: crate::credentials::TokenCache::new(token),
                base_url: Some("https://found.test/?sig=1".to_owned()),
            }))
        })
        .build_offline();
    let other = found.to_builder().api_key("k").build_offline();
    assert_eq!(other.base_url(), Client::DEFAULT_BASE_URL);
    assert!(other.inner.base_query.is_empty());
    for client in [found.to_builder().build_offline(), found] {
        assert_eq!(client.inner.base_query, "sig=1");
    }
}

#[test]
fn an_invalid_base_url_that_came_with_credentials_is_not_blamed_on_the_environment() {
    let refused = Client::builder()
        .look_up("stored_credentials", |_| {
            let token = || async { Ok::<_, std::convert::Infallible>("token") };
            Ok(Some(crate::credentials::ResolvedCredentials {
                credentials: crate::credentials::TokenCache::new(token),
                base_url: Some("found.test".to_owned()),
            }))
        })
        .try_build_offline()
        .expect_err("no scheme");
    assert!(
        matches!(refused, ConfigError::InvalidUrl { .. }),
        "{refused:?}"
    );
    assert!(!refused.to_string().contains("BASE_URL"), "{refused}");
}

#[test]
fn credentials_take_the_place_of_any_other_credential() {
    let tokens = || async { Ok::<_, std::io::Error>("secret-token") };
    let sends_fixed = |client: &Client| {
        client
            .default_headers()
            .iter()
            .any(|(name, _)| *name == "authorization")
    };

    // In code, they turn off what the environment has.
    let from_env = ClientBuilder {
        found_keys: Keys {
            api_key: Some("env".to_owned()),
            ..Keys::default()
        },
        ..ClientBuilder::default()
    };
    let client = from_env.credentials(tokens).build_offline();
    assert!(client.inner.tokens.credentials.is_some() && !sends_fixed(&client));
    // Beside one that is set in code, the build fails.
    let refused = Client::builder()
        .credentials(tokens)
        .api_key("k")
        .try_build_offline()
        .expect_err("two credentials");
    assert!(
        matches!(refused, ConfigError::ConflictingCredentials { .. }),
        "{refused:?}"
    );

    // A copy shares them, unless it is given a credential of its own.
    let client = Client::builder().credentials(tokens).build_offline();
    let shared = client
        .inner
        .tokens
        .credentials
        .as_ref()
        .expect("credentials");
    let copy = client.to_builder().build_offline();
    assert!(
        copy.inner
            .tokens
            .credentials
            .as_ref()
            .is_some_and(|c| std::sync::Arc::ptr_eq(c, shared))
    );
    let other = client.to_builder().credentials(tokens).build_offline();
    assert!(
        other
            .inner
            .tokens
            .credentials
            .as_ref()
            .is_some_and(|c| !std::sync::Arc::ptr_eq(c, shared))
    );
    let fixed = client.to_builder().api_key("k").build_offline();
    assert!(fixed.inner.tokens.credentials.is_none() && sends_fixed(&fixed));
    let fixed = Client::builder().api_key("k").build_offline();
    let copy = fixed.to_builder().credentials(tokens).build_offline();
    assert!(copy.inner.tokens.credentials.is_some() && !sends_fixed(&copy));
    let none = client.to_builder().without_auth().build_offline();
    assert!(none.inner.tokens.credentials.is_none());

    let debug = format!("{client:?} {:?}", client.to_builder());
    assert_eq!(
        debug.matches("credentials: Some(\"REDACTED\")").count(),
        2,
        "{debug}"
    );
}

#[test]
fn tokens_are_asked_for_without_the_settings_of_with_options() {
    let client = Client::builder()
        .default_header("x-a", "client")
        .build_offline();
    let options = crate::RequestOptions::new()
        .header("x-a", "options")
        .query("q", 1);
    let copy = client.with_options(options.append_header("x-b", "1").max_retries(9));
    let copy = copy.with_options(crate::RequestOptions::new().query("r", 1));
    let asking = copy.for_token_requests();
    let config = &asking.inner.config;
    assert_eq!(config.extra_headers, client.inner.config.extra_headers);
    assert!(config.extra_query.is_empty() && config.options.appended.is_empty());
    assert_eq!(asking.max_retries(), client.max_retries());
}

#[test]
fn token_requests_keep_the_size_limit_but_not_below_one_mebibyte() {
    for (set, kept) in [
        (None, None),
        (Some(3), Some(1 << 20)),
        (Some(2 << 20), Some(2 << 20)),
    ] {
        let client = Client::builder().max_response_bytes(set).build_offline();
        let asking = client.for_token_requests();
        assert_eq!(asking.inner.config.max_response_bytes, kept);
    }
}

#[test]
fn credentials_are_looked_up_when_there_are_no_others() {
    use crate::credentials::{Lookup, ResolvedCredentials, TokenCache};
    use std::sync::atomic::{AtomicUsize, Ordering};

    let looked = std::sync::Arc::new(AtomicUsize::new(0));
    let lookup = |base_url: Option<&'static str>| {
        let looked = std::sync::Arc::clone(&looked);
        Lookup {
            setter: "stored_credentials",
            find: std::sync::Arc::new(move |_| {
                looked.fetch_add(1, Ordering::SeqCst);
                Ok(Some(ResolvedCredentials {
                    credentials: TokenCache::new(|| async { Ok::<_, std::io::Error>("t") }),
                    base_url: base_url.map(str::to_owned),
                }))
            }),
        }
    };
    let has_tokens = |client: &Client| client.inner.tokens.credentials.is_some();
    let from_env = with(ClientBuilder::default(), |tokens| {
        tokens.lookup_from_env = Some(lookup(Some("https://found.test/")));
    });
    let in_code = with(ClientBuilder::default(), |tokens| {
        tokens.lookups = vec![lookup(None)];
    });

    // From the environment if nothing else is there, with its base URL if
    // none is set.
    let client = from_env.clone().build_offline();
    assert!(has_tokens(&client));
    assert_eq!(client.base_url(), "https://found.test");
    let client = from_env
        .clone()
        .base_url("https://set.test")
        .build_offline();
    assert!(has_tokens(&client));
    assert_eq!(client.base_url(), "https://set.test");
    assert_eq!(looked.swap(0, Ordering::SeqCst), 2);
    for builder in [
        from_env.clone().api_key("k"),
        ClientBuilder {
            found_keys: Keys {
                api_key: Some("k".to_owned()),
                ..Keys::default()
            },
            ..from_env.clone()
        },
        from_env
            .clone()
            .default_header("authorization".to_uppercase(), "mine"),
        from_env.clone().without_auth(),
        in_code.clone().without_auth(),
    ] {
        let client = builder.build_offline();
        assert!(!has_tokens(&client));
        assert_eq!(client.base_url(), Client::DEFAULT_BASE_URL);
    }
    assert_eq!(looked.load(Ordering::SeqCst), 0);

    // In code, beside no other; and what is found there replaces what a
    // copied client had.
    let client = with(from_env.clone(), |tokens| {
        tokens.lookups = vec![lookup(None)];
    });
    assert_eq!(client.build_offline().base_url(), Client::DEFAULT_BASE_URL);
    let refused = in_code
        .clone()
        .api_key("k")
        .try_build_offline()
        .expect_err("two credentials");
    assert!(
        matches!(refused, ConfigError::ConflictingCredentials { .. }),
        "{refused:?}"
    );
    assert!(
        refused
            .to_string()
            .contains("ClientBuilder::stored_credentials"),
        "{refused}"
    );
    let twice = in_code.clone().look_up("stored_credentials", |_| Ok(None));
    assert!(!has_tokens(&twice.clone().build_offline()));
    let refused = twice
        .look_up("other_credentials", |_| Ok(None))
        .try_build_offline()
        .expect_err("two credentials");
    assert!(
        matches!(refused, ConfigError::ConflictingCredentials { .. }),
        "{refused:?}"
    );
    let found = from_env.build_offline();
    let copy = with(found.to_builder(), |tokens| {
        tokens.lookups = vec![lookup(Some("https://other.test"))];
    });
    assert_eq!(copy.build_offline().base_url(), "https://other.test");

    // A base URL that was found goes with the credentials.
    assert_eq!(
        found.to_builder().build_offline().base_url(),
        "https://found.test"
    );
    let copies = [
        with(found.to_builder(), |tokens| {
            tokens.lookups = vec![lookup(None)];
        }),
        found.to_builder().api_key("k"),
    ];
    for copy in copies {
        assert_eq!(copy.build_offline().base_url(), Client::DEFAULT_BASE_URL);
    }

    // One that fails is why the client is not built.
    let failing = ClientBuilder::default().look_up("stored_credentials", |_| {
        Err(crate::ConfigError::credentials(
            "not there".to_owned(),
            "gone",
        ))
    });
    let error = failing.try_build_offline().expect_err("nothing to find");
    assert!(
        matches!(error, ConfigError::Credentials { .. }),
        "{error:?}"
    );
}
