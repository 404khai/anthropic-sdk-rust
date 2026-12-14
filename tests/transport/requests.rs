// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The request that reaches the transport.

use anthropic::{RequestOptions, StreamError, transport::Bytes};

use super::*;

#[test]
fn a_buffered_call_arrives_fully_formed_with_a_total_deadline() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_json(200, OK);
    let client = client_on(&mock, &sleep, 2);
    block_on(answered(call(&client))).expect("call succeeds");

    let request = mock.last_request();
    let uri = request.uri.to_string();
    assert!(
        uri.starts_with("https://api.test/prefix/") && !uri["https://".len()..].contains("//"),
        "base URL and operation path joined cleanly: {uri}"
    );
    assert_eq!(request.uri.host(), Some("api.test"), "{uri}");
    assert_eq!(
        request.header(CREDENTIAL_HEADER),
        Some(as_sent("transport-test-key"))
    );
    assert_eq!(request.header(VERSION_HEADER), Some(VERSION));
    assert_eq!(request.header("accept"), Some(ACCEPT));
    assert_eq!(request.header("x-stainless-retry-count"), Some("0"));
    assert!(request.header("user-agent").is_some());
    assert_eq!(request.header("content-type"), Some("application/json"));
    assert!(request.json().is_object() || request.json().is_array());

    assert_eq!(request.options.timeout, Some(Client::DEFAULT_TIMEOUT));
    assert_eq!(request.options.read_timeout, None);
    assert_eq!(
        request.options.connect_timeout,
        Some(Client::DEFAULT_CONNECT_TIMEOUT)
    );
    assert!(!request.options.expect_stream);
    assert_eq!(request.options.retries_taken, 0);
    assert!(sleep.sleeps().is_empty(), "no waiting on the happy path");
}

#[test]
fn configured_timeouts_reach_the_transport() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_json(200, OK);
    let client = builder_with_key("transport-test-key")
        .connect_timeout(Duration::from_millis(700))
        .max_retries(0)
        .http_client(mock.clone())
        .async_sleep(sleep.clone())
        .build()
        .expect("client");
    block_on(answered(call(&client).timeout(Duration::from_millis(2500)))).expect("call succeeds");
    let request = mock.last_request();
    assert_eq!(request.options.timeout, Some(Duration::from_millis(2500)));
    assert_eq!(
        request.options.connect_timeout,
        Some(Duration::from_millis(700))
    );
    assert_eq!(request.header("x-stainless-timeout"), Some("2"));

    mock.push_json(200, OK);
    let short = Duration::from_millis(300);
    block_on(answered(call(&client).timeout(short).read_timeout(short))).expect("call succeeds");
    for name in ["x-stainless-timeout", "x-stainless-read-timeout"] {
        assert_eq!(mock.last_request().header(name), Some("1"));
    }
}

#[test]
fn credentials_reach_the_transport_flagged_sensitive() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_json(200, OK);
    let client = with_header_options(builder_with_key("configured-secret"))
        .http_client(mock.clone())
        .async_sleep(sleep.clone())
        .build()
        .expect("client");
    block_on(answered(
        call(&client).header("x-custom-auth", "per-request-secret"),
    ))
    .expect("call succeeds");
    let request = mock.last_request();
    for name in [OPTION_HEADERS, &[CREDENTIAL_HEADER, "x-custom-auth"]].concat() {
        assert!(request.headers[name].is_sensitive(), "{name}");
    }
    assert!(!request.headers[VERSION_HEADER].is_sensitive());
    let debug = format!("{:?}", request.headers);
    assert!(!debug.contains("-secret"), "{debug}");
}

#[test]
fn the_raw_response_envelope_is_filled_from_the_transport_response() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_response(response(
        200,
        &[
            (REQUEST_ID_HEADER, "req_123"),
            ("x-feature", "a"),
            ("x-feature", "b"),
        ],
        OK,
    ));
    let client = client_on(&mock, &sleep, 0);
    let envelope = block_on(call(&client).raw()).expect("call succeeds");
    assert_eq!(envelope.status(), 200);
    assert_eq!(envelope.request_id(), Some("req_123"));
    let repeated: Vec<&str> = envelope
        .headers()
        .get_all("x-feature")
        .iter()
        .map(|value| value.to_str().expect("ascii"))
        .collect();
    assert_eq!(repeated, ["a", "b"], "repeated headers survive in order");
    assert_eq!(block_on(envelope.text()).expect("text"), OK);
}

