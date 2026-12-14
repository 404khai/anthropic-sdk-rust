// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Redirects.

use anthropic::transport::mock::RecordedRequest;

use super::*;

#[test]
fn a_cross_origin_redirect_on_any_transport_drops_every_credential_header() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_response(redirect(307, "https://elsewhere.test/v1/landed?sig=S"))
        .push_json(200, OK);
    let client = with_header_options(builder_with_key("transport-test-key"))
        .max_retries(0)
        .http_client(mock.clone())
        .async_sleep(sleep.clone())
        .build()
        .expect("client");
    let mut given = call(&client).header("x-custom", "kept");
    let callers = [
        "authorization",
        "api-key",
        "x-api-key",
        "cookie",
        "cookie2",
        "proxy-authorization",
    ];
    for name in callers
        .into_iter()
        .filter(|name| *name != CREDENTIAL_HEADER)
    {
        given = given.header(name, "secret");
    }
    block_on(answered(given)).expect("the redirected call succeeds");

    let requests = mock.requests();
    assert_eq!(requests.len(), 2, "one hop");
    assert_eq!(
        requests[0].header(CREDENTIAL_HEADER),
        Some(as_sent("transport-test-key"))
    );
    let hop = &requests[1];
    assert_eq!(hop.uri.host(), Some("elsewhere.test"));
    assert_eq!(hop.uri.path(), "/v1/landed");
    assert_eq!(
        hop.uri.query(),
        Some("sig=S"),
        "the target's own query rides along"
    );
    for name in [&callers, OPTION_HEADERS, &[CREDENTIAL_HEADER]].concat() {
        assert!(requests[0].header(name).is_some(), "{name} was not sent");
        assert_eq!(hop.header(name), None, "{name} crossed the origin");
    }
    assert_eq!(hop.header("x-custom"), Some("kept"));
    for name in [VERSION_HEADER, "user-agent"] {
        assert_eq!(hop.header(name), requests[0].header(name));
    }
    assert_eq!(hop.header("x-stainless-retry-count"), Some("0"));
    assert_eq!(hop.method, requests[0].method);
    assert_eq!(hop.body, requests[0].body);
    assert!(sleep.sleeps().is_empty(), "no backoff between hops");
}

#[test]
fn a_redirect_into_a_get_drops_the_headers_that_describe_the_body() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_response(redirect(303, "/prefix/done"))
        .push_json(200, "null");
    let described = [
        ("content-type", "text/plain"),
        ("content-encoding", "identity"),
        ("content-language", "en"),
        ("content-location", "/prefix/a"),
    ];
    let client = client_on(&mock, &sleep, 0);
    let call = client.post::<()>("/x").body("text/plain", "a");
    let call = described
        .into_iter()
        .fold(call, |call, (name, value)| call.header(name, value));
    block_on(call).expect("followed");
    let requests = mock.requests();
    for (name, value) in described {
        assert_eq!(requests[0].header(name), Some(value));
        assert_eq!(requests[1].header(name), None, "{name}");
    }
}

#[test]
fn a_downgrade_to_plain_http_is_refused_unretried_and_names_no_query() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_response(redirect(302, "http://api.test/prefix/plain?sig=S"));
    let client = client_on(&mock, &sleep, 2);
    let err = block_on(call(&client)).expect_err("an https -> http redirect");
    assert!(
        is_refused(&err, "InsecureRedirect")
            && err.to_string().ends_with(" http://api.test/prefix/plain"),
        "got {err:?}"
    );
    assert!(
        !format!("{err} {err:?}").contains("sig=S"),
        "the query stays out of the error"
    );
    assert_eq!(
        mock.requests().len(),
        1,
        "refused before a second request, and never retried"
    );
    assert!(sleep.sleeps().is_empty());
}

#[test]
fn the_hop_limit_holds_on_any_transport() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    for _ in 0..11 {
        mock.push_response(redirect(302, "/v1/loop?sig=S"));
    }
    let client = client_on(&mock, &sleep, 2);
    let err = block_on(call(&client)).expect_err("a redirect loop");
    assert!(
        is_refused(&err, "TooManyRedirects") && err.to_string().ends_with("/v1/loop"),
        "got {err:?}"
    );
    assert_eq!(mock.requests().len(), 11);
    assert!(sleep.sleeps().is_empty());
}

#[test]
fn a_client_can_follow_no_redirects_or_fewer() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let client = |max_redirects| {
        builder_with_key("k")
            .base_url("https://api.test/prefix/")
            .max_redirects(max_redirects)
            .http_client(mock.clone())
            .async_sleep(sleep.clone())
            .build()
            .expect("client")
    };
    mock.push_response(redirect(307, "/x?sig=abc"));
    let err = block_on(answered(call(&client(0)))).expect_err("a redirect");
    let location = api_error(&err).header("location");
    assert_eq!(location, Some("/x?sig=abc"));
    assert!(err.status().is_some_and(|status| status == 307) && !err.is_retryable());
    mock.push_response(redirect(307, "/x"))
        .push_response(redirect(307, "/y"));
    let once = client(1);
    let err = block_on(answered(call(
        &once
            .to_builder()
            .http_client(mock.clone())
            .async_sleep(sleep.clone())
            .build()
            .expect("copy"),
    )))
    .expect_err("a second one");
    assert!(is_refused(&err, "TooManyRedirects"), "{err:?}");
    mock.push_response(redirect(307, "/x")).push_json(200, OK);
    block_on(answered(call(&once))).expect("one is followed");
    assert_eq!(mock.requests().len(), 5);
}

