// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The deadline of an attempt.

use std::sync::atomic::AtomicBool;

use anthropic::transport::sleep_fn;

use super::*;

#[test]
fn a_stalled_attempt_times_out_and_its_future_is_dropped_before_the_backoff() {
    struct Guard(Arc<AtomicBool>);
    impl Drop for Guard {
        fn drop(&mut self) {
            self.0.store(true, Ordering::SeqCst);
        }
    }
    let mock = MockHttpClient::new();
    let released = Arc::new(AtomicBool::new(false));
    let guard = Guard(released.clone());
    mock.push_handler(|_request, _options| async move {
        let _held_for_the_whole_exchange = guard;
        std::future::pending().await
    })
    .push_json(200, OK);
    let backoffs = Arc::new(AtomicUsize::new(0));
    let sleeper = {
        let (released, backoffs) = (released.clone(), backoffs.clone());
        sleep_fn(move |duration| {
            // The deadline sleeps are the long ones; a backoff is short.
            if duration <= Client::DEFAULT_MAX_RETRY_DELAY {
                assert!(
                    released.load(Ordering::SeqCst),
                    "the timed-out exchange must be released before waiting to retry"
                );
                backoffs.fetch_add(1, Ordering::SeqCst);
            }
            std::future::ready(())
        })
    };
    let client = builder_with_key("transport-test-key")
        .max_retries(1)
        .http_client(mock.clone())
        .async_sleep(sleeper)
        .build()
        .expect("client");
    block_on(answered(call(&client))).expect("the retry succeeds");
    assert_eq!(backoffs.load(Ordering::SeqCst), 1);
    assert_eq!(mock.requests().len(), 2);

    let sleep = InstantSleep::new();
    mock.push_stall();
    let client = client_on(&mock, &sleep, 0);
    let err = block_on(answered(call(&client))).expect_err("a stall, no retries");
    assert!(
        err.is_timeout() && std::error::Error::source(&err).is_none(),
        "an SDK-imposed deadline has no underlying error, got {err:?}"
    );
    assert_eq!(
        sleep.sleeps(),
        [Client::DEFAULT_TIMEOUT],
        "the deadline that fired, and no backoff without a retry"
    );
}

#[test]
fn the_error_body_shares_the_deadline_of_the_attempt() {
    let armed = Arc::new(AtomicUsize::new(0));
    let sleeper = {
        let armed = armed.clone();
        sleep_fn(move |duration| {
            assert_eq!(
                duration,
                Client::DEFAULT_TIMEOUT,
                "only deadlines; no backoff"
            );
            armed.fetch_add(1, Ordering::SeqCst);
            // Fires on its second poll: after the head is in, while
            // the body is still stuck.
            yield_times(1)
        })
    };
    let mock = MockHttpClient::new();
    mock.push_handler(|_request, _options| async {
        // The head takes a turn to arrive, which arms the deadline...
        yield_times(1).await;
        Ok(response(400, &[], then_silence("{\"type\":\"err")))
    });
    let client = builder_with_key("transport-test-key")
        .max_retries(0)
        .http_client(mock.clone())
        .async_sleep(sleeper)
        .build()
        .expect("client");
    let err = block_on(answered(call(&client))).expect_err("a 400 whose body then stalls");
    assert_eq!(status_of(&err), Some(400));
    assert_eq!(api_error(&err).raw_body(), "");
    // ...and the stuck body runs out the rest of that deadline.
    assert_eq!(
        armed.load(Ordering::SeqCst),
        1,
        "one deadline spans the exchange and its error body"
    );
}

#[test]
fn work_that_takes_a_few_turns_beats_a_deadline_that_has_not_fired() {
    let armed = Arc::new(AtomicUsize::new(0));
    let never_fires = {
        let armed = armed.clone();
        sleep_fn(move |_| {
            armed.fetch_add(1, Ordering::SeqCst);
            std::future::pending::<()>()
        })
    };
    let mock = MockHttpClient::new();
    mock.push_handler(|_request, _options| async {
        yield_times(3).await;
        Ok(http::Response::new(Body::from(OK)))
    });
    let client = builder_with_key("transport-test-key")
        .max_retries(0)
        .http_client(mock.clone())
        .async_sleep(never_fires)
        .build()
        .expect("client");
    block_on(answered(call(&client))).expect("the response wins the race");
    assert_eq!(
        armed.load(Ordering::SeqCst),
        1,
        "armed once the exchange first had to wait, then kept — not re-armed per poll"
    );
}