#[test]
fn a_raw_response_is_bounded_per_chunk_and_not_retried_past_its_head() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_json(503, ERROR_BODY).push_response(response(
        200,
        &[(REQUEST_ID_HEADER, "req_123")],
        Body::from_stream(futures_util::stream::iter([
            Ok("{"),
            Err(std::io::Error::other("connection reset mid-body")),
        ])),
    ));
    let client = client_on(&mock, &sleep, 2);
    let response = block_on(call(&client).raw()).expect("a head");
    assert_eq!(response.retries_taken(), 1);
    let options = mock.last_request().options;
    assert_eq!(
        options.timeout, None,
        "reading the body has no total deadline"
    );
    assert_eq!(options.read_timeout, Some(Client::DEFAULT_TIMEOUT));
    assert!(options.expect_stream);

    let err = block_on(response.parse()).expect_err("the body breaks off");
    assert!(
        matches!(&err, StreamError::Connection(e) if e.is_incomplete_body()) && err.is_retryable(),
        "{err:?}"
    );
    assert_eq!(err.request_id(), Some("req_123"));
    assert_eq!(mock.requests().len(), 2, "no third request");
}

#[test]
fn the_mock_scripts_an_event_stream() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_events([
        ("item", serde_json::json!({ "n": 1 })),
        ("", serde_json::json!({ "n": 2 })),
    ]);
    let client = client_on(&mock, &sleep, 0);
    let stream =
        block_on(client.get::<anthropic::streaming::ByteStream>("/v1/items")).expect("a stream");
    assert_eq!(stream.header("content-type"), Some("text/event-stream"));
    assert_eq!(
        block_on(stream.bytes()).expect("the whole of it"),
        "event: item\ndata: {\"n\":1}\n\ndata: {\"n\":2}\n\n"
    );
}

#[test]
fn a_custom_request_marks_caller_headers_sensitive() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_json(200, r#"{"ok": true}"#);
    let client = client_on(&mock, &sleep, 2);
    let answer: serde_json::Value = block_on(
        client
            .post("/v1/widgets")
            .query("limit", "1")
            .header("x-partner-token", "builder-secret")
            .json_body(&serde_json::json!({ "name": "w" }))
            .header("x-trace", "per-request-secret"),
    )
    .expect("call succeeds");
    assert_eq!(answer["ok"], true);

    let request = mock.last_request();
    assert_eq!(request.method, http::Method::POST);
    assert_eq!(request.uri, "https://api.test/prefix/v1/widgets?limit=1");
    assert_eq!(request.header("content-type"), Some("application/json"));
    assert_eq!(request.json(), serde_json::json!({ "name": "w" }));
    assert_eq!(
        request.header(CREDENTIAL_HEADER),
        Some(as_sent("transport-test-key"))
    );
    assert_eq!(request.header(VERSION_HEADER), Some(VERSION));
    assert_eq!(request.header("x-stainless-retry-count"), Some("0"));
    assert_eq!(request.options.timeout, Some(Client::DEFAULT_TIMEOUT));
    assert!(!request.options.expect_stream);
    assert_eq!(request.header("x-partner-token"), Some("builder-secret"));
    for name in [CREDENTIAL_HEADER, "x-partner-token", "x-trace"] {
        assert!(request.headers[name].is_sensitive(), "{name}");
    }
    assert!(!request.headers[VERSION_HEADER].is_sensitive());
    let debug = format!("{:?}", request.headers);
    for secret in ["builder-secret", "per-request-secret"] {
        assert!(!debug.contains(secret), "{debug}");
    }
}

#[test]
fn each_verb_sends_its_method_and_an_empty_body_has_a_length() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let client = client_on(&mock, &sleep, 0);
    let without_length = client.post("/x").remove_header("Content-Length");
    for (call, method, length) in [
        (client.get::<()>("/x"), "GET", None),
        (client.post("/x"), "POST", Some("0")),
        (client.put("/x"), "PUT", Some("0")),
        (client.patch("/x"), "PATCH", Some("0")),
        (client.delete("/x"), "DELETE", None),
        (client.put("/x").body("text/plain", ""), "PUT", Some("0")),
        (without_length, "POST", None),
    ] {
        mock.push_json(200, "null");
        block_on(call).expect(method);
        let request = mock.last_request();
        assert_eq!(
            (request.method.as_str(), request.header("content-length")),
            (method, length)
        );
    }
}

