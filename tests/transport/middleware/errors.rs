// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use anthropic::transport::BoxError;

use super::*;

#[test]
fn a_failure_comes_through_middleware_as_the_error_it_is() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_error(TransportError::connect("no route"))
        .push_error(TransportError::connect("no route"));
    let seen = Arc::new(AtomicUsize::new(0));
    let count = seen.clone();
    let client = layered(
        &mock,
        &sleep,
        from_fn(move |request, next| {
            let count = count.clone();
            async move {
                let answer = next.run(request).await;
                if answer.as_ref().is_err_and(CallError::is_connect) {
                    count.fetch_add(1, Ordering::SeqCst);
                }
                answer
            }
        }),
    );
    let err = block_on(answered(call(&client))).expect_err("unreachable");
    assert!(err.is_connect(), "{err:?}");
    assert_eq!(err.to_string(), "connection to api.test failed: no route");
    assert_eq!(
        (seen.load(Ordering::SeqCst), mock.requests().len()),
        (2, 2),
        "one retry"
    );
}

#[derive(Debug)]
struct Own(Option<CallError>);

impl std::fmt::Display for Own {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("not today")
    }
}

impl std::error::Error for Own {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.0.as_ref().map(|cause| cause as _)
    }
}

#[test]
fn a_middlewares_own_error_reaches_the_caller_and_is_retried_if_it_says_so() {
    type Make = fn(CallError) -> CallError;
    let cases: [(&str, Make, usize); 5] = [
        ("replaced", |_| CallError::other(Own(None)), 1),
        ("retryable", |_| CallError::retryable(Own(None)), 2),
        (
            "caused by the connection",
            |cause| CallError::other(Own(Some(cause))),
            2,
        ),
        (
            "caused by a retryable one",
            |_| CallError::other(Own(Some(CallError::retryable("busy")))),
            2,
        ),
        (
            "caused by another",
            |_| CallError::other(Own(Some(CallError::other("no")))),
            1,
        ),
    ];
    for (name, make, sent) in cases {
        let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
        mock.push_error(TransportError::io("reset"))
            .push_error(TransportError::io("reset"));
        let client = layered(
            &mock,
            &sleep,
            from_fn(move |request, next| async move { next.run(request).await.map_err(make) }),
        );
        let err = block_on(answered(call(&client))).expect_err(name);
        assert_eq!(err.to_string(), "not today", "{name}");
        assert!(err.downcast_ref::<Own>().is_some(), "{name}");
        assert_eq!(
            (mock.requests().len(), err.is_retryable()),
            (sent, sent > 1),
            "{name}"
        );
        let CallError::Other(other) = err else {
            panic!("{name}: {err:?}")
        };
        assert!(other.into_inner().is::<Own>(), "{name}");
    }
}

#[test]
fn a_response_is_dropped_when_middleware_fails_after_it() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let connection = Arc::new(());
    let held = connection.clone();
    let body = futures_util::stream::pending::<std::io::Result<Bytes>>().inspect(move |_| {
        let _ = &held;
    });
    mock.push_response(http::Response::new(Body::from_stream(body)));
    let client = layered(
        &mock,
        &sleep,
        from_fn(|request, next| async move {
            let _unread = next.run(request).await?;
            Err(CallError::other(Own(None)))
        }),
    );
    block_on(answered(call(&client))).expect_err("the middleware's error");
    assert_eq!(Arc::strong_count(&connection), 1);
}

#[test]
fn a_middleware_can_stand_in_for_a_connection_that_fails() {
    let (mock, sleep, log) = (MockHttpClient::new(), InstantSleep::new(), Log::default());
    let seen = log.clone();
    let client = layered(
        &mock,
        &sleep,
        from_fn(move |_request, _next| async move {
            seen.push("attempt".to_string());
            Err(TransportError::connect("unplugged").into())
        }),
    );
    let err = block_on(answered(call(&client))).expect_err("unplugged");
    assert!(err.is_connect(), "{err:?}");
    assert_eq!(err.to_string(), "connection to api.test failed: unplugged");
    assert_eq!((log.lines().len(), mock.requests().len()), (2, 0));

    assert!(CallError::other(TransportError::connect("unplugged")).is_connect());
    assert!(CallError::retryable(err).is_connect());
}

#[test]
fn the_error_of_a_call_that_a_middleware_makes_is_not_retried_again() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_json(503, ERROR_BODY).push_json(503, ERROR_BODY);
    let other = client_on(&mock, &sleep, 1);
    let client = layered(
        &mock,
        &sleep,
        from_fn(move |request, next| async move {
            call(&other).await.map_err(CallError::other)?;
            next.run(request).await
        }),
    );
    let err = block_on(answered(call(&client))).expect_err("unavailable");
    assert_eq!(status_of(&err), Some(503));
    assert!(err.is_retryable(), "{err:?}");
    assert_eq!(mock.requests().len(), 2);
}

