// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Headers and query parameters.

use anthropic::{Client, RequestOptions};

use super::*;

#[tokio::test]
async fn default_headers_are_sent_exactly() {
    let (base_url, handle) = serve(vec![bad_request()]);
    let client = wire_client(&base_url, 0);
    let _ = call(&client).await;
    let recorded = finish(handle).await;
    assert_eq!(recorded.len(), 1);
    let request = &recorded[0];
    let credential = (CREDENTIAL_HEADER, as_sent("wire-test-key"));
    for (name, value) in DEFAULT_HEADERS.iter().chain([&credential]) {
        assert_eq!(request.header_values(name), [*value], "{name}");
    }
    let timeout = Client::DEFAULT_TIMEOUT.as_secs().to_string();
    for (name, value) in [
        ("x-stainless-lang", "rust"),
        ("x-stainless-package-version", env!("CARGO_PKG_VERSION")),
        ("x-stainless-runtime", "rust"),
        (
            "x-stainless-runtime-version",
            env!("STAINLESS_RUNTIME_VERSION"),
        ),
        ("x-stainless-retry-count", "0"),
        ("x-stainless-timeout", &timeout),
    ] {
        assert_eq!(
            request.header_values(name),
            Some(value).as_slice(),
            "{name}"
        );
    }
    for name in ["x-stainless-os", "x-stainless-arch"] {
        assert_eq!(request.header(name).map(|_| name), Some(name));
    }
    assert_eq!(request.header_values("content-type"), ["application/json"]);
    // A buffered body goes out with its exact length, not chunked.
    let length = request.body.len().to_string();
    assert_eq!(request.header_values("content-length"), [length.as_str()]);
    assert_eq!(request.header("transfer-encoding"), None);
}

#[tokio::test]
async fn removed_headers_and_query_pairs_are_not_sent() {
    let (base_url, handle) = serve(vec![bad_request(), bad_request(), bad_request()]);
    let client = builder_with_key("wire-test-key")
        .base_url(&base_url)
        .default_header("x-team", "a")
        .default_query("k", "v")
        .remove_default_header("User-Agent")
        .max_retries(0)
        .build()
        .expect("client");
    let _ = call(&client).await;
    let less = RequestOptions::new()
        .header("x-mine", "1")
        .remove_header("X-Team")
        .remove_header("x-mine")
        .remove_header("content-type")
        .remove_query("k");
    let _ = call(&client).options(less.clone()).await;
    let again = less
        .header("x-team", "b")
        .header("user-agent", "mine/1")
        .query("k", "w");
    let _ = call(&client).options(again).await;

    let sent = finish(handle).await;
    let k = |request: &Recorded| {
        let pair = request
            .query_pairs()
            .into_iter()
            .find(|(name, _)| name == "k");
        pair.map(|(_, value)| value)
    };
    assert_eq!(sent[0].header("user-agent"), None);
    assert_eq!(sent[0].header("x-team"), Some("a"));
    assert_eq!(k(&sent[0]).as_deref(), Some("v"));
    for name in ["user-agent", "x-team", "x-mine", "content-type"] {
        assert_eq!(sent[1].header(name), None, "{name}");
    }
    assert_eq!(k(&sent[1]), None);
    assert_eq!(sent[2].header("x-team"), Some("b"));
    assert_eq!(sent[2].header("user-agent"), Some("mine/1"));
    assert_eq!(k(&sent[2]).as_deref(), Some("w"));
}

#[tokio::test]
async fn user_headers_are_sent_once_with_the_user_value() {
    let (base_url, handle) = serve(vec![bad_request()]);
    let client = wire_client(&base_url, 0);
    let options = RequestOptions::new()
        .header("user-agent", "my-app/1.0")
        .header(VERSION_HEADER, "2099-01-01")
        .header(CREDENTIAL_HEADER, "override-key")
        .header("content-type", "application/vnd.wire-test+json")
        .header("X-Custom-CASE", "kept");
    let _ = call(&client).options(options).await;
    let recorded = finish(handle).await;
    for (name, value) in [
        ("user-agent", "my-app/1.0"),
        (VERSION_HEADER, "2099-01-01"),
        (CREDENTIAL_HEADER, "override-key"),
        ("content-type", "application/vnd.wire-test+json"),
        ("x-custom-case", "kept"),
    ] {
        assert_eq!(recorded[0].header_values(name), [value], "{name}");
    }
}

#[tokio::test]
async fn per_request_query_is_appended_and_encoded() {
    let (base_url, handle) = serve(vec![bad_request()]);
    let client = wire_client(&base_url, 0);
    let options = RequestOptions::new()
        .query("plain", "v")
        .query("needs encoding", "a&b=c/é");
    let _ = call(&client).options(options).await;
    let recorded = finish(handle).await;
    let query = recorded[0].query().expect("a query string");
    let pairs: Vec<&str> = query.split('&').collect();
    assert!(pairs.contains(&"plain=v"), "{query}");
    assert!(
        pairs.contains(&"needs%20encoding=a%26b%3Dc%2F%C3%A9"),
        "{query}"
    );
}
