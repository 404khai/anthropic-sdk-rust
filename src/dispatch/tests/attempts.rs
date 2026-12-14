// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use crate::{
    Client, ClientBuilder,
    dispatch::{Qualifiers, RequestParts},
    transport::Body,
};

fn builder() -> ClientBuilder {
    Client::builder()
        .api_key("unit-test-key")
        .base_url("https://api.test")
        .max_retries(2)
}

#[tokio::test]
async fn qualifiers_reach_middleware_on_each_attempt_and_are_not_sent() {
    use crate::transport::mock::{InstantSleep, MockHttpClient};

    let mock = MockHttpClient::new();
    mock.push_json(500, "{}")
        .push_json(200, "{}")
        .push_json(200, "{}");
    let client = builder()
        .middleware(crate::middleware::from_fn(|mut request, next| async move {
            let variant = Qualifiers::get(request.extensions(), "variant").unwrap_or("none");
            request
                .headers_mut()
                .insert("x-seen", http::HeaderValue::from_static(variant));
            next.run(request).await
        }))
        .max_retries(1)
        .http_client(mock.clone())
        .async_sleep(InstantSleep::new())
        .build()
        .expect("a client");
    let parts = || RequestParts::new(http::Method::GET, "/x");
    let qualified = RequestParts {
        qualifiers: Qualifiers(&[("other", "a"), ("variant", "b")]),
        ..parts()
    };
    crate::Call::new_unit(&client, qualified)
        .await
        .expect("the second attempt");
    crate::Call::new_unit(&client, parts()).await.expect("ok");
    let requests = mock.requests();
    let seen: Vec<_> = requests
        .iter()
        .map(|request| (request.header("x-seen"), request.uri.query()))
        .collect();
    assert_eq!(
        seen,
        [(Some("b"), None), (Some("b"), None), (Some("none"), None)]
    );
}

#[test]
fn a_total_timeout_limits_an_attempt_only_up_to_the_default_timeout() {
    use crate::{RequestOptions, dispatch::exchange::chosen_timeout};

    let (default, long) = (Client::DEFAULT_TIMEOUT, Client::DEFAULT_TIMEOUT * 2);
    let total = |limit| RequestOptions::new().total_timeout(limit);
    assert_eq!(chosen_timeout(&RequestOptions::new()), None);
    assert_eq!(chosen_timeout(&total(Some(default))), Some(default));
    assert_eq!(chosen_timeout(&total(Some(long))), None);
    assert_eq!(chosen_timeout(&total(None)), None);
    assert_eq!(chosen_timeout(&total(None).timeout(long)), Some(long));
}

#[tokio::test]
async fn a_redirect_shows_that_the_api_has_seen_the_request() {
    use crate::transport::{
        TransportError, TransportErrorKind,
        mock::{InstantSleep, MockHttpClient},
    };

    type Second = fn(&MockHttpClient);

    // What the request meets after the redirect.
    let seconds: [(&str, Second); 3] = [
        ("no connection", |mock| {
            mock.push_error(TransportError::new(TransportErrorKind::Connect, "scripted"));
        }),
        ("no connection in time", |mock| {
            mock.push_error(TransportError::new(
                TransportErrorKind::ConnectTimeout,
                "scripted",
            ));
        }),
        ("429", |mock| {
            mock.push_response(
                http::Response::builder()
                    .status(429)
                    .body("{}")
                    .expect("a response"),
            );
        }),
    ];
    for (name, second) in seconds {
        for (status, non_idempotent, middleware) in [
            (303, true, false),
            (303, false, false),
            (307, true, false),
            (307, false, false),
            (307, true, true),
            (307, false, true),
        ] {
            let mock = MockHttpClient::new();
            mock.push_response(
                http::Response::builder()
                    .status(status)
                    .header("location", "/y")
                    .body("")
                    .expect("a response"),
            );
            second(&mock);
            mock.push_json(200, "null");
            let mut builder = builder().max_retries(1);
            if middleware {
                builder =
                    builder.middleware(crate::middleware::from_fn(|request, next| async move {
                        next.run(request).await
                    }));
            }
            let client = builder
                .http_client(mock.clone())
                .async_sleep(InstantSleep::new())
                .build()
                .expect("a client");
            let parts = RequestParts {
                non_idempotent,
                ..RequestParts::new(http::Method::POST, "/x")
            };
            let result = crate::Call::new_unit(&client, parts).await;
            let sent = if non_idempotent { 2 } else { 3 };
            assert_eq!(
                mock.requests().len(),
                sent,
                "{status}, {name}: {non_idempotent}"
            );
            match result {
                Ok(()) => assert!(!non_idempotent, "{status}, {name}"),
                Err(error) => {
                    assert!(
                        non_idempotent && !error.is_retryable(),
                        "{status}, {name}: {error:?}"
                    );
                }
            }
        }
    }
}

