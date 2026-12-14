// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! What tokens come from.

use super::*;

#[test]
fn a_token_is_sent_without_the_white_space_around_it() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let from_file = || async { Ok::<_, std::io::Error>(" token\r\n") };
    for builder in [
        Client::builder().credentials(from_file),
        Client::builder().api_key_provider(from_file),
    ] {
        let client = builder
            .http_client(mock.clone())
            .async_sleep(sleep.clone())
            .build();
        mock.push_json(200, OK);
        block_on(answered(call(&client.expect("client")))).expect("answered");
        assert_eq!(
            mock.last_request().header(CREDENTIAL_HEADER),
            Some(as_token("token"))
        );
    }
}

#[test]
fn a_token_converts_from_text() {
    use anthropic::credentials::AccessToken;

    let text = String::from("token");
    let tokens: [AccessToken; 3] = ["token".into(), (&text).into(), text.clone().into()];
    assert!(tokens.iter().all(|token| token.value() == text));
}

#[test]
fn without_a_token_nothing_is_sent() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let client = |source: fn() -> std::future::Ready<Result<&'static str, std::io::Error>>| {
        Client::builder()
            .max_retries(2)
            .credentials(source)
            .http_client(mock.clone())
            .async_sleep(sleep.clone())
            .build()
            .expect("client")
    };
    let failing = client(|| std::future::ready(Err(std::io::Error::other("signed out"))));
    let err = block_on(answered(call(&failing))).expect_err("no token");
    assert!(
        is_refused(&err, "Credentials") && !err.is_retryable(),
        "{err:?}"
    );
    assert_eq!(
        err.to_string(),
        "could not get a token for the request: signed out"
    );
    assert!(err.is::<std::io::Error>(), "{err:?}");

    let empty = client(|| std::future::ready(Ok("")));
    let err = block_on(answered(call(&empty))).expect_err("an empty token");
    assert!(is_refused(&err, "Credentials"), "{err:?}");

    let broken = client(|| std::future::ready(Ok("two\nlines")));
    let err = block_on(answered(call(&broken))).expect_err("an impossible token");
    assert!(is_refused(&err, "Credentials"), "{err:?}");
    assert!(!format!("{err} {err:?}").contains("lines"), "{err:?}");

    // And one that does not come is waited for as long as the request.
    let timeout = std::time::Duration::from_secs(60);
    let never = Client::builder()
        .timeout(timeout)
        .credentials(std::future::pending::<Result<&'static str, std::io::Error>>)
        .http_client(mock.clone())
        .async_sleep(anthropic::transport::sleep_fn(move |time| async move {
            if time > timeout {
                std::future::pending().await
            }
        }))
        .build()
        .expect("client");
    let err = block_on(answered(call(&never))).expect_err("no token in time");
    assert!(err.is_timeout());
    assert_eq!(
        err.to_string(),
        format!(
            "could not get a token for the request: the client's credentials did not return one within the request timeout ({timeout:?})"
        )
    );
    assert!(mock.requests().is_empty());
}

#[test]
fn an_error_of_the_sdk_is_found_inside_an_io_error() {
    use anthropic::{CallError, transport::TransportError};

    let timeout = || CallError::other(TransportError::timeout("slow"));
    let client = Client::builder()
        .credentials(move || async move { Err::<String, _>(std::io::Error::other(timeout())) })
        .http_client(MockHttpClient::new())
        .async_sleep(InstantSleep::new())
        .build()
        .expect("client");
    let err = block_on(answered(call(&client))).expect_err("no token");
    assert!(err.is_timeout() && err.is_retryable(), "{err:?}");
    assert!(err.is::<CallError>() && err.is::<std::io::Error>());
}

#[test]
fn a_call_without_a_token_is_retryable_only_if_its_body_can_be_sent_again() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let client = Client::builder()
        .credentials(std::future::pending::<Result<&'static str, std::io::Error>>)
        .http_client(mock.clone())
        .async_sleep(sleep.clone())
        .build()
        .expect("client");
    let chunks = futures_util::stream::iter([Ok::<_, std::io::Error>("once")]);
    for (body, is_retryable) in [
        (Body::from("again"), true),
        (Body::from_stream(chunks), false),
    ] {
        let call = client.post::<serde_json::Value>("/v1/x");
        let err = block_on(call.body("text/plain", body)).expect_err("no token in time");
        assert_eq!(err.is_retryable(), is_retryable, "{err:?}");
    }
}