#[test]
fn a_path_segment_is_encoded_or_refused() {
    use anthropic::call::encode_path_segment;

    assert_eq!(
        encode_path_segment("a/b ?").expect("a segment"),
        "a%2Fb%20%3F"
    );
    let err = encode_path_segment("..").expect_err("a dot segment").into();
    assert!(is_refused_for(&err, "InvalidPathParam", "value"), "{err:?}");
}

#[test]
fn an_error_does_not_show_the_credentials_that_its_response_echoes() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let client = client_on(&mock, &sleep, 0);
    let names: &[&str] = &[
        "authorization",
        "proxy-authorization",
        "api-key",
        "x-api-key",
        "x-amz-security-token",
        "cookie",
        "set-cookie",
        "cookie2",
        "x-amz-sso_bearer_token",
    ];
    for &name in names {
        let response = http::Response::builder().status(400).header(name, "s3cr3t");
        mock.push_response(response.body(ERROR_BODY).expect("a response"));
        let err = block_on(call(&client)).expect_err("a 400");
        assert_eq!(api_error(&err).header(name), Some("s3cr3t"));
        let shown = format!("{err:#?}");
        assert!(shown.contains(name) && !shown.contains("s3cr3t"), "{shown}");
    }
}

#[test]
fn an_error_does_not_show_the_fragment_of_a_location() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let client = client_on(&mock, &sleep, 0);
    mock.push_response(redirect(302, "/moved#user@s3cr3t"));
    let err = block_on(call(&client).max_redirects(0)).expect_err("the 302");
    let shown = format!("{err:#?}");
    assert!(!shown.contains("s3cr3t"), "{shown}");
    assert!(shown.contains("/moved"), "{shown}");
}

#[test]
fn a_custom_request_to_another_origin_goes_without_the_clients_credentials() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let client = with_header_options(builder_with_key("key"))
        .base_url("https://api.test/prefix/")
        .default_header("x-team", "t")
        .default_header("api-key", "a")
        .default_header("x-api-key", "b")
        .default_header("cookie", "a=1")
        .default_header("host", "gateway.test")
        .default_header("traceparent", "00-1-1-01")
        .http_client(mock.clone())
        .async_sleep(sleep)
        .build()
        .expect("client")
        .with_options(RequestOptions::new().header("proxy-authorization", "secret"))
        .with_options(RequestOptions::new().append_header("cookie2", "b=2"));
    let bound = [
        &[CREDENTIAL_HEADER, "proxy-authorization"][..],
        &["api-key", "x-api-key"],
        &["cookie", "cookie2", "host", "traceparent"],
        OPTION_HEADERS,
    ]
    .concat();
    for (target, is_same_origin) in [
        ("https://api.test/x?a=1", true),
        ("HTTPS://API.test:443/x?a=1", true),
        ("https://elsewhere.test/x?a=1", false),
        ("https://api.test.elsewhere.test/x?a=1", false),
        ("http://api.test/x?a=1", false),
        ("https://api.test:8443/x?a=1", false),
    ] {
        mock.push_json(200, OK);
        block_on(client.get::<serde_json::Value>(target)).expect("sent");
        let request = mock.last_request();
        for &name in &bound {
            let is_sent = request.header(name).is_some();
            assert_eq!(is_sent, is_same_origin, "{name} to {target}");
        }
        assert!(is_same_origin || request.uri == target, "{}", request.uri);
        assert_eq!(request.header("x-team"), Some("t"));
    }

    let target = "https://user:hunter2@elsewhere.test/x?sig=hunter2";
    let err = block_on(client.get::<serde_json::Value>(target)).expect_err(target);
    assert!(is_refused(&err, "InvalidUrl"), "{err:?}");
    assert!(!format!("{err} / {err:?}").contains("hunter2"));
}

#[test]
fn a_credential_set_on_the_call_goes_to_the_origin_that_the_call_names_and_no_further() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let client = client_on(&mock, &sleep, 0);
    mock.push_response(redirect(307, "/moved"))
        .push_response(redirect(307, "https://third.test/x"))
        .push_json(200, OK);
    let call = client.get::<serde_json::Value>("https://elsewhere.test/x");
    block_on(call.header(CREDENTIAL_HEADER, "theirs")).expect("sent");
    let requests = mock.requests();
    let sent: Vec<_> = requests
        .iter()
        .map(|request| request.header(CREDENTIAL_HEADER))
        .collect();
    assert_eq!(sent, [Some("theirs"), Some("theirs"), None]);
}

