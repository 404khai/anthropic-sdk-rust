// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

#![allow(dead_code)] // not every API has each kind of method

use std::sync::{Arc, OnceLock};

use anthropic::{
    Call, CallError, Client, HeaderMap, RequestOptions,
    error::RequestError,
    middleware::from_fn,
    streaming::{ByteStream, JsonlStream},
};

pub fn test_client() -> Client {
    let base_url =
        std::env::var("TEST_API_BASE_URL").unwrap_or_else(|_| "http://127.0.0.1:4010".to_string());
    Client::builder()
        .api_key("mock-server-test-key")
        .base_url(base_url)
        .build()
        .expect("a client")
}

/// A client for a test that needs the mock server, or `None` to skip it.
pub fn mock_client() -> Option<Client> {
    if std::env::var("SKIP_MOCK_TESTS").is_ok_and(|skip| skip == "true") {
        return None;
    }
    assert!(
        std::env::var_os("TEST_API_BASE_URL").is_some()
            || std::net::TcpStream::connect("127.0.0.1:4010").is_ok(),
        "no mock server at 127.0.0.1:4010: start one with ./scripts/mock --daemon (./scripts/test does), set TEST_API_BASE_URL, or skip these tests with SKIP_MOCK_TESTS=true",
    );
    Some(test_client())
}

/// The query by which the mock tells the operations at one path apart.
pub fn route(pairs: &[(&str, &str)]) -> RequestOptions {
    let options = RequestOptions::new();
    pairs.iter().fold(options, |options, (name, value)| {
        options.query(*name, *value)
    })
}

/// Returns the headers that a call would send, without sending it.
pub async fn headers_of<T>(call: Call<T>) -> HeaderMap {
    let seen = Arc::new(OnceLock::new());
    let record = seen.clone();
    let stop = from_fn(move |request, _next| async move {
        record.get_or_init(|| request.headers().clone());
        Err(CallError::other("not sent"))
    });
    assert!(call.middleware(stop).await.is_err());
    seen.get().expect("the call reached the middleware").clone()
}

pub async fn assert_has_lines<T>(lines: JsonlStream<T>) {
    let lines: Vec<T> = lines.try_collect().await.unwrap();
    assert!(!lines.is_empty());
}

pub async fn assert_has_bytes(download: ByteStream) {
    assert!(!download.bytes().await.unwrap().is_empty());
}

#[track_caller]
pub fn assert_refuses_empty<T>(param: &str, result: Result<T, CallError>) {
    match result {
        Err(CallError::Request(error)) => {
            assert!(
                matches!(&error, RequestError::InvalidPathParam { name, .. } if name == param),
                "{error:?}"
            );
        }
        Err(other) => panic!("expected an invalid path parameter, got {other}"),
        Ok(_) => panic!("an empty path parameter was sent"),
    }
}
