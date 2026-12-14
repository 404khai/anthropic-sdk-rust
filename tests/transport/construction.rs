// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Custom transports and timers.

use anthropic::transport::{AttemptOptions, HttpClient, TransportError, client_fn, sleep_fn};

use super::*;

#[test]
fn a_transport_can_be_shared_between_clients() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let first = client_on(&mock, &sleep, 0);
    let second = builder_with_key("another-key")
        .http_client(first.http_client())
        .async_sleep(first.async_sleep())
        .build()
        .expect("client");
    mock.push_json(200, OK);
    block_on(answered(call(&second))).expect("call succeeds");
    assert_eq!(
        mock.last_request().header(CREDENTIAL_HEADER),
        Some(as_sent("another-key"))
    );
}

#[test]
fn closures_are_transports_and_sleepers() {
    let seen = Arc::new(AtomicUsize::new(0));
    let counter = seen.clone();
    let client = builder_with_key("k")
        .http_client(client_fn(move |_request, options: AttemptOptions| {
            counter.fetch_add(1, Ordering::SeqCst);
            assert_eq!(options.retries_taken, 0);
            async { Ok(http::Response::new(OK)) }
        }))
        .async_sleep(sleep_fn(|_| async {}))
        .build()
        .expect("client");
    block_on(answered(call(&client))).expect("call succeeds");
    assert_eq!(seen.load(Ordering::SeqCst), 1);
}

#[test]
#[should_panic(expected = "no step queued")]
fn an_unscripted_attempt_fails_the_test_loudly() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let client = client_on(&mock, &sleep, 0);
    let _ = block_on(answered(call(&client)));
}

#[test]
fn a_hand_written_transport_type_plugs_in() {
    #[derive(Default)]
    struct Counting(AtomicUsize);
    impl HttpClient for Counting {
        async fn send(
            &self,
            _request: http::Request<Body>,
            _options: AttemptOptions,
        ) -> Result<http::Response<Body>, TransportError> {
            self.0.fetch_add(1, Ordering::SeqCst);
            Ok(http::Response::new(Body::from(OK)))
        }
    }
    let transport = Arc::new(Counting::default());
    let client = builder_with_key("k")
        .http_client(transport.clone())
        .async_sleep(InstantSleep::new())
        .build()
        .expect("client");
    block_on(answered(call(&client))).expect("call succeeds");
    assert_eq!(transport.0.load(Ordering::SeqCst), 1);
}

#[cfg(any(feature = "rustls", feature = "native-tls"))]
#[test]
fn http_client_and_async_sleep_each_replace_one_default() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let on_mock = builder_with_key("k")
        .http_client(mock.clone())
        .build()
        .expect("client");
    assert!(format!("{:?}", on_mock.async_sleep()).contains("TokioSleep"));
    // An immediately available response never arms the timer, so this
    // runs without a tokio runtime.
    mock.push_json(200, OK);
    block_on(answered(call(&on_mock))).expect("served by the mock");
    assert_eq!(mock.requests().len(), 1);

    let on_sleep = builder_with_key("k")
        .async_sleep(sleep.clone())
        .build()
        .expect("client");
    assert!(format!("{:?}", on_sleep.http_client()).contains("ReqwestClient"));
    assert!(format!("{:?}", on_sleep.async_sleep()).contains("InstantSleep"));

    // Last call wins.
    let other = MockHttpClient::new();
    other.push_json(200, OK);
    let client = builder_with_key("k")
        .http_client(mock.clone())
        .http_client(other.clone())
        .async_sleep(sleep.clone())
        .build()
        .expect("client");
    block_on(answered(call(&client))).expect("served by the second mock");
    assert_eq!((mock.requests().len(), other.requests().len()), (1, 1));
}
