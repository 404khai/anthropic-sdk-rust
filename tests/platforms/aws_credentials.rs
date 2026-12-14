// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Credentials from a provider or an AWS SDK config, and how long they are kept.

use std::{
    mem::discriminant,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::{Duration, SystemTime},
};

use anthropic::{
    Client, Error, Upload,
    error::RequestError,
    platforms::{
        Builder, Platform,
        aws::{self, Auth},
    },
    transport::{TokioSleep, mock::MockHttpClient},
};
use aws_credential_types::{
    Credentials,
    credential_fn::provide_credentials_fn,
    provider::{ProvideCredentials, SharedCredentialsProvider, error::CredentialsError},
};
use aws_types::{SdkConfig, region::Region};

use crate::common::{aws::*, platforms::*};

/// Creates a provider that counts its calls and returns what `answer` makes of the count.
fn provider(
    answer: impl Fn(usize) -> Result<Credentials, CredentialsError> + Send + Sync + 'static,
) -> (impl ProvideCredentials, Arc<AtomicUsize>) {
    let asked = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&asked);
    let provider = provide_credentials_fn(move || {
        let answer = answer(count.fetch_add(1, Ordering::SeqCst));
        async {
            tokio::time::sleep(Duration::from_millis(5)).await;
            answer
        }
    });
    (provider, asked)
}

fn expiring(number: usize, lifetime: Option<Duration>) -> Credentials {
    let expiry = lifetime.map(|lifetime| SystemTime::now() + lifetime);
    Credentials::new(format!("key-{number}"), SECRET_KEY, None, expiry, "test")
}

/// Builds a client that sleeps on tokio's clock, for tests that pause it.
pub fn build_on_clock<P: Platform>(builder: Builder<P>) -> (Client, MockHttpClient) {
    let mock = MockHttpClient::new();
    let client = builder
        .http_client(mock.clone())
        .async_sleep(TokioSleep::new())
        .build();
    (client.unwrap().into(), mock)
}

#[tokio::test(start_paused = true)]
async fn credentials_are_kept_until_they_are_about_to_expire() {
    for (lifetime, askings) in [
        (None, 1),
        (Some(Duration::from_secs(3600)), 1),
        (Some(Duration::from_secs(150)), 1),
        (Some(Duration::from_secs(20)), 3),
    ] {
        let (provider, asked) = provider(move |number| Ok(expiring(number, lifetime)));
        let (client, mock) = build_on_clock(aws_platform().auth(Auth::provider(provider)));
        let (copy, copy_mock) = build_on_clock(client.to_builder());
        mock.push_json(200, MESSAGE).push_json(200, MESSAGE);
        copy_mock.push_json(200, MESSAGE);
        create(&client).await.unwrap();
        create(&client).await.unwrap();
        create(&copy).await.unwrap();
        assert_eq!(asked.load(Ordering::SeqCst), askings, "{lifetime:?}");
        let last = verify(&copy_mock.last_request(), SECRET_KEY);
        assert_eq!(last.access_key, format!("key-{}", askings - 1));
    }
}

#[tokio::test(start_paused = true)]
async fn credentials_close_to_expiry_are_renewed_in_the_background() {
    let asked = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&asked);
    let provider = provide_credentials_fn(move || {
        let number = count.fetch_add(1, Ordering::SeqCst);
        async move { Ok(expiring(number, Some(Duration::from_secs(100)))) }
    });
    let (client, mock) = build_on_clock(aws_platform().auth(Auth::provider(provider)));
    mock.push_json(200, MESSAGE).push_json(200, MESSAGE);

    create(&client).await.unwrap();
    assert_eq!(asked.load(Ordering::SeqCst), 1);
    create(&client).await.unwrap();

    assert_eq!(asked.load(Ordering::SeqCst), 2);
    assert_eq!(verify(&mock.last_request(), SECRET_KEY).access_key, "key-0");
}

#[tokio::test]
async fn credentials_are_fetched_after_a_streamed_upload_was_read() {
    let (provider, asked) = provider(|number| Ok(expiring(number, None)));
    let (client, mock) = build_on_clock(aws_platform().auth(Auth::provider(provider)));
    mock.push_json(200, FILE);
    let piece = async move { std::io::Result::Ok(asked.load(Ordering::SeqCst).to_string()) };
    let upload = Upload::from_stream(futures_util::stream::once(piece), "asked.txt");

    client.files().upload(upload).await.unwrap();

    let body = mock.last_request().body;
    assert!(body.windows(5).any(|window| window == b"\r\n0\r\n"));
}

