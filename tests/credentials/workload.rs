// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Workload identities as the credentials of a client.

use anthropic::{
    Client,
    credentials::{IdentityToken, SignInError},
    transport::{http, mock::MockHttpClient},
};
use serde_json::Value;
use tracing::Level;

use crate::common::{credentials::*, logs::logged};

#[tokio::test]
async fn one_exchanged_token_serves_several_requests() {
    let mock = MockHttpClient::new();
    issue(&mock, "issued");
    let client = build(
        Client::builder()
            .base_url("https://api.example.test/prefix")
            .credentials(workload().workspace_id("wrkspc_1")),
        &mock,
    );
    for _ in 0..2 {
        mock.push_json(200, "{}");
        ask(&client).await.expect("an answer");
    }

    let requests = mock.requests();
    let [exchange, first, second] = &requests[..] else {
        panic!("not one exchange and two requests: {requests:?}");
    };
    assert_eq!(
        exchange.uri.to_string(),
        "https://api.example.test/prefix/v1/oauth/token"
    );
    assert_eq!(exchange.header("authorization"), None);
    for request in [first, second] {
        assert_eq!(request.header("authorization"), Some("Bearer issued"));
        assert_eq!(request.header("anthropic-beta"), Some("oauth-2025-04-20"));
        // The token is for its workspace, so a header need not name it.
        assert_eq!(request.header("anthropic-workspace-id"), None);
    }
}

#[tokio::test]
async fn the_identity_token_is_read_at_each_exchange() {
    let mock = MockHttpClient::new();
    let file = tempfile::NamedTempFile::new().expect("a file");
    let path = file.path();
    std::fs::write(path, "first\n").expect("written");
    let workload = workload_with(IdentityToken::file(path));
    let client = build(Client::builder().credentials(workload), &mock);
    issue(&mock, "one");
    mock.push_json(200, "{}");
    ask(&client).await.expect("an answer");

    // The API refuses the token, so it is exchanged again.
    std::fs::write(path, "second\n").expect("written");
    mock.push_json(401, "{}");
    issue(&mock, "two");
    mock.push_json(200, "{}");
    ask(&client).await.expect("an answer");
    let exchanged: Vec<Value> = mock
        .requests()
        .iter()
        .filter(|request| request.uri.path() == "/v1/oauth/token")
        .map(|request| request.json()["assertion"].clone())
        .collect();
    assert_eq!(exchanged, ["first", "second"]);
    assert_eq!(
        mock.last_request().header("authorization"),
        Some("Bearer two")
    );
}

#[tokio::test]
async fn an_invalid_identity_token_is_not_sent() {
    let mock = MockHttpClient::new();
    for (identity, why) in [
        (Ok(String::new()), "the identity token is empty"),
        (
            Err("no vault"),
            "could not get the identity token: no vault",
        ),
    ] {
        let source = IdentityToken::from_fn(move || std::future::ready(identity.clone()));
        let client = build(Client::builder().credentials(workload_with(source)), &mock);
        let error = ask(&client).await.expect_err("no token");
        assert!(error.to_string().contains(why), "{error}");
        assert!(error.is::<SignInError>(), "{error:?}");
    }
    assert!(mock.requests().is_empty());
}

