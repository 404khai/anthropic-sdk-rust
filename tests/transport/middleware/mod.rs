// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Middleware.

mod bodies;
mod errors;

use std::sync::Mutex;

use anthropic::{
    CallError, ClientBuilder,
    middleware::{self, Middleware, Next, SharedMiddleware, from_fn},
    streaming::{ServerSentEvent, ServerSentEvents},
    transport::{AttemptOptions, Bytes, TransportError, client_fn},
};

use super::*;

/// What the layers below saw, in order.
#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<String>>>);

impl Log {
    fn push(&self, line: String) {
        self.0.lock().expect("log").push(line);
    }

    fn lines(&self) -> Vec<String> {
        self.0.lock().expect("log").clone()
    }

    /// A middleware that notes the way in and the status on the way out.
    fn layer(&self, name: &'static str) -> impl Middleware {
        let log = self.clone();
        from_fn(move |request, next| async move {
            log.push(format!("{name} in"));
            let response = next.run(request).await?;
            log.push(format!("{name} {}", response.status().as_u16()));
            Ok(response)
        })
    }
}

fn with_middleware(mock: &MockHttpClient, sleep: &InstantSleep) -> ClientBuilder {
    client_on(mock, sleep, 1).to_builder()
}

fn layered(mock: &MockHttpClient, sleep: &InstantSleep, middleware: impl Middleware) -> Client {
    with_middleware(mock, sleep)
        .middleware(middleware)
        .http_client(mock.clone())
        .async_sleep(sleep.clone())
        .build()
        .expect("client")
}

#[test]
fn middleware_of_different_types_fits_in_one_list() {
    let (mock, sleep, log) = (MockHttpClient::new(), InstantSleep::new(), Log::default());
    mock.push_json(http::StatusCode::OK, OK);
    let read_body = from_fn(|request, next| async move {
        let (head, body) = next.run(request).await?.into_parts();
        Ok(http::Response::from_parts(head, body.bytes().await?.into()))
    });
    let list = [
        SharedMiddleware::new(log.layer("log")),
        SharedMiddleware::new(read_body),
    ];
    let client = list
        .into_iter()
        .fold(with_middleware(&mock, &sleep), ClientBuilder::middleware)
        .http_client(mock.clone())
        .async_sleep(sleep.clone())
        .build()
        .expect("client");
    block_on(answered(call(&client).extension(7_u8))).expect("an answer");
    assert_eq!(log.lines(), ["log in", "log 200"]);
    assert_eq!(mock.last_request().extensions.get(), Some(&7_u8));
}

#[test]
fn middleware_wraps_each_attempt_the_first_one_outermost() {
    let (mock, sleep, log) = (MockHttpClient::new(), InstantSleep::new(), Log::default());
    mock.push_json(503, ERROR_BODY)
        .push_response(redirect(307, "/prefix/moved"))
        .push_json(200, OK);
    let client = with_middleware(&mock, &sleep)
        .middleware(log.layer("outer"))
        .middleware(log.layer("inner"))
        .http_client(mock.clone())
        .async_sleep(sleep.clone())
        .build()
        .expect("client");
    block_on(answered(call(&client))).expect("the second attempt");
    // Every status is seen, and redirects are below middleware.
    assert_eq!(
        log.lines(),
        [
            "outer in",
            "inner in",
            "inner 503",
            "outer 503",
            "outer in",
            "inner in",
            "inner 200",
            "outer 200",
        ]
    );
    assert_eq!(mock.requests().len(), 3);
    assert_eq!(
        mock.requests()[1].header("x-stainless-retry-count"),
        Some("1")
    );
    // A copy of the client keeps them.
    assert!(
        format!("{client:?}").contains("middleware: 2"),
        "{client:?}"
    );
    mock.push_json(200, OK);
    let copy = client
        .to_builder()
        .http_client(mock.clone())
        .async_sleep(sleep.clone())
        .build()
        .expect("copy");
    block_on(answered(call(&copy))).expect("answered");
    assert_eq!(log.lines().len(), 12);
    mock.push_json(200, OK);
    let bare = client
        .to_builder()
        .clear_middleware()
        .http_client(mock.clone())
        .async_sleep(sleep.clone())
        .build()
        .expect("copy");
    block_on(answered(call(&bare))).expect("answered");
    assert_eq!(log.lines().len(), 12);
}

