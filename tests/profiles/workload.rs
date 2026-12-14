// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Workload identities of profiles, and their cached tokens.

use std::{fs, time::Duration};

use anthropic::{
    Client,
    credentials::IdentityToken,
    transport::{mock::MockHttpClient, sleep_fn},
};
use tracing::Level;

use crate::{common::logs::logged, profiles::fixtures::*};

#[tokio::test]
async fn a_workload_in_code_needs_no_file() {
    let files = Files::new();
    let token = files.write("token", "identity");
    let config = workload_profile(token);
    let mock = MockHttpClient::new();
    issue(&mock, "issued");
    mock.push_json(200, "{}");
    ask(&build(Client::builder().profile_config(config), &mock))
        .await
        .expect("an answer");
    assert_eq!(mock.requests()[0].json()["assertion"], "identity");
    assert_eq!(fs::read_dir(files.path()).expect("it").count(), 1);
}

#[tokio::test]
async fn a_workload_profile_is_exchanged_at_its_own_base_url() {
    let files = Files::new();
    let token = files.write("token", "identity");
    let config = workload_profile(token).base_url("https://tokens.test");
    let mock = MockHttpClient::new();
    issue(&mock, "issued");
    mock.push_json(200, "{}");
    let builder = Client::builder()
        .base_url("https://gateway.test")
        .profile_config(config);
    ask(&build(builder, &mock)).await.expect("an answer");
    let requests = mock.requests();
    assert_eq!(
        requests[0].uri.to_string(),
        "https://tokens.test/v1/oauth/token"
    );
    assert_eq!(
        requests[1].uri.to_string(),
        "https://gateway.test/v1/models"
    );
}

#[tokio::test]
async fn the_query_of_the_url_to_exchange_at_is_sent() {
    let files = Files::new();
    let base_url = "https://tokens.test?sig=a+b/~&flag";
    let profile = workload_profile(files.write("identity", "identity")).base_url(base_url);
    for builder in [
        Client::builder().credentials(workload().base_url(base_url)),
        Client::builder().profile_config(profile),
    ] {
        let mock = MockHttpClient::new();
        issue(&mock, "issued");
        mock.push_json(200, "{}");
        let client = build(builder.base_url("https://api.test"), &mock);
        ask(&client).await.expect("an answer");
        let sent = mock.requests().into_iter().map(|request| request.uri);
        assert_eq!(
            sent.collect::<Vec<_>>(),
            [
                "https://tokens.test/v1/oauth/token?sig=a+b/~&flag",
                "https://api.test/v1/models"
            ]
        );
    }
}

#[tokio::test]
async fn a_workload_can_have_its_own_host_and_file() {
    let files = Files::new();
    let workload = workload()
        .base_url("https://Tokens.test/")
        .credentials_path(files.path().join("cache.json"));
    let mock = MockHttpClient::new();
    issue(&mock, "issued");
    for _ in 0..2 {
        mock.push_json(200, "{}");
        let builder = Client::builder()
            .base_url("https://gateway.test/?tenant=t")
            .default_header("x-gateway", "secret")
            .default_query("gateway", "secret")
            .credentials(workload.clone());
        ask(&build(builder, &mock)).await.expect("an answer");
        let request = mock.last_request();
        assert_eq!(request.header("authorization"), Some("Bearer issued"));
        assert_eq!(request.uri.query(), Some("tenant=t&gateway=secret"));
    }
    let requests = mock.requests();
    assert_eq!(requests.len(), 3, "one exchange for both");
    assert_eq!(
        requests[0].uri.to_string(),
        "https://tokens.test/v1/oauth/token"
    );
    assert_eq!(requests[0].header("x-gateway"), None);
    assert_eq!(files.json("cache.json").get("refresh_token"), None);
}

