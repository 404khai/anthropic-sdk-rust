// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! CallError statuses.

use super::*;
use anthropic::error::ApiErrorKind;

#[tokio::test]
async fn non_2xx_maps_to_a_typed_api_error_with_a_complete_message() {
    let (base_url, handle) = serve(vec![
        Exchange::new(400, ERROR_BODY).header(REQUEST_ID_HEADER, "req_wire_1"),
    ]);
    let client = wire_client(&base_url, 0);
    let err = call(&client).await.expect_err("scripted 400");
    let api = api_error(&err);
    assert_eq!(api.status(), 400);
    assert_eq!(api.request_id(), Some("req_wire_1"));
    assert!(
        api.error_type()
            .is_some_and(|t| t == "invalid_request_error")
    );
    assert_eq!(api.message(), Some("wire test boom"));
    assert_eq!(api.kind(), ApiErrorKind::BadRequest);
    let id = "request_id: req_wire_1, ";
    let path = api.path();
    assert_eq!(
        err.to_string(),
        format!("400 wire test boom ({id}path: {path}, type: invalid_request_error)")
    );
    // It prints what the ApiError prints, and so does not chain it.
    assert_eq!(err.to_string(), api.to_string());
    assert!(std::error::Error::source(&err).is_none());
    drop(client);
    let recorded = finish(handle).await;
    assert_eq!(recorded.len(), 1);
    // The request that failed.
    let url = format!("{base_url}{}", recorded[0].target);
    assert_eq!(api.method().as_str(), recorded[0].method);
    assert_eq!(api.url(), url);
    assert_eq!(path, recorded[0].path());
}

#[tokio::test]
async fn an_error_shows_its_path_without_query_or_fragment() {
    for target in ["/x?token=hunter2", "/x#hunter2"] {
        let (base_url, _) = serve(vec![bad_request()]);
        let client = wire_client(&base_url, 0);
        let err = client.get::<u32>(target).await.expect_err(target);
        assert_eq!(api_error(&err).path(), "/x");
        assert!(!format!("{err:?}").contains("hunter2"), "{err:?}");
    }
}

#[tokio::test]
async fn an_error_that_is_no_object_is_shown_and_classified_by_status() {
    for body in [
        r#"{"error":"text"}"#,
        r#"{"error":["a list"]}"#,
        r#"{"error":null}"#,
    ] {
        let (base_url, _) = serve(vec![Exchange::new(400, body)]);
        let err = call(&wire_client(&base_url, 0)).await.expect_err(body);
        let api = api_error(&err);
        assert!(
            api.kind() == ApiErrorKind::BadRequest && api.message().is_none(),
            "{body}"
        );
        let printed = format!("400 {body} (path: {})", api.path());
        assert_eq!(err.to_string(), printed);
    }
}

#[tokio::test]
async fn only_the_error_envelope_is_a_typed_body() {
    let envelope = r#"{"type":"error","error":{"type":"invalid_request_error","message":"x"},"request_id":"x"}"#;
    let bodies = [envelope, "<html></html>", ""];
    let script = bodies.map(|body| Exchange::new(400, body));
    let (base_url, handle) = serve(script.into());
    let client = wire_client(&base_url, 0);
    for body in bodies {
        let err = call(&client).await.expect_err("scripted 400");
        assert_eq!(api_error(&err).raw_body(), body);
        assert_eq!(api_error(&err).body().is_some(), body == envelope, "{body}");
    }
    assert_eq!(finish(handle).await.len(), 3);
}
