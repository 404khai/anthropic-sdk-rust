// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

use super::{signature::*, *};
use crate::error::{SignatureError, WebhookKeyError};

// Made-up keys, not secrets. The expected signatures were computed outside this crate, with
// Python's `hmac` module and again with the `standardwebhooks` npm package.
const KEY: &str = concat!("whsec_", "MadeUpKeyNotASecretForTests00001");
const ID: &str = "msg_madeUpForTheseTests004";
const TIMESTAMP: u64 = 1_763_640_000;
const PAYLOAD: &[u8] = br#"{"count": 3000000007}"#;
const SIGNATURE: &str = "v1,rA8xixmopQN/vQ3o34+P2L6rHEyqK6ZKoSKOET1EaQQ=";

fn key() -> SigningKey {
    SigningKey::from_base64(KEY).unwrap()
}

/// The key whose bytes are "secret\n" (base64 c2VjcmV0Cg==).
fn raw_secret() -> SigningKey {
    SigningKey(b"secret\n".to_vec())
}

fn headers(id: &str, timestamp: &str, signature: &str) -> [(String, String); 3] {
    [
        (HEADER_ID.to_owned(), id.to_owned()),
        (HEADER_TIMESTAMP.to_owned(), timestamp.to_owned()),
        (HEADER_SIGNATURE.to_owned(), signature.to_owned()),
    ]
}

fn reference_headers() -> [(String, String); 3] {
    headers(ID, &TIMESTAMP.to_string(), SIGNATURE)
}

fn reason(result: Result<(), SignatureError>) -> SignatureError {
    let error = result.expect_err("a delivery that does not verify");
    assert!(error.is_verification_failure(), "{error:?}");
    error
}

fn key_error(result: Result<SigningKey, WebhookKeyError>) -> Option<WebhookKeyError> {
    result.err()
}

#[test]
fn signs_and_verifies_as_other_implementations_do() {
    assert_eq!(key().sign(ID, TIMESTAMP, PAYLOAD), SIGNATURE);
    verify(&key(), PAYLOAD, reference_headers(), TIMESTAMP).unwrap();
    // A key with `+` and `/` in it.
    let key =
        SigningKey::from_base64(concat!("whsec_", "MadeUpKey+NotASecret/ForTests002")).unwrap();
    let payload = br#"{"event":"crab.moved","direction":"sideways"}"#;
    let signature = "v1,1GrVJ0KlgHeU2VrSPpOkIpy8SRwSMSJI6bzsu9ZVF/8=";
    let id = "msg_madeUpForTheseTestsTwo";
    assert_eq!(key.sign(id, 1_731_000_123, payload), signature);
    verify(
        &key,
        payload,
        headers(id, "1731000123", signature),
        1_731_000_123,
    )
    .unwrap();
}

#[test]
fn a_32_byte_key_with_base64_padding_signs_and_verifies() {
    // Issued secrets are 32 bytes, so their base64 form ends in
    // padding; the 24-byte keys above do not. Key bytes 0x00..=0x1f.
    let key = SigningKey::from_base64(concat!(
        "whsec_",
        "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8="
    ))
    .unwrap();
    let signature = "v1,kLLcE/G+dC4OohCSEB9uGeBgmaicebOMaxk8IePQcV8=";
    assert_eq!(key.sign(ID, TIMESTAMP, PAYLOAD), signature);
    verify(
        &key,
        PAYLOAD,
        headers(ID, "1763640000", signature),
        TIMESTAMP,
    )
    .unwrap();
}

#[test]
fn a_key_in_the_url_safe_alphabet_is_read() {
    let key = SigningKey::from_base64("whsec_-__-").unwrap();
    assert_eq!(key.0, [0xfb, 0xff, 0xfe]);
}

#[test]
fn the_key_prefix_is_optional() {
    let bare = SigningKey::from_base64(KEY.trim_start_matches("whsec_")).unwrap();
    assert_eq!(bare.sign(ID, TIMESTAMP, PAYLOAD), SIGNATURE);
}

