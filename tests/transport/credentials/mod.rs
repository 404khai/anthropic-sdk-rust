// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Tokens that a client fetches on demand.

mod refusals;
mod sources;

use anthropic::{ClientBuilder, RequestOptions, middleware::from_fn};

use super::*;

fn as_token(token: &str) -> &'static str {
    leak(format!("{TOKEN_PREFIX}{token}"))
}

/// A client whose tokens are `token-1`, `token-2` and so on, and how often
/// it asked for one.
fn client_with_tokens(
    mock: &MockHttpClient,
    sleep: &InstantSleep,
    max_retries: u32,
) -> (Client, Arc<AtomicUsize>) {
    let asked = Arc::new(AtomicUsize::new(0));
    let count = asked.clone();
    let client = Client::builder()
        .base_url("https://api.test/prefix/")
        .max_retries(max_retries)
        .credentials(move || {
            let number = count.fetch_add(1, Ordering::SeqCst) + 1;
            async move { Ok::<_, std::io::Error>(format!("token-{number}")) }
        })
        .http_client(mock.clone())
        .async_sleep(sleep.clone())
        .build()
        .expect("client");
    (client, asked)
}

#[test]
fn a_token_is_asked_for_once_and_sent_with_every_request() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_json(200, OK)
        .push_json(500, ERROR_BODY)
        .push_json(200, OK);
    let (client, asked) = client_with_tokens(&mock, &sleep, 1);
    block_on(answered(call(&client))).expect("answered");
    block_on(answered(call(&client.clone()))).expect("answered");
    for request in mock.requests() {
        assert_eq!(request.header(CREDENTIAL_HEADER), Some(as_token("token-1")));
        assert!(request.headers[CREDENTIAL_HEADER].is_sensitive());
    }
    assert_eq!(
        (mock.requests().len(), asked.load(Ordering::SeqCst)),
        (3, 1)
    );
}

#[test]
fn a_token_is_not_sent_to_another_host() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_json(200, "null");
    let (client, asked) = client_with_tokens(&mock, &sleep, 0);
    block_on(client.get::<()>("https://elsewhere.test/x")).expect("answered");
    assert_eq!(mock.requests()[0].header(CREDENTIAL_HEADER), None);
    assert_eq!(asked.load(Ordering::SeqCst), 0);
}

#[test]
fn a_key_given_to_a_copy_replaces_the_header_that_the_client_signs_in_with() {
    let mock = MockHttpClient::new();
    let build = |builder: ClientBuilder| {
        builder
            .http_client(mock.clone())
            .async_sleep(InstantSleep::new())
            .build()
    };
    let by_default = Client::builder().default_header(CREDENTIAL_HEADER, "operator");
    let options = RequestOptions::new().header(CREDENTIAL_HEADER, "operator");
    for client in [
        build(by_default).expect("client"),
        build(Client::builder())
            .expect("client")
            .with_options(options),
    ] {
        mock.push_json(200, OK);
        let copy = client.to_builder().base_url("https://tenant.test");
        let copy = build(with_key(copy, "tenant")).expect("client");
        block_on(answered(call(&copy))).expect("answered");
        let request = mock.last_request();
        let sent: Vec<_> = request.headers.get_all(CREDENTIAL_HEADER).iter().collect();
        assert_eq!(sent, [as_sent("tenant")]);
    }
}

#[test]
fn a_copy_that_is_given_a_blank_key_does_not_use_the_tokens() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let (client, asked) = client_with_tokens(&mock, &sleep, 0);
    let token = || async { Ok::<_, std::io::Error>("token") };
    // A source undoes an earlier without_auth.
    let others = [
        Client::builder().without_auth().credentials(token),
        Client::builder().without_auth().api_key_provider(token),
        Client::builder().api_key_provider(token),
    ]
    .map(|builder| {
        builder
            .http_client(mock.clone())
            .async_sleep(sleep.clone())
            .build()
            .expect("client")
    });
    for client in std::iter::once(&client).chain(&others) {
        for blank in ["", " "] {
            let copy = with_key(client.to_builder(), blank)
                .http_client(mock.clone())
                .async_sleep(sleep.clone())
                .build();
            let err = block_on(call(&copy.expect("client"))).expect_err("no credential");
            assert!(is_refused(&err, "MissingCredentials"), "{err:?}");
        }
    }
    assert_eq!(asked.load(Ordering::SeqCst), 0);
}

