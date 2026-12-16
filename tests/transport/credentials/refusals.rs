// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::*;

#[test]
fn a_refused_token_is_replaced_and_the_request_sent_once_more() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    // Not one of the retries, so a client without any does it too.
    for max_retries in [2, 0] {
        mock.push_json(401, ERROR_BODY).push_json(200, OK);
        let (client, asked) = client_with_tokens(&mock, &sleep, max_retries);
        let before = mock.requests().len();
        block_on(answered(call(&client))).expect("the second token is good");
        let requests = mock.requests();
        assert_eq!(
            (requests.len() - before, asked.load(Ordering::SeqCst)),
            (2, 2)
        );
        assert_eq!(
            requests[before].header(CREDENTIAL_HEADER),
            Some(as_token("token-1"))
        );
        assert_eq!(
            requests[before + 1].header(CREDENTIAL_HEADER),
            Some(as_token("token-2"))
        );
        assert_eq!(
            mock.last_request().header("x-stainless-retry-count"),
            Some("0")
        );
        assert!(sleep.sleeps().is_empty(), "at once");
    }

    // A second refusal is the answer. The next request tries that token again.
    mock.push_json(401, ERROR_BODY)
        .push_json(401, ERROR_BODY)
        .push_json(200, OK);
    let (client, asked) = client_with_tokens(&mock, &sleep, 2);
    let err = block_on(answered(call(&client))).expect_err("refused twice");
    assert_eq!(status_of(&err), Some(401));
    block_on(answered(call(&client))).expect("answered");
    assert_eq!(
        mock.last_request().header(CREDENTIAL_HEADER),
        Some(as_token("token-2"))
    );
    assert_eq!(
        (mock.requests().len(), asked.load(Ordering::SeqCst)),
        (7, 2)
    );
}

#[test]
fn each_call_that_is_refused_asks_for_another_token() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let (client, asked) = client_with_tokens(&mock, &sleep, 0);
    for token in ["token-2", "token-3"] {
        mock.push_json(401, ERROR_BODY).push_json(200, OK);
        block_on(answered(call(&client))).expect("answered");
        assert_eq!(
            mock.last_request().header(CREDENTIAL_HEADER),
            Some(as_token(token))
        );
    }
    assert_eq!(asked.load(Ordering::SeqCst), 3);
}

#[test]
fn a_token_that_is_given_again_is_tried_once_more() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let asked = Arc::new(AtomicUsize::new(0));
    let count = asked.clone();
    let client = Client::builder()
        .credentials(move || {
            count.fetch_add(1, Ordering::SeqCst);
            async { Ok::<_, std::io::Error>("the only one") }
        })
        .http_client(mock.clone())
        .async_sleep(sleep.clone())
        .build()
        .expect("client");
    mock.push_json(401, ERROR_BODY).push_json(401, ERROR_BODY);
    let err = block_on(answered(call(&client))).expect_err("refused");
    assert_eq!(status_of(&err), Some(401));
    assert_eq!(
        (mock.requests().len(), asked.load(Ordering::SeqCst)),
        (2, 2)
    );
}

#[test]
fn a_source_that_fails_after_a_refusal_gives_the_error() {
    use anthropic::error::RequestError;

    for retryable in [false, true] {
        let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
        let asked = Arc::new(AtomicUsize::new(0));
        let client = Client::builder()
            .credentials(move || async move {
                match asked.fetch_add(1, Ordering::SeqCst) {
                    1 if retryable => Err(anthropic::CallError::retryable("down")),
                    1 => Err(anthropic::CallError::other("down")),
                    _ => Ok("token"),
                }
            })
            .http_client(mock.clone())
            .async_sleep(sleep.clone())
            .build()
            .expect("client");
        mock.push_json(401, ERROR_BODY).push_json(200, OK);
        let err = block_on(answered(call(&client))).expect_err("no token");
        assert!(
            matches!(
                &err,
                anthropic::CallError::Request(RequestError::Credentials(_))
            ),
            "{err:?}"
        );
        assert!(err.to_string().ends_with("down"), "{err}");
        assert_eq!((err.is_retryable(), mock.requests().len()), (retryable, 1));
        block_on(answered(call(&client))).expect("the source is back");
    }
}