#[test]
fn undecodable_unpadded_or_empty_keys_are_invalid() {
    for invalid in [
        "",
        " \n",
        "whsec_",
        "whsec_****",
        "not base64!",
        "whsec_c2VjcmV0Cg",
        "whsec_c2Vj cmV0Cg==",
        "whsec_ c2VjcmV0Cg==",
    ] {
        let refused = key_error(SigningKey::from_base64(invalid));
        assert_eq!(refused, Some(WebhookKeyError::Invalid), "{invalid:?}");
    }
}

#[test]
fn whitespace_around_a_base64_key_is_ignored() {
    for padded in [
        " whsec_c2VjcmV0Cg==",
        "whsec_c2VjcmV0Cg==\n",
        "\tc2VjcmV0Cg==\r\n ",
    ] {
        let key = SigningKey::from_base64(padded).unwrap();
        assert_eq!(
            key.sign(ID, TIMESTAMP, PAYLOAD),
            raw_secret().sign(ID, TIMESTAMP, PAYLOAD)
        );
    }
}

#[test]
fn header_names_are_case_insensitive_and_the_first_occurrence_wins() {
    let mixed = [
        ("Content-Type", "application/json"),
        ("Webhook-Id", ID),
        ("WEBHOOK-TIMESTAMP", "1763640000"),
        ("webhook-Signature", SIGNATURE),
        // A repeated header must not let an appended value
        // override the one that was signed.
        ("webhook-id", "msg_someoneelse"),
    ];
    verify(&key(), PAYLOAD, mixed, TIMESTAMP).unwrap();
    let reversed = [
        ("webhook-id", "msg_someoneelse"),
        ("Webhook-Id", ID),
        ("webhook-timestamp", "1763640000"),
        ("webhook-signature", SIGNATURE),
    ];
    assert_eq!(
        reason(verify(&key(), PAYLOAD, reversed, TIMESTAMP)),
        SignatureError::NoMatchingSignature
    );
}

#[test]
fn headers_may_be_borrowed_pairs_byte_values_or_a_map() {
    let pairs: Vec<(String, Vec<u8>)> = reference_headers()
        .into_iter()
        .map(|(name, value)| (name, value.into_bytes()))
        .collect();
    verify(
        &key(),
        PAYLOAD,
        pairs.iter().map(|(n, v)| (n, v)),
        TIMESTAMP,
    )
    .unwrap();
    let map: std::collections::HashMap<String, String> = reference_headers().into_iter().collect();
    verify(&key(), PAYLOAD, &map, TIMESTAMP).unwrap();
    verify(&key(), PAYLOAD, map, TIMESTAMP).unwrap();
}

#[test]
fn each_missing_header_is_named() {
    for (index, name) in [HEADER_ID, HEADER_TIMESTAMP, HEADER_SIGNATURE]
        .into_iter()
        .enumerate()
    {
        let present: Vec<(String, String)> = reference_headers()
            .into_iter()
            .enumerate()
            .filter_map(|(i, header)| (i != index).then_some(header))
            .collect();
        let error = verify(&key(), PAYLOAD, present, TIMESTAMP).expect_err(name);
        assert_eq!(error, SignatureError::MissingHeader(name));
        assert!(error.to_string().ends_with(name), "{error}");
        assert!(error.is_verification_failure(), "{error:?}");
    }
    let error =
        verify(&key(), PAYLOAD, Vec::<(String, String)>::new(), TIMESTAMP).expect_err("none");
    assert_eq!(error, SignatureError::MissingHeader(HEADER_ID));
}

