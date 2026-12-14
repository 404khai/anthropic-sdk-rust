// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Logins in code and from profiles, and how they are refreshed.

use std::time::{Duration, SystemTime};

use anthropic::{
    Client,
    credentials::{
        SignInError,
        profiles::{ProfileConfig, UserOAuth},
    },
    transport::{
        http,
        mock::{InstantSleep, MockHttpClient},
    },
};
#[cfg(feature = "rt-tokio")]
use futures_util::FutureExt as _;
use serde_json::json;

use crate::profiles::fixtures::*;

#[tokio::test]
async fn a_loaded_profile_knows_its_credentials_file() {
    let files = Files::new();
    let dir = files.dir();
    dir.save("p", &json!({ "authentication": { "type": "user_oauth" } }))
        .expect("saved");
    Tokens::new("stored")
        .save(dir.tokens_path("p"))
        .expect("saved");
    let config = dir.load("p").expect("a profile");
    let request = sent(Client::builder().profile_config(config)).await;
    assert_eq!(request.header("authorization"), Some("Bearer stored"));
}

#[tokio::test]
async fn a_login_without_an_access_token_is_not_refreshed() {
    let files = Files::new();
    let file = files.path().join("login.json");
    let stored = Tokens::new("").refresh_token("refresh");
    stored.save(&file).expect("saved");
    let mock = MockHttpClient::new();
    let login = UserOAuth::new(&file);
    for login in [login.clone().client_id("client"), login] {
        let client = build(
            Client::builder().profile_config(ProfileConfig::new(login)),
            &mock,
        );
        let error = ask(&client).await.expect_err("no login");
        let why = "login.json: it has no access_token; run `ant auth login`, with `--profile <name>` if this is not the active profile";
        assert!(error.to_string().ends_with(why), "{error}");
    }
    assert!(mock.requests().is_empty());
}

