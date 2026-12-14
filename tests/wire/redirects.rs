// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Redirects.

use super::*;

#[tokio::test]
async fn a_same_origin_redirect_is_followed_with_the_request_intact() {
    let (base_url, handle) = serve(vec![
        redirect(307, "/moved/here?via=redirect"),
        bad_request(),
    ]);
    let client = wire_client(&base_url, 2);
    let err = call(&client)
        .await
        .expect_err("the followed hop answers 400");
    assert_eq!(status_of(&err), Some(400));
    let recorded = finish(handle).await;
    assert_eq!(recorded.len(), 2);
    assert_eq!(recorded[1].target, "/moved/here?via=redirect");
    assert_eq!(recorded[1].method, recorded[0].method);
    assert_eq!(recorded[1].body, recorded[0].body);
    assert_eq!(
        recorded[1].header(CREDENTIAL_HEADER),
        Some(as_sent("wire-test-key"))
    );
    assert_eq!(
        recorded[1].header(VERSION_HEADER),
        recorded[0].header(VERSION_HEADER)
    );
    assert_eq!(
        recorded[1].header("content-type"),
        recorded[0].header("content-type")
    );
    // A redirect is not a retry.
    assert_eq!(recorded[0].header("x-stainless-retry-count"), Some("0"));
    assert_eq!(recorded[1].header("x-stainless-retry-count"), Some("0"));
}

#[tokio::test]
async fn userinfo_in_a_location_is_not_turned_into_credentials() {
    // reqwest would make an authorization header of it.
    let (elsewhere, target) = serve(vec![bad_request()]);
    let host = elsewhere.trim_start_matches("http://");
    let location = format!("http://planted:secret@{host}/v1/landed");
    let (base_url, origin) = serve(vec![redirect(302, &location)]);
    let client = wire_client(&base_url, 0);
    let err = call(&client).await.expect_err("the target answers 400");
    assert_eq!(status_of(&err), Some(400));
    assert_eq!(origin.join().expect("origin thread").len(), 1);
    let landed = target.join().expect("target thread");
    assert_eq!(landed.len(), 1);
    assert_eq!(landed[0].target, "/v1/landed");
    assert_eq!(landed[0].header("authorization"), None);
    assert_eq!(landed[0].header(CREDENTIAL_HEADER), None);
}

#[tokio::test]
async fn transport_errors_name_the_url_without_its_query() {
    // reqwest's own text has the whole URL.
    let dead = "http://127.0.0.1:1";
    let client = builder_with_key("wire-test-key")
        .base_url(dead)
        .default_query("key", "QUERYSECRET")
        .max_retries(0)
        .build()
        .expect("client");
    let err = call(&client)
        .query("sig", "SIGSECRET")
        .await
        .expect_err("nothing listens there");
    assert!(err.is_connect(), "got {err:?}");
    let text = format!("{err} || {err:?}");
    assert!(
        !text.contains("QUERYSECRET") && !text.contains("SIGSECRET"),
        "{text}"
    );
    // …and the same for a followed hop that dies.
    let location = format!("{dead}/v1/away?sig=SIGSECRET#frag");
    let (base_url, origin) = serve(vec![redirect(307, &location)]);
    let err = call(&wire_client(&base_url, 0))
        .await
        .expect_err("the hop's target is dead");
    assert!(err.is_connect(), "got {err:?}");
    let text = format!("{err} || {err:?}");
    assert!(text.contains("/v1/away"), "{text}");
    assert!(
        !text.contains("SIGSECRET") && !text.contains("frag"),
        "{text}"
    );
    assert_eq!(origin.join().expect("origin thread").len(), 1);
}

#[cfg(feature = "reqwest-0_13")]
#[tokio::test]
async fn a_reqwest_client_that_follows_a_redirect_fails_the_call_unretried() {
    let (elsewhere, _) = serve(vec![ok()]);
    let (base_url, _) = serve(vec![redirect(302, &elsewhere)]);
    let client = builder_with_key("wire-test-key")
        .base_url(&base_url)
        .http_client(anthropic::transport::reqwest::Client::new())
        .build()
        .expect("client");
    let err = call(&client).await.expect_err("another host answered");
    assert!(err.to_string().contains("Policy::none"), "{err:?}");
    assert!(!err.is_retryable());
}

#[cfg(feature = "reqwest-0_13")]
#[tokio::test]
async fn a_configured_reqwest_client_cannot_take_over_redirect_handling() {
    use anthropic::transport::{ReqwestClient, reqwest};
    let script: Vec<Exchange> = (0..11).map(|_| redirect(302, "/loop")).collect();
    let (base_url, handle) = serve(script);
    let transport =
        ReqwestClient::configure(|builder| builder.redirect(reqwest::redirect::Policy::limited(5)))
            .expect("TLS backend available");
    let client = builder_with_key("wire-test-key")
        .base_url(&base_url)
        .max_retries(2)
        .http_client(transport)
        .build()
        .expect("client");
    let err = call(&client).await.expect_err("the chain never ends");
    assert!(is_refused(&err, "TooManyRedirects"), "got {err:?}");
    assert_eq!(finish(handle).await.len(), 11);
}