#[test]
fn a_request_with_a_credential_of_its_own_asks_for_no_token() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let (client, asked) = client_with_tokens(&mock, &sleep, 1);
    for &name in CREDENTIAL_CARRIERS {
        mock.push_json(200, OK).push_json(401, ERROR_BODY);
        let own = RequestOptions::new().header(name, "mine");
        block_on(answered(call(&client).options(own.clone()))).expect("answered");
        for &other in CREDENTIAL_CARRIERS {
            let sent = (other == name).then_some("mine");
            assert_eq!(mock.last_request().header(other), sent, "{name}");
        }
        block_on(answered(call(&client).options(own))).expect_err("its own credential is refused");
    }
    assert_eq!(
        (mock.requests().len(), asked.load(Ordering::SeqCst)),
        (2 * CREDENTIAL_CARRIERS.len(), 0)
    );
}

#[test]
fn a_credential_given_to_a_copy_replaces_one_in_any_other_header() {
    use anthropic::credentials::AccessToken;

    let (plain, ..) = mocked(builder_with_key("operator"));
    let others = CREDENTIAL_CARRIERS.iter();
    for &name in others.filter(|name| **name != CREDENTIAL_HEADER) {
        let (by_default, ..) = mocked(Client::builder().default_header(name, "operator"));
        let options = RequestOptions::new;
        for operator in [
            by_default,
            plain.with_options(options().header(name, "operator")),
            plain.with_options(options().append_header(name, "operator")),
        ] {
            let copy = || operator.to_builder().base_url("https://tenant.test");
            let set_again = copy().default_header(name, "own");
            let token = AccessToken::new("tenant");
            for (copy, credential, other) in [
                (with_key(copy(), "tenant"), as_sent("tenant"), None),
                (copy().credentials(token), as_token("tenant"), None),
                (
                    with_key(set_again, "tenant"),
                    as_sent("tenant"),
                    Some("own"),
                ),
            ] {
                let (copy, mock, _) = mocked(copy);
                mock.push_json(200, OK);
                block_on(answered(call(&copy))).expect("answered");
                let request = mock.last_request();
                assert_eq!(request.header(CREDENTIAL_HEADER), Some(credential));
                assert_eq!(request.header(name), other);
            }
            let (blanked, ..) = mocked(with_key(copy(), ""));
            let err = block_on(call(&blanked)).expect_err("no credential");
            assert!(is_refused(&err, "MissingCredentials"), "{err:?}");
        }
    }
}

#[test]
fn a_header_that_is_set_again_on_a_copy_stays_when_the_copy_is_given_a_key() {
    let builder = Client::builder().default_header(CREDENTIAL_HEADER, "operator");
    let (client, ..) = mocked(builder);
    let mut again = http::HeaderMap::new();
    again.insert(CREDENTIAL_HEADER, "operator".parse().expect("a value"));
    let copy = || client.to_builder();
    for (copy, sent) in [
        (
            copy().default_header(CREDENTIAL_HEADER, "operator"),
            "operator",
        ),
        (copy().default_headers(again), "operator"),
        (copy().default_header("x-team", "a"), as_sent("tenant")),
    ] {
        let (copy, mock, _) = mocked(with_key(copy, "tenant"));
        mock.push_json(200, OK);
        block_on(answered(call(&copy))).expect("answered");
        assert_eq!(mock.last_request().header(CREDENTIAL_HEADER), Some(sent));
    }
}