#[test]
fn a_stalled_hop_times_out_and_the_retry_starts_over() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_response(redirect(307, "https://elsewhere.test/v1/landed"))
        .push_stall()
        .push_json(200, OK);
    let client = client_on(&mock, &sleep, 1);
    block_on(answered(call(&client))).expect("the retry succeeds");

    let requests = mock.requests();
    assert_eq!(
        requests.len(),
        3,
        "original, the stalled hop, then one retry"
    );
    assert_eq!(requests[1].uri.host(), Some("elsewhere.test"));
    assert_eq!(requests[1].header(CREDENTIAL_HEADER), None);
    let retry = &requests[2];
    assert_eq!(retry.uri.host(), Some("api.test"));
    assert_eq!(retry.uri.path(), requests[0].uri.path());
    assert_eq!(
        retry.header(CREDENTIAL_HEADER),
        Some(as_sent("transport-test-key"))
    );
    assert_eq!(retry.header("x-stainless-retry-count"), Some("1"));
    let sleeps = sleep.sleeps();
    assert_eq!(sleeps.len(), 2, "the deadline, then a backoff: {sleeps:?}");
    assert_eq!(sleeps[0], Client::DEFAULT_TIMEOUT);
    assert!(sleeps[1] <= Client::DEFAULT_MAX_RETRY_DELAY);
}

#[test]
fn userinfo_in_a_location_mints_no_credentials() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_response(redirect(307, "https://user:pass@elsewhere.test/x"))
        .push_json(200, OK);
    let client = client_on(&mock, &sleep, 0);
    block_on(answered(call(&client))).expect("the call succeeds");
    let hop = &mock.requests()[1];
    assert!(!hop.uri.to_string().contains("user"), "{}", hop.uri);
    for name in ["authorization", CREDENTIAL_HEADER] {
        assert_eq!(hop.header(name), None, "{name}");
    }
}

#[test]
fn a_retry_after_a_redirect_sends_credentials_to_the_first_origin_only() {
    let builder = builder_with_key("key")
        .base_url("https://api.test")
        .default_header("baggage", "tenant=a")
        .default_header("tracestate", "a=1");
    let (client, mock, _) = mocked(builder);
    for status in [500, 200] {
        mock.push_response(redirect(307, "https://elsewhere.test/x"))
            .push_json(status, "null");
    }

    block_on(client.get::<()>("/x")).expect("answered after a retry");

    let requests = mock.requests();
    let hosts: Vec<_> = requests.iter().map(|sent| sent.uri.host()).collect();
    let (own, other) = (Some("api.test"), Some("elsewhere.test"));
    assert_eq!(hosts, [own, other, own, other]);
    for name in [CREDENTIAL_HEADER, "baggage", "tracestate"] {
        let has = |sent: &RecordedRequest| sent.headers.contains_key(name);
        let sent: Vec<_> = requests.iter().map(has).collect();
        assert_eq!(sent, [true, false, true, false], "{name}");
    }
}

#[test]
fn credentials_dropped_on_leaving_the_origin_stay_dropped_on_the_way_back() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_response(redirect(307, "https://elsewhere.test/bounce"))
        .push_response(redirect(307, "https://api.test/prefix/v1/back"))
        .push_json(200, OK);
    let client = client_on(&mock, &sleep, 0);
    block_on(answered(call(&client).header("cookie", "session=secret")))
        .expect("the call lands after two hops");
    let requests = mock.requests();
    assert_eq!(requests.len(), 3, "two hops");
    assert_eq!(
        requests[0].header(CREDENTIAL_HEADER),
        Some(as_sent("transport-test-key"))
    );
    assert_eq!(requests[0].header("cookie"), Some("session=secret"));
    assert_eq!(requests[1].uri.host(), Some("elsewhere.test"));
    assert_eq!(
        requests[2].uri.host(),
        Some("api.test"),
        "back on the origin"
    );
    for hop in &requests[1..] {
        for name in [CREDENTIAL_HEADER, "cookie"] {
            assert_eq!(hop.header(name), None, "{name} sent to {}", hop.uri);
        }
    }
    assert_eq!(requests[2].method, requests[0].method);
    assert_eq!(requests[2].body, requests[0].body, "the body still replays");
    assert_eq!(
        requests[2].header("x-stainless-retry-count"),
        Some("0"),
        "hops are not retries"
    );
}