#[tokio::test]
async fn a_rejected_refresh_waits_for_another_program_to_save_one() {
    let files = Files::new();
    let file = files.path().join("login.json");
    for saved_meanwhile in [false, true] {
        expired_login().save(&file).expect("saved");
        let mock = MockHttpClient::new();
        let sleep = InstantSleep::new();
        let client = Client::builder()
            .profile_config(login_profile(&file))
            .http_client(mock.clone())
            .async_sleep(sleep.clone())
            .build()
            .expect("a client");
        let saved_to = saved_meanwhile.then(|| file.clone());
        mock.push_handler(move |_, _| async move {
            if let Some(file) = saved_to {
                Tokens::new("theirs")
                    .refresh_token("their-refresh")
                    .expires_at(SystemTime::now() + Duration::from_secs(3600))
                    .save(file)
                    .expect("saved");
            }
            let rejected = http::Response::builder().status(400);
            Ok(rejected
                .body(r#"{"error":"invalid_grant"}"#.into())
                .unwrap())
        });
        mock.push_json(200, "{}");

        let answer = ask(&client).await;

        let waited: Duration = sleep.sleeps().iter().sum();
        if saved_meanwhile {
            answer.expect("an answer");
            let token = mock.last_request();
            assert_eq!(token.header("authorization"), Some("Bearer theirs"));
            assert_eq!(waited, Duration::ZERO);
        } else {
            let error = answer.expect_err("logged out");
            assert!(error.downcast_ref::<SignInError>().is_some(), "{error}");
            assert_eq!(mock.requests().len(), 1);
            assert_eq!(waited, Duration::from_millis(3250));
        }
    }
}

#[cfg(feature = "rt-tokio")]
async fn wait_for_save(files: &Files) {
    let saved = async {
        while files.json("login.json")["refresh_token"] != "next" {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    let saved = tokio::time::timeout(Duration::from_secs(10), saved).await;
    saved.expect("saved");
}

#[cfg(feature = "reqwest")]
#[tokio::test]
async fn a_refresh_is_saved_after_its_request_and_client_are_dropped() {
    use crate::support::{Exchange, Step, finish, serve_steps};

    let files = Files::new();
    let file = files.path().join("login.json");
    expired_login().save(&file).expect("saved");
    let issued = r#"{"access_token":"issued","refresh_token":"next","expires_in":3600}"#;
    let issued = Exchange::new(200, issued).header("content-type", "application/json");
    let late = Step::RespondAfter(Duration::from_millis(500), issued);
    let (base_url, handle) = serve_steps(vec![late]);
    let client = Client::builder()
        .profile_config(login_profile(&file).base_url(&base_url))
        .build()
        .expect("a client");

    let gone = tokio::time::timeout(Duration::from_millis(100), ask(&client)).await;
    gone.expect_err("the refresh takes longer");
    drop(client);

    assert_eq!(finish(handle).await.len(), 1);
    wait_for_save(&files).await;
}

#[cfg(feature = "rt-tokio")]
#[tokio::test]
async fn a_refresh_with_a_custom_http_client_is_saved_after_a_drop() {
    let files = Files::new();
    let file = files.path().join("login.json");
    expired_login().save(&file).expect("saved");
    let mock = MockHttpClient::new();
    mock.push_handler(|_, _| async {
        tokio::task::yield_now().await;
        let issued = r#"{"access_token":"issued","refresh_token":"next","expires_in":3600}"#;
        Ok(http::Response::new(issued.into()))
    });
    let client = Client::builder()
        .profile_config(login_profile(&file))
        .http_client(mock)
        .build()
        .expect("a client");
    assert!(ask(&client).now_or_never().is_none());
    drop(client);
    assert_eq!(files.json("login.json")["refresh_token"], "refresh");
    wait_for_save(&files).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_refresh_with_a_custom_http_client_starts_in_the_task_of_its_request() {
    tokio::task_local!(static TENANT: u8);

    let files = Files::new();
    let file = files.path().join("login.json");
    expired_login().save(&file).expect("saved");
    let mock = MockHttpClient::new();
    mock.push_handler(|_request, _options| async {
        assert_eq!(TENANT.get(), 1);
        Ok(http::Response::new(r#"{"access_token": "renewed"}"#.into()))
    });
    mock.push_json(200, "{}");
    let client = build(
        Client::builder().profile_config(login_profile(&file)),
        &mock,
    );
    TENANT.scope(1, ask(&client)).await.expect("an answer");
}

#[cfg(feature = "reqwest")]
#[tokio::test]
async fn a_token_request_is_not_redirected() {
    use anthropic::ClientBuilder;

    use crate::support::{Exchange, bind, finish, serve};

    let files = Files::new();
    let file = files.path().join("login.json");
    expired_login().save(&file).expect("saved");
    let identity = files.write("identity-token", "identity");
    let clients: &[fn() -> ClientBuilder] = &[
        || Client::builder().no_proxy(),
        #[cfg(feature = "reqwest-0_13")]
        || {
            let following = anthropic::transport::reqwest::Client::builder().no_proxy();
            Client::builder().http_client(following.build().expect("a reqwest client"))
        },
    ];
    for builder in clients {
        for profile in [login_profile(&file), workload_profile(&identity)] {
            let (elsewhere, elsewhere_url) = bind();
            let location = format!("{elsewhere_url}/v1/oauth/token");
            let redirect = Exchange::new(307, "").header("location", &location);
            let (base_url, handle) = serve(vec![redirect]);
            let client = builder()
                .profile_config(profile.base_url(&base_url))
                .build()
                .expect("a client");

            ask(&client).await.expect_err("no token");

            let recorded = finish(handle).await;
            assert_eq!(recorded.len(), 1);
            assert_eq!(recorded[0].path(), "/v1/oauth/token");
            elsewhere.set_nonblocking(true).expect("nonblocking");
            assert!(elsewhere.accept().is_err(), "the redirect was followed");
        }
    }
}

#[tokio::test]
async fn an_invalid_expires_in_does_not_fail_a_refresh() {
    let files = Files::new();
    let file = files.path().join("login.json");
    let mock = MockHttpClient::new();
    for lifetime in [json!("soon"), json!("NaN"), json!({})] {
        let issued = json!({ "access_token": "issued", "expires_in": lifetime }).to_string();
        expired_login().save(&file).expect("saved");
        mock.push_json(200, issued).push_json(200, "{}");
        let login = Client::builder().profile_config(login_profile(&file));
        ask(&build(login, &mock)).await.expect("an answer");
        assert_eq!(files.json("login.json").get("expires_at"), None);
    }
}
