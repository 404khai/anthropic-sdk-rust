// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! What `Client::from_env` reads. The environment belongs to the whole process, so this is one test
//! in a binary of its own.
#![cfg(all(any(feature = "rustls", feature = "native-tls"), feature = "test-util"))]

mod support;

use std::io::Seek;

use anthropic::{
    CallError, Client, ClientBuilder,
    error::ConfigError,
    transport::mock::{InstantSleep, MockHttpClient, RecordedRequest},
};
use support::*;

const ELSEWHERE: &str = "https://elsewhere.test/x";

fn set(name: &str, value: &str) {
    // SAFETY: no other thread reads the environment while the only test runs.
    unsafe { std::env::set_var(name, value) }
}

fn unset(name: &str) {
    // SAFETY: as above.
    unsafe { std::env::remove_var(name) }
}

fn from_env() -> Client {
    Client::from_env().expect("a client")
}

async fn sent(builder: ClientBuilder) -> Result<RecordedRequest, CallError> {
    sent_to("/x", builder).await
}

async fn sent_to(target: &str, builder: ClientBuilder) -> Result<RecordedRequest, CallError> {
    let mock = MockHttpClient::new();
    mock.push_json(200, "null");
    let client = builder
        .http_client(mock.clone())
        .async_sleep(InstantSleep::new())
        .build()
        .map_err(CallError::other)?;
    client.get::<()>(target).await?;
    Ok(mock.last_request())
}

#[tokio::test]
async fn from_env_honors_the_environment_and_explicit_builder_wins() {
    // The developer's own settings and stored logins must not reach the test.
    for (name, _) in std::env::vars_os() {
        let Some(name) = name.to_str() else { continue };
        let home = ["HOME", "XDG_CONFIG_HOME", "APPDATA", "USERPROFILE"].contains(&name);
        if home || name.starts_with(ENV_PREFIX) {
            unset(name);
        }
    }
    base_url();
    credentials().await;
    rival_credentials();
    custom_headers().await;
    credentials_in_custom_headers().await;
    webhook_keys();
}

fn base_url() {
    assert_eq!(from_env().base_url(), Client::DEFAULT_BASE_URL);
    set(BASE_URL_ENV, " ");
    assert_eq!(from_env().base_url(), Client::DEFAULT_BASE_URL);
    set(BASE_URL_ENV, " https://env.example.test/\n");
    assert_eq!(from_env().base_url(), "https://env.example.test");

    let in_code = Client::builder().build().expect("a client");
    assert_eq!(in_code.base_url(), Client::DEFAULT_BASE_URL);
    let replaced = ClientBuilder::from_env().base_url("https://explicit.example.test");
    let replaced = replaced.build().expect("a client");
    assert_eq!(replaced.base_url(), "https://explicit.example.test");
    let added_to = ClientBuilder::from_env().max_retries(7).build();
    assert_eq!(
        added_to.expect("a client").base_url(),
        "https://env.example.test"
    );

    set(BASE_URL_ENV, "api.example.test");
    let refused = Client::from_env().expect_err("no scheme");
    assert!(
        matches!(refused, ConfigError::InvalidUrl { .. }),
        "{refused:?}"
    );
    let named = format!("{BASE_URL_ENV} must");
    assert!(refused.to_string().contains(&named), "{refused}");
    for builder in [ClientBuilder::from_env(), Client::builder()] {
        let refused = builder.base_url("code.example.test").build();
        let refused = refused.expect_err("no scheme");
        assert!(!refused.to_string().contains(BASE_URL_ENV), "{refused}");
    }
    unset(BASE_URL_ENV);
}

async fn credentials() {
    for &[name, setter, header, prefix] in CREDENTIAL_ENVS {
        for blank in ["", "   "] {
            set(name, blank);
            let shown = format!("{:?}", from_env());
            assert!(shown.contains(&format!("{setter}: None")), "{shown}");
        }

        set(name, "  env-key\t\n");
        let shown = format!("{:?}", from_env());
        assert!(
            shown.contains(&format!("{setter}: Some(\"REDACTED\")")),
            "{shown}"
        );
        let request = sent(ClientBuilder::from_env()).await.expect("sent");
        assert_eq!(request.header(header), Some(&*format!("{prefix}env-key")));
        let request = sent_to(ELSEWHERE, ClientBuilder::from_env()).await;
        assert_eq!(request.expect("sent").header(header), None);

        let explicit = with_key(ClientBuilder::from_env(), "explicit-key");
        let request = sent(explicit).await.expect("sent");
        assert_eq!(
            request.header(CREDENTIAL_HEADER),
            Some(as_sent("explicit-key"))
        );

        let error = sent(Client::builder()).await.expect_err("no credential");
        let missing = "MissingCredentials";
        assert!(is_refused(&error, missing), "{error:?}");
        unset(name);
    }
}