#[test]
fn an_api_error_of_the_transport_is_retried_below_middleware() {
    let (mock, sleep, log) = (MockHttpClient::new(), InstantSleep::new(), Log::default());
    mock.push_error(TransportError::other(api_error(503)))
        .push_json(200, OK);
    let client = layered(&mock, &sleep, log.layer("only"));
    block_on(answered(call(&client))).expect("the second attempt");
    assert_eq!(mock.requests().len(), 2);
}

#[test]
fn a_middlewares_api_error_is_not_retryable_after_a_streamed_body() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let refuses = from_fn(|_request, _next| async { Err(api_error(429)) });
    let client = layered(&mock, &sleep, refuses);
    let chunks = futures_util::stream::iter([Ok::<_, std::io::Error>("once")]);
    let streamed = client
        .post::<serde_json::Value>("/v1/x")
        .body("text/plain", Body::from_stream(chunks));
    let err = block_on(streamed).expect_err("refused");
    assert!(!err.is_retryable(), "{err:?}");
}

fn api_error(status: u16) -> CallError {
    let status = http::StatusCode::from_u16(status).expect("a status");
    anthropic::ApiError::new(
        http::Method::GET,
        &http::Uri::from_static("/x"),
        status,
        http::HeaderMap::new(),
        ERROR_BODY,
    )
    .into()
}

#[test]
fn a_middlewares_api_error_is_retryable_for_an_unsafe_request_only_after_a_429() {
    for (status, is_retryable) in [(429, true), (500, false)] {
        let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
        mock.push_json(status, ERROR_BODY);
        let raises = from_fn(|request, next| async move {
            Err(api_error(next.run(request).await?.status().as_u16()))
        });
        let client = layered(&mock, &sleep, raises);
        let err = block_on(unsafe_to_repeat(&client).raw()).expect_err("an error status");
        assert_eq!(err.is_retryable(), is_retryable, "{err:?}");
        assert_eq!(mock.requests().len(), 1);
    }
}

#[test]
fn an_unsafe_request_is_not_sent_again_for_an_error_caused_by_a_late_failure() {
    type Cause = fn() -> BoxError;

    #[derive(Debug)]
    struct CausedBy(BoxError);

    impl std::fmt::Display for CausedBy {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("not today")
        }
    }

    impl std::error::Error for CausedBy {
        fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
            Some(&*self.0)
        }
    }

    fn unwrapped(error: TransportError) -> BoxError {
        match CallError::from(error) {
            CallError::Timeout(error) => error.into(),
            CallError::Connection(error) => error.into(),
            error => panic!("{error:?}"),
        }
    }

    fn in_io_error(error: TransportError) -> BoxError {
        std::io::Error::other(CallError::from(error)).into()
    }

    let cases: [(Cause, usize); 11] = [
        (|| TransportError::timeout("slow").into(), 1),
        (|| TransportError::io("reset").into(), 1),
        (|| TransportError::connect("no route").into(), 2),
        (|| TransportError::connect_timeout("slow").into(), 2),
        (|| unwrapped(TransportError::timeout("slow")), 1),
        (|| unwrapped(TransportError::io("reset")), 1),
        (|| unwrapped(TransportError::connect("no route")), 2),
        (|| unwrapped(TransportError::connect_timeout("slow")), 2),
        (|| in_io_error(TransportError::timeout("slow")), 1),
        (|| in_io_error(TransportError::connect("no route")), 2),
        (|| "busy".into(), 2),
    ];
    for (cause, attempts) in cases {
        let (mock, sleep, log) = (MockHttpClient::new(), InstantSleep::new(), Log::default());
        let seen = log.clone();
        let fails = from_fn(move |_request, _next| async move {
            seen.push("attempt".to_owned());
            Err(CallError::retryable(CausedBy(cause())))
        });
        let client = layered(&mock, &sleep, fails);
        block_on(unsafe_to_repeat(&client).raw()).expect_err("not today");
        assert_eq!(log.lines().len(), attempts, "{:?}", cause());
    }
}

#[test]
fn an_unsafe_request_is_retried_below_middleware_if_it_was_not_applied() {
    let (mock, sleep, log) = (MockHttpClient::new(), InstantSleep::new(), Log::default());
    mock.push_json(429, ERROR_BODY)
        .push_json(200, OK)
        .push_error(TransportError::connect("no route"))
        .push_json(200, OK);
    let client = layered(&mock, &sleep, log.layer("only"));
    for _ in 0..2 {
        let response = block_on(unsafe_to_repeat(&client).raw()).expect("the second attempt");
        assert_eq!(response.status(), 200);
    }
    assert_eq!(mock.requests().len(), 4);
}