#[test]
fn middleware_changes_the_request_and_passes_values_inward() {
    #[derive(Clone)]
    struct Tag(u32);

    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_json(200, OK);
    let client = with_middleware(&mock, &sleep)
        .middleware(from_fn(|mut request, next| async move {
            assert!(request.headers().contains_key(CREDENTIAL_HEADER));
            request.extensions_mut().insert(Tag(7));
            next.run(request).await
        }))
        .middleware(from_fn(|mut request, next| async move {
            let Tag(tag) = request
                .extensions()
                .get()
                .cloned()
                .expect("set further out");
            request.headers_mut().insert("x-tag", tag.into());
            next.run(request).await
        }))
        .http_client(mock.clone())
        .async_sleep(sleep.clone())
        .build()
        .expect("client");
    block_on(answered(call(&client))).expect("answered");
    assert_eq!(mock.last_request().header("x-tag"), Some("7"));
}

#[test]
fn the_transport_gets_a_middlewares_values_and_its_credential() {
    let transport = client_fn(|request: http::Request<Body>, _| async move {
        assert_eq!(request.extensions().get(), Some(&7_u32));
        let credentials = request.headers().get_all(CREDENTIAL_HEADER);
        assert_eq!(credentials.iter().collect::<Vec<_>>(), ["replaced"]);
        assert!(credentials.iter().all(http::HeaderValue::is_sensitive));
        Ok(http::Response::new(OK))
    });
    let client = builder_with_key("transport-test-key")
        .middleware(from_fn(|mut request, next| async move {
            request.extensions_mut().insert(7_u32);
            let replaced = http::HeaderValue::from_static("replaced");
            request.headers_mut().insert(CREDENTIAL_HEADER, replaced);
            next.run(request).await
        }))
        .http_client(transport)
        .async_sleep(InstantSleep::new())
        .build()
        .expect("client");
    block_on(answered(call(&client))).expect("answered");
}

#[test]
fn middleware_rewrites_each_attempt_from_the_start() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_json(503, ERROR_BODY).push_json(200, "null");
    let client = layered(
        &mock,
        &sleep,
        from_fn(|mut request, next| async move {
            let mut numbers: Vec<u32> = request.body_mut().json().await?;
            numbers.push(2);
            *request.body_mut() = serde_json::Value::from(numbers).into();
            *request.method_mut() = http::Method::PUT;
            *request.uri_mut() = http::Uri::from_static("https://elsewhere.test/x?y=z");
            request
                .headers_mut()
                .append("x-seen", http::HeaderValue::from_static("once"));
            next.run(request).await
        }),
    );
    let call = client
        .post::<()>("/v1/items")
        .header("content-length", "3")
        .json_body(&[1]);
    block_on(call).expect("the second attempt");
    for request in mock.requests() {
        assert_eq!(
            (request.method.as_str(), &request.body[..]),
            ("PUT", &b"[1,2]"[..])
        );
        assert_eq!(request.uri, "https://elsewhere.test/x?y=z");
        assert_eq!(request.headers.get_all("x-seen").iter().count(), 1);
        assert_eq!(request.header("content-length"), None);
    }
}

#[test]
fn a_length_that_no_longer_fits_the_body_is_not_sent() {
    for (after, length) in [("abc", None), ("", Some("0"))] {
        let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
        mock.push_json(200, "null");
        let client = layered(
            &mock,
            &sleep,
            from_fn(move |request, next| async move {
                next.run(request.map(|_| Body::from(after))).await
            }),
        );
        block_on(client.post::<()>("/v1/items")).expect("sent");
        assert_eq!(mock.last_request().header("content-length"), length);
    }
}

#[test]
fn a_length_is_not_sent_with_a_stream_that_middleware_put_in_place_of_the_body() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_json(200, "null");
    let client = layered(
        &mock,
        &sleep,
        from_fn(|request, next| async move { next.run(request.map(|_| chunks(&["abc"]))).await }),
    );
    block_on(client.post::<()>("/v1/items")).expect("sent");
    assert_eq!(mock.last_request().header("content-length"), None);
}

