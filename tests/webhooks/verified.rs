// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Deliveries that are signed here, without the SDK.

use anthropic::error::{SignatureError, WebhookError, WebhookKeyError};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use hmac::{KeyInit as _, Mac as _};

use super::*;

const PAYLOAD: &str = "{\"id\":\"whe_0f1e2d3c4b5a69788796a5b4c3d2e1f0\",\"created_at\":\"2026-03-15T10:00:00Z\",\"data\":{\"id\":\"sesn_011CZkZAtmR3yMPDzynEDxu7\",\"organization_id\":\"org_011CZkZZAe0sMna4vkBdtrfx\",\"session_id\":\"sesn_011CZkZAtmR3yMPDzynEDxu7\",\"type\":\"session.status_idled\",\"workspace_id\":\"wrkspc_011CZkZaBF1tNoB5wlCeusgy\"},\"type\":\"event\"}";
// Made-up keys, not secrets.
const KEY: &str = concat!("whsec_", "dGhlLXRlc3Qtc2lnbmluZy1rZXktMDAw");
const OTHER_KEY: &str = concat!("whsec_", "YW5vdGhlci1zaWduaW5nLWtleS0wMDAw");

fn now() -> u64 {
    let since_epoch = std::time::UNIX_EPOCH.elapsed();
    since_epoch.expect("it is after 1970").as_secs()
}

/// The headers of a delivery.
fn signed(key: &str, timestamp: u64, payload: &[u8]) -> Vec<(String, String)> {
    let key = STANDARD.decode(&key["whsec_".len()..]).expect("base64");
    let id = "msg_test";
    let mut mac = hmac::Hmac::<sha2::Sha256>::new_from_slice(&key).expect("any length");
    mac.update(format!("{id}.{timestamp}.").as_bytes());
    mac.update(payload);
    let signature = STANDARD.encode(mac.finalize().into_bytes());
    vec![
        ("webhook-id".to_owned(), id.to_owned()),
        ("webhook-timestamp".to_owned(), timestamp.to_string()),
        ("webhook-signature".to_owned(), format!("v1,{signature}")),
    ]
}

fn client_with(key: Option<&str>) -> Client {
    let builder = builder_with_key("sk-test");
    offline(match key {
        Some(key) => builder.webhook_key(key),
        None => builder,
    })
}

fn signature(error: &WebhookError) -> &SignatureError {
    match error {
        WebhookError::Signature(error) => error,
        other => panic!("{other:?}"),
    }
}

/// Checks a delivery of `PAYLOAD`.
fn check(client: &Client, headers: &[(String, String)]) -> Result<(), SignatureError> {
    let resource = client.beta().webhooks();
    resource.verify_signature(PAYLOAD, headers)
}

/// [`check`], with a key for this call.
fn check_with(
    client: &Client,
    key: &str,
    headers: &[(String, String)],
) -> Result<(), SignatureError> {
    let resource = client.beta().webhooks().key(key);
    resource.verify_signature(PAYLOAD, headers)
}

/// Checks and decodes a delivery.
fn read(client: &Client, payload: &[u8], headers: &[(String, String)]) -> Result<(), WebhookError> {
    let resource = client.beta().webhooks();
    resource.verify(payload, headers).map(drop)
}

#[test]
fn a_signed_delivery_verifies_and_decodes_to_the_typed_event() {
    let client = client_with(Some(KEY));
    let headers = signed(KEY, now(), PAYLOAD.as_bytes());
    let resource = client.beta().webhooks();
    let event = resource.verify(PAYLOAD, &headers);
    assert_decoded(
        &event.expect("a correctly signed delivery verifies"),
        PAYLOAD,
    );
    let map: http::HeaderMap = headers
        .iter()
        .map(|(n, v)| {
            (
                n.parse::<http::HeaderName>().unwrap(),
                v.parse::<http::HeaderValue>().unwrap(),
            )
        })
        .collect();
    resource
        .verify_signature(PAYLOAD, &map)
        .expect("the check alone accepts the same delivery");
}

#[test]
fn the_payload_must_be_the_exact_signed_bytes() {
    let client = client_with(Some(KEY));
    let headers = signed(KEY, now(), PAYLOAD.as_bytes());
    let mut tampered = PAYLOAD.as_bytes().to_vec();
    tampered[1] ^= 0x01;
    for payload in [&tampered[..], format!("{PAYLOAD}\n").as_bytes()] {
        let err = read(&client, payload, &headers).expect_err("another payload");
        assert_eq!(signature(&err), &SignatureError::NoMatchingSignature);
        assert!(err.is_verification_failure(), "{err:?}");
    }
}

#[test]
fn a_delivery_signed_with_another_key_or_too_long_ago_is_rejected() {
    let client = client_with(Some(KEY));
    let forged = signed(OTHER_KEY, now(), PAYLOAD.as_bytes());
    let err = read(&client, PAYLOAD.as_bytes(), &forged).expect_err("a forgery");
    assert_eq!(
        err.to_string(),
        "webhook signature verification failed: no matching signature found"
    );
    assert_eq!(signature(&err), &SignatureError::NoMatchingSignature);
    let stale = signed(KEY, now() - 360, PAYLOAD.as_bytes());
    assert!(matches!(
        check(&client, &stale),
        Err(SignatureError::TimestampTooOld { .. })
    ));
    let err = read(&client, PAYLOAD.as_bytes(), &[]).expect_err("no headers");
    assert_eq!(
        signature(&err),
        &SignatureError::MissingHeader("webhook-id")
    );
}

