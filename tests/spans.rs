// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The span of a call: when it ends, its status and its attributes.
#![cfg(all(feature = "test-util", feature = "opentelemetry-0_33"))]

mod support;

use std::time::Duration;

use anthropic::{
    ApiError, CallError, RequestOptions,
    middleware::{from_fn, try_clone},
    telemetry::{ContentMode, Traces},
    transport::{TransportError, http},
};
use futures_util::poll;
use opentelemetry::trace::{SpanId, SpanKind};
use serde_json::{Value, json};
use support::{spans::*, *};

fn outcomes(traced: &Traced) -> Vec<String> {
    traced.spans().iter().map(outcome).collect()
}

#[tokio::test]
async fn a_call_has_a_client_span_named_after_its_method() {
    let traced = Traced::new();
    traced.mock.push_json(200, REPLY);

    answered(call(&traced.client())).await.unwrap();

    let span = traced.only_span();
    let sent = traced.mock.last_request();
    assert_eq!(span.name, SPAN_NAME);
    assert_eq!(span.span_kind, SpanKind::Client);
    assert_eq!(span.parent_span_id, SpanId::INVALID);
    assert_eq!(span.instrumentation_scope.name(), SPAN_SCOPE);
    assert_eq!(
        span.instrumentation_scope.version(),
        Some(anthropic::VERSION)
    );
    let expected = json!({
        "http.request.method": sent.method.as_str(),
        "http.route": SPAN_ROUTE,
        "http.response.status_code": 200,
        "http.request.resend_count": null,
        "server.address": "api.test",
        "url.path": sent.uri.path(),
    });
    assert_attributes(&span, &expected);
}

#[tokio::test]
async fn custom_requests_and_calls_that_are_not_awaited_have_no_span() {
    let traced = Traced::new();
    traced.mock.push_json(200, "{}");

    traced.client().get::<Value>("/widgets").await.unwrap();
    drop(call(&traced.client()));

    assert!(traced.spans().is_empty());
}

#[tokio::test]
async fn the_server_is_that_of_the_base_url() {
    for (base_url, address, port) in [
        ("http://localhost:8080/api", "localhost", 8080),
        ("http://localhost", "localhost", 80),
        ("https://[::1]:8443", "::1", 8443),
    ] {
        let traced = Traced::new();
        traced.mock.push_json(200, REPLY);
        let client = traced.builder().base_url(base_url).build().unwrap();

        answered(call(&client)).await.unwrap();

        let expected = json!({ "server.address": address, "server.port": port });
        assert_attributes(&traced.only_span(), &expected);
    }
}

#[tokio::test]
async fn the_query_has_only_the_parameters_that_the_method_defines() {
    let traced = Traced::new();
    traced.mock.push_json(404, ERROR_BODY);
    let name = RECORDED_QUERY;
    let call = with_recorded_query(&traced.client())
        .query("undefined", "1")
        .query(format!("{name}[]"), "a b")
        .query(format!("{name}[x]"), "2")
        .query(name, "3");

    call.await.unwrap_err();

    let query = format!("{name}%5B%5D=a%20b&{name}=3");
    let path = traced.mock.last_request().uri.path().to_owned();
    let full = format!("https://api.test{path}?{query}");
    let expected = json!({ "url.query": query, "url.full": full });
    assert_attributes(&traced.only_span(), &expected);
}

async fn assert_needs_content_mode<T: std::fmt::Debug>(
    call: fn(&anthropic::Client) -> anthropic::Call<T>,
    param: &str,
) {
    for mode in [ContentMode::MetadataOnly, ContentMode::Content] {
        let traced = Traced::new();
        traced.mock.push_json(404, ERROR_BODY);
        let options = traced.options().traces(Traces::new().content_mode(mode));
        let client = traced.builder().open_telemetry(options).build().unwrap();

        call(&client).query(param, "a").await.unwrap_err();

        let (span, shown) = (traced.only_span(), mode == ContentMode::Content);
        let query = shown.then(|| format!("{param}=a"));
        assert_eq!(attribute(&span, "url.query"), json!(query));
        assert_eq!(attribute(&span, "url.full").is_string(), shown);
    }
}

#[tokio::test]
async fn a_param_that_is_content_everywhere_needs_the_content_mode() {
    assert_needs_content_mode(with_shared_content_query, SHARED_CONTENT_QUERY).await;
}

#[tokio::test]
async fn a_param_that_is_content_in_one_method_needs_the_content_mode() {
    assert_needs_content_mode(with_own_content_query, OWN_CONTENT_QUERY).await;
}