#[tokio::test]
async fn a_rejected_exchange_says_why_without_the_secret() {
    let mock = MockHttpClient::new();
    let client = build(Client::builder().credentials(workload()), &mock);
    mock.push_response(
        http::Response::builder()
            .status(401)
            .header("request-id", "req_1")
            .body(r#"{"error":"invalid_grant","error_description":"no rule matches","assertion":"s3cret"}"#)
            .expect("a response"),
    );
    let error = ask(&client).await.expect_err("refused");
    assert!(!error.is_retryable());
    assert_eq!(error.request_id(), Some("req_1"));
    let shown = error.to_string();
    assert!(
        shown.starts_with(
            "could not get a token for the request: the token endpoint of https://api.anthropic.com responded with 401 Unauthorized, invalid_grant: no rule matches (request_id: req_1); check that the federation rule"
        ),
        "{shown}"
    );
    assert!(shown.contains("set workspace_id"), "{shown}");
    assert!(
        shown.ends_with("Workload identity page of the Claude Console"),
        "{shown}"
    );
    assert!(!format!("{error:?}").contains("s3cret"), "{error:?}");
}

#[tokio::test]
async fn an_exchange_is_not_redirected() {
    let mock = MockHttpClient::new();
    let client = build(Client::builder().credentials(workload()), &mock);
    issue(&mock, "issued");
    let redirect = http::Response::builder()
        .status(307)
        .header("location", "https://elsewhere.test/v1/oauth/token");
    mock.push_json(401, "{}");
    mock.push_response(redirect.body("").expect("a response"));
    let error = ask(&client)
        .await
        .expect_err("rejected, and no other token");
    let cause = error.downcast_ref();
    assert!(matches!(cause, Some(SignInError::ErrorResponse { status, .. }) if *status == 307));
    assert_eq!(mock.requests().len(), 3);
}

#[cfg_attr(not(feature = "rt-tokio"), ignore = "no early refresh without tokio")]
#[tokio::test]
async fn the_response_to_a_request_for_an_identity_token_is_not_logged() {
    let mock = MockHttpClient::new();
    let issuer = build(Client::builder().without_auth(), &mock);
    let identity =
        IdentityToken::from_fn(|| async move { issuer.get::<String>("/identity").await });
    let workload = workload_with(identity);
    let client = build(Client::builder().credentials(workload), &mock);
    mock.push_json(200, r#""identity""#);
    mock.push_json(200, r#"{"access_token": "brief", "expires_in": 60}"#);
    mock.push_json(200, "{}");
    ask(&client).await.expect("an answer");

    mock.push_json(401, r#"{"message": "hunter2"}"#);
    mock.push_json(200, "{}");
    let (asked, logged) = logged(Level::WARN, ask(&client)).await;
    asked.expect("an answer");
    assert!(logged.contains("could not refresh"), "{logged}");
    assert!(!logged.contains("hunter2"), "{logged}");
}

#[cfg_attr(not(feature = "rt-tokio"), ignore = "no early refresh without tokio")]
#[tokio::test]
async fn the_log_of_a_rejected_refresh_has_no_text_of_the_response() {
    for body in [
        r#"{"error": "hunter2", "error_description": "hunter2"}"#,
        r#"{"error": {"type": "hunter2", "message": "hunter2"}}"#,
    ] {
        let mock = MockHttpClient::new();
        let issuer = build(Client::builder().without_auth(), &mock);
        let chained = IdentityToken::from_fn(|| async move {
            let token = workload().exchange(&issuer).await?;
            Ok::<_, SignInError>(token.value().to_owned())
        });
        for (workload, exchanges) in [(workload(), 1), (workload_with(chained), 2)] {
            let client = build(Client::builder().credentials(workload), &mock);
            for _ in 0..exchanges {
                mock.push_json(200, r#"{"access_token": "brief", "expires_in": 60}"#);
            }
            mock.push_json(200, "{}");
            ask(&client).await.expect("an answer");

            mock.push_json(401, body).push_json(200, "{}");
            let (asked, logged) = logged(Level::WARN, ask(&client)).await;
            asked.expect("an answer");
            assert!(logged.contains("could not refresh"), "{logged}");
            assert!(!logged.contains("hunter2"), "{logged}");
        }
    }
}

#[test]
fn debug_output_shows_no_identity_token() {
    let token = IdentityToken::new("s3cret");
    let workload = workload_with(token.clone()).base_url("https://user:s3cret@api.test?s3cret");
    let printed = format!("{workload:?} {token:?}");
    assert!(
        printed.contains("fdrl_1") && !printed.contains("s3cret"),
        "{printed}"
    );
}
