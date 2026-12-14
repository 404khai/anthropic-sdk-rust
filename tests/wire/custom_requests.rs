// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Requests to endpoints that have no method: `Client::get`, `Client::post` and the other verbs.

use anthropic::{
    CallError, Method,
    streaming::{ByteStream, EventStream, JsonlStream},
};
use serde_json::{Value, json};

use crate::support::*;

const OK_JSON: &[(&str, &str)] = &[
    ("content-type", "application/json"),
    (REQUEST_ID_HEADER, "req_custom_1"),
];

fn ok(body: &str) -> Exchange {
    Exchange::new(200, body).headers(OK_JSON)
}

#[derive(Debug, serde::Deserialize, PartialEq)]
struct Widget {
    id: String,
    size: u32,
}

#[tokio::test]
async fn get_sends_method_target_headers_and_credentials_and_parses_the_named_type() {
    let (base_url, server) = serve(vec![ok(r#"{"id":"w_1","size":3,"newer_field":true}"#)]);
    let client = wire_client(&base_url, 0);
    let widget: Widget = client
        .get("/v1/widgets/w_1?expand=all")
        .query("tag", "a b&c")
        .query("tag", "d")
        .header("X-Example-Feature", "first")
        .header("x-example-feature", "widgets-2099-01-01")
        .await
        .expect("typed body");
    assert_eq!(
        widget,
        Widget {
            id: "w_1".into(),
            size: 3
        }
    );

    let recorded = server.join().unwrap();
    assert_eq!(recorded.len(), 1);
    let r = &recorded[0];
    assert_eq!(r.method, "GET");
    assert_eq!(r.path(), "/v1/widgets/w_1");
    assert!(
        r.target.starts_with("/v1/widgets/w_1?expand=all&"),
        "the path's own query is sent as written, first: {}",
        r.target
    );
    assert_eq!(
        r.query_pairs(),
        [("expand", "all"), ("tag", "a b&c"), ("tag", "d")]
            .map(|(n, v)| (n.to_string(), v.to_string())),
        "then the query() pairs, form-encoded, in order, repeats kept"
    );
    assert_eq!(
        r.header(CREDENTIAL_HEADER),
        Some(as_sent("wire-test-key")),
        "the client's credential"
    );
    assert!(
        r.header(VERSION_HEADER).is_some(),
        "the client's default headers"
    );
    assert_eq!(
        r.header_values("x-example-feature"),
        ["widgets-2099-01-01"],
        "header() is last-wins per name"
    );
    assert_eq!(r.header("accept"), Some(ACCEPT));
    assert!(
        r.body.is_empty() && r.header("content-type").is_none(),
        "no body, no content type"
    );
}

#[tokio::test]
async fn a_method_that_has_no_body_can_be_given_one() {
    let (base_url, server) = serve(vec![ok("1"), ok("1")]);
    let client = wire_client(&base_url, 0);
    for call in [client.get::<Value>("/x"), client.delete("/x")] {
        call.json_body(&[1]).await.expect("sent");
    }
    for request in server.join().unwrap() {
        assert_eq!(request.body, "[1]", "{}", request.method);
        assert_eq!(request.header("content-type"), Some("application/json"));
    }
}

#[tokio::test]
async fn an_empty_body_is_unit_or_none_and_fails_other_types() {
    let no_content = || Exchange::new(204, "");
    let (base_url, server) = serve(vec![no_content(), no_content(), no_content()]);
    let client = wire_client(&base_url, 0);
    client
        .delete::<()>("/v1/widgets/w_1")
        .await
        .expect("unit from an empty body");
    let none: Option<Widget> = client
        .delete("/v1/widgets/w_1")
        .await
        .expect("None from an empty body");
    assert_eq!(none, None);
    let err = client
        .delete::<Widget>("/v1/widgets/w_1")
        .await
        .expect_err("a struct cannot come from an empty body");
    assert!(
        matches!(&err, CallError::Decode(e) if e.raw_body().is_empty()),
        "{err:?}"
    );
    assert!(
        err.to_string()
            .contains("the response body is empty; to accept an empty body"),
        "{err}"
    );
    assert_eq!(server.join().unwrap().len(), 3);
}

#[tokio::test]
async fn an_error_status_is_error_api_and_the_envelope_is_available_on_success() {
    let (base_url, server) = serve(vec![
        Exchange::new(404, ERROR_BODY).header(REQUEST_ID_HEADER, "req_missing"),
        ok(r#"{"id":"w_3","size":9}"#),
    ]);
    let client = wire_client(&base_url, 0);
    let err = client.get::<Value>("/v1/nope").await.expect_err("404");
    let api = api_error(&err);
    assert_eq!(api.status(), 404);
    assert_eq!(api.request_id(), Some("req_missing"));

    let response = client
        .get::<Widget>("/v1/widgets/w_3")
        .raw()
        .await
        .expect("envelope");
    assert_eq!(response.status(), 200);
    assert_eq!(response.request_id(), Some("req_custom_1"));
    assert_eq!(response.header("content-type"), Some("application/json"));
    assert_eq!(response.parse().await.expect("the typed body").size, 9);
    assert_eq!(server.join().unwrap().len(), 2);
}

#[tokio::test]
async fn any_method_reaches_the_wire_including_extension_methods() {
    let (base_url, server) = serve(vec![ok("{}"), ok("{}")]);
    let client = wire_client(&base_url, 0);
    let _: Value = client
        .request(Method::OPTIONS, "/v1/widgets")
        .await
        .unwrap();
    let _: Value = client
        .request(Method::from_bytes(b"QUERY").unwrap(), "/v1/widgets")
        .json_body(&json!({ "filter": "size > 2" }))
        .await
        .unwrap();
    let recorded = server.join().unwrap();
    assert_eq!(recorded[0].method, "OPTIONS");
    assert_eq!(recorded[1].method, "QUERY");
    assert_eq!(recorded[1].body, r#"{"filter":"size > 2"}"#);
}

#[tokio::test]
async fn an_absolute_url_is_sent_as_is_and_a_bad_one_is_refused() {
    let (base_url, server) = serve(vec![ok("{}"), ok("{}")]);
    let client = wire_client(&base_url, 0);

    // As the API hands them back (a results URL, a signed download link).
    let signed = format!("{base_url}/v1/files/f_1/content?sig=a%2Bb%2F%3D&exp=17");
    let _: Value = client.get(&signed).await.expect("same origin");

    let host_port = base_url.trim_start_matches("http://");
    for (target, why) in [
        (
            format!("http://user:pw@{host_port}/v1/x"),
            "credentials embedded in a URL",
        ),
        (
            "ftp://files.example.test/x".to_string(),
            "not an absolute http:// or https:// URL",
        ),
    ] {
        let err = client.get::<Value>(&target).await.expect_err(&target);
        assert!(is_refused(&err, "InvalidUrl"), "{target}: {err:?}");
        let shown = err.to_string();
        assert!(shown.contains(why), "{target}: {shown}");
        assert!(
            !shown.contains("pw") && !shown.contains('?'),
            "the URL in the error is reduced: {shown}"
        );
        assert!(!err.is_connect() && !err.is_timeout());
    }

    let _: Value = client.get("/v1/after").await.unwrap();
    let recorded = server.join().unwrap();
    assert_eq!(
        recorded.len(),
        2,
        "the refused requests never reached the server"
    );
    assert_eq!(
        recorded[0].target, "/v1/files/f_1/content?sig=a%2Bb%2F%3D&exp=17",
        "the signed query byte for byte"
    );
    assert_eq!(
        recorded[0].header(CREDENTIAL_HEADER),
        Some(as_sent("wire-test-key"))
    );
    assert_eq!(recorded[1].path(), "/v1/after");
}

#[tokio::test]
async fn streams_open_through_the_builder_with_the_matching_accept_header() {
    let (base_url, server) = serve(vec![
        Exchange::new(
            200,
            [r#"{"n":1}"#, r#"{"n":2}"#]
                .map(|data| event("widget_delta", data))
                .concat(),
        )
        .header("content-type", "text/event-stream"),
        Exchange::new(200, "{\"n\":1}\n{\"n\":2}\n{\"n\":3}\n")
            .header("content-type", "application/x-jsonl"),
        Exchange::new(200, "%PDF-1.7 not really").headers(&[
            ("content-type", "application/pdf"),
            (REQUEST_ID_HEADER, "req_dl"),
        ]),
    ]);
    let client = wire_client(&base_url, 0);

    let mut events = client
        .post::<EventStream<Value>>("/v1/widgets/stream")
        .json_body(&json!({ "stream": true }))
        .await
        .expect("event stream opens");
    let mut seen = Vec::new();
    while let Some(event) = events.try_next().await.expect("event") {
        seen.push(event["n"].as_u64().unwrap());
    }
    assert_eq!(seen, [1, 2]);

    let mut lines = client
        .get::<JsonlStream<Value>>("/v1/widgets/export")
        .await
        .expect("jsonl opens");
    let mut count = 0;
    while let Some(line) = lines.try_next().await.expect("line") {
        count += line["n"].as_u64().unwrap();
    }
    assert_eq!(count, 6);

    let download = client
        .get::<ByteStream>("/v1/widgets/w_1/render")
        .await
        .expect("download opens");
    assert_eq!(download.content_type(), Some("application/pdf"));
    assert_eq!(download.request_id(), Some("req_dl"));
    assert_eq!(download.bytes().await.expect("body"), "%PDF-1.7 not really");

    let recorded = server.join().unwrap();
    assert_eq!(recorded[0].header("accept"), Some("text/event-stream"));
    assert_eq!(recorded[0].body, r#"{"stream":true}"#);
    assert_eq!(recorded[1].header("accept"), Some("application/x-jsonl"));
    assert_eq!(recorded[2].header("accept"), Some("*/*"));
}