#[test]
fn the_key_of_a_call_replaces_the_clients_and_an_empty_one_is_an_error() {
    let headers = signed(KEY, now(), PAYLOAD.as_bytes());
    for client in [client_with(None), client_with(Some(OTHER_KEY))] {
        assert_eq!(check_with(&client, KEY, &headers), Ok(()));
    }
    let client = client_with(Some(KEY));
    assert_eq!(
        check_with(&client, OTHER_KEY, &headers),
        Err(SignatureError::NoMatchingSignature)
    );
    for empty in ["", " "] {
        assert_eq!(
            check_with(&client, empty, &headers),
            Err(WebhookKeyError::Invalid.into())
        );
    }
}

#[test]
fn without_a_key_the_call_is_refused() {
    let headers = signed(KEY, now(), PAYLOAD.as_bytes());
    for client in [client_with(None), client_with(Some("  "))] {
        let err = read(&client, PAYLOAD.as_bytes(), &headers).expect_err("no key");
        assert_eq!(signature(&err), &WebhookKeyError::Missing.into());
        assert!(err.to_string().contains("webhook_key"), "{err}");
    }
}

#[test]
fn a_base64_key_is_trimmed_and_a_malformed_one_is_reported() {
    let headers = signed(KEY, now(), PAYLOAD.as_bytes());
    let spaced = format!("  {KEY}\r\n");
    assert_eq!(check(&client_with(Some(&spaced)), &headers), Ok(()));
    assert_eq!(check_with(&client_with(None), &spaced, &headers), Ok(()));
    let bad = client_with(Some("whsec_not base64!"));
    assert_eq!(check(&bad, &headers), Err(WebhookKeyError::Invalid.into()));
    assert_eq!(
        check_with(&client_with(Some(KEY)), "whsec_not base64!", &headers),
        Err(WebhookKeyError::Invalid.into())
    );
    // The client's key is not decoded if the call has one.
    assert_eq!(check_with(&bad, KEY, &headers), Ok(()));
}

#[test]
fn the_check_does_not_decode_and_a_payload_that_cannot_be_read_is_no_forgery() {
    let client = client_with(Some(KEY));
    let body = b"\xffnot an event";
    let headers = signed(KEY, now(), body);
    client
        .beta()
        .webhooks()
        .verify_signature(body, &headers)
        .expect("the payload is not read");
    let err = read(&client, body, &headers).expect_err("no event");
    assert!(matches!(err, WebhookError::Payload(_)), "{err:?}");
    assert!(!err.is_verification_failure(), "{err:?}");
    // A forgery is refused before its payload is read.
    let err = read(&client, body, &signed(OTHER_KEY, now(), body)).expect_err("a forgery");
    assert_eq!(signature(&err), &SignatureError::NoMatchingSignature);
}

#[test]
fn a_payload_may_have_the_key_that_serde_json_reserves_but_not_be_too_deep() {
    let client = client_with(Some(KEY));
    let deep = format!("{}{}", "[".repeat(100_000), "]".repeat(100_000));
    for (field, is_read) in [
        (r#"{"$serde_json::private::RawValue":"1"}"#, true),
        (&deep, false),
    ] {
        let payload = PAYLOAD.replacen('{', &format!(r#"{{"later":{field},"#), 1);
        let headers = signed(KEY, now(), payload.as_bytes());

        let event = read(&client, payload.as_bytes(), &headers);

        assert_eq!(event.is_ok(), is_read, "{field:.40}");
    }
}

#[test]
fn a_copy_of_the_client_keeps_the_key_until_it_is_given_another() {
    let headers = signed(KEY, now(), PAYLOAD.as_bytes());
    let verify = |builder| check(&offline(builder), &headers);
    let copy = || client_with(Some(KEY)).to_builder();
    assert_eq!(verify(copy()), Ok(()));
    assert_eq!(
        verify(copy().webhook_key(OTHER_KEY)),
        Err(SignatureError::NoMatchingSignature)
    );
    assert_eq!(
        verify(copy().webhook_key("")),
        Err(WebhookKeyError::Missing.into())
    );
}

#[test]
fn keys_are_redacted_in_debug_output() {
    let client = client_with(Some(KEY));
    let shown = format!("{client:?} {:?}", Client::builder().webhook_key(KEY));
    assert!(
        !shown.contains(KEY) && !shown.contains(&KEY[KEY.len() / 2..]),
        "{shown}"
    );
    assert!(
        shown.contains(r#"webhook_key: Some("REDACTED")"#),
        "{shown}"
    );
    let handle = format!("{:?}", client.beta().webhooks().key(OTHER_KEY));
    assert!(!handle.contains(OTHER_KEY), "{handle}");
    assert!(handle.ends_with("key: Some(REDACTED) }"), "{handle}");
    assert!(format!("{:?}", client.beta().webhooks()).ends_with("key: None }"));
}