#[test]
fn an_unsafe_request_is_not_sent_again_when_middleware_fails_after_its_success() {
    let failures: [fn() -> CallError; 2] = [
        || TransportError::connect("no route to the audit log").into(),
        || CallError::retryable("the audit log is restarting"),
    ];
    for failure in failures {
        let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
        mock.push_json(200, OK);
        let audits = from_fn(move |request, next| async move {
            next.run(request).await?;
            Err(failure())
        });
        let client = layered(&mock, &sleep, audits);
        let err = block_on(unsafe_to_repeat(&client).raw()).expect_err("not audited");
        assert!(!err.is_retryable(), "{err:?}");
        assert_eq!(mock.requests().len(), 1);
    }
}

#[test]
fn an_unsafe_request_is_not_sent_again_when_middleware_fails_after_its_redirect() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let moved = http::Response::builder()
        .status(307)
        .header("location", "/moved");
    mock.push_response(moved.body("").expect("a redirect"))
        .push_error(TransportError::connect("no route"));
    let renames = from_fn(|request, next| async move {
        let response = next.run(request).await;
        response.map_err(|_| CallError::retryable("the API is out of reach"))
    });
    let client = layered(&mock, &sleep, renames);
    let err = block_on(unsafe_to_repeat(&client).raw()).expect_err("no route");
    assert!(!err.is_retryable(), "{err:?}");
    assert_eq!(mock.requests().len(), 2);
}

#[test]
fn an_unsafe_request_is_not_sent_again_when_its_redirect_leads_to_a_refusal() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let moved = http::Response::builder()
        .status(303)
        .header("location", "/created");
    mock.push_response(moved.body("").expect("a redirect"))
        .push_json(404, ERROR_BODY);
    let renames = from_fn(|request, next| async move {
        next.run(request).await?;
        Err(CallError::retryable("not there yet"))
    });
    let client = layered(&mock, &sleep, renames);
    let err = block_on(unsafe_to_repeat(&client).raw()).expect_err("not there");
    assert!(!err.is_retryable(), "{err:?}");
    assert_eq!(mock.requests().len(), 2);
}

#[test]
fn an_unsafe_request_is_not_sent_again_when_middleware_fails_the_body_of_its_success() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_json(200, OK);
    let audits = from_fn(|request, next| async move {
        let failed = Err::<Bytes, _>(CallError::retryable("the audit log is restarting"));
        let body = Body::from_stream(futures_util::stream::iter([failed]));
        Ok(next.run(request).await?.map(|_| body))
    });
    let client = layered(&mock, &sleep, audits);
    let err = block_on(unsafe_to_repeat(&client)).expect_err("not audited");
    assert!(!err.is_retryable(), "{err:?}");
    assert_eq!(mock.requests().len(), 1);
}

#[test]
fn an_unsafe_request_is_not_sent_again_when_middleware_hides_that_it_got_no_answer() {
    let failures: [fn() -> CallError; 2] = [
        || TransportError::connect("no route to the audit log").into(),
        || CallError::retryable("the API is out of reach"),
    ];
    for failure in failures {
        let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
        mock.push_error(TransportError::io("reset")).push_stall();
        let renames =
            from_fn(
                move |request, next| async move { next.run(request).await.map_err(|_| failure()) },
            );
        let client = layered(&mock, &sleep, renames);
        for sent in 1..=2 {
            let err = block_on(unsafe_to_repeat(&client).raw()).expect_err("no answer");
            assert!(!err.is_retryable(), "{err:?}");
            assert_eq!(mock.requests().len(), sent);
        }
    }
}

#[test]
fn an_unsafe_request_is_not_sent_again_when_middleware_fails_after_a_server_error() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_json(500, ERROR_BODY);
    let audits = from_fn(|request, next| async move {
        next.run(request).await?;
        Err(TransportError::connect("no route to the audit log").into())
    });
    let client = layered(&mock, &sleep, audits);
    let err = block_on(unsafe_to_repeat(&client).raw()).expect_err("no audit log");
    assert!(!err.is_retryable(), "{err:?}");
    assert_eq!(mock.requests().len(), 1);
}

#[test]
fn an_unsafe_request_is_not_sent_again_when_middleware_gives_up_waiting() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_stall();
    let impatient = from_fn(|request, next| async move {
        let answer = futures_util::FutureExt::now_or_never(next.run(request));
        answer.ok_or_else(|| CallError::retryable("too slow"))?
    });
    let client = layered(&mock, &sleep, impatient);
    let err = block_on(unsafe_to_repeat(&client).timeout(None).raw()).expect_err("no answer");
    assert!(!err.is_retryable(), "{err:?}");
    assert_eq!(mock.requests().len(), 1);
}

#[test]
fn an_error_does_not_show_a_password_that_middleware_put_in_the_url() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_json(400, ERROR_BODY);
    let reroutes = from_fn(|mut request, next| async move {
        *request.uri_mut() = http::Uri::from_static("https://user:hunter2@gateway.test/x");
        next.run(request).await
    });
    let client = layered(&mock, &sleep, reroutes);
    let err = block_on(answered(call(&client))).expect_err("refused");
    let shown = format!("{err:?}");
    assert!(shown.contains("https://gateway.test/x"), "{shown}");
    assert!(!shown.contains("hunter2"), "{shown}");
}