#[test]
fn an_empty_header_is_a_missing_one() {
    let signature = key().sign("", TIMESTAMP, PAYLOAD);
    let timestamp = TIMESTAMP.to_string();
    for (given, name) in [
        (headers("", &timestamp, &signature), HEADER_ID),
        (headers(ID, "", SIGNATURE), HEADER_TIMESTAMP),
        (headers(ID, &timestamp, ""), HEADER_SIGNATURE),
    ] {
        let error = verify(&key(), PAYLOAD, given, TIMESTAMP).expect_err(name);
        assert_eq!(error, SignatureError::MissingHeader(name));
    }
}

#[test]
fn an_empty_header_is_not_replaced_by_a_later_one() {
    for name in [HEADER_ID, HEADER_TIMESTAMP, HEADER_SIGNATURE] {
        let empty = (name.to_owned(), String::new());
        let given = std::iter::once(empty).chain(reference_headers());
        let error = verify(&key(), PAYLOAD, given, TIMESTAMP).expect_err(name);
        assert_eq!(error, SignatureError::MissingHeader(name));
    }
}

#[test]
fn malformed_timestamps_are_invalid_and_never_panic() {
    for malformed in [
        " ",
        "-1",
        "+1763640000",
        " 1763640000",
        "1763640000 ",
        "1763640000.0",
        "1.6e9",
        "0x10",
        "18446744073709551616",
        "99999999999999999999999",
    ] {
        assert_eq!(
            reason(verify(
                &key(),
                PAYLOAD,
                headers(ID, malformed, SIGNATURE),
                TIMESTAMP
            )),
            SignatureError::InvalidTimestamp,
            "{malformed:?}"
        );
    }
    // Non-UTF-8 bytes in a header value are a mismatch or an
    // invalid timestamp, never a panic.
    let raw: [(&str, &[u8]); 3] = [
        (HEADER_ID, b"\xff\xfe"),
        (HEADER_TIMESTAMP, b"1763640000"),
        (HEADER_SIGNATURE, SIGNATURE.as_bytes()),
    ];
    assert_eq!(
        reason(verify(&key(), PAYLOAD, raw, TIMESTAMP)),
        SignatureError::NoMatchingSignature
    );
    let raw: [(&str, &[u8]); 3] = [
        (HEADER_ID, ID.as_bytes()),
        (HEADER_TIMESTAMP, b"\xff"),
        (HEADER_SIGNATURE, SIGNATURE.as_bytes()),
    ];
    assert_eq!(
        reason(verify(&key(), PAYLOAD, raw, TIMESTAMP)),
        SignatureError::InvalidTimestamp
    );
}

#[test]
fn the_timestamp_tolerance_is_five_minutes_either_way() {
    let at = |now: u64| verify(&key(), PAYLOAD, reference_headers(), now);
    at(TIMESTAMP).unwrap();
    at(TIMESTAMP + 300).unwrap();
    at(TIMESTAMP - 300).unwrap();
    assert!(matches!(
        reason(at(TIMESTAMP + 301)),
        SignatureError::TimestampTooOld { .. }
    ));
    assert!(matches!(
        reason(at(TIMESTAMP - 301)),
        SignatureError::TimestampTooNew { .. }
    ));
    assert!(matches!(
        reason(at(u64::MAX)),
        SignatureError::TimestampTooOld { .. }
    ));
    // Saturating bounds: a clock at zero and a timestamp at the
    // top of the range are refused, not overflowed.
    assert!(matches!(
        reason(at(0)),
        SignatureError::TimestampTooNew { .. }
    ));
    let signature = key().sign(ID, u64::MAX, PAYLOAD);
    let far = headers(ID, "18446744073709551615", &signature);
    assert!(matches!(
        reason(verify(&key(), PAYLOAD, far, TIMESTAMP)),
        SignatureError::TimestampTooNew { .. }
    ));
    // The signature covers the parsed timestamp, so leading zeros do not matter.
    let padded = headers(ID, "0001763640000", SIGNATURE);
    verify(&key(), PAYLOAD, padded, TIMESTAMP).unwrap();
}