#[tokio::test]
async fn a_success_inside_middleware_shows_that_the_api_has_applied_the_request() {
    use crate::{
        middleware::{from_fn, try_clone},
        transport::{
            TransportError,
            mock::{InstantSleep, MockHttpClient},
        },
    };

    for (first, non_idempotent, sent) in [(200, true, 2), (200, false, 4), (425, true, 4)] {
        let mock = MockHttpClient::new();
        mock.push_json(first, "null")
            .push_error(TransportError::connect("refused"))
            .push_json(first, "null")
            .push_json(200, "null");
        let client = builder()
            .middleware(from_fn(|request, next| async move {
                let again = try_clone(&request).expect("a copy");
                next.run(request).await?;
                next.run(again).await
            }))
            .http_client(mock.clone())
            .async_sleep(InstantSleep::new())
            .build()
            .expect("a client");
        let parts = RequestParts {
            non_idempotent,
            ..RequestParts::new(http::Method::POST, "/x")
        };
        let result = crate::Call::new_unit(&client, parts).await;
        assert_eq!(mock.requests().len(), sent, "{first}: {non_idempotent}");
        assert_eq!(result.is_ok(), sent == 4, "{result:?}");
    }
}

#[tokio::test]
async fn a_429_that_middleware_makes_of_a_success_does_not_repeat_a_create() {
    use crate::{
        middleware::from_fn,
        transport::mock::{InstantSleep, MockHttpClient},
    };

    for (answer, is_new, sent) in [(200, true, 1), (200, false, 1), (429, true, 3)] {
        let mock = MockHttpClient::new();
        for _ in 0..sent {
            mock.push_json(answer, "null");
        }
        let client = builder()
            .middleware(from_fn(move |request, next| async move {
                let mut response = next.run(request).await?;
                if is_new {
                    response = http::Response::new(Body::empty());
                }
                *response.status_mut() = http::StatusCode::TOO_MANY_REQUESTS;
                Ok(response)
            }))
            .http_client(mock.clone())
            .async_sleep(InstantSleep::new())
            .build()
            .expect("a client");
        let parts = RequestParts {
            non_idempotent: true,
            ..RequestParts::new(http::Method::POST, "/x")
        };
        let result = crate::Call::new_unit(&client, parts).await;
        result.expect_err("too many requests");
        assert_eq!(mock.requests().len(), sent, "{answer}: {is_new}");
    }
}