fn rival_credentials() {
    let mut log = tempfile::tempfile().expect("a file");
    let subscriber = tracing_subscriber::fmt()
        .with_writer(log.try_clone().expect("a second handle"))
        .finish();
    let _logging = tracing::subscriber::set_default(subscriber);
    let mut warnings = || {
        log.rewind().expect("the start");
        let text = std::io::read_to_string(&mut log).expect("text");
        let warning = "ANTHROPIC_API_KEY and ANTHROPIC_AUTH_TOKEN are both set";
        text.matches(warning).count()
    };

    set("ANTHROPIC_API_KEY", "env-key");
    from_env();
    set("ANTHROPIC_AUTH_TOKEN", "env-key");
    mocked(ClientBuilder::from_env().api_key("explicit-key"));
    assert_eq!(warnings(), 0);
    from_env();
    from_env();
    assert_eq!(warnings(), 1);

    unset("ANTHROPIC_API_KEY");
    unset("ANTHROPIC_AUTH_TOKEN");
}

async fn custom_headers() {
    let keyed = || with_key(ClientBuilder::from_env(), "k");
    set(
        CUSTOM_HEADERS_ENV,
        "X-Env-One: 1\n not a header line \n  X-Env-Two :  two  ",
    );
    let request = sent(keyed()).await.expect("sent");
    assert_eq!(request.header("x-env-one"), Some("1"));
    assert_eq!(request.header("x-env-two"), Some("two"));
    let replaced = keyed().default_header("x-env-two", "explicit");
    let request = sent(replaced).await.expect("sent");
    assert_eq!(request.headers.get_all("x-env-two").iter().count(), 1);
    assert_eq!(request.header("x-env-two"), Some("explicit"));
    let request = sent(builder_with_key("k")).await.expect("sent");
    assert_eq!(request.header("x-env-one"), None);

    // A blank line for the credential's header blanks the key of another variable.
    set(CUSTOM_HEADERS_ENV, &format!("{CREDENTIAL_HEADER}:"));
    let sent_in_it = |read: &&[&str; 4]| read[2].eq_ignore_ascii_case(CREDENTIAL_HEADER);
    if let Some([key, ..]) = CREDENTIAL_ENVS.iter().find(sent_in_it) {
        set(key, "env-key");
        let err = sent(ClientBuilder::from_env())
            .await
            .expect_err("no credential");
        unset(key);
        let missing = "MissingCredentials";
        assert!(is_refused(&err, missing), "{err:?}");
    }

    set(CUSTOM_HEADERS_ENV, "X-Fine: 1\nBad Name: 2");
    let refused = Client::from_env().expect_err("a space in a header's name");
    assert!(
        matches!(refused, ConfigError::InvalidHeaderName { .. }),
        "{refused:?}"
    );
    assert!(refused.to_string().contains("`Bad Name`"), "{refused}");
    unset(CUSTOM_HEADERS_ENV);
}

async fn credentials_in_custom_headers() {
    for &name in CREDENTIAL_CARRIERS {
        set(CUSTOM_HEADERS_ENV, &format!("{name}: env-key"));
        let request = sent(ClientBuilder::from_env()).await.expect("sent");
        assert_eq!(request.header(name), Some("env-key"));
        let request = sent_to(ELSEWHERE, ClientBuilder::from_env()).await;
        assert_eq!(request.expect("sent").header(name), None);

        let token = || async { Ok::<_, std::io::Error>("code") };
        for (in_code, prefix) in [
            (
                with_key(ClientBuilder::from_env(), "code"),
                CREDENTIAL_PREFIX,
            ),
            (ClientBuilder::from_env().credentials(token), TOKEN_PREFIX),
        ] {
            let request = sent(in_code).await.expect("sent");
            for &other in CREDENTIAL_CARRIERS {
                let expected = (other == CREDENTIAL_HEADER).then(|| format!("{prefix}code"));
                assert_eq!(request.header(other), expected.as_deref(), "{name}");
            }
        }
        match sent(with_key(ClientBuilder::from_env(), "")).await {
            Ok(request) => assert_eq!(request.header(name), None),
            Err(err) => assert!(is_refused(&err, "MissingCredentials"), "{err:?}"),
        }
    }
    unset(CUSTOM_HEADERS_ENV);
}

fn webhook_keys() {
    for &(name, setter) in WEBHOOK_KEY_ENVS {
        set(name, "  ");
        let shown = format!("{:?}", from_env());
        assert!(shown.contains(&format!("{setter}: None")), "{shown}");
        set(name, " whsec_c2VjcmV0\n");
        let shown = format!("{:?}", from_env());
        assert!(
            shown.contains(&format!("{setter}: Some(\"REDACTED\")")),
            "{shown}"
        );
        assert!(!shown.contains("c2VjcmV0"), "{shown}");
        if setter == "webhook_key" {
            let client = from_env();
            let no_headers: [(&str, &str); 0] = [];
            let checked = client.beta().webhooks().verify_signature(b"{}", no_headers);
            let refused = checked.expect_err("no headers");
            assert!(refused.is_verification_failure(), "{refused:?}");
        }
        unset(name);
    }
}