#[tokio::test]
async fn a_rejected_exchange_waits_for_another_program_to_save_a_token() {
    let files = Files::new();
    let (file, theirs) = (files.path().join("cache.json"), files.path().join("theirs"));
    let mock = MockHttpClient::new();
    issue(&mock, "theirs");
    mock.push_json(200, "{}");
    let builder = Client::builder().credentials(workload().credentials_path(&theirs));
    ask(&build(builder, &mock)).await.expect("an answer");

    mock.push_json(401, "{}");
    mock.push_json(200, "{}");
    let client = Client::builder()
        .credentials(workload().credentials_path(&file))
        .http_client(mock.clone())
        .async_sleep(sleep_fn(move |wait: Duration| {
            if !wait.is_zero() {
                fs::copy(&theirs, &file).expect("saved");
            }
            std::future::ready(())
        }))
        .build()
        .expect("a client");
    ask(&client).await.expect("an answer");
    let request = mock.last_request();
    assert_eq!(request.header("authorization"), Some("Bearer theirs"));
}

#[tokio::test]
async fn an_invalid_base_url_of_a_workload_says_who_set_it() {
    let builder = Client::builder().credentials(workload().base_url("nonsense"));
    let client = build(builder, &MockHttpClient::new());
    let error = ask(&client).await.expect_err("no URL").to_string();
    assert!(
        error.contains("set with `WorkloadIdentity::base_url`"),
        "{error}"
    );
}

#[tokio::test]
async fn an_expired_token_is_not_saved() {
    let files = Files::new();
    let mock = MockHttpClient::new();
    mock.push_json(200, r#"{"access_token":"issued","expires_in":0}"#);
    mock.push_json(200, "{}");
    let file = files.path().join("cache.json");
    let builder = Client::builder().credentials(workload().credentials_path(&file));
    ask(&build(builder, &mock)).await.expect("an answer");
    assert!(!file.exists());
}

#[tokio::test]
async fn a_login_that_is_saved_during_the_exchange_is_kept() {
    let files = Files::new();
    let login = r#"{"access_token": "a", "refresh_token": "r"}"#;
    let path = files.write("cache", "{}");
    let mock = MockHttpClient::new();
    issue(&mock, "issued");
    mock.push_json(200, "{}");
    let file = path.clone();
    let identity_token =
        IdentityToken::from_fn(async move || fs::write(&file, login).map(|()| "identity"));
    let workload = workload_with(identity_token).credentials_path(&path);
    ask(&build(Client::builder().credentials(workload), &mock))
        .await
        .expect("an answer");
    assert_eq!(fs::read_to_string(&path).expect("it"), login);
}

#[tokio::test]
async fn only_a_cached_token_is_replaced() {
    let files = Files::new();
    let login = r#"{"access_token": "a", "refresh_token": "r"}"#;
    let cached = r#"{"access_token": ""}"#;
    for (text, is_open, replaced) in [
        ("", false, false),
        ("{", false, false),
        (r#"{"type": "x509"}"#, false, false),
        (r#"{"type": "x509", "scope": []}"#, false, false),
        (login, false, false),
        (
            r#"{"access_token": "a", "account_email": "e"}"#,
            false,
            false,
        ),
        (r#"{"access_token": "a", "refresh_token": ""}"#, false, true),
        (cached, false, true),
        (cached, true, cfg!(not(unix))),
    ] {
        let path = files.write("cache", text);
        #[cfg(unix)]
        set_mode(&path, if is_open { 0o640 } else { 0o600 });
        let mock = MockHttpClient::new();
        issue(&mock, "issued");
        mock.push_json(200, "{}");
        let workload = workload().credentials_path(&path);
        ask(&build(Client::builder().credentials(workload), &mock))
            .await
            .expect("an answer");
        let now = fs::read_to_string(&path).expect("it");
        assert_eq!(now.contains("issued"), replaced, "{text}, {is_open}");
    }
}

#[tokio::test]
async fn a_cache_file_that_is_not_used_as_usual_is_logged() {
    let files = Files::new();
    // No temporary file can have so long a name.
    let unwritable = files.path().join("x".repeat(250));
    for (path, message) in [
        (files.write("other", r#"{"type": "x509"}"#), "could not use"),
        (unwritable, "could not write"),
    ] {
        let mock = MockHttpClient::new();
        issue(&mock, "s3cret");
        mock.push_json(200, "{}");
        let workload = workload().base_url("https://a.test").credentials_path(path);
        let client = build(Client::builder().credentials(workload), &mock);
        let (asked, logged) = logged(Level::WARN, ask(&client)).await;
        asked.expect("an answer");
        assert!(logged.contains(message), "{logged}");
        assert!(!logged.contains("s3cret"), "{logged}");
    }
}