#[test]
fn a_token_brings_its_headers_along() {
    use anthropic::credentials::AccessToken;

    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    for _ in 0..4 {
        mock.push_json(200, OK);
    }
    let client = Client::builder()
        .credentials(|| async {
            let token = AccessToken::new("token").header("x-tenant", "its own");
            Ok::<_, std::io::Error>(token)
        })
        .http_client(mock.clone())
        .async_sleep(sleep.clone())
        .build()
        .expect("client");
    let options = RequestOptions::new;
    for (options, tenant) in [
        (options(), Some("its own")),
        (options().header("X-Tenant", "another"), Some("another")),
        (options().remove_header("X-Tenant"), None),
        // Nor with a credential of the request's own.
        (options().header(CREDENTIAL_HEADER, "mine"), None),
    ] {
        block_on(answered(call(&client).options(options))).expect("answered");
        assert_eq!(mock.last_request().header("x-tenant"), tenant);
        let shown = format!("{:?}", mock.last_request().headers);
        assert!(!shown.contains("its own"), "{shown}");
    }

    let broken = client
        .to_builder()
        .credentials(|| async {
            let token = AccessToken::new("token").header("x-tenant", "two\nlines");
            Ok::<_, std::io::Error>(token)
        })
        .http_client(mock.clone())
        .async_sleep(sleep.clone())
        .build()
        .expect("client");
    let err = block_on(answered(call(&broken).options(options()))).expect_err("a broken header");
    assert!(is_refused(&err, "Credentials"), "{err:?}");
    assert!(!format!("{err} {err:?}").contains("lines"), "{err:?}");
}

#[test]
fn a_copy_for_another_base_url_gets_tokens_of_its_own() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    for _ in 0..5 {
        mock.push_json(200, OK);
    }
    let (client, asked) = client_with_tokens(&mock, &sleep, 2);
    let copy = |base_url: &str| {
        client
            .to_builder()
            .base_url(base_url)
            .http_client(mock.clone())
            .async_sleep(sleep.clone())
            .build()
            .expect("client")
    };
    let elsewhere = copy("https://elsewhere.test");
    let other_query = copy(&format!("{}?tenant=b", client.base_url()));
    for (client, token) in [
        (&client, as_token("token-1")),
        (&elsewhere, as_token("token-2")),
        (&client, as_token("token-1")),
        (&copy(client.base_url()), as_token("token-1")),
        (&other_query, as_token("token-3")),
    ] {
        block_on(answered(call(client))).expect("answered");
        assert_eq!(mock.last_request().header(CREDENTIAL_HEADER), Some(token));
    }
    assert_eq!(asked.load(Ordering::SeqCst), 3);
}

#[test]
fn clients_of_one_builder_for_two_base_urls_get_tokens_of_their_own() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let asked = Arc::new(AtomicUsize::new(0));
    let count = asked.clone();
    let builder = Client::builder().credentials(move || {
        let number = count.fetch_add(1, Ordering::SeqCst) + 1;
        async move { Ok::<_, std::io::Error>(format!("token-{number}")) }
    });
    for (base_url, token) in [
        ("https://one.test", as_token("token-1")),
        ("https://two.test", as_token("token-2")),
        ("https://one.test/", as_token("token-1")),
    ] {
        let client = builder
            .clone()
            .base_url(base_url)
            .http_client(mock.clone())
            .async_sleep(sleep.clone())
            .build()
            .expect("client");
        mock.push_json(200, OK);
        block_on(answered(call(&client))).expect("answered");
        assert_eq!(mock.last_request().header(CREDENTIAL_HEADER), Some(token));
    }
}

#[test]
fn a_source_that_fails_or_hangs_at_one_base_url_leaves_another_alone() {
    use anthropic::{
        credentials::{AccessToken, Credentials, TokenRequest},
        transport::BoxError,
    };

    struct ByBaseUrl;

    impl Credentials for ByBaseUrl {
        async fn token(&self, request: TokenRequest) -> Result<AccessToken, BoxError> {
            match request.client().base_url() {
                "https://failing.test" => Err("signed out".into()),
                "https://hanging.test" => std::future::pending().await,
                _ => Ok(AccessToken::new("token")),
            }
        }
    }

    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let client = Client::builder()
        .base_url("https://api.test")
        .credentials(ByBaseUrl)
        .http_client(mock.clone())
        .async_sleep(sleep.clone())
        .build()
        .expect("client");
    for stuck in ["https://failing.test", "https://hanging.test"] {
        let copy = client.to_builder().base_url(stuck);
        let copy = copy
            .http_client(mock.clone())
            .async_sleep(sleep.clone())
            .build()
            .expect("client");
        block_on(call(&copy)).expect_err("no token");
        mock.push_json(200, OK);
        block_on(answered(call(&client))).expect("answered");
        assert_eq!(
            mock.last_request().header(CREDENTIAL_HEADER),
            Some(as_token("token"))
        );
    }
    assert_eq!(mock.requests().len(), 2);
}