#[test]
fn any_one_valid_v1_entry_suffices_and_nothing_else_matches() {
    let bare = SIGNATURE.trim_start_matches("v1,");
    let accepted = [
        format!("v1,AAAA {SIGNATURE}"),
        format!("{SIGNATURE} v1,AAAA"),
        format!("v2,{bare} v1a,{bare} {SIGNATURE}"),
        format!("garbage  {SIGNATURE}  "),
        format!("{SIGNATURE} {SIGNATURE}"),
    ];
    for header in &accepted {
        verify(
            &key(),
            PAYLOAD,
            headers(ID, "1763640000", header),
            TIMESTAMP,
        )
        .unwrap_or_else(|e| panic!("{header:?}: {e}"));
    }
    let rejected = [
        " ".to_owned(),
        bare.to_owned(),
        format!("v2,{bare}"),
        format!("V1,{bare}"),
        format!("v1, {bare}"),
        format!("v1,{bare}A"),
        format!("v1,{}", &bare[..bare.len() - 4]),
        format!("v1,{}", bare.trim_end_matches('=')),
        "v1,".to_owned(),
        "v1,****".to_owned(),
        "v1,9ypizaEUn/81JAhkM4ZAae9s3qZQn7Ph0tuOmwc27+o=".to_owned(),
    ];
    for header in &rejected {
        assert_eq!(
            reason(verify(
                &key(),
                PAYLOAD,
                headers(ID, "1763640000", header),
                TIMESTAMP
            )),
            SignatureError::NoMatchingSignature,
            "{header:?}"
        );
    }
}

#[test]
fn a_different_key_id_timestamp_or_payload_does_not_verify() {
    let other =
        SigningKey::from_base64(concat!("whsec_", "MadeUpKey+NotASecret/ForTests002")).unwrap();
    assert_eq!(
        reason(verify(&other, PAYLOAD, reference_headers(), TIMESTAMP)),
        SignatureError::NoMatchingSignature
    );
    assert_eq!(
        reason(verify(
            &key(),
            PAYLOAD,
            headers("msg_other", "1763640000", SIGNATURE),
            TIMESTAMP
        )),
        SignatureError::NoMatchingSignature
    );
    assert_eq!(
        reason(verify(
            &key(),
            PAYLOAD,
            headers(ID, "1763640001", SIGNATURE),
            TIMESTAMP
        )),
        SignatureError::NoMatchingSignature
    );
    for payload in [
        &br#"{"count":3000000007}"#[..],
        br#"{"count": 3000000007} "#,
        b"",
        b"\xff\x00",
    ] {
        assert_eq!(
            reason(verify(&key(), payload, reference_headers(), TIMESTAMP)),
            SignatureError::NoMatchingSignature
        );
        let signed = headers(ID, "1763640000", &key().sign(ID, TIMESTAMP, payload));
        verify(&key(), payload, signed, TIMESTAMP).unwrap();
    }
}

#[test]
fn parse_says_that_a_payload_cannot_be_read() {
    let client = crate::Client::builder().build_offline();
    let parsed: serde_json::Value = parse(&client, PAYLOAD).unwrap();
    assert_eq!(parsed["count"], 3_000_000_007_u64);
    let error = parse::<serde_json::Value>(&client, b"{not json").expect_err("not JSON");
    assert_eq!(error.raw_text(), "{not json");
}

#[test]
fn a_bad_signature_is_reported_before_a_late_timestamp() {
    let forged = headers(ID, "1763640000", "v1,AAAA");
    let refused = verify(&key(), PAYLOAD, forged, TIMESTAMP + 3600);
    assert_eq!(reason(refused), SignatureError::NoMatchingSignature);

    let late = verify(&key(), PAYLOAD, reference_headers(), TIMESTAMP + 3600).unwrap_err();
    assert_eq!(
        late.to_string(),
        "webhook delivery rejected: it was signed 3600 seconds ago, more than the 300 seconds allowed"
    );
}
