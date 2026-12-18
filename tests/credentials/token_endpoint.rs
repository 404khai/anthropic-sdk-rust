// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The token endpoint, as workload identities use it.

use std::{
    io::ErrorKind,
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use anthropic::{
    Client, Error, ErrorType,
    credentials::{IdentityToken, OAuthErrorCode, SignInError, WorkloadIdentity},
    transport::{Body, TransportError, http, mock::MockHttpClient},
};
use serde_json::json;
use tracing::Level;

use crate::common::{credentials::*, logs::logged};

fn client(mock: &MockHttpClient) -> Client {
    build(Client::builder().api_key("fake-key").max_retries(0), mock)
}

#[tokio::test]
async fn an_exchange_is_a_json_post_to_the_token_endpoint() {
    let mock = MockHttpClient::new();
    issue(&mock, "issued");
    workload()
        .service_account_id("svac_1")
        .workspace_id("wrkspc_1")
        .exchange(&client(&mock))
        .await
        .expect("a token");
    let request = mock.last_request();
    assert_eq!(request.method, http::Method::POST);
    assert_eq!(
        request.uri.to_string(),
        "https://api.anthropic.com/v1/oauth/token"
    );
    assert_eq!(request.header("content-type"), Some("application/json"));
    assert_eq!(request.options.timeout, Some(Duration::from_secs(30)));
    assert_eq!(
        request.json(),
        json!({
            "grant_type": "urn:ietf:params:oauth:grant-type:jwt-bearer",
            "assertion": "identity",
            "federation_rule_id": "fdrl_1",
            "organization_id": "org",
            "service_account_id": "svac_1",
            "workspace_id": "wrkspc_1",
        })
    );
}

#[tokio::test]
async fn an_exchange_takes_only_the_user_agent_of_the_client() {
    let mock = MockHttpClient::new();
    let builder = || {
        Client::builder()
            .timeout(Duration::from_secs(5))
            .default_header("anthropic-beta", "mine")
            .default_header("x-gateway", "secret")
            .default_query("gateway", "secret")
    };
    let named = || builder().default_header("User-Agent", "my-tool");
    let elsewhere = workload().base_url("https://tokens.test");
    for (builder, workload, agent) in [
        (builder(), workload(), "Anthropic/Rust "),
        (named(), workload(), "my-tool"),
        (named(), elsewhere, "my-tool"),
    ] {
        issue(&mock, "issued");
        let client = build(builder, &mock);
        workload.exchange(&client).await.expect("a token");
        let exchange = mock.last_request();
        let mut names: Vec<_> = exchange.headers.keys().map(|name| name.as_str()).collect();
        names.sort_unstable();
        assert_eq!(
            names,
            [
                "accept",
                "anthropic-beta",
                "content-length",
                "content-type",
                "user-agent"
            ]
        );
        assert_eq!(
            exchange.header("anthropic-beta"),
            Some("oauth-2025-04-20,oidc-federation-2026-04-01")
        );
        let sent = exchange.header("user-agent").expect("a user agent");
        assert!(sent.starts_with(agent), "{sent}");
        assert_eq!(exchange.uri.query(), None);
        assert_eq!(exchange.options.timeout, Some(Duration::from_secs(30)));
    }
}

#[tokio::test]
async fn an_exchange_returns_a_token_with_its_expiry() {
    let mock = MockHttpClient::new();
    let client = build(Client::builder().api_key("k"), &mock);
    for (expires_in, seconds) in [
        (json!(3600), Some(3600.0)),
        (json!(60.5), Some(60.5)),
        (json!(" 120 "), Some(120.0)),
        (json!(-5), Some(0.0)),
        (json!(null), None),
        (json!("soon"), None),
        (json!("NaN"), None),
        (json!({}), None),
        (json!(1e300), None),
        (json!(u64::MAX), None),
    ] {
        let issued = json!({ "access_token": "issued", "expires_in": expires_in });
        mock.push_json(200, issued.to_string());
        let before = SystemTime::now();
        let token = workload().exchange(&client).await.expect("a token");
        assert_eq!(token.value(), "issued");
        let after = SystemTime::now();
        let range = seconds
            .map(Duration::from_secs_f64)
            .map(|lasts| before + lasts - Duration::from_secs(1)..=after + lasts);
        match (token.get_expires_at(), range) {
            (Some(expires_at), Some(range)) => {
                assert!(range.contains(&expires_at), "{expires_in}: {expires_at:?}");
                let since_epoch = expires_at.duration_since(UNIX_EPOCH).expect("a time");
                assert_eq!(since_epoch.subsec_nanos(), 0, "as in a credentials file");
            }
            (expires_at, range) => assert_eq!((expires_at, range), (None, None), "{expires_in}"),
        }
        assert_eq!(mock.last_request().header("authorization"), None);
    }
}

#[tokio::test]
async fn the_query_of_the_base_url_stays_with_its_host() {
    let mock = MockHttpClient::new();
    issue(&mock, "issued");
    mock.push_json(200, "{}").push_json(200, "{}");
    let builder = Client::builder().credentials(workload().base_url("https://tokens.test"));
    let client = build(builder.base_url("https://api.test?sig=1"), &mock);
    for target in ["/x", "https://other.test/x"] {
        client.get::<()>(target).await.expect("an answer");
    }
    let sent = mock.requests().into_iter().map(|request| request.uri);
    assert_eq!(
        sent.collect::<Vec<_>>(),
        [
            "https://tokens.test/v1/oauth/token",
            "https://api.test/x?sig=1",
            "https://other.test/x"
        ]
    );
}

#[tokio::test]
async fn a_transient_failure_of_an_exchange_is_retryable() {
    let mock = MockHttpClient::new();
    mock.push_json(503, "{}");
    mock.push_error(TransportError::connect("nobody there"));
    for responds in [true, false] {
        let error = workload()
            .exchange(&client(&mock))
            .await
            .expect_err("failed");
        assert_eq!(matches!(error, SignInError::ErrorResponse { .. }), responds);
        assert_eq!(matches!(error, SignInError::NoResponse { .. }), !responds);
        assert!(error.is_retryable(), "{error}");
        assert!(<Error>::from(error).is_retryable());
    }
}

#[tokio::test]
async fn the_builder_sets_each_id_by_name() {
    let mock = MockHttpClient::new();
    issue(&mock, "token");
    let workload = WorkloadIdentity::builder()
        .identity_token(IdentityToken::new("identity"))
        .organization_id("org")
        .clone()
        .workspace_id("wrkspc_1")
        .service_account_id(" ")
        .federation_rule_id("fdrl_1")
        .build();
    workload.exchange(&client(&mock)).await.expect("a token");
    let sent = mock.last_request().json();
    assert_eq!(sent["federation_rule_id"], "fdrl_1");
    assert_eq!(sent["organization_id"], "org");
    assert_eq!(sent["workspace_id"], "wrkspc_1");
    assert_eq!(sent.get("service_account_id"), None);
    assert_eq!(sent["assertion"], "identity");
}

#[tokio::test]
async fn an_identity_token_that_cannot_be_read_fails_the_exchange() {
    let file = IdentityToken::file("/nowhere/token");
    let error = workload_with(file)
        .exchange(&client(&MockHttpClient::new()))
        .await
        .expect_err("no identity token");
    let SignInError::IdentityToken { path, .. } = &error else {
        panic!("{error:?}");
    };
    assert_eq!(path.as_deref(), Some(Path::new("/nowhere/token")));
    assert!(std::error::Error::source(&error).is_none(), "shown twice");
    let error = <Error>::from(error);
    let cause = error.downcast_ref().map(std::io::Error::kind);
    assert_eq!(cause, Some(ErrorKind::NotFound));
}

#[tokio::test]
async fn a_request_has_the_request_id_or_timeout_of_its_failed_exchange() {
    let mock = MockHttpClient::new();
    let builder = Client::builder().max_retries(0).credentials(workload());
    let client = build(builder, &mock);
    for status in [200, 400] {
        let answer = http::Response::builder()
            .status(status)
            .header("request-id", "req_1");
        mock.push_response(answer.body("{}").expect("a response"));
        let error = ask(&client).await.expect_err("no token");
        assert_eq!(error.request_id(), Some("req_1"));
        assert!(!error.is_timeout());
    }
    mock.push_error(TransportError::timeout("too slow"));
    let error = ask(&client).await.expect_err("no token");
    assert!(error.is_timeout() && error.request_id().is_none());
}

#[tokio::test]
async fn a_token_response_that_was_cut_off_keeps_the_request_id_of_its_headers() {
    let mock = MockHttpClient::new();
    let client = build(
        Client::builder().max_retries(0).credentials(workload()),
        &mock,
    );
    let cut_off = || Body::from_stream(futures_util::stream::iter([Err::<String, _>("cut off")]));
    for status in [200, 503] {
        let answer = http::Response::builder()
            .status(status)
            .header("request-id", "req_1");
        mock.push_response(answer.body(cut_off()).expect("a response"));
        let error = ask(&client).await.expect_err("no token");
        assert_eq!(error.request_id(), Some("req_1"), "status {status}");
        let cause: &SignInError = error.downcast_ref().expect("a cause");
        assert_eq!(cause.request_id(), Some("req_1"), "status {status}");
    }
}

#[tokio::test]
async fn an_identity_token_of_any_length_is_sent() {
    let mock = MockHttpClient::new();
    issue(&mock, "issued");
    let long = "j".repeat(20_000);
    let workload = workload_with(IdentityToken::new(&long));
    workload.exchange(&client(&mock)).await.expect("a token");
    assert_eq!(mock.last_request().json()["assertion"], long);
}

#[tokio::test]
async fn an_identity_token_that_was_rotated_is_tried_once() {
    let mock = MockHttpClient::new();
    let client = build(Client::builder(), &mock);
    let asked = Arc::new(AtomicUsize::new(0));
    let rotating = workload_with(IdentityToken::from_fn(move || async move {
        let number = asked.fetch_add(1, Ordering::SeqCst);
        Ok::<_, std::io::Error>(format!("identity-{number}"))
    }));
    mock.push_json(401, "{}");
    issue(&mock, "issued");
    rotating.exchange(&client).await.expect("a token");
    assert_eq!(mock.last_request().json()["assertion"], "identity-1");

    // It is tried once, and only if it has changed.
    mock.push_json(401, "{}").push_json(401, "{}");
    let error = rotating.exchange(&client).await.expect_err("refused");
    assert!(matches!(error, SignInError::ErrorResponse { status, .. } if status == 401));
    mock.push_json(401, "{}");
    workload().exchange(&client).await.expect_err("refused");
    assert_eq!(mock.requests().len(), 5);
}

#[tokio::test]
async fn an_oversized_response_is_not_read_to_its_end() {
    let mock = MockHttpClient::new();
    let client = build(Client::builder().max_retries(0), &mock);
    for status in [200, 400] {
        let read = Arc::new(AtomicUsize::new(0));
        let count = Arc::clone(&read);
        let padding = std::iter::repeat_with(move || {
            count.fetch_add(1, Ordering::SeqCst);
            " ".repeat(1024)
        });
        let chunks = std::iter::once(r#"{"access_token": "t"}"#.to_owned())
            .chain(padding.take(4096))
            .map(Ok::<_, std::io::Error>);
        let body = Body::from_stream(futures_util::stream::iter(chunks));
        let answer = http::Response::builder().status(status);
        mock.push_response(answer.body(body).expect("a response"));
        let error = workload().exchange(&client).await.expect_err("too long");
        let is_invalid = matches!(error, SignInError::InvalidResponse { .. });
        assert_eq!(is_invalid, status == 200);
        assert_eq!(error.to_string().contains("1 MiB"), status == 200);
        assert_eq!(read.load(Ordering::SeqCst), 1024);
    }
}

#[tokio::test]
async fn a_response_without_a_usable_bearer_token_is_final() {
    for (status, body) in [
        (200, json!({ "expires_in": "s3cret" })),
        (
            200,
            json!({ "access_token": "s3cret", "token_type": "mac" }),
        ),
        (200, json!({ "access_token": " ", "x": "s3cret" })),
        (200, json!({ "access_token": "", "expires_in": 3600 })),
        (200, json!({ "access_token": 2, "expires_in": 3600 })),
        (200, json!({ "access_token": null, "expires_in": 3600 })),
        (200, json!(["s3cret"])),
        (302, json!({ "access_token": "s3cret", "expires_in": 3600 })),
        (304, json!({ "access_token": "s3cret", "expires_in": 3600 })),
    ] {
        let mock = MockHttpClient::new();
        let response = http::Response::builder()
            .status(status)
            .header("request-id", "req_1");
        mock.push_response(response.body(body.to_string()).expect("a response"));
        let client = build(Client::builder().credentials(workload()), &mock);
        let error = ask(&client).await.expect_err("no bearer token");
        let shown = format!("{error} {error:?}");
        assert!(!shown.contains("s3cret"), "{shown}");
        let without = shown.contains("responded without a bearer token");
        assert_eq!(without, status == 200, "{shown}");
        let cause: &SignInError = error.downcast_ref().expect("a cause");
        let is_invalid = matches!(cause, SignInError::InvalidResponse { .. });
        assert_eq!(is_invalid, status == 200, "{body}");
        assert_eq!(cause.request_id(), Some("req_1"), "{body}");
        assert!(!cause.is_retryable(), "{body}");
        assert_eq!(mock.requests().len(), 1, "{body}");
    }
}

#[tokio::test]
async fn a_rejection_has_the_error_of_oauth_or_of_the_api() {
    let api = json!({ "type": "invalid_request_error", "message": "from the API" });
    for (body, expected_type, expected_code, expected_description) in [
        (
            json!({ "error": "invalid_grant", "error_description": "from OAuth" }),
            None,
            Some(OAuthErrorCode::InvalidGrant),
            "from OAuth",
        ),
        (
            json!({ "error": "new", "error_description": "from OAuth" }),
            None,
            Some(OAuthErrorCode::from_raw("new")),
            "from OAuth",
        ),
        (
            json!({ "type": "error", "error": api }),
            Some(ErrorType::InvalidRequest),
            None,
            "from the API",
        ),
        (
            json!({ "error": api, "error_description": "from OAuth" }),
            Some(ErrorType::InvalidRequest),
            None,
            "from OAuth",
        ),
    ] {
        let mock = MockHttpClient::new();
        mock.push_json(400, body.to_string());
        let error = workload()
            .exchange(&client(&mock))
            .await
            .expect_err("refused");
        let SignInError::ErrorResponse {
            error_type,
            code,
            description,
            ..
        } = error
        else {
            panic!("{error:?}");
        };
        assert_eq!(error_type, expected_type, "{body}");
        assert_eq!(code, expected_code, "{body}");
        assert_eq!(description.as_deref(), Some(expected_description), "{body}");
    }
}

#[test]
fn an_oauth_error_code_is_its_string() {
    for text in OAuthErrorCode::values() {
        let code = OAuthErrorCode::try_from(*text).expect("a known code");
        assert_eq!(code.as_str(), *text);
        assert_eq!(code, OAuthErrorCode::from_raw(text));
    }
    let unknown = OAuthErrorCode::from_raw("slow_down");
    assert!(matches!(unknown, OAuthErrorCode::Unknown(_)));
    assert_eq!(unknown, "slow_down");
}

#[tokio::test]
async fn a_rejection_that_echoes_the_identity_token_does_not_show_it() {
    let secret = || workload_with(IdentityToken::new("the-assertion"));
    let echo = "cannot read the-assertion";
    for body in [
        json!({ "error": echo, "error_description": echo, "error_uri": echo }),
        json!({ "error": { "type": echo, "message": echo } }),
    ] {
        let mock = MockHttpClient::new();
        mock.push_json(400, body.to_string());
        let client = build(Client::builder().credentials(secret()), &mock);
        let error = ask(&client).await.expect_err("rejected");
        let shown = format!("{error} {error:?}");
        assert!(!shown.contains("the-assertion"), "{shown}");
        assert!(shown.contains("cannot read REDACTED"), "{shown}");
    }
}

#[tokio::test]
async fn a_header_that_echoes_the_identity_token_is_not_shown() {
    let workload = workload_with(IdentityToken::new("The-Assertion"));
    let cut_off = || Body::from_stream(futures_util::stream::iter([Err::<String, _>("cut off")]));
    for (name, value) in [
        ("request-id", "req_The-Assertion"),
        ("x-should-retry", "The-Assertion"),
        ("content-type", "text/THE-ASSERTION"),
        ("x-the-assertion", "1"),
    ] {
        for (status, is_complete) in [(200, true), (200, false), (400, true), (503, true)] {
            let mock = MockHttpClient::new();
            let client = build(Client::builder().max_retries(1), &mock);
            for _ in 0..2 {
                let answer = http::Response::builder()
                    .status(status)
                    .header(name, value)
                    .header("request-id", "req_1");
                let body = if is_complete { "{}".into() } else { cut_off() };
                mock.push_response(answer.body(body).expect("a response"));
            }
            let (result, log) = logged(Level::TRACE, workload.exchange(&client)).await;
            let cause = result.expect_err("no token");
            let error = <Error>::from(cause.clone());
            let ids = [cause.request_id(), error.request_id()];
            let shown = format!("{cause} {cause:?} {error} {error:?} {ids:?} {log}");
            assert!(log.contains(&format!("status={status}")), "{log}");
            assert!(!shown.to_lowercase().contains("the-assertion"), "{shown}");
            assert_eq!(shown.contains("req_1"), name != "request-id", "{shown}");
        }
    }
}

#[tokio::test]
async fn a_small_size_limit_of_the_client_leaves_the_1_mib_as_it_is() {
    let mock = MockHttpClient::new();
    let client = build(Client::builder().max_response_bytes(3), &mock);
    let token = r#"{"access_token":"issued"}"#;
    let padded = |length: usize| format!("{token}{}", " ".repeat(length - token.len()));
    mock.push_json(200, padded(1 << 20));
    workload().exchange(&client).await.expect("a token");
    mock.push_json(200, padded((1 << 20) + 1));
    let error = workload().exchange(&client).await.expect_err("too long");
    assert!(error.to_string().contains("1 MiB"), "{error}");
}

#[tokio::test]
async fn a_failed_sign_in_does_not_print_secrets() {
    let workload = workload_with(IdentityToken::new("hunter2"));
    for (status, answer) in [
        (400, r#"{"error":"invalid_grant","assertion":"hunter2"}"#),
        (400, "hunter2"),
        (200, r#"{"access_token":"hunter2","#),
        (200, r#""hunter2""#),
    ] {
        let mock = MockHttpClient::new();
        mock.push_json(status, answer);
        let error = workload
            .exchange(&client(&mock))
            .await
            .expect_err("refused");
        let shown = format!("{error} {error:?} {:?}", <Error>::from(error.clone()));
        assert!(!shown.contains("hunter2"), "{shown}");
    }
}

#[tokio::test]
async fn the_bodies_of_a_token_exchange_are_not_logged() {
    let token = r#"{"access_token":"token-secret"}"#;
    let refusal = r#"{"error":"invalid_grant","assertion":"identity-secret"}"#;
    for (status, answer) in [(200, token), (400, refusal)] {
        let identity = workload_with(IdentityToken::new("identity-secret"));
        let mock = MockHttpClient::new();
        let client = build(Client::builder().credentials(identity.clone()), &mock);

        mock.push_json(status, answer);
        let (exchanged, directly) = logged(Level::TRACE, identity.exchange(&client)).await;
        mock.push_json(status, answer).push_json(200, "{}");
        let call = client.models().retrieve("some").unvalidated();
        let (called, by_a_call) = logged(Level::TRACE, call).await;

        assert_eq!(exchanged.is_ok(), status == 200);
        assert_eq!(called.is_ok(), status == 200);
        for log in [directly, by_a_call] {
            assert!(log.contains("/v1/oauth/token"), "{log}");
            assert!(log.contains(&format!("status={status}")), "{log}");
            assert!(!log.contains("secret"), "{log}");
        }
    }
}

#[cfg(feature = "reqwest")]
#[tokio::test]
async fn an_exchange_on_this_machine_does_not_go_through_the_proxy() {
    use crate::support::{Exchange, bind, finish, serve};

    let issued = r#"{"access_token":"issued","expires_in":3600}"#;
    let issued = Exchange::new(200, issued).header("content-type", "application/json");
    let (base_url, handle) = serve(vec![issued]);
    let (proxy, proxy_url) = bind();
    let client = Client::builder().proxy(proxy_url).max_retries(0);
    let client = client
        .timeout(Duration::from_secs(5))
        .build()
        .expect("a client");

    let token = workload().base_url(base_url).exchange(&client).await;

    proxy.set_nonblocking(true).expect("nonblocking");
    assert!(proxy.accept().is_err(), "the proxy was asked");
    token.expect("a token");
    assert_eq!(finish(handle).await.len(), 1);
}

#[cfg(feature = "reqwest-0_13")]
#[tokio::test]
async fn an_exchange_is_retried_but_not_redirected() {
    use anthropic::transport::reqwest;

    use crate::support::{Exchange, bind, finish, serve};

    let (elsewhere, elsewhere_url) = bind();
    let busy = Exchange::new(503, "{}").header("retry-after-ms", "1");
    let redirect = Exchange::new(307, "").header("location", &elsewhere_url);
    let (base_url, handle) = serve(vec![busy, redirect]);
    let following = reqwest::Client::builder().no_proxy();
    let client = Client::builder()
        .api_key("fake-key")
        .http_client(following.build().expect("a reqwest client"))
        .max_retries(1)
        .build()
        .expect("a client");

    let workload = workload().base_url(base_url);
    workload.exchange(&client).await.expect_err("no token");

    let sent = finish(handle).await;
    assert_eq!(sent.len(), 2);
    for request in sent {
        assert!(request.body.contains(r#""assertion":"identity""#));
        let length = request.body.len().to_string();
        assert_eq!(request.header("content-length"), Some(length.as_str()));
    }
    elsewhere.set_nonblocking(true).expect("nonblocking");
    assert!(elsewhere.accept().is_err(), "the redirect was followed");
}

#[tokio::test]
async fn an_error_for_a_base_url_says_who_set_it() {
    let mock = MockHttpClient::new();
    let client = build(Client::builder().base_url("http://api.test"), &mock);
    for (workload, setter) in [
        (workload(), "it is the client's base URL"),
        (
            workload().base_url("ftp://api.test"),
            "it was set with `WorkloadIdentity::base_url`",
        ),
    ] {
        let error = workload.exchange(&client).await.expect_err("not https");
        assert!(error.to_string().contains(setter), "{error}");
        assert!(std::error::Error::source(&error).is_none(), "shown twice");
    }
}

#[tokio::test]
async fn exchanges_require_https_except_on_loopback() {
    for (base_url, host) in [
        ("http://LOCALHOST:8080", Some("localhost")),
        ("http://127.1", Some("127.0.0.1")),
        ("http://[0:0:0:0:0:0:0:1]", Some("[::1]")),
        ("http://api.test", None),
        ("http://localhost.example.test", None),
        ("http://127.0.0.1.example.test", None),
        ("http://localhost%2eexample.test", None),
        ("http://localhost@example.test", None),
        ("http://localhost:80@example.test", None),
        ("http://example.test\\@localhost", None),
        ("http://example.test#@localhost", None),
        ("http://0.0.0.0", None),
    ] {
        let own = (Client::builder(), workload().base_url(base_url));
        let of_client = (Client::builder().base_url(base_url), workload());
        // The client itself refuses some of these URLs.
        let is_base_url = !base_url.contains(['@', '#', '%']);
        for (builder, workload) in [Some(own), is_base_url.then_some(of_client)]
            .into_iter()
            .flatten()
        {
            let mock = MockHttpClient::new();
            issue(&mock, "issued");
            let result = workload.exchange(&build(builder, &mock)).await;
            assert_eq!(result.is_ok(), host.is_some(), "{base_url}");
            if let Err(error) = result {
                assert!(matches!(error, SignInError::Config { .. }), "{base_url}");
                if is_base_url {
                    let why = "the URL must use https or point to localhost";
                    assert!(error.to_string().contains(why), "{error}");
                }
                assert!(!error.is_retryable(), "{base_url}");
                assert!(
                    matches!(<Error>::from(error), Error::Config(_)),
                    "{base_url}"
                );
            }
            let requests = mock.requests();
            let asked = requests.first().and_then(|request| request.uri.host());
            assert_eq!(asked, host, "{base_url}");
        }
    }
}