#[cfg(feature = "rt-tokio")]
#[tokio::test]
async fn a_file_that_could_not_be_read_earlier_is_not_why_a_connection_failed() {
    use crate::transport::{AttemptOptions, TransportError, client_fn, mock::InstantSleep};

    let file = std::sync::Arc::new(tempfile::tempfile().expect("a file"));
    file.set_len(1 << 20).expect("room");
    let upload = crate::Upload::from_file(file.try_clone().expect("a handle"), "f").await;
    let mut form = crate::multipart::Form::new();
    form.file("file", upload.expect("an upload"));
    let http = client_fn(
        move |request: http::Request<Body>, options: AttemptOptions| async move {
            let status = match options.retries_taken {
                0 => {
                    file.set_len(0).expect("cut");
                    assert!(request.into_body().bytes().await.is_err());
                    file.set_len(1 << 20).expect("restored");
                    503
                }
                1 => return Err(TransportError::connect("refused")),
                _ => 200,
            };
            Ok(http::Response::builder()
                .status(status)
                .body("null")
                .expect("a response"))
        },
    );
    let client = builder()
        .timeout(None)
        .http_client(http)
        .async_sleep(InstantSleep::new())
        .build();
    let parts = RequestParts {
        body: Some(crate::dispatch::RequestBody::Multipart(form)),
        ..RequestParts::new(http::Method::POST, "/x")
    };
    let call = crate::Call::new_unit(&client.expect("a client"), parts);
    call.await.expect("the third attempt");
}

#[tokio::test]
async fn after_a_redirect_a_create_is_not_sent_again_with_another_token() {
    use crate::{
        credentials::AccessToken,
        transport::mock::{InstantSleep, MockHttpClient},
    };
    use std::sync::atomic::{AtomicUsize, Ordering};

    for (non_idempotent, sent) in [(true, 2), (false, 3)] {
        let mock = MockHttpClient::new();
        mock.push_response(
            http::Response::builder()
                .status(307)
                .header("location", "/y")
                .body("")
                .expect("a response"),
        );
        mock.push_json(401, "{}").push_json(200, "null");
        let asked = std::sync::Arc::new(AtomicUsize::new(0));
        let client = Client::builder()
            .credentials(move || {
                let n = asked.fetch_add(1, Ordering::SeqCst);
                std::future::ready(Ok::<_, std::io::Error>(AccessToken::new(format!(
                    "token-{n}"
                ))))
            })
            .http_client(mock.clone())
            .async_sleep(InstantSleep::new())
            .build()
            .expect("a client");
        let parts = RequestParts {
            non_idempotent,
            ..RequestParts::new(http::Method::POST, "/x")
        };
        let result = crate::Call::new_unit(&client, parts).await;
        assert_eq!(mock.requests().len(), sent, "{non_idempotent}");
        assert_eq!(result.is_ok(), !non_idempotent, "{result:?}");
    }
}

#[tokio::test]
async fn a_create_that_succeeded_inside_middleware_is_not_sent_again_after_a_401() {
    use crate::{
        middleware::{from_fn, try_clone},
        transport::mock::{InstantSleep, MockHttpClient},
    };

    for (non_idempotent, sent) in [(true, 2), (false, 4)] {
        let mock = MockHttpClient::new();
        mock.push_json(200, "null")
            .push_json(401, "{}")
            .push_json(200, "null")
            .push_json(200, "null");
        let client = Client::builder()
            .credentials(|| async { Ok::<_, std::io::Error>("token") })
            .middleware(from_fn(|request, next| async move {
                let again = try_clone(&request).expect("a copy");
                next.run(request).await?;
                next.run(again).await
            }))
            .http_client(mock.clone())
            .async_sleep(InstantSleep::new())
            .build()
            .expect("a client");
        let parts = RequestParts {
            non_idempotent,
            ..RequestParts::new(http::Method::POST, "/x")
        };
        let result = crate::Call::new_unit(&client, parts).await;
        assert_eq!(mock.requests().len(), sent, "{non_idempotent}");
        assert_eq!(result.is_ok(), !non_idempotent, "{result:?}");
    }
}

#[tokio::test(start_paused = true)]
async fn the_time_middleware_takes_is_not_the_body_s_also_after_a_wait_for_a_token() {
    use crate::transport::mock::MockHttpClient;
    use std::time::Duration;
    use tokio::time::sleep;

    let second = Duration::from_secs(1);
    let mock = MockHttpClient::new();
    let late = futures_util::stream::once(async move {
        sleep(second).await;
        Ok::<_, std::io::Error>("null")
    });
    mock.push_response(http::Response::new(Body::from_stream(late)));
    let client = Client::builder()
        .timeout(10 * second)
        .max_retries(0)
        .credentials(move || async move {
            sleep(second).await;
            Ok::<_, std::io::Error>("token")
        })
        .middleware(crate::middleware::from_fn(
            move |request, next| async move {
                sleep(20 * second).await;
                next.run(request).await
            },
        ))
        .http_client(mock)
        .async_sleep(crate::transport::sleep_fn(sleep))
        .build()
        .expect("a client");
    client.get::<()>("/x").await.expect("in time");
}