#[test]
fn a_request_that_middleware_leaves_without_a_host_is_refused() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let client = layered(
        &mock,
        &sleep,
        from_fn(|mut request, next| async move {
            *request.uri_mut() = http::Uri::from_static("/x?key=s3cr3t");
            next.run(request).await
        }),
    );
    let err = block_on(call(&client)).expect_err("nowhere to go");
    assert!(is_refused(&err, "InvalidUrl"), "{err:?}");
    let shown = err.to_string();
    assert!(
        shown.ends_with("not an absolute http:// or https:// URL") && !shown.contains("s3cr3t"),
        "{shown}"
    );
    assert!(mock.requests().is_empty() && sleep.sleeps().is_empty());
}

#[test]
fn middleware_answers_by_itself_or_asks_again() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let canned = layered(
        &mock,
        &sleep,
        from_fn(|_request, _next| async move { Ok(http::Response::new(Body::from(OK))) }),
    );
    block_on(answered(call(&canned))).expect("answered");
    assert_eq!(mock.requests().len(), 0);

    mock.push_json(401, ERROR_BODY).push_json(200, OK);
    let again = layered(
        &mock,
        &sleep,
        from_fn(|request, next| async move {
            let again = middleware::try_clone(&request).expect("not a stream");
            let response = next.run(request).await?;
            if response.status() == 401 {
                return next.run(again).await;
            }
            Ok(response)
        }),
    );
    block_on(answered(call(&again))).expect("answered");
    let requests = mock.requests();
    assert_eq!(requests.len(), 2);
    assert_eq!(
        (
            &requests[0].method,
            &requests[0].uri,
            &requests[0].headers,
            &requests[0].body
        ),
        (
            &requests[1].method,
            &requests[1].uri,
            &requests[1].headers,
            &requests[1].body
        )
    );

    let streamed = http::Request::new(then_silence("{"));
    assert!(middleware::try_clone(&streamed).is_none());
}

#[test]
fn a_type_is_a_middleware_and_so_is_an_arc_of_it() {
    #[derive(Default)]
    struct Attempts(Mutex<Vec<(u32, u32, bool)>>);

    impl Middleware for Attempts {
        async fn handle(
            &self,
            request: middleware::Request,
            next: Next,
        ) -> Result<middleware::Response, CallError> {
            let options: &AttemptOptions =
                request.extensions().get().expect("the attempt's options");
            let seen = (
                options.retries_taken,
                options.max_retries,
                options.expect_stream,
            );
            self.0.lock().expect("log").push(seen);
            next.run(request).await
        }
    }

    let (mock, sleep, attempts) = (
        MockHttpClient::new(),
        InstantSleep::new(),
        Arc::new(Attempts::default()),
    );
    mock.push_json(503, ERROR_BODY)
        .push_json(200, OK)
        .push_json(200, OK);
    let client = layered(&mock, &sleep, attempts.clone());
    block_on(answered(call(&client))).expect("the second attempt");
    let _ = block_on(call(&client).max_retries(5).raw()).expect("a head");
    assert_eq!(
        *attempts.0.lock().expect("log"),
        [(0, 1, false), (1, 1, false), (0, 5, true)]
    );
}

#[test]
fn the_time_middleware_takes_is_not_the_requests() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    // Under this sleeper, whatever waits under the deadline has timed out.
    mock.push_json(200, OK);
    let client = layered(
        &mock,
        &sleep,
        from_fn(|request, next| async move {
            yield_times(1).await;
            let response = next.run(request).await;
            yield_times(1).await;
            response
        }),
    );
    block_on(answered(call(&client))).expect("answered");
    assert!(sleep.sleeps().is_empty());

    mock.push_stall().push_stall();
    let limit = Duration::from_secs(3);
    let err = block_on(answered(call(&client).timeout(limit))).expect_err("no answer");
    assert!(err.is_timeout(), "{err:?}");
    assert_eq!(err.to_string(), "request to api.test timed out after 3s");
    assert_eq!(mock.requests().len(), 3, "and is retried");
}
