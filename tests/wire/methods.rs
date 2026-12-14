// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Behaviour that only some kinds of methods have.
#![allow(unused_imports)] // not every API has each kind

use std::{
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

use anthropic::{CallError, middleware::from_fn, transport::TransportError};

use super::*;

#[tokio::test]
async fn a_methods_own_params_sit_between_client_defaults_and_per_request_options() {
    let ((header, header_value), (query, query_value)) = (HEADER_PARAM, QUERY_PARAM);
    let (base_url, handle) = serve(vec![bad_request(), bad_request()]);
    let client = builder_with_key("wire-test-key")
        .base_url(&base_url)
        .max_retries(0)
        .default_header(header, "from-client")
        .default_query(query, "from-client")
        .build()
        .expect("client");
    let _ = with_header_and_query_params(&client).await;
    let _ = with_header_and_query_params(&client)
        .header(header, "from-options")
        .query(query, "from-options")
        .await;

    let recorded = finish(handle).await;
    assert_eq!(recorded.len(), 2);
    let in_query = |request: &Recorded| -> Vec<String> {
        let pairs = request.query_pairs().into_iter();
        pairs
            .filter(|(name, _)| name == query)
            .map(|(_, value)| value)
            .collect()
    };
    assert_eq!(recorded[0].header_values(header), [header_value]);
    assert_eq!(in_query(&recorded[0]), [query_value]);
    assert_eq!(recorded[1].header_values(header), ["from-options"]);
    assert_eq!(in_query(&recorded[1]), ["from-options"]);
}

#[tokio::test]
async fn a_header_param_does_not_let_a_default_content_type_through() {
    let (base_url, handle) = serve(vec![bad_request()]);
    let client = builder_with_key("wire-test-key")
        .base_url(&base_url)
        .max_retries(0)
        .default_header("content-type", "text/csv")
        .build()
        .expect("client");
    let _ = with_header_and_query_params(&client).json_body(&1).await;
    let recorded = finish(handle).await;
    assert_eq!(
        recorded[0].header_values("content-type"),
        ["application/json"]
    );
}

#[tokio::test]
async fn body_extra_field_wins_on_the_wire() {
    let (base_url, handle) = serve(vec![bad_request()]);
    let client = wire_client(&base_url, 0);
    let _ = with_body_param_replaced_by(&client, "mine").await;
    let recorded = finish(handle).await;
    let body: serde_json::Value = serde_json::from_str(&recorded[0].body).expect("a JSON body");
    assert_eq!(body[BODY_PARAM], "mine");
    let keys = top_level_keys(&recorded[0].body);
    assert_eq!(
        keys.iter().filter(|key| *key == BODY_PARAM).count(),
        1,
        "{keys:?}"
    );
}

/// The keys of a JSON object body in wire order, duplicates included.
fn top_level_keys(body: &str) -> Vec<String> {
    struct Keys;
    impl<'de> serde::de::Visitor<'de> for Keys {
        type Value = Vec<String>;
        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("a JSON object")
        }
        fn visit_map<A: serde::de::MapAccess<'de>>(
            self,
            mut map: A,
        ) -> Result<Vec<String>, A::Error> {
            let mut keys = Vec::new();
            while let Some((key, _value)) = map.next_entry::<String, serde::de::IgnoredAny>()? {
                keys.push(key);
            }
            Ok(keys)
        }
    }
    serde::Deserializer::deserialize_map(&mut serde_json::Deserializer::from_str(body), Keys)
        .expect("JSON object request body")
}

#[tokio::test]
async fn a_request_that_could_be_applied_twice_is_sent_again_only_after_a_429() {
    for (status, requests) in [(500, 1), (429, 2)] {
        let refusal = |_| busy(status);
        let (base_url, handle) = serve((0..requests).map(refusal).collect());
        let client = wire_client(&base_url, 1);
        let err = unsafe_to_repeat(&client)
            .await
            .expect_err("scripted errors");
        assert_eq!(status_of(&err), Some(status));
        assert_eq!(err.is_retryable(), status == 429);
        assert_eq!(finish(handle).await.len(), requests);
    }

    // Nor is one whose answer breaks off, which was applied.
    let (base_url, handle) = serve_steps(vec![Step::Chunked {
        status: 200,
        headers: &[("content-type", "application/json")],
        chunks: &[r#"{"id": "cut-"#],
        gap: Duration::ZERO,
        complete: false,
    }]);
    let client = wire_client(&base_url, 1);
    let err = unsafe_to_repeat(&client)
        .await
        .expect_err("a body cut short");
    assert!(
        matches!(&err, CallError::Connection(e) if e.is_incomplete_body()) && !err.is_retryable(),
        "{err:?}"
    );
    assert_eq!(finish(handle).await.len(), 1);
}

#[derive(Debug)]
struct CausedBy(CallError);

impl std::fmt::Display for CausedBy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("not today")
    }
}

impl std::error::Error for CausedBy {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

#[tokio::test(start_paused = true)]
async fn an_unsafe_request_is_retried_after_a_middleware_error_only_if_not_applied() {
    type Make = fn() -> CallError;
    let cases: [(&str, Make, usize); 4] = [
        ("retryable", || CallError::retryable("busy"), 2),
        (
            "caused by no connection",
            || CallError::other(CausedBy(TransportError::connect("refused").into())),
            2,
        ),
        (
            "caused by a broken connection",
            || CallError::other(CausedBy(TransportError::io("reset").into())),
            1,
        ),
        (
            "retryable, and caused by a broken connection",
            || CallError::retryable(CausedBy(TransportError::io("reset").into())),
            1,
        ),
    ];
    for (name, make, expected) in cases {
        let attempts = Arc::new(AtomicUsize::new(0));
        let count = attempts.clone();
        let client = wire_client("http://127.0.0.1:9", 1)
            .to_builder()
            .middleware(from_fn(move |_request, _next| {
                count.fetch_add(1, Ordering::SeqCst);
                async move { Err(make()) }
            }))
            .build()
            .expect("client");
        let err = unsafe_to_repeat(&client).await.expect_err(name);
        assert_eq!(
            (attempts.load(Ordering::SeqCst), err.is_retryable()),
            (expected, expected > 1),
            "{name}"
        );
    }
}

#[tokio::test]
async fn an_empty_answer_is_none_where_a_method_returns_an_option() {
    let answer = |status, body| Exchange::new(status, body);
    let (base_url, handle) = serve(vec![answer(200, ""), answer(204, ""), answer(200, "null")]);
    let client = wire_client(&base_url, 0);
    for _ in 0..3 {
        assert!(optional(&client).await.expect("an answer").is_none());
    }
    assert_eq!(finish(handle).await.len(), 3);
}