#[test]
fn only_its_own_header_takes_a_token_off() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let (client, _) = client_with_tokens(&mock, &sleep, 0);
    for removed in ["x-api-key-of-another", "x-api-key", CREDENTIAL_HEADER] {
        let sent = (removed != CREDENTIAL_HEADER).then(|| as_token("token-1"));
        mock.push_json(200, OK);
        block_on(answered(call(&client).remove_header(removed))).expect("answered");
        assert_eq!(
            mock.last_request().header(CREDENTIAL_HEADER),
            sent,
            "{removed}"
        );
    }
}

#[test]
fn authorization_applies_the_credential_to_headers() {
    use anthropic::{credentials::AccessToken, transport::http::HeaderMap};

    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let applied = |client: &Client, mut headers: HeaderMap| {
        let authorization = block_on(client.authorization()).expect("a credential");
        authorization.apply_to(&mut headers);
        (authorization, headers)
    };

    let (client, asked) = client_with_tokens(&mock, &sleep, 0);
    let mut given = HeaderMap::new();
    given.insert(CREDENTIAL_HEADER, "old".parse().expect("a value"));
    let (authorization, headers) = applied(&client, given);
    assert_eq!(headers[CREDENTIAL_HEADER], as_token("token-1"));
    assert!(headers[CREDENTIAL_HEADER].is_sensitive());
    assert!(!format!("{authorization:?}").contains("token-1"));

    let own = RequestOptions::new().remove_header(CREDENTIAL_HEADER);
    let own = client.with_options(own.append_header(CREDENTIAL_HEADER, "own"));
    let (_, headers) = applied(&own, HeaderMap::new());
    assert_eq!(headers[CREDENTIAL_HEADER], "own");

    // The client's own token, until it is refused.
    assert_eq!(
        applied(&client, HeaderMap::new()).1[CREDENTIAL_HEADER],
        as_token("token-1")
    );
    assert!(authorization.invalidate());
    assert_eq!(
        applied(&client, HeaderMap::new()).1[CREDENTIAL_HEADER],
        as_token("token-2")
    );
    assert_eq!(asked.load(Ordering::SeqCst), 2);

    // What goes along with a token, unless the request has it.
    let client = Client::builder()
        .default_header("x-team", "a")
        .credentials(
            AccessToken::new("t")
                .header("x-tenant", "its own")
                .header("x-zone", "its own"),
        )
        .http_client(mock.clone())
        .async_sleep(sleep.clone())
        .build()
        .expect("client");
    let mut given = HeaderMap::new();
    given.insert("x-zone", "mine".parse().expect("a value"));
    let (_, headers) = applied(&client, given);
    assert_eq!(
        (&headers["x-tenant"], &headers["x-zone"]),
        (
            &"its own".parse().expect("a value"),
            &"mine".parse().expect("a value")
        )
    );
    assert!(!headers.contains_key("x-team"));

    // A fixed credential comes alone, and stays.
    let client = Client::builder()
        .api_key("k")
        .http_client(mock.clone())
        .async_sleep(sleep.clone())
        .build()
        .expect("client");
    assert_eq!(client.api_key(), Some("k"));
    let (authorization, headers) = applied(&client, HeaderMap::new());
    assert_eq!(headers[CREDENTIAL_HEADER], as_token("k"));
    assert_eq!(headers.len(), 1);
    assert!(!authorization.invalidate());
    assert!(mock.requests().is_empty());
}

#[test]
fn a_client_without_credentials_has_no_authorization() {
    let client = Client::builder()
        .http_client(MockHttpClient::new())
        .async_sleep(InstantSleep::new())
        .build();
    let err = block_on(client.expect("client").authorization()).expect_err("no credential");
    assert!(
        matches!(
            err,
            anthropic::error::RequestError::MissingCredentials { .. }
        ),
        "{err:?}"
    );
}

#[test]
fn without_auth_asks_for_no_token() {
    let mock = MockHttpClient::new();
    mock.push_json(200, OK);
    let client = Client::builder()
        .credentials(async || Ok::<_, std::io::Error>("token"))
        .without_auth()
        .http_client(mock.clone())
        .async_sleep(InstantSleep::new())
        .build()
        .expect("client");
    block_on(answered(call(&client))).expect("answered");
    assert_eq!(mock.last_request().header(CREDENTIAL_HEADER), None);
}