#[tokio::test]
async fn what_could_be_applied_twice_is_sent_again_only_if_it_was_not_applied() {
    use crate::transport::{
        TransportError, TransportErrorKind,
        mock::{InstantSleep, MockHttpClient},
    };

    type First = Box<dyn Fn(&MockHttpClient)>;

    let answer = |status: u16, should_retry: &'static str| {
        move |mock: &MockHttpClient| {
            mock.push_response(
                http::Response::builder()
                    .status(status)
                    .header("x-should-retry", should_retry)
                    .body("{}")
                    .expect("a response"),
            );
        }
    };
    let failure = |kind: TransportErrorKind| {
        move |mock: &MockHttpClient| {
            mock.push_error(TransportError::new(kind, "scripted"));
        }
    };
    // Each case: its name, what the first request meets, and how many
    // are sent when the request could be applied twice and when not.
    let cases: [(&str, First, usize, usize); 11] = [
        ("429", Box::new(answer(429, "")), 2, 2),
        (
            "429, x-should-retry: false",
            Box::new(answer(429, "false")),
            1,
            1,
        ),
        ("408", Box::new(answer(408, "")), 1, 2),
        ("500", Box::new(answer(500, "")), 1, 2),
        (
            "503, x-should-retry: true",
            Box::new(answer(503, "true")),
            1,
            2,
        ),
        (
            "no connection",
            Box::new(failure(TransportErrorKind::Connect)),
            2,
            2,
        ),
        (
            "no connection in time",
            Box::new(failure(TransportErrorKind::ConnectTimeout)),
            2,
            2,
        ),
        (
            "a connection that broke",
            Box::new(failure(TransportErrorKind::Io)),
            1,
            2,
        ),
        (
            "a transport's timeout",
            Box::new(failure(TransportErrorKind::Timeout)),
            1,
            2,
        ),
        (
            "no answer in time",
            Box::new(|mock| _ = mock.push_stall()),
            1,
            2,
        ),
        (
            "a response cut short",
            Box::new(|mock| {
                let cut = Body::from_stream(futures_util::stream::iter([
                    Ok("{"),
                    Err(std::io::Error::from(std::io::ErrorKind::UnexpectedEof)),
                ]));
                mock.push_response(http::Response::new(cut));
            }),
            1,
            2,
        ),
    ];
    for (name, first, once, plain) in &cases {
        for (non_idempotent, requests) in [(true, once), (false, plain)] {
            let mock = MockHttpClient::new();
            first(&mock);
            mock.push_json(200, "null");
            let client = |max_retries| {
                builder()
                    .max_retries(max_retries)
                    .http_client(mock.clone())
                    .async_sleep(InstantSleep::new())
                    .build()
                    .expect("a client")
            };
            let parts = || RequestParts {
                non_idempotent,
                ..RequestParts::new(http::Method::POST, "/x")
            };
            let result = crate::Call::new_unit(&client(1), parts()).await;
            assert_eq!(mock.requests().len(), *requests, "{name}: {non_idempotent}");
            assert_eq!(result.is_ok(), *requests == 2, "{name}: {result:?}");
            // Without the client's retries, the error says as much.
            if mock.remaining() > 0 {
                drop(crate::Call::new_unit(&client(0), parts()).await);
            }
            first(&mock);
            let error = crate::Call::new_unit(&client(0), parts())
                .await
                .expect_err(name);
            assert_eq!(error.is_retryable(), *requests == 2, "{name}: {error:?}");
        }
    }
}