#[test]
fn a_source_that_hangs_after_a_refusal_is_a_timeout() {
    let limit = Duration::from_secs(2);
    for total in [false, true] {
        let mock = MockHttpClient::new();
        mock.push_json(401, ERROR_BODY);
        let asked = Arc::new(AtomicUsize::new(0));
        let only_the_limit_passes = anthropic::transport::sleep_fn(move |wait| async move {
            if wait != limit {
                std::future::pending::<()>().await;
            }
        });
        let client = Client::builder()
            .credentials(move || async move {
                if asked.fetch_add(1, Ordering::SeqCst) > 0 {
                    std::future::pending::<()>().await;
                }
                Ok::<_, std::io::Error>("token")
            })
            .http_client(mock)
            .async_sleep(only_the_limit_passes)
            .build()
            .expect("client");
        let call = if total {
            call(&client).total_timeout(limit)
        } else {
            call(&client).timeout(limit)
        };
        let err = block_on(answered(call)).expect_err("no token");
        assert!(err.is_timeout(), "{err:?}");
    }
}

#[test]
fn a_streamed_body_is_not_sent_again_with_another_token() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_json(401, ERROR_BODY).push_json(200, OK);
    let (client, _) = client_with_tokens(&mock, &sleep, 2);
    let chunks = futures_util::stream::iter([Ok::<_, std::io::Error>("once")]);
    let streamed = client
        .post::<serde_json::Value>("/v1/x")
        .body("text/plain", Body::from_stream(chunks));
    let err = block_on(streamed).expect_err("refused");
    assert_eq!((status_of(&err), mock.requests().len()), (Some(401), 1));

    block_on(answered(call(&client))).expect("answered");
    assert_eq!(
        mock.last_request().header(CREDENTIAL_HEADER),
        Some(as_token("token-2"))
    );
}

#[test]
fn a_retry_uses_the_current_token() {
    use anthropic::credentials::AccessToken;

    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_json(429, ERROR_BODY).push_json(200, OK);
    let asked = Arc::new(AtomicUsize::new(0));
    let client = Client::builder()
        .credentials(move || async move {
            let number = asked.fetch_add(1, Ordering::SeqCst) + 1;
            let token = AccessToken::new(format!("token-{number}"));
            Ok::<_, std::io::Error>(token.expires_in(Duration::ZERO))
        })
        .max_retries(1)
        .http_client(mock.clone())
        .async_sleep(sleep.clone())
        .build()
        .expect("client");
    block_on(answered(call(&client))).expect("answered");
    let requests = mock.requests();
    let tokens = requests
        .iter()
        .map(|request| request.header(CREDENTIAL_HEADER));
    // The first token was for the requests that shared it.
    assert!(tokens.eq([Some(as_token("token-2")), Some(as_token("token-3"))]));
}

#[test]
fn a_401_after_a_redirect_keeps_the_token() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_response(redirect(307, "https://elsewhere.test/x"))
        .push_json(401, ERROR_BODY)
        .push_json(200, OK);
    let (client, asked) = client_with_tokens(&mock, &sleep, 2);
    block_on(answered(call(&client))).expect_err("refused elsewhere");
    block_on(answered(call(&client))).expect("answered");
    assert_eq!(
        mock.last_request().header(CREDENTIAL_HEADER),
        Some(as_token("token-1"))
    );
    assert_eq!(
        (mock.requests().len(), asked.load(Ordering::SeqCst)),
        (3, 1)
    );
}

#[test]
fn a_401_from_middleware_keeps_the_token() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let (client, asked) = client_with_tokens(&mock, &sleep, 2);
    let refuses = from_fn(|_request, _next| async {
        let mut response = http::Response::new(Body::from(ERROR_BODY));
        *response.status_mut() = http::StatusCode::UNAUTHORIZED;
        Ok(response)
    });
    let err = block_on(call(&client).middleware(refuses)).expect_err("refused");
    assert_eq!(
        (status_of(&err), asked.load(Ordering::SeqCst)),
        (Some(401), 1)
    );
}