#[test]
fn the_errors_of_a_token_request_print_nothing_of_the_response() {
    use anthropic::{CallError, credentials::TokenRequest};

    for (status, body) in [
        (
            400,
            r#"{"error":{"type":"secret","message":"secret"},"request_id":"secret"}"#,
        ),
        (400, "secret"),
        (200, r#""secret""#),
        (200, "secret"),
    ] {
        let mock = MockHttpClient::new();
        let client = Client::builder()
            .credentials(|| async { Ok::<_, std::io::Error>("token") })
            .http_client(mock.clone())
            .async_sleep(InstantSleep::new())
            .build()
            .expect("client");
        let printed = |client: &Client| {
            let response = http::Response::builder().status(status);
            let response = response.header("x-issued", "secret").body(body);
            mock.push_response(response.expect("response"));
            let error =
                block_on(client.post::<u8>("/sign-in").into_future()).expect_err("an error");
            let (raw_body, headers) = match &error {
                CallError::Api(error) => (error.raw_body(), error.headers()),
                CallError::Decode(error) => (error.raw_body(), error.headers()),
                error => panic!("{error:?}"),
            };
            assert_eq!(raw_body, body);
            assert_eq!(headers["x-issued"], "secret");
            let source = std::error::Error::source(&error);
            format!("{error} {error:?} {error:#?} {source:?} {headers:?}")
        };
        assert!(printed(&client).contains("secret"));
        let hidden = printed(TokenRequest::new(&client).client());
        assert!(!hidden.contains("secret"), "{hidden}");
    }
}

#[test]
fn the_error_of_a_token_request_names_a_standard_oauth_code_whoever_built_it() {
    use anthropic::{ApiError, CallError, credentials::TokenRequest};

    let client = Client::builder()
        .credentials(|| async { Ok::<_, std::io::Error>("token") })
        .http_client(MockHttpClient::new())
        .async_sleep(InstantSleep::new())
        .build()
        .expect("client");
    let request = TokenRequest::new(&client);
    let call = request.client().post::<u8>("/sign-in");
    let call = call.middleware(from_fn(|_, _| async {
        let body = r#"{"error":"invalid_grant","request_id":"secret"}"#;
        let status = http::StatusCode::BAD_REQUEST;
        let error = ApiError::new(
            http::Method::GET,
            &http::Uri::from_static("/x"),
            status,
            http::HeaderMap::new(),
            body,
        );
        Err(CallError::Api(error))
    }));
    let error = block_on(call.into_future()).expect_err("an error");
    assert_eq!(
        error.to_string(),
        "400 invalid_grant, body of a token response not shown (path: /x)"
    );
}

#[test]
fn a_source_fetches_its_token_with_the_client_that_asks() {
    use anthropic::credentials::{AccessToken, Credentials, TokenRequest};

    struct SignIn;

    impl Credentials for SignIn {
        async fn token(
            &self,
            request: TokenRequest,
        ) -> Result<AccessToken, anthropic::transport::BoxError> {
            let token: String = request.client().post("/sign-in").await?;
            Ok(token.into())
        }
    }

    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_json(200, "\"fetched\"").push_json(200, OK);
    let seen = Arc::new(AtomicUsize::new(0));
    let count = seen.clone();
    let client = Client::builder()
        .base_url("https://api.example.test/prefix")
        .default_header("x-team", "a")
        .middleware(from_fn(move |request, next| {
            count.fetch_add(1, Ordering::SeqCst);
            next.run(request)
        }))
        .credentials(SignIn)
        .http_client(mock.clone())
        .async_sleep(sleep.clone())
        .build()
        .expect("client");
    block_on(answered(call(&client))).expect("answered");
    let requests = mock.requests();
    let [sign_in, request] = &requests[..] else {
        panic!("two requests: {requests:?}");
    };
    assert_eq!(
        sign_in.uri.to_string(),
        "https://api.example.test/prefix/sign-in"
    );
    assert_eq!(
        (sign_in.header("x-team"), sign_in.header(CREDENTIAL_HEADER)),
        (Some("a"), None)
    );
    assert_eq!(request.header(CREDENTIAL_HEADER), Some(as_token("fetched")));
    assert_eq!(seen.load(Ordering::SeqCst), 1, "the request alone");

    // The request for a token follows no redirect.
    mock.push_response(redirect(307, "/elsewhere"));
    let copy = client
        .to_builder()
        .credentials(SignIn)
        .http_client(mock.clone())
        .async_sleep(sleep.clone())
        .build()
        .expect("client");
    let err = block_on(answered(call(&copy))).expect_err("no token");
    assert!(is_refused(&err, "Credentials"), "{err:?}");
    assert_eq!(mock.requests().len(), 3);

    // A source can be tested by itself, with any client.
    mock.push_json(200, "\"by itself\"");
    let client = builder_with_key("k")
        .http_client(mock.clone())
        .async_sleep(sleep.clone())
        .build()
        .expect("client");
    let token = block_on(SignIn.token(TokenRequest::new(&client))).expect("a token");
    assert_eq!(token.value(), "by itself");
    assert_eq!(mock.last_request().header(CREDENTIAL_HEADER), None);
}

#[test]
fn the_error_describes_the_token_request() {
    use anthropic::{
        credentials::{AccessToken, Credentials, TokenRequest},
        transport::{BoxError, TransportError},
    };

    struct SignIn;

    impl Credentials for SignIn {
        async fn token(&self, request: TokenRequest) -> Result<AccessToken, BoxError> {
            let token: String = request.client().post("/sign-in").await?;
            Ok(token.into())
        }
    }

    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let client = Client::builder()
        .max_retries(0)
        .credentials(SignIn)
        .http_client(mock.clone())
        .async_sleep(sleep.clone())
        .build()
        .expect("client");
    let refusal = http::Response::builder()
        .status(403)
        .header(REQUEST_ID_HEADER, "req_1");
    mock.push_response(refusal.body(ERROR_BODY).expect("a valid response"));
    let err = block_on(answered(call(&client))).expect_err("refused");
    assert!(is_refused(&err, "Credentials"), "{err:?}");
    assert_eq!(err.request_id(), Some("req_1"));
    assert!(!err.is_timeout());

    mock.push_error(TransportError::timeout("too slow"));
    let err = block_on(answered(call(&client))).expect_err("timed out");
    assert!(is_refused(&err, "Credentials"), "{err:?}");
    assert!(err.is_timeout() && err.request_id().is_none(), "{err:?}");
}

#[test]
fn access_token_is_credentials() {
    use anthropic::credentials::AccessToken;

    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_json(200, OK);
    let client = Client::builder()
        .credentials(AccessToken::new("fixed"))
        .http_client(mock.clone())
        .async_sleep(sleep.clone())
        .build()
        .expect("client");
    block_on(answered(call(&client))).expect("answered");
    assert_eq!(
        mock.last_request().header(CREDENTIAL_HEADER),
        Some(as_token("fixed"))
    );
}

#[test]
fn a_key_from_a_function_is_asked_for_by_every_request() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let asked = Arc::new(AtomicUsize::new(0));
    let builder = Client::builder().api_key_provider(move || async move {
        let number = asked.fetch_add(1, Ordering::SeqCst) + 1;
        Ok::<_, std::io::Error>(format!("key-{number}"))
    });
    let client = builder
        .clone()
        .http_client(mock.clone())
        .async_sleep(sleep.clone())
        .build()
        .expect("client");
    for key in [as_token("key-1"), as_token("key-2")] {
        mock.push_json(200, OK);
        block_on(client.get::<serde_json::Value>("/v1/x").into_future()).expect("answered");
        assert_eq!(mock.last_request().header(CREDENTIAL_HEADER), Some(key));
    }
    let refused = builder
        .api_key("k")
        .http_client(mock.clone())
        .async_sleep(sleep.clone())
        .build()
        .expect_err("two credentials");
    assert!(
        refused
            .to_string()
            .contains("ClientBuilder::api_key_provider"),
        "{refused}"
    );
}