#[test]
fn a_custom_url_with_only_a_user_or_only_a_password_is_refused() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let client = client_on(&mock, &sleep, 0);
    for target in [
        "https://user@elsewhere.test/x",
        "https://:hunter2@elsewhere.test/x",
    ] {
        mock.push_json(200, "null");
        let err = block_on(client.get::<()>(target)).expect_err(target);
        assert!(is_refused(&err, "InvalidUrl"), "{err:?}");
    }
    assert!(mock.requests().is_empty());
}

#[test]
fn a_custom_path_with_a_dot_segment_never_reaches_the_transport() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    let client = client_on(&mock, &sleep, 2);
    for target in [
        "/v1/widgets/..",
        "/v1/widgets/./archive",
        "/v1/widgets/%2E%2e/archive",
        "/v1/widgets/..;x",
        "/v1/widgets/%2E%2E%3Bx",
        "/v1/widgets/;x",
        "../v1/x",
        r"/v1\..\x",
        r"%2e%2e\x",
        "/v1/.\t./x",
        "/v1/.\n./x",
        "/v1/.\r./x",
        "/v1/.. ",
        "https://api.test/prefix/../v1/x",
        "https://elsewhere.test/v1/../x",
    ] {
        mock.push_json(200, "null");
        let err = block_on(client.delete::<()>(target)).expect_err(target);
        assert!(is_refused(&err, "InvalidUrl"), "{target}: got {err:?}");
    }
    assert!(mock.requests().is_empty());

    for target in [
        "/v1/a..;x/.../..%2Fb/%252e/",
        "/v1//x?up=/../#/..",
        "/v1/x#/..",
    ] {
        block_on(client.delete::<()>(target)).expect(target);
    }
}

#[test]
fn a_bytes_body_is_replayed_and_a_byte_stream_is_streamed() {
    let (mock, sleep) = (MockHttpClient::new(), InstantSleep::new());
    mock.push_json(503, ERROR_BODY);
    mock.push_json(200, OK);
    let client = client_on(&mock, &sleep, 2);
    let _ = block_on(
        client
            .put::<serde_json::Value>("/v1/blobs/b1")
            .body(
                "application/octet-stream",
                Bytes::from_static(b"opaque bytes, not json"),
            )
            .raw(),
    )
    .expect("succeeds on the retry");
    let requests = mock.requests();
    assert_eq!(requests.len(), 2, "one retry");
    for (attempt, request) in requests.iter().enumerate() {
        assert_eq!(request.method, http::Method::PUT);
        assert_eq!(
            request.header("content-type"),
            Some("application/octet-stream")
        );
        assert_eq!(
            &request.body[..],
            b"opaque bytes, not json",
            "attempt {attempt}: the same bytes again"
        );
        assert_eq!(
            request.header("x-stainless-retry-count"),
            Some(attempt.to_string().as_str())
        );
    }
    assert_eq!(
        sleep.sleeps().len(),
        1,
        "one backoff between the two attempts"
    );

    mock.push_response(response(
        200,
        &[("content-type", "application/pdf")],
        Body::from_stream(futures_util::stream::iter(
            ["%PDF-1.7 ", "not really", " a pdf"].map(Ok::<_, std::io::Error>),
        )),
    ));
    let mut stream =
        block_on(client.get::<anthropic::streaming::ByteStream>("/v1/blobs/b1/content"))
            .expect("opens");
    assert_eq!(stream.content_type(), Some("application/pdf"));
    let mut body = Vec::new();
    while let Some(chunk) = block_on(stream.next()) {
        body.extend_from_slice(&chunk.expect("each chunk arrives"));
    }
    assert_eq!(body, b"%PDF-1.7 not really a pdf");
    let request = mock.last_request();
    assert_eq!(
        request.header("accept"),
        Some("*/*"),
        "a raw byte stream asks for no particular content type"
    );
    assert!(request.body.is_empty());
    assert!(
        request.options.expect_stream,
        "the transport is asked to hand the body over as it arrives"
    );
    assert_eq!(request.options.timeout, None);
    assert_eq!(request.options.read_timeout, Some(Client::DEFAULT_TIMEOUT));
}