#[test]
fn a_401_that_middleware_rebuilds_replaces_the_token_if_it_was_sent() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let (client, asked) = client_with_tokens(&mock, &sleep, 0);
    let rebuilds = from_fn(|request, next| async move {
        let (head, body) = next.run(request).await?.into_parts();
        let mut response = http::Response::new(body);
        *response.status_mut() = head.status;
        Ok(response)
    });
    mock.push_response(redirect(307, "https://elsewhere.test/x"))
        .push_json(401, ERROR_BODY);
    block_on(answered(call(&client).middleware(rebuilds))).expect_err("refused elsewhere");
    assert_eq!(asked.load(Ordering::SeqCst), 1);

    mock.push_json(401, ERROR_BODY).push_json(200, OK);
    block_on(answered(call(&client).middleware(rebuilds))).expect("the second token is good");
    assert_eq!(asked.load(Ordering::SeqCst), 2);
}

#[test]
fn a_token_that_middleware_moves_to_another_header_is_replaced() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let (client, asked) = client_with_tokens(&mock, &sleep, 0);
    let moves = from_fn(|mut request, next| async move {
        let headers = request.headers_mut();
        let token = headers.remove(CREDENTIAL_HEADER).expect("a token");
        headers.insert("x-forwarded-authorization", token);
        next.run(request).await
    });
    mock.push_response(redirect(307, "https://elsewhere.test/x"))
        .push_json(401, ERROR_BODY);
    block_on(answered(call(&client).middleware(moves))).expect_err("refused elsewhere");
    assert_eq!(asked.load(Ordering::SeqCst), 1);

    mock.push_json(401, ERROR_BODY).push_json(200, OK);
    block_on(answered(call(&client).middleware(moves))).expect("the second token is good");
    assert_eq!(
        mock.last_request().header("x-forwarded-authorization"),
        Some(as_token("token-2"))
    );
    assert_eq!(asked.load(Ordering::SeqCst), 2);

    let rebuilds = from_fn(|request, next| async move {
        let (head, body) = next.run(request).await?.into_parts();
        let mut response = http::Response::new(body);
        *response.status_mut() = head.status;
        Ok(response)
    });
    mock.push_json(401, ERROR_BODY).push_json(200, OK);
    let both = call(&client).middleware(rebuilds).middleware(moves);
    block_on(answered(both)).expect("the third token is good");
    assert_eq!(asked.load(Ordering::SeqCst), 3);
}

#[test]
fn a_token_that_middleware_removes_is_replaced_too() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let (client, asked) = client_with_tokens(&mock, &sleep, 0);
    let removes = from_fn(|mut request, next| async move {
        request.headers_mut().remove(CREDENTIAL_HEADER);
        next.run(request).await
    });
    mock.push_json(401, ERROR_BODY).push_json(401, ERROR_BODY);
    block_on(answered(call(&client).middleware(removes))).expect_err("refused twice");
    assert_eq!(
        (mock.requests().len(), asked.load(Ordering::SeqCst)),
        (2, 2)
    );
}

#[test]
fn a_401_whose_body_stalls_does_not_hold_up_the_next_token() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let refusal = http::Response::builder().status(401);
    mock.push_response(refusal.body(then_silence("{")).expect("a response"))
        .push_json(200, OK);
    let (client, _) = client_with_tokens(&mock, &sleep, 0);
    block_on(answered(call(&client))).expect("the second token is good");
    assert!(sleep.sleeps().is_empty(), "at once");
}

#[test]
fn a_total_timeout_after_the_token_is_replaced_is_not_the_401() {
    let total = Duration::from_secs(2);
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_json(401, ERROR_BODY).push_json(200, OK);
    let (client, _) = client_with_tokens(&mock, &sleep, 0);
    let only_total_passes = anthropic::transport::sleep_fn(move |wait| async move {
        if wait != total {
            std::future::pending::<()>().await;
        }
    });
    let sent = Arc::new(AtomicUsize::new(0));
    let second_hangs = anthropic::middleware::from_fn(move |request, next| {
        let first = sent.fetch_add(1, Ordering::SeqCst) == 0;
        async move {
            if !first {
                std::future::pending::<()>().await;
            }
            next.run(request).await
        }
    });
    let client = client
        .to_builder()
        .async_sleep(only_total_passes)
        .middleware(second_hangs);
    let client = client.build().expect("client");
    let err = block_on(answered(call(&client).total_timeout(total))).expect_err("out of time");
    assert!(err.is_timeout(), "{err:?}");
}