#[test]
fn under_instant_sleep_whatever_is_not_immediately_ready_has_timed_out() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_handler(|_request, _options| async {
        yield_times(1).await;
        Ok(http::Response::new(Body::from(OK)))
    });
    let client = client_on(&mock, &sleep, 0);
    let err = block_on(answered(call(&client))).expect_err("a response one poll away");
    assert!(
        err.is_timeout() && std::error::Error::source(&err).is_none(),
        "got {err:?}"
    );
    assert_eq!(sleep.sleeps(), [Client::DEFAULT_TIMEOUT]);
}

#[test]
fn instant_sleep_is_instant_again_after_a_long_body_has_yielded() {
    use anthropic::transport::{AsyncSleep, Bytes};
    use futures_util::FutureExt;

    let mebibyte = Bytes::from(vec![0; 1 << 20]);
    let chunks = futures_util::stream::iter(vec![mebibyte; 16]).map(Ok::<_, std::io::Error>);
    let mut chunks = Body::from_stream(chunks).into_stream();
    let is_instant = || {
        let sleep = InstantSleep::new();
        sleep.sleep(Duration::ZERO).now_or_never().is_some()
    };
    while let Some(chunk) = chunks.next().now_or_never() {
        chunk.expect("a yield before the end").expect("read");
    }
    assert!(!is_instant());
    block_on(chunks.next()).expect("a chunk").expect("read");
    assert!(is_instant());
}

#[test]
fn redirect_hops_share_one_deadline() {
    let armed = Arc::new(AtomicUsize::new(0));
    let sleeper = {
        let armed = armed.clone();
        sleep_fn(move |_| {
            armed.fetch_add(1, Ordering::SeqCst);
            yield_times(1)
        })
    };
    let mock = MockHttpClient::new();
    mock.push_handler(|_request, _options| async {
        yield_times(1).await;
        Ok(redirect(307, "/stalled"))
    })
    .push_stall();
    let client = builder_with_key("transport-test-key")
        .max_retries(0)
        .http_client(mock.clone())
        .async_sleep(sleeper)
        .build()
        .expect("client");
    let err = block_on(answered(call(&client))).expect_err("the second hop stalls");
    assert!(err.is_timeout(), "{err:?}");
    assert_eq!(mock.requests().len(), 2);
    assert_eq!(armed.load(Ordering::SeqCst), 1);
}

#[test]
fn an_error_status_whose_body_stalls_is_still_that_status_not_a_timeout() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_response(response(
        400,
        &[(REQUEST_ID_HEADER, "req_slowbody")],
        then_silence("{\"type\":\"err"),
    ));
    let client = client_on(&mock, &sleep, 2);
    let err = block_on(answered(call(&client))).expect_err("a 400 with a stuck body");
    let api = api_error(&err);
    assert_eq!(api.status(), 400);
    assert_eq!(api.raw_body(), "", "the unreadable body degrades to empty");
    assert_eq!(api.request_id(), Some("req_slowbody"));
    assert_eq!(
        mock.requests().len(),
        1,
        "a 400 is terminal; the stall changes nothing"
    );
}

#[test]
fn a_success_body_that_stalls_is_a_timeout_and_is_retried() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_response(http::Response::new(then_silence("{\"ok\": tr")))
        .push_json(200, OK);
    let client = client_on(&mock, &sleep, 1);
    block_on(answered(call(&client))).expect("the retry succeeds");
    assert_eq!(mock.requests().len(), 2);

    let sleep = InstantSleep::new();
    mock.push_response(http::Response::new(then_silence("{\"ok\": tr")));
    let client = client_on(&mock, &sleep, 0);
    let err = block_on(answered(call(&client))).expect_err("a body stall, no retries");
    assert!(
        err.is_timeout() && std::error::Error::source(&err).is_none(),
        "an SDK-imposed deadline has no underlying error, got {err:?}"
    );
    assert_eq!(
        sleep.sleeps(),
        [Client::DEFAULT_TIMEOUT],
        "the deadline that fired, and no backoff without a retry"
    );
}

#[test]
fn under_instant_sleep_a_long_body_that_is_ready_does_not_time_out() {
    let long_body = || {
        let padding = std::iter::repeat_n(" ".repeat(64 * 1024), 48);
        let pieces = padding.chain([OK.to_owned()]).map(Ok::<_, std::io::Error>);
        http::Response::new(Body::from_stream(futures_util::stream::iter(pieces)))
    };
    for with_middleware in [false, true] {
        let mock = MockHttpClient::new();
        mock.push_response(long_body());
        let mut builder = builder_with_key("transport-test-key").max_retries(0);
        if with_middleware {
            builder =
                builder.middleware(anthropic::middleware::from_fn(|request, next| async move {
                    next.run(request).await
                }));
        }
        let client = builder
            .http_client(mock)
            .async_sleep(InstantSleep::new())
            .build()
            .expect("client");
        let call = call(&client).total_timeout(Duration::from_secs(60));
        block_on(answered(call)).expect("a yield is not a stall");
    }
}