#[tokio::test(start_paused = true)]
async fn a_transient_provider_failure_is_retried_and_each_is_returned_without_its_message() {
    let failures: [(usize, fn() -> CredentialsError); 5] = [
        (1, || CredentialsError::not_loaded("my-secret")),
        (1, || CredentialsError::invalid_configuration("my-secret")),
        (3, || {
            CredentialsError::provider_timed_out(Duration::from_secs(1))
        }),
        (3, || CredentialsError::provider_error("my-secret")),
        (3, || CredentialsError::unhandled("my-secret")),
    ];
    for (attempts, failure) in failures {
        let (provider, asked) = provider(move |_| Err(failure()));
        let (client, mock) = build_on_clock(aws_platform().auth(Auth::provider(provider)));

        let error = create(&client).await.unwrap_err();

        assert!(
            matches!(error, Error::Request(RequestError::Credentials(_))),
            "{error:?}"
        );
        assert_hides(&error, "my-secret");
        let cause = error.downcast_ref::<CredentialsError>().unwrap();
        assert_eq!(discriminant(cause), discriminant(&failure()));
        assert_eq!(error.is_retryable(), attempts > 1, "{error:?}");
        assert_eq!(asked.load(Ordering::SeqCst), attempts);
        assert!(mock.requests().is_empty());
    }
}

#[tokio::test]
async fn a_provider_that_hangs_ends_with_the_timeout() {
    let hangs = provide_credentials_fn(std::future::pending);
    let (client, _) = build(aws_platform().auth(Auth::provider(hangs)));
    let error = create(&client).await.unwrap_err();
    assert!(
        matches!(error, Error::Request(RequestError::Credentials(_))),
        "{error:?}"
    );
    assert!(error.is_timeout(), "{error}");
}

#[tokio::test]
async fn a_copy_keeps_the_credentials_until_they_are_replaced() {
    let (client, _) = mocked(aws_platform().auth(temporary_key("old", "old", "old")));
    let copy = sent(
        client.to_builder().default_header("x-copy", "1"),
        hello(MODEL),
    )
    .await;
    assert_eq!(verify(&copy, "old").access_key, "old");
    assert_eq!(copy.header("x-amz-security-token"), Some("old"));
    assert_eq!(copy.header("anthropic-workspace-id"), Some("wrkspc_test"));

    let new = sent(client.to_builder().auth(key("new", "new")), hello(MODEL)).await;
    assert_eq!(verify(&new, "new").access_key, "new");
    assert_eq!(new.header("x-amz-security-token"), None);
    let provided = sent(
        client.to_builder().auth(Auth::provider(expiring(1, None))),
        hello(MODEL),
    )
    .await;
    assert_eq!(verify(&provided, SECRET_KEY).access_key, "key-1");
    assert_eq!(provided.header("x-amz-security-token"), None);

    let (keyed, _) = mocked(
        aws_platform()
            .auth(Auth::ApiKey("cloud-key".into()))
            .base_url("https://gateway.test"),
    );
    let copy = sent(keyed.to_builder(), hello(MODEL)).await;
    assert_eq!(copy.header("authorization"), Some("Bearer cloud-key"));
    let other = sent(
        keyed.to_builder().auth(Auth::ApiKey("other-key".into())),
        hello(MODEL),
    )
    .await;
    assert_eq!(other.header("authorization"), Some("Bearer other-key"));
    let signing = sent(keyed.to_builder().auth(key("new", "new")), hello(MODEL)).await;
    assert_eq!(signing.uri.host(), Some("gateway.test"));
    verify(&signing, "new");
    let config = SdkConfig::builder()
        .credentials_provider(SharedCredentialsProvider::new(expiring(2, None)))
        .build();
    let tenant = sent(keyed.to_builder().sdk_config(&config), hello(MODEL)).await;
    assert_eq!(verify(&tenant, SECRET_KEY).access_key, "key-2");
}

