// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The credential of a request: where it comes from, and what happens without one.

use super::*;

#[test]
fn a_key_that_is_no_header_value_fails_the_build() {
    let builder = builder_with_key("key\nwith-newline");
    let refused = builder
        .http_client(MockHttpClient::new())
        .async_sleep(InstantSleep::new())
        .build();
    let refused = refused.expect_err("a key with a newline");
    assert!(matches!(
        refused,
        anthropic::ConfigError::InvalidHeaderValue { name, .. } if name == CREDENTIAL_HEADER
    ));
}

#[cfg(any(feature = "rustls", feature = "native-tls"))]
#[test]
fn new_returns_an_error_for_a_key_that_is_no_header_value() {
    let refused = Client::new("key\nwith-newline").expect_err("a key with a newline");
    assert!(matches!(
        refused,
        anthropic::ConfigError::InvalidHeaderValue { name, .. } if name == CREDENTIAL_HEADER
    ));
    Client::new("key").expect("a valid key");
}

#[test]
fn a_request_without_a_credential_is_not_sent() {
    let (bare, mock, _) = mocked(Client::builder());
    let (keyed, keyed_mock, _) = mocked(builder_with_key("k"));
    let blanked = builder_with_key("k").default_header(CREDENTIAL_HEADER.to_uppercase(), " ");
    let (blanked, blanked_mock, _) = mocked(blanked);
    let mut calls = vec![
        call(&bare),
        call(&bare).header("x-unrelated", "v"),
        call(&keyed).header(CREDENTIAL_HEADER, ""),
        call(&blanked),
    ];
    for name in CREDENTIAL_HEADERS {
        calls.extend(["", "   "].map(|blank| call(&bare).header(*name, blank)));
    }
    for (number, call) in calls.into_iter().enumerate() {
        let err = block_on(call).expect_err("no credential");
        assert!(is_refused(&err, "MissingCredentials"), "{number}: {err:?}");
    }
    for mock in [mock, keyed_mock, blanked_mock] {
        assert!(mock.requests().is_empty());
    }
}

#[test]
fn a_header_of_the_call_or_of_the_client_is_a_credential() {
    for &name in CREDENTIAL_CARRIERS {
        let (bare, mock, _) = mocked(Client::builder());
        mock.push_json(200, OK);
        block_on(answered(call(&bare).header(name.to_uppercase(), "tenant"))).expect("answered");
        let (gateway, gateway_mock, _) = mocked(Client::builder().default_header(name, "gateway"));
        gateway_mock.push_json(200, OK);
        block_on(answered(call(&gateway))).expect("answered");
        for &other in CREDENTIAL_CARRIERS {
            let sent = |value| (other == name).then_some(value);
            assert_eq!(mock.last_request().header(other), sent("tenant"));
            assert_eq!(gateway_mock.last_request().header(other), sent("gateway"));
        }
    }
}

#[test]
fn a_credential_need_not_be_ascii() {
    let (bare, mock, _) = mocked(Client::builder());
    mock.push_json(200, OK);
    block_on(answered(call(&bare).header(CREDENTIAL_HEADER, "clé"))).expect("answered");
    assert_eq!(mock.last_request().header(CREDENTIAL_HEADER), Some("clé"));
}

#[test]
fn a_key_is_sent_beside_one_in_another_header() {
    let others = CREDENTIAL_CARRIERS.iter();
    for &name in others.filter(|name| !CREDENTIAL_HEADERS.contains(name)) {
        let (client, mock, _) = mocked(builder_with_key("k").default_header(name, "gateway"));
        mock.push_json(200, OK);
        block_on(answered(call(&client))).expect("answered");
        let request = mock.last_request();
        assert_eq!(request.header(CREDENTIAL_HEADER), Some(as_sent("k")));
        assert_eq!(request.header(name), Some("gateway"));
    }
}

#[test]
fn without_auth_sends_no_credentials() {
    let (client, mock, _) = mocked(builder_with_key("configured-key").without_auth());
    mock.push_json(200, OK).push_json(200, OK);
    block_on(answered(call(&client))).expect("answered");
    for &name in CREDENTIAL_HEADERS {
        assert_eq!(mock.last_request().header(name), None);
    }
    block_on(answered(call(&client).header(CREDENTIAL_HEADER, ""))).expect("answered");
    assert_eq!(mock.last_request().header(CREDENTIAL_HEADER), Some(""));
}

#[test]
fn without_auth_sends_a_default_header_alone() {
    for &name in CREDENTIAL_CARRIERS {
        let builder = builder_with_key("k").default_header(name, "gateway");
        let (client, mock, _) = mocked(builder.without_auth());
        mock.push_json(200, OK);
        block_on(answered(call(&client))).expect("answered");
        for &other in CREDENTIAL_CARRIERS {
            let sent = (other == name).then_some("gateway");
            assert_eq!(mock.last_request().header(other), sent);
        }
    }
}

#[test]
fn a_call_or_a_client_can_remove_the_credential_with_a_key_or_without() {
    let name = CREDENTIAL_HEADER.to_uppercase();
    for builder in [builder_with_key("k"), Client::builder()] {
        let (client, mock, _) = mocked(builder.clone());
        mock.push_json(200, OK);
        block_on(answered(call(&client).remove_header(&name))).expect("answered");
        assert_eq!(mock.last_request().header(CREDENTIAL_HEADER), None);

        let (client, mock, _) = mocked(builder.remove_default_header(&name));
        mock.push_json(200, OK);
        block_on(answered(call(&client))).expect("answered");
        assert_eq!(mock.last_request().header(CREDENTIAL_HEADER), None);
    }
}

#[test]
fn a_blank_key_leaves_without_auth_in_place_and_a_key_undoes_it() {
    let (client, mock, _) = mocked(with_key(Client::builder().without_auth(), " "));
    mock.push_json(200, OK);
    block_on(answered(call(&client))).expect("answered");
    assert_eq!(mock.last_request().header(CREDENTIAL_HEADER), None);

    let (keyed, ..) = mocked(with_key(Client::builder().without_auth(), "k"));
    let (copy, ..) = mocked(with_key(keyed.to_builder(), " "));
    let err = block_on(call(&copy)).expect_err("no credential");
    assert!(is_refused(&err, "MissingCredentials"), "{err:?}");
}