#[test]
fn a_key_from_a_function_is_sent_beside_the_key_header_of_a_gateway() {
    let mock = MockHttpClient::new();
    let others = ["api-key", "x-api-key"];
    for other in others.into_iter().filter(|name| *name != CREDENTIAL_HEADER) {
        let client = Client::builder()
            .api_key_provider(async || Ok::<_, std::io::Error>("key"))
            .default_header(other, "gateway")
            .http_client(mock.clone())
            .async_sleep(InstantSleep::new())
            .build()
            .expect("client");
        mock.push_json(200, OK);
        block_on(answered(call(&client))).expect("answered");
        let request = mock.last_request();
        assert_eq!(request.header(CREDENTIAL_HEADER), Some(as_token("key")));
        assert_eq!(request.header(other), Some("gateway"));
    }
}

#[test]
fn a_key_is_asked_for_by_a_retry_and_not_after_a_refusal() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let asked = Arc::new(AtomicUsize::new(0));
    let keys = [Ok("old"), Ok("new"), Ok(""), Err("no vault")];
    let client = Client::builder()
        .api_key_provider(move || async move { keys[asked.fetch_add(1, Ordering::SeqCst)] })
        .max_retries(1)
        .http_client(mock.clone())
        .async_sleep(sleep.clone())
        .build()
        .expect("client");
    mock.push_json(429, ERROR_BODY).push_json(401, ERROR_BODY);
    let err = block_on(answered(call(&client))).expect_err("refused");
    assert_eq!(status_of(&err), Some(401));
    assert_eq!(
        mock.last_request().header(CREDENTIAL_HEADER),
        Some(as_token("new"))
    );
    for why in ["empty", "no vault"] {
        let err = block_on(answered(call(&client))).expect_err(why);
        assert!(is_refused(&err, "Credentials"), "{err:?}");
        assert!(err.to_string().contains(why), "{err}");
    }
    assert_eq!(mock.requests().len(), 2);
}