#[tokio::test]
async fn an_sdk_config_provides_region_and_credentials() {
    let config = SdkConfig::builder()
        .region(Region::new("ap-south-1"))
        .credentials_provider(SharedCredentialsProvider::new(expiring(7, None)));
    let builder = aws::Client::builder().workspace_id("w").auth(test_key());

    let request = sent(builder.sdk_config(&config.build()), hello(MODEL)).await;

    let signed = verify(&request, SECRET_KEY);
    let found = (&*signed.access_key, &*signed.region);
    assert_eq!(found, ("key-7", "ap-south-1"));
}

#[tokio::test(start_paused = true)]
async fn without_auth_nothing_is_sent_or_looked_up() {
    let (never, asked) = provider(|_| panic!("asked"));
    let never = SharedCredentialsProvider::new(never);
    for builder in each_platform!(|platform| platform.auth(Auth::provider(never.clone()))) {
        let request = sent(builder.without_auth(), hello(MODEL)).await;
        for name in ["authorization", "x-api-key", "x-amz-date"] {
            assert_eq!(request.header(name), None);
        }
    }
    assert_eq!(asked.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn a_copy_given_an_sdk_config_without_credentials_keeps_its_keys_without_the_environment() {
    let keyed = aws::ClientBuilder::new()
        .workspace_id("w")
        .region("us-east-1")
        .auth(test_key());
    let (client, _) = mocked(keyed);
    let sdk_config = SdkConfig::builder()
        .region(Region::new("eu-west-1"))
        .build();

    let request = sent(client.to_builder().sdk_config(&sdk_config), hello(MODEL)).await;

    assert_eq!(verify(&request, SECRET_KEY).access_key, ACCESS_KEY);
}

#[test]
fn a_region_in_a_config_counts_only_if_none_was_set() {
    let config = |region| SdkConfig::builder().region(Region::new(region)).build();
    for builder in [
        aws().region("set").sdk_config(&config("config")),
        aws().sdk_config(&config("config")).region("set"),
    ] {
        let (client, _) = mocked(builder);
        assert_eq!(client.region(), Some("set"));
        let (copy, _) = mocked(client.to_builder().sdk_config(&config("config")));
        assert_eq!(copy.region(), Some("set"));
    }

    let unset = aws::ClientBuilder::new().workspace_id("w").auth(test_key());
    let (client, _) = mocked(unset.sdk_config(&config("first")));
    for (region, expected) in [("other", "other"), ("", "first")] {
        let (copy, _) = mocked(client.to_builder().sdk_config(&config(region)));
        assert_eq!(copy.region(), Some(expected));
    }
}

#[test]
fn an_invalid_region_in_a_config_is_named() {
    let config = SdkConfig::builder().region(Region::new("us-east-1.test"));
    let builder = aws::ClientBuilder::new().sdk_config(&config.build());
    assert_says(&build_error(builder), &["AWS SDK config", "us-east-1.test"]);
}

#[tokio::test]
async fn an_empty_session_token_is_not_sent() {
    let key = temporary_key(ACCESS_KEY, SECRET_KEY, "");
    let request = sent(aws_platform().auth(key), hello(MODEL)).await;
    assert_eq!(request.header("x-amz-security-token"), None);
    assert_eq!(verify(&request, SECRET_KEY).access_key, ACCESS_KEY);
}

#[tokio::test]
async fn a_blank_access_key_fails_the_request() {
    for (id, secret, blank) in [
        ("", SECRET_KEY, "blank access key ID"),
        (" ", SECRET_KEY, "blank access key ID"),
        (ACCESS_KEY, "", "blank secret access key"),
    ] {
        let (client, mock) = build(aws_platform().auth(key(id, secret)));
        let error = create(&client).await.unwrap_err();
        assert_says(&error, &[blank]);
        assert!(error.downcast_ref::<CredentialsError>().is_some());
        assert!(!error.is_retryable());
        assert!(mock.requests().is_empty());
    }
}

#[test]
fn a_config_that_asks_for_fips_needs_a_base_url() {
    let builder = aws().sdk_config(&SdkConfig::builder().use_fips(true).build());
    assert_says(&build_error(builder.clone()), &["FIPS", "base_url"]);
    let (client, _) = mocked(builder.base_url("https://fips.test"));
    mocked(client.to_builder());
}