#[tokio::test]
async fn a_list_header_is_recorded_without_empty_entries() {
    let (key, header) = LIST_HEADER_ATTRIBUTE;
    let traced = Traced::new();
    traced.mock.push_json(404, ERROR_BODY);

    let call = call(&traced.client()).header(header, "a, b,");
    call.await.unwrap_err();

    assert_eq!(attribute(&traced.only_span(), key), r#"["a","b"]"#);
}

#[tokio::test]
async fn the_id_in_the_path_is_an_attribute_and_an_invalid_one_leaves_no_span() {
    let traced = Traced::new();
    traced.mock.push_json(404, ERROR_BODY);

    by_id(&traced.client(), "").await.unwrap_err();
    by_id(&traced.client(), "a b").await.unwrap_err();

    assert_eq!(attribute(&traced.only_span(), PATH_ID_ATTRIBUTE), "a b");
}

#[tokio::test]
async fn one_span_covers_every_attempt_and_describes_the_last() {
    let headers = |value| SPAN_HEADERS.map(|(_, header)| (header, value));
    let traced = Traced::new();
    traced
        .mock
        .push_response(response(500, &headers("first"), ERROR_BODY))
        .push_error(TransportError::connect("refused"))
        .push_response(response(200, &headers("last"), REPLY));

    answered(call(&traced.client()).max_retries(2))
        .await
        .unwrap();

    let span = traced.only_span();
    let expected = json!({
        "http.request.resend_count": 2,
        "http.response.status_code": 200,
        "url.path": traced.mock.last_request().uri.path(),
    });
    assert_attributes(&span, &expected);
    assert_eq!(
        SPAN_HEADERS.map(|(key, _)| attribute(&span, key)),
        SPAN_HEADERS.map(|_| "last")
    );
}

#[tokio::test]
async fn a_last_request_without_a_response_leaves_no_status_code() {
    let twice = from_fn(|request, next| async move {
        let again = try_clone(&request).unwrap();
        next.clone().run(request).await?;
        next.run(again).await
    });
    let traced = Traced::new();
    let retried = call(&traced.client()).max_retries(1);
    let resent = call(&traced.client()).max_retries(0).middleware(twice);

    for (call, status) in [(retried, 500), (resent, 200)] {
        traced.mock.push_json(status, "{}");
        traced.mock.push_error(TransportError::connect("refused"));
        call.await.unwrap_err();
    }

    assert_eq!(outcomes(&traced), ["connection_error"; 2]);
    let expected = json!({ "http.response.status_code": null, "http.request.resend_count": 1 });
    for span in traced.spans() {
        assert_attributes(&span, &expected);
    }
}

#[tokio::test]
async fn a_failed_call_has_an_error_type() {
    let reserved_key = r#"{"new":{"$serde_json::private::RawValue":1},"#;
    let odd_teapot = TEAPOT_ERROR.replacen('{', reserved_key, 1);
    let traced = Traced::new();
    let mock = &traced.mock;
    let cases = [
        (mock.push_json(418, TEAPOT_ERROR), "teapot_error", Some(418)),
        (mock.push_json(418, odd_teapot), "teapot_error", Some(418)),
        (mock.push_json(502, "<html>"), "502", Some(502)),
        (mock.push_json(200, "<html>"), "client_error", Some(200)),
        (
            mock.push_response(response(200, &[], broken_after(""))),
            "connection_error",
            Some(200),
        ),
        (
            mock.push_error(TransportError::connect("refused")),
            "connection_error",
            None,
        ),
        (mock.push_stall(), "client_timeout_error", None),
    ];

    for (_, error_type, status) in cases {
        let call = call(&traced.client()).timeout(Duration::from_secs(1));
        call.max_retries(0).await.unwrap_err();

        let span = traced.spans().pop().unwrap();
        assert_eq!(outcome(&span), error_type);
        assert_eq!(attribute(&span, "http.response.status_code"), json!(status));
    }
}

#[tokio::test]
async fn the_span_describes_what_middleware_answers_in_place_of_the_server() {
    let cached = from_fn(|_, _| async { Ok(response(200, &[], REPLY)) });
    let refused = from_fn(|_, _| async {
        let headers = SPAN_HEADERS.map(|(_, header)| (header, "refused"));
        let (head, _) = response(403, &headers, "").into_parts();
        let uri = http::Uri::from_static("/x");
        let error = ApiError::new(http::Method::GET, &uri, head.status, head.headers, "{}");
        Err(CallError::Api(error))
    });
    let failed = from_fn(|_, _| async { Err(CallError::other("failed")) });
    let traced = Traced::new();

    answered(call(&traced.client()).middleware(cached))
        .await
        .unwrap();
    call(&traced.client())
        .middleware(refused)
        .await
        .unwrap_err();
    call(&traced.client()).middleware(failed).await.unwrap_err();

    let spans = traced.spans();
    for (span, status) in spans.iter().zip([Some(200), Some(403), None]) {
        let expected = json!({
            "http.response.status_code": status,
            "http.route": SPAN_ROUTE,
            "url.path": null,
        });
        assert_attributes(span, &expected);
    }
    assert_eq!(outcomes(&traced)[1..], ["403", "client_error"]);
    assert_eq!(
        SPAN_HEADERS.map(|(key, _)| attribute(&spans[1], key)),
        SPAN_HEADERS.map(|_| "refused")
    );
}

#[tokio::test]
async fn dropping_a_call_or_a_body_that_is_under_way_leaves_the_status_unset() {
    let traced = Traced::new();
    traced
        .mock
        .push_stall()
        .push_response(response(200, &[], then_silence("{")))
        .push_response(response(200, &[], then_silence("{")));
    let client = traced.patient_client();

    assert!(poll!(call(&client).into_future()).is_pending());
    let raw = call(&client).raw().await.unwrap();
    assert!(poll!(Box::pin(raw.text())).is_pending());
    let raw = call(&client).raw().await.unwrap();
    assert!(poll!(Box::pin(raw.parse())).is_pending());

    assert_eq!(outcomes(&traced), ["unset"; 3]);
}

#[tokio::test]
async fn a_raw_response_ends_its_span_when_it_is_read_or_dropped() {
    let traced = Traced::new();
    traced.mock.push_json(200, "{}").push_json(200, "{}");

    let read = call(&traced.client()).raw().await.unwrap();
    let unread = call(&traced.client()).raw().await.unwrap();
    assert!(traced.spans().is_empty());
    read.text().await.unwrap();
    assert_eq!(outcomes(&traced), ["ok"]);
    drop(unread);

    assert_eq!(outcomes(&traced), ["ok"; 2]);
}

#[tokio::test]
async fn a_reply_without_content_is_a_success() {
    let traced = Traced::new();

    for (status, body) in [(204, ""), (200, ""), (200, "null")] {
        traced.mock.push_json(status, body);
        optional(&traced.client()).await.unwrap();
    }

    assert_eq!(outcomes(&traced), ["ok"; 3]);
}

#[tokio::test]
async fn the_span_reads_every_reply_that_the_call_reads() {
    let rest = REPLY.strip_prefix('{').unwrap().as_bytes();
    let starts = [
        b"{".as_slice(),
        b"\xef\xbb\xbf{",
        br#"{"new":"\ud83d","#,
        b"{\"new\":\"\xff\",",
        br#"{"new":{"$serde_json::private::RawValue":1},"#,
    ];
    let (key, value) = REPLY_ATTRIBUTE;

    for start in starts {
        let traced = Traced::new();
        traced.mock.push_json(200, [start, rest].concat());
        traced.mock.push_json(200, [start, rest].concat());

        call(&traced.client()).await.unwrap();
        let raw = call(&traced.client()).raw().await.unwrap();
        raw.parse().await.unwrap();

        assert_eq!(outcomes(&traced), ["ok"; 2]);
        for span in traced.spans() {
            assert_eq!(attribute(&span, key), value);
        }
    }
}

#[tokio::test]
async fn a_value_of_another_type_omits_its_attribute_alone() {
    let (key, value) = REPLY_ATTRIBUTE;
    let traced = Traced::new();
    traced.mock.push_json(200, REPLY);
    traced
        .mock
        .push_json(200, REPLY.replace(&format!("{value:?}"), "7"));

    call(&traced.client()).await.unwrap();
    call(&traced.client()).await.unwrap_err();

    let [valid, odd] = traced.spans().try_into().unwrap();
    let lost: Vec<_> = (valid.attributes.iter())
        .filter(|kv| !odd.attributes.contains(kv))
        .map(|kv| kv.key.as_str())
        .collect();
    assert_eq!(lost, [key]);
    assert_eq!(attribute(&odd, key), Value::Null);
}

#[tokio::test]
async fn an_invalid_reply_keeps_its_attributes() {
    let traced = Traced::new();
    traced.mock.push_json(200, INVALID_REPLY);

    call(&traced.client()).await.unwrap_err();

    let (key, value) = REPLY_ATTRIBUTE;
    assert_eq!(attribute(&traced.only_span(), key), value);
    assert_eq!(outcomes(&traced), ["client_error"]);
}

#[tokio::test]
async fn only_a_valid_reply_gives_the_id_of_what_was_created() {
    let traced = Traced::new();
    traced.mock.push_json(200, CREATED);
    traced.mock.push_json(200, INVALID_CREATED);

    create(&traced.client()).await.unwrap();
    create(&traced.client()).await.unwrap_err();

    let (key, id) = CREATED_ATTRIBUTE;
    let ids: Vec<_> = (traced.spans().iter())
        .map(|span| attribute(span, key))
        .collect();
    assert_eq!(ids, [json!(id), Value::Null]);
}

#[tokio::test]
async fn the_conversation_id_of_a_call_wins_and_none_is_sent() {
    let traced = Traced::new();
    let client = traced.builder().conversation_id("conv_client");
    let client = client.build().unwrap();
    let options = RequestOptions::new().conversation_id("conv_options");
    let calls = [
        (call(&client), "conv_client"),
        (call(&client).conversation_id("conv_call"), "conv_call"),
        (call(&client).options(options), "conv_options"),
    ];

    for (call, id) in calls {
        traced.mock.push_json(200, REPLY);
        answered(call).await.unwrap();

        let span = traced.spans().pop().unwrap();
        assert_eq!(attribute(&span, "gen_ai.conversation.id"), id);
        let sent = traced.mock.last_request();
        let body = String::from_utf8_lossy(&sent.body);
        assert!(!format!("{} {:?} {body}", sent.uri, sent.headers).contains(id));
    }
}

#[tokio::test]
async fn spans_hold_no_secrets_even_with_content() {
    const SECRET: &str = "hunter2";
    let traced = Traced::new();
    let content = Traces::new().content_mode(ContentMode::Content);
    let client = with_key(traced.builder(), SECRET)
        .default_header("x-gateway-token", SECRET)
        .default_query("gateway_key", SECRET)
        .open_telemetry(traced.options().traces(content))
        .max_retries(0)
        .build()
        .unwrap();
    let cookie = [("set-cookie", SECRET)];
    traced
        .mock
        .push_response(response(200, &cookie, r#"{"access_token":"hunter2"}"#))
        .push_response(response(200, &cookie, SECRET))
        .push_response(response(400, &cookie, r#"{"message":"hunter2"}"#))
        .push_error(TransportError::connect(SECRET));

    while traced.mock.remaining() > 0 {
        let call = call(&client).header("x-call-token", SECRET);
        let call = call.append_header("x-listed-token", SECRET);
        let _ = call.query("call_signature", SECRET).await;
    }

    let spans = traced.spans();
    assert_eq!(spans.len(), 4);
    assert!(!format!("{spans:?}").contains(SECRET), "{spans:#?}");
}

/// Reads the events in `body` to their end, and returns the outcome of the span.
async fn outcome_of_events(body: anthropic::transport::Body) -> String {
    use futures_util::StreamExt;

    let traced = Traced::new();
    let headers = [("content-type", "text/event-stream")];
    traced.mock.push_response(response(200, &headers, body));

    let call = open_event_feed(&traced.client()).read_timeout(Duration::from_secs(1));
    let mut events = call.await.unwrap();
    assert!(traced.spans().is_empty());
    while events.next().await.is_some() {}

    outcome(&traced.only_span())
}

#[tokio::test]
async fn a_stream_of_events_ends_its_span_with_its_body() {
    let invalid = leak(event("invalid", "{"));
    let cases = [
        // No event marks the end of this stream, so its success is unknown.
        (chunks(&[QUIET_FRAME]), "unset"),
        (chunks(&[invalid, QUIET_FRAME]), "client_error"),
        (broken_after(QUIET_FRAME), "connection_error"),
        (then_silence(QUIET_FRAME), "client_timeout_error"),
    ];

    for (body, expected) in cases {
        assert_eq!(outcome_of_events(body).await, expected);
    }
}

#[tokio::test]
async fn an_error_event_gives_the_error_type() {
    let error = |data| format!("event: {ERROR_EVENT}\ndata: {data}\n\n");
    let cases = [
        (error(TEAPOT_ERROR), "teapot_error"),
        (event("invalid", "{") + &error(TEAPOT_ERROR), "teapot_error"),
        (error("no"), "client_error"),
    ];

    for (body, expected) in cases {
        assert_eq!(outcome_of_events(body.into()).await, expected);
    }
}

#[tokio::test]
async fn a_stream_of_lines_ends_its_span_with_its_body() {
    use futures_util::StreamExt;

    let line = leak(format!("{JSONL_LINE}\n"));
    let traced = Traced::new();

    for body in [chunks(&[line]), broken_after(line)] {
        traced.mock.push_response(response(200, &[], body));
        open_jsonl(&traced.client()).await.unwrap().count().await;
    }
    traced.mock.push_response(response(200, &[], line));
    drop(open_jsonl(&traced.client()).await.unwrap());

    assert_eq!(outcomes(&traced), ["ok", "connection_error", "unset"]);
}

#[tokio::test]
async fn a_download_ends_its_span_with_its_body() {
    let traced = Traced::new();
    traced.mock.push_response(response(200, &[], "bytes"));

    let file = open_download(&traced.client()).await.unwrap();
    assert!(traced.spans().is_empty());
    file.bytes().await.unwrap();

    assert_eq!(outcomes(&traced), ["ok"]);
}