#[test]
fn a_token_file_is_read_for_every_request() {
    use anthropic::credentials::TokenFile;

    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_json(200, OK).push_json(200, OK);
    let dir = tempfile::tempdir().expect("a directory");
    let path = dir.path().join("token-file");
    let client = Client::builder()
        .credentials(TokenFile::new(&path))
        .http_client(mock.clone())
        .async_sleep(sleep.clone())
        .build()
        .expect("client");
    for token in ["first", "second"] {
        std::fs::write(&path, format!(" {token}\n")).expect("a token file");
        block_on(answered(call(&client))).expect("answered");
        assert_eq!(
            mock.last_request().header(CREDENTIAL_HEADER),
            Some(as_token(token))
        );
    }
    std::fs::write(&path, " \n").expect("a token file");
    let err = block_on(answered(call(&client))).expect_err("an empty file");
    assert!(err.to_string().contains("is empty"), "{err}");
    std::fs::remove_file(&path).expect("removed");
    let err = block_on(answered(call(&client))).expect_err("no file");
    assert!(is_refused(&err, "Credentials"), "{err:?}");
    let kind = err.downcast_ref().map(std::io::Error::kind);
    assert_eq!(kind, Some(std::io::ErrorKind::NotFound), "{err:?}");
    assert!(
        err.to_string().contains(&path.display().to_string()),
        "{err}"
    );
    // Nor one that is a directory or not text.
    std::fs::create_dir(&path).expect("a directory");
    let in_the_way = block_on(answered(call(&client))).expect_err("a directory");
    std::fs::remove_dir(&path).expect("removed");
    std::fs::write(&path, [0xff, 0xfe]).expect("a token file");
    let not_text = block_on(answered(call(&client))).expect_err("not text");
    for err in [in_the_way, not_text] {
        assert!(is_refused(&err, "Credentials"), "{err:?}");
        assert!(
            err.to_string().contains(&path.display().to_string()),
            "{err}"
        );
    }
    assert_eq!(mock.requests().len(), 2);
}

#[test]
fn a_type_and_an_async_closure_give_tokens_too() {
    struct Constant;

    impl anthropic::credentials::Credentials for Constant {
        async fn token(
            &self,
            _request: anthropic::credentials::TokenRequest,
        ) -> Result<anthropic::credentials::AccessToken, anthropic::transport::BoxError> {
            Ok("constant".into())
        }
    }

    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    for (builder, value) in [
        (
            Client::builder().credentials(Constant),
            as_token("constant"),
        ),
        (
            Client::builder().credentials(async || Ok::<_, std::io::Error>("closure")),
            as_token("closure"),
        ),
    ] {
        mock.push_json(200, OK);
        let client = builder
            .http_client(mock.clone())
            .async_sleep(sleep.clone())
            .build()
            .expect("client");
        block_on(answered(call(&client))).expect("answered");
        assert_eq!(mock.last_request().header(CREDENTIAL_HEADER), Some(value));
    }
}
